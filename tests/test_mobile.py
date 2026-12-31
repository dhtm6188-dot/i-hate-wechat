"""Offline verification for retry, history, iPhone Web Push and HTTPS-only registration."""
from pathlib import Path
import base64, tempfile, secrets, unittest, sys, json, importlib.util
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from app import create
from forum import Forum
from forum_core import Failure
from notifications import validate


def account(site, name):
    t = site.login(dict(login=name, password=secrets.token_hex(12), nickname=name), True)["token"]
    return t, site.auth(t)


def send(site, u, r, body, key=None):
    return site.send(u, dict(room=r, key=key or secrets.token_hex(15), body=body))


class Delivery(unittest.TestCase):
    def test_replay_large_gap_and_join_boundary(self):
        with tempfile.TemporaryDirectory() as folder:
            site = Forum(folder)
            ta, a = account(site, "alice")
            tb, b = account(site, "bobby")
            _, outsider = account(site, "charlie")
            g = site.group(a, dict(action="create", title="test"))
            r = g["room"]
            send(site, a, r, "before join")
            site.group(b, dict(action="join", code=g["code"]))
            with site.connection() as c:
                for n in range(216):
                    site.add(c, r, a, str(n), secrets.token_hex(16))
            key = secrets.token_hex(16)
            receipt = send(site, a, r, "last", key)
            site.pool.shutdown()
            site = Forum(folder)
            self.assertEqual(receipt, send(site, site.auth(ta), r, "last", key))
            page = site.snapshot(site.auth(tb), r)
            rows = page["messages"]
            self.assertEqual(len(rows), 100)
            while page["older"]:
                page = site.history(b, {"room": r, "before": rows[0]["id"]})
                rows = page["messages"] + rows
            self.assertEqual([x["body"] for x in rows], [str(n) for n in range(216)] + ["last"])
            with self.assertRaises(Failure):
                site.history(outsider, dict(room=r, before=100))
            site.pool.shutdown()

    def test_upgrade_and_restart_keep_first_notes_private(self):
        with tempfile.TemporaryDirectory() as folder:
            site = Forum(folder)
            _, a = account(site, "alice")
            tb, b = account(site, "bobby")
            number = site.snapshot(b, None)["me"]["number"]
            r = site.send(a, dict(number=number, body="sealed", key=secrets.token_hex(16)))["room"]
            # Simulate a pre-consent database with an unanswered message.
            with site.connection() as c:
                c.execute("DROP TABLE note_consents")
            site.pool.shutdown()
            site = Forum(folder)
            self.assertEqual(site.snapshot(site.auth(tb), r)["messages"], [])
            site.organize(b, dict(room=r, action="receive"))
            site.pool.shutdown()
            site = Forum(folder)
            self.assertEqual(site.snapshot(site.auth(tb), r)["messages"][0]["body"], "sealed")
            site.pool.shutdown()

    def test_origin_and_registration(self):
        with tempfile.TemporaryDirectory() as folder:
            origin = "https://chat.example.org"
            secret = secrets.token_urlsafe(20)
            app = create(folder, origin=origin, signup_code=secret)
            c = app.test_client()

            def post(path, data={}, tag="", source=origin):
                return c.post(
                    "/api/" + path,
                    base_url=origin,
                    json=data,
                    headers={"Origin": source, "Authorization": "Bearer " + tag},
                )

            body = dict(login="annie", nickname="A", password=secrets.token_hex(20))
            self.assertEqual(post("register", body).status_code, 403)
            body["code"] = secret
            self.assertEqual(post("register", body, source="https://else.example").status_code, 403)
            res = post("register", body)
            tag = res.json["token"]
            self.assertIn("HttpOnly", res.headers["Set-Cookie"])
            self.assertIn("Secure", res.headers["Set-Cookie"])
            self.assertEqual(post("resume").json["token"], tag)
            self.assertEqual(post("state").status_code, 401)
            self.assertEqual(post("state", tag=tag).status_code, 200)
            self.assertEqual(post("logout", tag=tag).status_code, 200)
            self.assertIsNone(post("resume").json["token"])

    @unittest.skipUnless(importlib.util.find_spec("pywebpush"), "install requirements-mobile.txt")
    def test_webpush_vapid_and_retries(self):
        from cryptography.hazmat.primitives.asymmetric import ec
        from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat
        from requests import Response
        from notifications import Notifications

        encode = lambda raw: base64.urlsafe_b64encode(raw).decode().rstrip("=")
        raw = (
            ec.generate_private_key(ec.SECP256R1())
            .public_key()
            .public_bytes(Encoding.X962, PublicFormat.UncompressedPoint)
        )
        subscription = {
            "endpoint": "https://web.push.apple.com/Q/" + secrets.token_urlsafe(32),
            "keys": {"p256dh": encode(raw), "auth": encode(secrets.token_bytes(16))},
        }
        with self.assertRaises(Failure):
            validate({**subscription, "endpoint": "https://127.0.0.1/private"})
        with tempfile.TemporaryDirectory() as folder:
            site = Forum(folder)
            ta, a = account(site, "ann")
            tb, b = account(site, "bob")
            push = Notifications(site, "https://chat.example.org", worker=False)
            cfg = push.settings(b, site.digest(tb), dict(action="subscribe", subscription=subscription))
            self.assertTrue(cfg["enabled"])
            with site.connection() as c:
                peer = site.seat(c, b)
            r = site.send(a, dict(number=peer, body="first", key=secrets.token_hex(16)))["room"]
            with site.connection() as c:
                self.assertEqual(c.execute("select count(*) from push_queue").fetchone()[0], 0)
            site.organize(b, dict(room=r, action="receive"))
            with site.connection() as c:
                self.assertEqual(c.execute("select count(*) from push_queue").fetchone()[0], 0)
            send(site, b, r, "reply")
            send(site, a, r, "secret-body")
            send(site, a, r, "second")
            with site.connection() as c:
                self.assertEqual(c.execute("select count(*) from push_queue").fetchone()[0], 1)
                c.execute("UPDATE push_queue SET due=0")
            with patch.object(push, "deliver", return_value=503):
                self.assertTrue(push.step())
            with site.connection() as c:
                self.assertEqual(c.execute("SELECT attempt FROM push_queue").fetchone()[0], 1)
                c.execute("UPDATE push_queue SET due=0")
            res = Response()
            res.status_code = 201
            with patch("requests.Session.request", return_value=res) as http:
                self.assertTrue(push.step())
                self.assertEqual(http.call_count, 1)
                packet = http.call_args.kwargs
                self.assertFalse(packet["allow_redirects"])
                self.assertNotIn(b"secret-body", packet["data"])
            with site.connection() as c:
                self.assertEqual(c.execute("select count(*) from push_queue").fetchone()[0], 0)
            send(site, a, r, "retry")
            with site.connection() as c:
                c.execute("UPDATE push_queue SET due=0")
            with patch.object(push, "deliver", return_value=410):
                push.step()
            self.assertFalse(push.settings(b, site.digest(tb), dict(action="status"))["enabled"])
            self.assertEqual(
                push.public, Notifications(site, "https://chat.example.org", worker=False).public
            )
            site.pool.shutdown()
