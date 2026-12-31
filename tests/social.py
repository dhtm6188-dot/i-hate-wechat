"""Browser acceptance with a private loopback mock and ephemeral credentials.
Run from the repo root with Python Playwright and Chrome installed.
"""
import tempfile
import json, secrets, threading, sys, time
from pathlib import Path
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from playwright.sync_api import sync_playwright, expect

workspace = tempfile.TemporaryDirectory()
out = Path(workspace.name)
secret = secrets.token_hex(14)
calls = []


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def reply(self, code, body=b""):
        self.send_response(code)
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Allow-Methods", "POST, OPTIONS")
        self.send_header("Access-Control-Allow-Headers", "Content-Type, Authorization")
        self.send_header("Access-Control-Allow-Private-Network", "true")
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(body)

    def do_OPTIONS(self):
        self.reply(204)

    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        calls.append(
            (self.path, self.headers.get("Authorization") == "Bearer " + secret, req)
        )
        value = req["messages"][1]["content"]
        if value == "失败":
            return self.reply(401, secret.encode())
        if value == "稍后":
            time.sleep(1)
        self.reply(
            200,
            json.dumps({"choices": [{"message": {"content": "回复 " + value}}]}).encode(),
        )


srv = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
threading.Thread(target=srv.serve_forever, daemon=True).start()
url = f"http://127.0.0.1:{srv.server_port}/v1"
with sync_playwright() as pw:
    browser = pw.chromium.launch(channel="chrome")
    for w in [int(a) for a in sys.argv[1:]] or [1360, 390, 320, 768]:
        calls.clear()
        small = w <= 760
        ctx = browser.new_context(
            viewport={"width": w, "height": 860 if w != 320 else 690},
            is_mobile=small,
            has_touch=small,
        )
        p = ctx.new_page()
        p.set_default_timeout(3400)
        errors = []
        requests = []
        p.on("pageerror", lambda e: errors.append(str(e)))
        p.on(
            "request",
            lambda r: requests.append(r.url[:60])
            if r.url.startswith("http") and not r.url.startswith(url)
            else None,
        )
        p.goto(Path("product.html").resolve().as_uri())

        def click(a):
            try:
                scope = (
                    p.locator(".modal-card") if p.locator(".modal-card").count() else p
                )
                scope.locator('[data-act="' + a + '"]:visible').first.click()
                widths = p.evaluate(
                    """[...document.querySelectorAll('body,.square,.board-wrap,.paper,.forum-modal,.board-meta,.post,.board-search,.api-buttons,.tools,.modal-card')].filter(e=>e.clientWidth && e.scrollWidth>e.clientWidth+3).map(e=>e.className)"""
                )
                assert not widths, (w, a, widths)
                assert not errors, errors
            except:
                print("FAIL", w, a, errors, flush=True)
                p.screenshot(path=out / "failure.png")
                raise

        def shot(name):
            if w in (1360, 390):
                p.mouse.move(2, 2)
                p.screenshot(path=out / f"{name}-{w}.png")

        def api(a):
            p.locator('[data-api="' + a + '"]').click()

        def back():
            if small:
                click("back")

        def text(t):
            expect(p.locator("#screen")).to_contain_text(t)

        def ask(t):
            p.fill("form textarea", t)
            p.click("form .red")
            click("deliver-now")

        def check_post_headers():
            gaps = p.locator(".post-head").evaluate_all(
                """heads => heads.map(head => {
                const rect = selector => head.querySelector(selector).getBoundingClientRect();
                const name = rect('b'), avatar = rect('.avatar'), stamp = rect('.post-stamp');
                const line = head.querySelector('.post-byline');
                const center = r => r.top + r.height / 2;
                const tags = [...head.querySelectorAll('.tag')].filter(t => t.offsetWidth);
                return name.width >= 28 && tags.length > 0 &&
                  Math.abs(name.left-stamp.left) < 1 && Math.abs(center(avatar)-center(rect('.post-meta'))) < 2 &&
                  Math.abs(center(name)-center(rect('.number-chip'))) < 1 &&
                  tags.every(t => Math.abs(center(t.getBoundingClientRect())-center(name)) < 1) &&
                  line.scrollWidth <= line.clientWidth + 1 &&
                  rect('.post-more').left >= line.getBoundingClientRect().right;
            })"""
            )
            assert gaps and all(gaps), (w, gaps)

        click("plaza")
        check_post_headers()
        shot("plaza")
        click("post-menu-0")
        expect(p.locator(".all-topics .tag")).to_have_count(2)
        click("discuss-0")
        expect(p.locator(".discussion")).to_be_visible()
        click("close")
        click("author-0")
        shot("card")
        click("follow-0")
        click("by-author")
        expect(p.locator(".post")).to_have_count(1)
        click("reset-filters")
        click("scope-1")
        expect(p.locator(".post")).to_have_count(1)
        click("scope-0")
        click("mark-0")
        click("scope-2")
        expect(p.locator(".post")).to_have_count(1)
        click("scope-0")
        click("topic-2")
        expect(p.locator(".post")).to_have_count(1)
        click("topic-0")
        p.fill(".board-search input", "胶片")
        click("search")
        expect(p.locator(".post")).to_have_count(1)
        click("clear-search")
        click("discuss-0")
        p.fill(".reply-box textarea", "我带一把伞。")
        click("reply-post")
        text("我带一把伞。")
        click("close")
        click("interactions")
        text("回复过")
        click("close")
        click("compose")
        click("ask-post")
        click("tag-1")
        click("tag-3")
        p.fill(".write-area textarea", "附近有好吃的面馆吗？")
        shot("compose")
        for t in [0, 2, 4]:
            click(f"tag-{t}")
        p.set_input_files(
            "#attachment",
            {"name": "菜单.txt", "mimeType": "text/plain", "buffer": b"my-noodles"},
        )
        text("菜单.txt")
        click("publish")
        check_post_headers()
        click("post-menu-0")
        expect(p.locator(".all-topics .tag")).to_have_count(5)
        click("close")
        text("附近有好吃的面馆吗？")
        text("菜单.txt")
        click("author-0")
        click("bio")
        p.fill(".modal-card textarea", "喜欢煮面")
        click("save-bio")
        click("author-0")
        text("喜欢煮面")
        click("close")
        click("work")
        expect(p.locator(".square")).not_to_contain_text("菜单.txt")
        click("life")
        click("like-1")
        text("仅作者可见")
        click("me")
        click("save-local")
        expect(p.locator('.desk [data-act="save-local"]')).to_contain_text("关闭本机保存")
        p.reload()
        click("plaza")
        text("菜单.txt")
        click("scope-2")
        expect(p.locator(".post")).to_have_count(1)
        click("scope-0")
        assert not calls
        click("chat")
        click("open-2")
        click("api")
        shot("api")
        p.fill("#api-url", url)
        p.fill("#api-model", "mock")
        p.fill("#api-key", secret)
        p.select_option("#api-style", index=1)
        api("test")
        expect(p.locator(".api-status")).to_contain_text("连接成功")
        api("apply")
        ask("你好")
        text("回复 你好")
        assert (
            len(calls) == 2 and calls[-1][1] and calls[-1][0] == "/v1/chat/completions"
        )
        assert "严谨" in calls[-1][2]["messages"][0]["content"]
        back()
        click("groups")
        click("open-4")
        ask("这里是私人信息 @橘猫AI助手 只发这句")
        text("回复 只发这句")
        assert calls[-1][2]["messages"][1]["content"] == "只发这句" and "私人信息" not in str(
            calls[-1][2]
        )
        ask("@橘猫AI助手 稍后")
        back()
        click("direct")
        click("open-0")
        p.wait_for_timeout(1350)
        expect(p.locator(".conversation")).not_to_contain_text("回复 稍后")
        back()
        click("groups")
        click("open-4")
        text("回复 稍后")
        ask("@橘猫AI助手 失败")
        text("HTTP 401")
        back()
        click("plaza")
        click("compose")
        p.fill(".write-area textarea", "小满周末见")
        click("polish")
        api("polish")
        expect(p.locator("#polish-text")).to_have_text("回复 小满周末见")
        api("use")
        expect(p.locator(".write-area textarea")).to_have_value("回复 小满周末见")
        assert calls[-1][2]["messages"][1]["content"] == "小满周末见"
        click("close")
        click("work")
        click("me")
        text("接入个人 API")
        click("life")
        click("api")
        api("off")
        text("接入个人 API")
        click("plaza")
        click("compose")
        click("discard-post")
        click("compose")
        click("tag-0")
        p.fill(".write-area textarea", "配图测试")
        p.set_input_files(
            "#attachment",
            {
                "name": "sun.png",
                "mimeType": "image/png",
                "buffer": Path("docs/client/chat.png").read_bytes(),
            },
        )
        expect(p.locator(".forum-modal .square-photo")).to_be_visible()
        click("publish")
        assert p.locator(".square-photo").first.evaluate(
            "img=>img.decode().then(()=>img.naturalWidth>0)"
        )
        with p.expect_download() as download:
            p.locator("a[download]").first.click()
        assert (
            Path(download.value.path()).read_bytes()
            == Path("docs/client/chat.png").read_bytes()
        )
        click("me")
        p.once("dialog", lambda popup: popup.accept())
        click("save-local")
        expect(p.locator('.desk [data-act="save-local"]')).to_contain_text("开启本机")
        click("api")
        p.fill("#api-url", "http://example.invalid/v1")
        p.fill("#api-model", "mock")
        api("test")
        expect(p.locator(".api-status")).to_contain_text("HTTPS")
        api("close")
        assert (
            secret not in p.evaluate("JSON.stringify(localStorage)")
            and secret not in p.content()
        )
        assert not errors and not requests, (errors, requests)
        print("PASS", w, "local API calls", len(calls), flush=True)
        ctx.close()
    browser.close()
srv.shutdown()
srv.server_close()
workspace.cleanup()
