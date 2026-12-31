"""Device-scoped Web Push. SQLite messages are authoritative, pushes are only hints."""
import base64
import os
import re
import threading
import time
from urllib.parse import urlsplit

from forum_core import Failure

SCHEMA = """
CREATE TABLE IF NOT EXISTS devices(
 id TEXT PRIMARY KEY,owner TEXT NOT NULL,session_hash TEXT NOT NULL,subscription TEXT NOT NULL);
CREATE INDEX IF NOT EXISTS ix_dev_owner ON devices(owner);
CREATE TABLE IF NOT EXISTS push_queue(
 device TEXT,room INTEGER,mid INTEGER,attempt INTEGER,due INTEGER,
 PRIMARY KEY(device,room));
CREATE INDEX IF NOT EXISTS ix_push_due ON push_queue(due);
"""
DESTINATIONS = {"web.push.apple.com", "fcm.googleapis.com", "updates.push.services.mozilla.com"}


def validate(subscription):
    if not isinstance(subscription, dict):
        raise Failure("设备订阅无效。")
    try:
        endpoint = subscription["endpoint"]
        keys = subscription["keys"]
        url = urlsplit(endpoint)
        if (
            url.scheme != "https"
            or url.netloc not in DESTINATIONS
            or url.fragment
            or len(endpoint) > 3072
            or not url.path.startswith("/")
            or len(url.path) < 4
        ):
            raise ValueError
        for field, size in [("p256dh", 65), ("auth", 16)]:
            raw = keys[field]
            if (
                not re.fullmatch(r"[A-Za-z0-9_-]{19,100}={0,2}", raw)
                or len(base64.urlsafe_b64decode(raw + "==")) != size
            ):
                raise ValueError
        return dict(endpoint=endpoint, keys={k: keys[k] for k in ("p256dh", "auth")})
    except (ValueError, KeyError, TypeError, AttributeError):
        raise Failure("暂不支持该浏览器的推送服务。")


def queue(c, room, author, mid):
    # Coalesce repeated arrivals per device/room, never include message text.
    c.execute(
        """INSERT INTO push_queue(device,room,mid,attempt,due)
      SELECT d.id,m.room_id,?,0,? FROM members m JOIN devices d ON d.owner=m.owner
      JOIN sessions s ON s.token_hash=d.session_hash AND s.owner=d.owner
      WHERE m.room_id=? AND m.owner<>? AND m.muted=0 AND s.expires>?
        AND NOT EXISTS (SELECT 1 FROM first_notes f WHERE f.room=m.room_id)
        AND NOT EXISTS (SELECT 1 FROM blocks b WHERE
          (b.owner=m.owner AND b.peer=?) OR (b.owner=? AND b.peer=m.owner))
      ON CONFLICT(device,room) DO UPDATE SET mid=excluded.mid,attempt=0,
       due=min(push_queue.due,excluded.due)""",
        (mid, int(time.time()) + 1, room, author, int(time.time()), author, author),
    )


def unsubscribe(c, session_hash):
    c.execute(
        "DELETE FROM push_queue WHERE device IN (SELECT id FROM devices WHERE session_hash=?)",
        (session_hash,),
    )
    c.execute("DELETE FROM devices WHERE session_hash=?", (session_hash,))


class Notifications:
    def __init__(self, site, contact, *, worker=True):
        from py_vapid import Vapid
        from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat

        self.site = site
        if not re.fullmatch(
            r"(?:mailto:[^@\s]+@[^@\s]+\.[^@\s]+|https://[a-z0-9.-]+\.[a-z]+)", contact
        ):
            raise ValueError("IHW_PUSH_CONTACT 需要 mailto 地址或 HTTPS 来源")
        self.contact = contact
        path = site.db_path.parent / "push.key"
        if not path.exists():
            vapid = Vapid()
            vapid.generate_keys()
            with path.open("xb") as f:
                f.write(vapid.private_pem())
            path.chmod(0o600)
        self.signer = Vapid.from_file(str(path))
        raw = self.signer.public_key.public_bytes(Encoding.X962, PublicFormat.UncompressedPoint)
        self.public = base64.urlsafe_b64encode(raw).decode().rstrip("=")
        if worker:
            threading.Thread(target=self.run, name="web-push", daemon=True).start()

    def settings(self, owner, session, data):
        op = data.get("action")
        with self.site.connection() as c:
            if op == "subscribe":
                sub = validate(data.get("subscription"))
                ident = self.site.digest(sub["endpoint"])
                c.execute("BEGIN IMMEDIATE")
                unsubscribe(c, session)
                c.execute("DELETE FROM push_queue WHERE device=?", (ident,))
                c.execute(
                    "INSERT OR REPLACE INTO devices VALUES (?,?,?,?)",
                    (ident, owner, session, self.site.seal("device:" + ident, sub)),
                )
            elif op == "unsubscribe":
                unsubscribe(c, session)
            elif op not in ("status", "test"):
                raise Failure("无效操作。")
            device = c.execute(
                "SELECT * FROM devices WHERE owner=? AND session_hash=?", (owner, session)
            ).fetchone()
        if op == "test":
            if not device:
                raise Failure("请先开启提醒。")
            code = self.deliver(device)
            if code not in (200, 201, 202):
                raise Failure("推送服务未接受测试，请检查权限并重新订阅。")
        return {"available": True, "publicKey": self.public, "enabled": bool(device)}

    def deliver(self, device):
        import requests
        from pywebpush import webpush, WebPushException

        class Direct(requests.Session):
            def post(self, url, **kwargs):
                return super().post(url, **{**kwargs, "allow_redirects": False})

        try:
            sub = validate(self.site.unseal("device:" + device["id"], device["subscription"]))
            with Direct() as http:
                http.trust_env = False
                response = webpush(
                    sub,
                    data="new",
                    vapid_private_key=self.signer,
                    vapid_claims={"sub": self.contact},
                    ttl=1800,
                    timeout=8,
                    requests_session=http,
                )
                return response.status_code
        except WebPushException as err:
            return getattr(err.response, "status_code", 0)
        except Exception:
            return 0

    def step(self):
        now = int(time.time())
        with self.site.connection() as c:
            for item in c.execute(
                "SELECT DISTINCT session_hash FROM devices WHERE NOT EXISTS (SELECT 1 FROM sessions WHERE token_hash=session_hash AND expires>?)",
                (now,),
            ).fetchall():
                unsubscribe(c, item[0])
            job = c.execute(
                """SELECT q.*,d.* FROM push_queue q JOIN devices d ON d.id=q.device
                WHERE q.due<=? ORDER BY q.due LIMIT 1""",
                (now,),
            ).fetchone()
            if not job:
                return False
            ok = c.execute(
                """SELECT 1 FROM members m JOIN messages msg ON msg.room_id=m.room_id
              WHERE m.owner=? AND m.room_id=? AND msg.id=? AND m.muted=0
                AND NOT EXISTS (SELECT 1 FROM blocks b WHERE
                (b.owner=m.owner AND b.peer=msg.author) OR (b.owner=msg.author AND b.peer=m.owner))""",
                (job["owner"], job["room"], job["mid"]),
            ).fetchone()
        code = self.deliver(job) if ok else 204
        with self.site.connection() as c:
            params = (job["device"], job["room"], job["mid"])
            if code in (404, 410):
                unsubscribe(c, job["session_hash"])
            elif (code == 0 or code == 429 or code >= 500) and job["attempt"] < 4:
                delay = [10, 45, 180, 600][job["attempt"]]
                c.execute(
                    "UPDATE push_queue SET attempt=attempt+1,due=? WHERE device=? AND room=? AND mid=?",
                    (now + delay, *params),
                )
            else:
                c.execute("DELETE FROM push_queue WHERE device=? AND room=? AND mid=?", params)
        return True

    def run(self):
        while True:
            try:
                if not self.step():
                    time.sleep(2)
            except Exception:
                time.sleep(10)
