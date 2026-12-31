"""Loopback integration: separate browser profiles, real QR images, temporary DB."""
import os, secrets, subprocess, socket, tempfile, time, sys
from pathlib import Path
from playwright.sync_api import sync_playwright, expect

root = Path(__file__).resolve().parents[1]
temp = tempfile.TemporaryDirectory()
out = Path(os.environ.get("IHW_TEST_SHOTS", temp.name))
key = secrets.token_hex(24)
with socket.socket() as sock:
    sock.bind(("127.0.0.1", 0))
    addr = "127.0.0.1:" + str(sock.getsockname()[1])
origin = "http://" + addr
env = dict(
    os.environ, IHW_JOIN_KEY=key, IHW_BIND=addr, IHW_STATE=temp.name, IHW_ORIGIN=origin
)


def run():
    server = subprocess.Popen(
        [str(root / "server/target/debug/ihw-groups")],
        env=env,
        stdout=subprocess.DEVNULL,
    )
    for _ in range(100):
        try:
            socket.create_connection(
                ("127.0.0.1", int(addr.split(":")[-1])), 0.15
            ).close()
            return server
        except OSError:
            time.sleep(0.03)
    server.terminate()
    raise RuntimeError("Could not start local server")


server = run()


def shot(p, name):
    p.mouse.move(0, 0)
    p.wait_for_timeout(120)
    p.screenshot(path=out / (name + ".png"))


def act(p, cmd):
    scope = p.locator(".modal-card") if p.locator(".modal-card").count() else p
    scope.locator('[data-act="' + cmd + '"]:visible').first.click()


def g(p, cmd):
    scope = p.locator("#join-panel") if p.locator("#join-panel[open]").count() else p
    try:
        scope.locator('[data-group="' + cmd + '"]:visible').first.click()
    except:
        shot(p, "error")
        print("action", cmd, p.locator("#join-status").all_text_contents())
        raise


def dialog(p, mode):
    try:
        expect(p.locator("#join-panel[open]")).to_have_attribute(
            "data-mode", mode, timeout=4000
        )
    except:
        shot(p, "error")
        print("mode", mode, p.locator("#join-status").all_text_contents())
        raise


def login(p):
    dialog(p, "login")
    p.fill("#join-key", key)
    g(p, "connect")


def scan(p, path):
    p.set_input_files("#join-file", path)
    dialog(p, "preview")


def download(p, path):
    with p.expect_download() as info:
        p.click("#qr-save")
    info.value.save_as(path)


def send(p, msg):
    p.fill("#live-text", msg)
    g(p, "send")
    expect(p.locator("#remote-log")).to_contain_text(msg)


def check(p):
    assert p.evaluate("document.documentElement.scrollWidth<=innerWidth")
    assert not p.evaluate(
        """[...document.querySelectorAll('#join-panel,.group-form,.roster,.group-fields,.join-entry')].some(e=>e.offsetWidth&&e.scrollWidth>e.clientWidth+2)"""
    )


try:
    with sync_playwright() as pw:
        b = pw.chromium.launch(channel="chrome")
        errors = []

        def new(url, width=390, offline=False):
            c = b.new_context(
                viewport={"width": width, "height": 870},
                is_mobile=width < 700,
                has_touch=width < 700,
                offline=offline,
            )
            p = c.new_page()
            p.set_default_timeout(3400)
            p.on("pageerror", lambda e: errors.append(str(e)))
            p.goto(url)
            expect(p.locator(".desk")).to_be_visible()
            return p

        for w in [390, 320]:
            l = new((root / "product.html").as_uri(), w, True)
            act(l, "groups")
            g(l, "lookup")
            dialog(l, "lookup")
            example = l.locator('[data-group="example"]').inner_text()[-6:]
            l.fill("#join-number", example)
            g(l, "preview")
            dialog(l, "preview")
            expect(l.locator(".roster li")).to_have_count(35)
            check(l)
            g(l, "dismiss")
            g(l, "lookup")
            g(l, "example")
            g(l, "confirm")
            expect(l.locator(".conversation")).to_contain_text("36 人")
            act(l, "back")
            act(l, "new-group")
            l.fill(".group-name textarea", "本地摄影")
            act(l, "create")
            g(l, "local-card")
            dialog(l, "card")
            download(l, out / "offline.png")
            g(l, "dismiss")
            act(l, "back")
            g(l, "lookup")
            scan(l, out / "offline.png")
            expect(l.locator("#join-panel")).to_contain_text("本地摄影")
            g(l, "enter")
            expect(l.locator(".conversation")).to_contain_text("本地摄影")
            l.context.close()
            print("PASS offline", w, flush=True)
        a = new(origin, 1280)
        act(a, "groups")
        act(a, "new-group")
        act(a, "theme-2")
        act(a, "keep")
        a.fill(".group-name textarea", "一起拍日落")
        act(a, "limit-4")
        check(a)
        g(a, "create")
        dialog(a, "create")
        a.fill("#join-nick", "小满")
        g(a, "publish")
        login(a)
        dialog(a, "card")
        check(a)
        code = a.locator('[data-group="code"]').inner_text()
        assert len(code) == 6 and code.isdigit()
        shot(a, "invite-desktop")
        download(a, out / "invite.png")
        a.set_viewport_size({"width": 390, "height": 870})
        shot(a, "invite")
        g(a, "view")
        g(a, "enter")
        dialog(a, "room")
        send(a, "入群前的小秘密")
        p = new(origin)
        act(p, "groups")
        g(p, "lookup")
        dialog(p, "lookup")
        check(p)
        p.fill("#join-number", code)
        shot(p, "lookup")
        g(p, "preview")
        login(p)
        dialog(p, "preview")
        expect(p.locator(".roster li")).to_have_count(1)
        assert "入群前的小秘密" not in p.content()
        g(p, "dismiss")
        g(p, "list")
        dialog(p, "list")
        expect(p.locator("#join-panel")).to_contain_text("还没有共享群聊")
        g(p, "lookup")
        scan(p, out / "invite.png")
        # Simulate a camera with a canvas stream of the invitation we just saved.
        # No physical camera, images from the host, or microphone are accessed.
        g(p, "dismiss")
        g(p, "lookup")
        import base64

        p.evaluate(
            """async src=>{
    const qr=new Image();qr.src=src;await qr.decode();
    const c=document.createElement('canvas');c.width=qr.width;c.height=qr.height;
    const ctx=c.getContext('2d');ctx.drawImage(qr,0,0);
    navigator.mediaDevices.getUserMedia=async()=>{
      window.fakeCamera=c.captureStream(10);
      setTimeout(()=>ctx.drawImage(qr,0,0),75);
      return window.fakeCamera;
    }
  }""",
            "data:image/png;base64,"
            + base64.b64encode((out / "invite.png").read_bytes()).decode(),
        )
        g(p, "scan")
        dialog(p, "preview")
        assert p.evaluate(
            "window.fakeCamera.getTracks().every(t=>t.readyState==='ended')"
        )
        p.fill("#join-nick", "陈一")
        g(p, "confirm")
        dialog(p, "room")
        assert "入群前的小秘密" not in p.content()
        send(p, "明天几点集合？")
        expect(a.locator("#remote-log")).to_contain_text("明天几点集合？", timeout=6500)
        downloads = []
        p.on(
            "request",
            lambda req: downloads.append(req.url)
            if req.url.endswith("/groups/download")
            else None,
        )
        for name in ("海边.mp4", "转发.mp4"):
            a.set_input_files(
                "#shared-attachment",
                {"name": name, "mimeType": "video/mp4", "buffer": b"video fixture"},
            )
            g(a, "upload")
            expect(p.locator("#remote-log")).to_contain_text(name, timeout=6500)
            if name == "海边.mp4":
                assert not downloads
                g(p, "fetch-file")
                expect(p.locator(".remote-open a")).to_be_visible()
                assert len(downloads) == 1
            else:
                g(p, "fetch-file")
                expect(p.locator(".remote-open a")).to_have_count(2)
                assert len(downloads) == 1
        other = new(origin + "/#join=" + code, 320)
        login(other)
        dialog(other, "preview")
        check(other)
        other.fill("#join-nick", "阿哲")
        g(other, "confirm")
        dialog(other, "room")
        send(a, "下午五点，老码头。")
        expect(p.locator("#remote-log")).to_contain_text("下午五点", timeout=6500)
        q = new(origin + "/#join=" + code)
        login(q)
        dialog(q, "preview")
        check(q)
        expect(q.locator(".roster li")).to_have_count(3)
        q.fill("#join-nick", "阿南")
        shot(q, "preview")
        g(q, "confirm")
        dialog(q, "room")
        expect(q.locator("#remote-log")).to_contain_text("从你加入")
        send(q, "大家好，我带三脚架。")
        expect(a.locator("#remote-log")).to_contain_text("三脚架", timeout=6500)
        shot(q, "room")
        full = new(origin + "/#join=" + code)
        login(full)
        dialog(full, "preview")
        expect(full.locator("#join-panel")).to_contain_text("已满")
        expect(full.locator('[data-group="confirm"]')).to_have_count(0)
        g(a, "share")
        g(a, "gate")
        expect(a.locator("#join-panel")).to_contain_text("已关闭")
        g(full, "dismiss")
        act(full, "groups")
        g(full, "lookup")
        full.fill("#join-number", code)
        g(full, "preview")
        expect(full.locator("#join-status")).to_contain_text("未找到")
        g(a, "gate")
        expect(a.locator("#invite-qr")).to_be_visible()
        server.terminate()
        server.wait()
        server = run()
        p.reload()
        act(p, "groups")
        g(p, "list")
        dialog(p, "list")
        expect(p.locator("#join-panel")).to_contain_text("一起拍日落")
        g(p, "remote")
        g(p, "enter")
        expect(p.locator("#remote-log")).to_contain_text("三脚架")
        assert not errors, errors
        b.close()
        print(
            "PASS host, code, QR, preview, 4 members, chat, capacity, invite gate and durable state"
        )
finally:
    server.terminate()
    server.wait()
    temp.cleanup()
