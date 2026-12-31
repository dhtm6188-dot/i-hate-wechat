"""Requires Chrome, Playwright and ffmpeg. No external servers or personal media."""
import os, secrets, subprocess, socket, tempfile, time
from pathlib import Path
from playwright.sync_api import sync_playwright, expect

root = Path(__file__).resolve().parents[1]


def same(p, link, file):
    with p.expect_download() as dl:
        link.click()
    assert dl.value.path().read_bytes() == file.read_bytes()
    print("byte match", file.name, file.stat().st_size, flush=True)


def run(tmp, pw):
    photo = tmp / "test.png"
    movie = tmp / "test.mp4"
    for file, source, extra in [
        (
            photo,
            "testsrc2=size=5120x2880,noise=alls=16:allf=t+u",
            ["-frames:v", "1", "-threads", "2"],
        ),
        (
            movie,
            "testsrc2=size=3840x2160:rate=24:duration=4",
            [
                "-c:v",
                "libx264",
                "-preset",
                "ultrafast",
                "-threads",
                "4",
                "-crf",
                "13",
                "-movflags",
                "+faststart",
            ],
        ),
    ]:
        subprocess.run(
            ["ffmpeg", "-v", "error", "-f", "lavfi", "-i", source, *extra, str(file)],
            check=True,
        )
        assert file.stat().st_size > 16 * 1024**2
    b = pw.chromium.launch(channel="chrome")
    p = b.new_page(offline=True, viewport=dict(width=390, height=844))
    p.set_default_timeout(10000)
    errors = []
    p.on("pageerror", lambda e: errors.append(str(e)))
    p.goto((root / "index.html").as_uri())

    def act(cmd):
        p.locator(f'[data-act="{cmd}"]:visible').first.click()

    act("scene-21")
    act("after")
    act("quality")
    act("try-publish")
    expect(p.locator("#attachment")).to_be_attached()
    act("close")
    act("me")
    act("save-local")
    act("plaza")
    for file in (photo, movie):
        act("compose")
        p.set_input_files("#attachment", file)
        p.locator(".forum-modal .media-card a[download]").wait_for()
        act("publish")
        row = p.locator(".square .media-card").first
        if file == photo:
            row.locator(".open-photo").click()
            expect(p.locator("#vault-panel")).to_contain_text("5120 × 2880")
            p.click("#vault-panel .vault-close")
        else:
            row.locator(".file-play").click()
            expect(row).to_contain_text("3840 × 2160")
        p.reload()
        act("product")
        act("plaza")
        same(p, row.locator("a[download]"), file)
    # A movie larger than the former ZIP reader limit must be restorable.
    act("me")
    act("vault")
    p.click("[data-vault=export-all]")
    with p.expect_download() as archive:
        p.click(".download-zip")
    backup = tmp / "originals.zip"
    archive.value.save_as(backup)
    p.click("[data-vault=dashboard]")
    p.set_input_files("#archive-input", backup)
    p.click("[data-vault=release]")
    p.click("[data-vault=confirm-release]")
    p.wait_for_selector("#archive-input", state="attached")
    p.set_input_files("#archive-input", backup)
    p.click("[data-vault=recover]")
    p.wait_for_selector(".vault-summary")
    p.click("#vault-panel .vault-close")
    act("plaza")
    same(p, p.locator(".square .media-card a[download]").first, movie)
    p.close()
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        addr = "127.0.0.1:" + str(sock.getsockname()[1])
    key = secrets.token_hex(24)
    origin = "http://" + addr
    env = dict(
        os.environ,
        IHW_JOIN_KEY=key,
        IHW_BIND=addr,
        IHW_STATE=str(tmp),
        IHW_ORIGIN=origin,
    )
    server = subprocess.Popen([str(root / "server/target/debug/ihw-groups")], env=env)
    try:
        for _ in range(100):
            try:
                socket.create_connection(
                    ("127.0.0.1", int(addr.split(":")[-1])), 0.15
                ).close()
                break
            except OSError:
                time.sleep(0.03)

        def member():
            page = b.new_page(viewport=dict(width=390, height=844))
            page.set_default_timeout(12000)
            page.on("pageerror", lambda e: errors.append(str(e)))
            page.goto(origin)
            page.locator("[data-act=plaza]:visible").first.click()
            page.click(".site-entry")
            page.fill("#join-key", key)
            page.click("[data-group=connect]")
            page.wait_for_selector("[data-group=share-new]")
            return page

        a = member()
        receiver = member()
        transfers = []
        receiver.on(
            "request",
            lambda r: transfers.append(r.url) if r.url.endswith("/fetch") else None,
        )
        for file in (photo, movie):
            a.click("[data-group=share-new]")
            a.set_input_files("#site-file", file)
            a.fill("#site-caption", file.name)
            offsets = []

            def interrupt(route):
                import json

                raw = route.request.post_data_buffer
                end = 4 + int.from_bytes(raw[:4], "big")
                offsets.append(json.loads(raw[4:end])["offset"])
                if len(offsets) == 2:
                    route.abort()
                else:
                    route.continue_()

            a.route("**/groups/part", interrupt)
            a.click("[data-group=share-now]")
            expect(a.locator("#join-status")).to_contain_text("续传", timeout=20000)
            receiver.click("#join-panel [data-group=gallery]")
            receiver.wait_for_selector("[data-group=share-new]")
            expect(
                receiver.locator(".site-post").filter(has_text=file.name)
            ).to_have_count(0)
            a.click("[data-group=share-now]")
            try:
                a.locator(".site-post").filter(has_text=file.name).wait_for(
                    timeout=40000
                )
            except:
                print(a.locator("#join-status").inner_text(), errors)
                raise
            assert offsets[:3] == [0, 2097152, 2097152], offsets
            a.unroute("**/groups/part", interrupt)
            transfers.clear()
            receiver.click("#join-panel [data-group=gallery]")
            row = receiver.locator(".site-post").filter(has_text=file.name)
            row.wait_for()
            if file == photo:
                expect(row.locator(".site-thumb")).to_be_visible()
            assert not transfers
            expect(row.locator(".remove-share")).to_have_count(0)
            row.locator(".site-media button").click()
            link = row.locator("a[download]")
            link.wait_for(timeout=30000)
            assert len(transfers) == len(offsets) - 1
            same(receiver, link, file)
        assert not errors, errors
        print("PASS offline, resume, download on demand, two browser profiles")
    finally:
        server.terminate()
        server.wait()
        b.close()


with tempfile.TemporaryDirectory() as path, sync_playwright() as pw:
    run(Path(path), pw)
