"""Development on loopback or single-instance deployment behind an HTTPS reverse proxy."""
import os, logging, webbrowser, sys, secrets, re
from urllib.parse import urlsplit
import notifications
from pathlib import Path
from flask import Flask, request, jsonify, send_from_directory
from werkzeug.serving import make_server
from werkzeug.exceptions import HTTPException
from forum_core import Failure
from forum import Forum, require

HERE = Path(__file__).resolve().parent


def create(
    folder,
    *,
    origin=None,
    signup_code=None,
    contact=None,
    prefix="/",
    push_worker=True,
    account_limit=None
):
    app = Flask(__name__, static_folder=None)
    app.config["MAX_CONTENT_LENGTH"] = 64000
    site = Forum(folder)
    app.extensions["forum"] = site

    if origin:
        if (
            not re.fullmatch(r"https://[a-z0-9.-]+(?::[0-9]{1,5})?", origin)
            or not signup_code
            or len(signup_code) < 16
        ):
            raise ValueError("请设置 HTTPS 来源和至少 16 位的随机注册口令")
        app.config["SESSION_COOKIE_SECURE"] = True
    if not re.fullmatch(r"/(?:[a-z0-9_-]+/)*", prefix):
        raise ValueError("Invalid base path")
    pushes = (
        notifications.Notifications(site, contact, worker=push_worker) if contact and origin else None
    )
    app.extensions["push"] = pushes
    cookie = "ihw_mobile"

    def session_tag(token):
        return site.digest("browser:" + token)[:32]

    @app.before_request
    def local():
        if origin:
            require(request.host == urlsplit(origin).netloc, "请用绑定的域名访问", 403)
            if request.method == "POST":
                require(request.headers.get("Origin") == origin, "来源不符", 403)
        else:
            require(
                request.host
                in ("localhost", "127.0.0.1", "127.0.0.1:" + str(request.environ["SERVER_PORT"])),
                "请使用本机地址",
                403,
            )
            if request.headers.get("Origin"):
                require(request.headers["Origin"] == request.host_url.rstrip("/"), "来源不符", 403)

    @app.after_request
    def secure(response):
        response.headers.update(
            {
                "Cache-Control": "no-store",
                "Referrer-Policy": "no-referrer",
                "X-Robots-Tag": "noindex, nofollow, noarchive",
                "X-Content-Type-Options": "nosniff",
                "Content-Security-Policy": "default-src 'self'; connect-src 'self'; style-src 'self'; img-src 'self'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'",
            }
        )
        return response

    @app.errorhandler(Exception)
    def errors(exc):
        if isinstance(exc, HTTPException):
            return jsonify(error="请求或路径无效。"), exc.code
        if isinstance(exc, Failure):
            return jsonify(error=exc.words), exc.status
        return jsonify(error="操作未完成，请检查输入后重试。"), 400

    @app.get("/")
    @app.get("/<name>")
    def page(name="index.html"):
        require(
            name
            in [
                "index.html",
                "topics.js",
                "chat.js",
                "forum.css",
                "logo.svg",
                "holiday.png",
                "icon-180.png",
                "sw.js",
                "mobile.js",
                "manifest.webmanifest",
                "icon-512.png",
                "cat.webp",
                "sunrise.png",
            ],
            "未找到页面",
            404,
        )
        return send_from_directory(HERE / "web", name)

    @app.post("/api/<path>")
    def api(path):
        data = request.get_json()
        require(isinstance(data, dict))
        if path in ["register", "login"]:
            site.throttle(request.remote_addr, "access", 30)
            if origin and path == "register":
                supplied = data.get("code")
                require(
                    isinstance(supplied, str)
                    and secrets.compare_digest(supplied.encode(), signup_code.encode()),
                    "注册口令不正确。",
                    403,
                )
            result = site.login(data, path == "register", account_limit)
            if not origin:
                return jsonify(result)
            token = result["token"]
            response = jsonify(token=session_tag(token))
            previous = request.cookies.get(cookie)
            if previous:
                with site.connection() as c:
                    notifications.unsubscribe(c, site.digest(previous))
                    c.execute("DELETE FROM sessions WHERE token_hash=?", (site.digest(previous),))
            response.set_cookie(
                cookie,
                token,
                max_age=604800,
                secure=True,
                httponly=True,
                samesite="Strict",
                path=prefix,
            )
            return response
        auth = request.headers.get("Authorization", "").removeprefix("Bearer ")
        token = request.cookies.get(cookie, "") if origin else auth
        if path == "resume":
            if origin and token:
                try:
                    site.auth(token)
                    return jsonify(token=session_tag(token))
                except Failure:
                    pass
            return jsonify(token=None)
        if origin:
            require(token and secrets.compare_digest(auth, session_tag(token)), "登录状态已变更", 401)
        owner = site.auth(token)
        if path == "logout":
            with site.connection() as c:
                notifications.unsubscribe(c, site.digest(token))
                c.execute("DELETE FROM sessions WHERE token_hash=?", (site.digest(token),))
            site.changed(owner)
            response = jsonify(ok=True)
            if origin:
                response.delete_cookie(
                    cookie, path=prefix, secure=True, httponly=True, samesite="Strict"
                )
            return response
        if path == "push":
            if not pushes:
                return jsonify(available=False, enabled=False)
            site.throttle(owner, "push", 20)
            return jsonify(pushes.settings(owner, site.digest(token), data))
        if path == "changes":
            version = site.revision(owner, data.get("since", ""))
            site.auth(token)
            return jsonify(version=version)
        if path == "state":
            r = data.get("room")
            require(r is None or type(r) is int and r > 0)
            return jsonify(site.snapshot(owner, r))
        routes = {
            "history": site.history,
            "settings": site.settings,
            "send": site.send,
            "lookup": site.lookup,
            "group": site.group,
            "organize": site.organize,
            "posts": site.forum,
        }
        require(path in routes)
        return jsonify(routes[path](owner, data))

    return app


if __name__ == "__main__":
    os.umask(0o077)
    logging.getLogger("werkzeug").setLevel(logging.ERROR)
    server = make_server(
        "127.0.0.1",
        int(os.getenv("PORT", "8791")),
        create(os.getenv("IHW_DATA", HERE / "data")),
        threaded=True,
    )
    url = "http://127.0.0.1:%s/" % server.server_port
    print("I Hate WeChat · " + url, flush=True)
    if "--open" in sys.argv:
        webbrowser.open(url)
    server.serve_forever()
