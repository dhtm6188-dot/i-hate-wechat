"""Usage, deduplication and round-trip archival in a disposable offline profile."""
from pathlib import Path
import tempfile, sys, zipfile, json
from playwright.sync_api import sync_playwright, expect

out = Path(__file__).resolve().parents[1]
photo = (out / "docs/chat.png").read_bytes()
with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
    b = pw.chromium.launch(channel="chrome")
    for w in [int(s) for s in sys.argv[1:]] or [1360, 390, 320]:
        c = b.new_context(
            viewport=dict(width=w, height=850),
            offline=True,
            is_mobile=w <= 760,
            has_touch=w <= 760,
        )
        p = c.new_page()
        p.set_default_timeout(3000)
        errors = []
        net = []
        p.on("pageerror", lambda e: errors.append(str(e)))
        p.on(
            "request",
            lambda r: net.append(r.url[:70])
            if r.url.startswith(("http", "ws"))
            else None,
        )
        p.goto((out / "product.html").as_uri())

        def click(cmd, k="act"):
            try:
                p.locator("[data-" + k + '="' + cmd + '"]:visible').first.click()
                assert not errors, errors
            except:
                print(
                    "FAIL",
                    cmd,
                    errors,
                    p.locator("#vault-panel").inner_text()[:500],
                    flush=True,
                )
                raise

        def vault(cmd):
            click(cmd, "vault")

        def back():
            if w <= 760:
                click("back")

        def stats():
            return p.evaluate(
                """async()=>{const db=await new Promise((ok,no)=>{
     const r=indexedDB.open('ihw-files-v1:'+location.pathname);r.onsuccess=()=>ok(r.result);r.onerror=no});
     const read=s=>new Promise(ok=>{const q=db.transaction(s).objectStore(s).getAll();q.onsuccess=()=>ok(q.result.map(r=>r.blob.size))});
     return [await read('original'),await read('cache'),new Blob([localStorage.getItem('ihw-desk-v1')]).size]}"""
            )

        click("me")
        click("save-local")
        expect(p.locator('[data-act="save-local"]')).to_contain_text("关闭本机")
        click("chat")
        click("open-0")
        file = lambda name: dict(name=name, mimeType="image/png", buffer=photo)
        p.set_input_files("form input[type=file]", file("晚霞.png"))
        expect(p.locator("form .square-photo")).to_be_visible()
        p.fill("form textarea", "周末的照片")
        p.click("form .red")
        click("cancel-send")
        expect(p.locator("form textarea")).to_have_value("周末的照片")
        p.click("form .red")
        click("deliver-now")
        for i in range(9):
            p.locator(".media-card [data-vault=forward]").last.click()
            vault("to-0")
            p.click("form .red")
            click("deliver-now")
        expect(p.locator(".log .media-card")).to_have_count(10)
        expect(p.locator(".log .media-card .square-photo").last).to_be_visible()
        first, thumbs, size = stats()
        print("DUPLICATE_TEST", w, len(photo), first, thumbs, size, flush=True)
        assert first == [len(photo)] and len(thumbs) == 1 and size < len(photo)
        back()
        click("plaza")
        click("compose")
        p.fill(".write-area textarea", "同一份照片")
        p.set_input_files("#attachment", file("同一张.png"))
        expect(p.locator(".modal-card .square-photo")).to_be_visible()
        click("publish")
        assert stats()[0] == [len(photo)]
        click("me")
        click("vault")
        expect(p.locator(".vault-summary")).to_be_visible()

        def readable():
            assert not p.evaluate(
                """[...document.querySelectorAll('.vault-line,.vault-summary,#vault-panel,.cache-settings,body')].some(e=>e.clientWidth&&e.scrollWidth>e.clientWidth+2)"""
            )

        readable()
        vault("preview")
        vault("dashboard")
        assert stats()[1] == thumbs
        vault("preview")
        vault("clear")
        expect(p.locator(".vault-summary")).to_be_visible()
        assert stats()[1] == [] and stats()[0] == [len(photo)]
        p.select_option("#cache-max", "0")
        vault("settings")
        expect(p.locator(".vault-summary")).to_be_visible()
        vault("export-all")
        with p.expect_download() as info:
            p.locator(".download-zip").click()
        archive = Path(tmp) / "archive.zip"
        info.value.save_as(archive)
        with zipfile.ZipFile(archive) as z:
            assert z.testzip() is None
            files = [n for n in z.namelist() if n.startswith("files/")]
            assert len(files) == 1 and z.read(files[0]) == photo
            manifest = json.loads(z.read("manifest.json"))
            assert (
                len(manifest["files"]) == 11
                and "周末的照片" in z.read("messages.txt").decode()
            )
            assert (
                "周老师" not in z.read("messages.txt").decode()
                and "周六能一起去吗" not in z.read("messages.txt").decode()
            )
        vault("dashboard")
        broken = bytearray(archive.read_bytes())
        broken[broken.index(photo) + 16] ^= 1
        p.set_input_files(
            "#archive-input",
            dict(name="broken.zip", mimeType="application/zip", buffer=bytes(broken)),
        )
        expect(p.locator("#vault-panel")).to_contain_text("校验失败")
        assert stats()[0] == [len(photo)]
        vault("dashboard")
        p.set_input_files("#archive-input", archive)
        vault("release")
        vault("confirm-release")
        expect(p.locator(".vault-summary")).to_be_visible()
        assert stats()[0] == []
        vault("close")
        p.reload()
        click("open-0")
        expect(p.locator(".log")).to_contain_text("原件不在本机")
        back()
        click("me")
        click("vault")
        p.set_input_files("#archive-input", archive)
        vault("recover")
        expect(p.locator(".vault-summary")).to_be_visible()
        assert stats()[0] == [len(photo)]
        vault("close")
        click("chat")
        click("open-0")
        expect(p.locator(".log .square-photo").last).to_be_visible()
        with p.expect_download() as info:
            p.locator(".log a[download]").last.click()
        assert Path(info.value.path()).read_bytes() == photo
        assert stats()[1] == []
        back()
        click("me")
        p.once("dialog", lambda popup: popup.accept())
        click("save-local")
        expect(p.locator('[data-act="save-local"]')).to_contain_text("开启本机")
        assert stats()[:2] == [[], []]
        assert not errors and not net, (errors, net)
        print("PASS storage", w, flush=True)
        c.close()
    b.close()
