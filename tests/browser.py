"""Run a disposable two-browser acceptance test. No paid service is called."""
from pathlib import Path
from tempfile import TemporaryDirectory
from subprocess import Popen, PIPE
from playwright.sync_api import sync_playwright, expect
from test_forum import Upstream, ThreadingHTTPServer
import os, sys, threading, secrets

ROOT = Path(__file__).resolve().parents[1]
shots = os.environ.get("IHW_SHOTS")


def capture(p, name):
    if shots:
        p.locator("#toast").wait_for(state="hidden")
        p.wait_for_timeout(220)
        p.screenshot(path=str(Path(shots) / (name + ".png")))


def click(p, op):
    scope = p.locator("dialog[open]") if p.locator("dialog[open]").count() else p
    scope.locator(f'[data-action="{op}"]:visible').first.click()


def sign(p, name):
    if p.locator("#begin").is_visible():
        p.click("#begin")
    p.fill("#loginID", "a" + secrets.token_hex(4))
    p.fill("#nickname", name)
    p.fill("#pass", secrets.token_hex(12))
    p.click("#enter")
    expect(p.locator("#app")).to_be_visible()


def send(p, body):
    p.fill("#message-input", body)
    p.click("#send-button")
    expect(p.locator("#message-input")).to_have_value("")


def check(pw, origin, server, url):
    chrome = pw.chromium.launch(channel="chrome")
    a = chrome.new_page(viewport={"width": 1380, "height": 880})
    b = chrome.new_page(viewport={"width": 390, "height": 844}, is_mobile=True, has_touch=True)
    errors = []
    for p in [a, b]:
        p.set_default_timeout(4000)
        p.on("pageerror", lambda e: errors.append(str(e)))
        p.goto(origin)
    expect(a).to_have_title("I Hate WeChat")
    assert a.locator(".sunrise img").evaluate("e => e.naturalHeight > e.naturalWidth")
    assert not a.locator("#begin").is_visible()
    assert b.locator("#begin").is_visible()
    assert b.evaluate("Object.values(topicQuestions).flat().length") == 60
    capture(a, "login")
    capture(b, "splash")
    sign(a, "林溪")
    sign(b, "阿哲")
    expect(a.locator(".day-off img")).to_be_visible()
    assert a.locator(".day-off img").evaluate("el => el.decode().then(()=>el.naturalWidth>0)")
    a.click("#chat-notes-open")
    expect(a.locator(".day-off p")).to_contain_text("没有新来信")
    capture(a, "quiet")
    a.click("#tab-chat")
    expect(a.locator("#peer-title")).to_have_text("橘猫同学")
    capture(a, "welcome")
    click(a, "fun")
    a.click("#send-button")
    expect(a.locator(".message")).to_have_count(2)
    assert "本地灵感卡" in a.locator("#messages").inner_text()
    a.click("#settings")
    expect(a.locator("#secret")).to_be_visible()
    capture(a, "settings")
    a.locator('[value="precise"]').check()
    expect(a.locator("#sample")).to_contain_text("20 分钟")
    click(a, "save")
    expect(a.locator("#peer-subtitle")).to_contain_text("严谨")
    a.reload()
    expect(a.locator("#peer-subtitle")).to_contain_text("严谨")
    b.click("#settings")
    expect(b.locator('[value="lively"]')).to_be_checked()
    b.locator('[value="warm"]').check()
    capture(b, "style-mobile")
    click(b, "save")
    expect(b.locator("#peer-subtitle")).to_contain_text("温柔")
    a.wait_for_timeout(390)
    a.click("#tab-groups")
    a.click("#sidebar-new")
    click(a, "create")
    a.fill("#title", "周末出逃计划")
    click(a, "make")
    code = a.input_value("#groupCode")
    click(a, "close")
    b.click("#tab-groups")
    b.click("#sidebar-new")
    click(b, "join")
    b.fill("#code", code)
    click(b, "preview")
    click(b, "enterGroup:" + code)
    expect(b.locator("#peer-title")).to_have_text("周末出逃计划")
    a.click("#topic-open")
    click(a, "genre:casual")
    original = a.locator(".paper p").inner_text()
    click(a, "redraw")
    assert original != a.locator(".paper p").inner_text()
    capture(a, "topics")
    click(a, "insert")
    assert "@" not in a.input_value("#message-input")
    assert not server.calls
    send(a, "大家都到了，先玩个小游戏？")
    expect(b.locator(".bubble")).to_have_count(1)
    send(b, "好呀！今天换个玩法。")
    expect(a.locator(".bubble")).to_have_count(2)
    a.click("#mention")
    expect(a.locator("#message-input")).to_have_value("@橘猫同学 ")
    expect(a.locator("#quick")).to_be_visible()
    capture(a, "mention")
    click(a, "fun")
    a.click("#send-button")
    expect(b.locator(".bubble")).to_have_count(4)
    expect(a.locator(".bubble")).to_have_count(4)
    expect(a.locator(".message .meta b").last).to_have_text("橘猫同学")
    capture(a, "group")
    capture(b, "mobile")
    assert len(server.calls) == 0
    a.click("#settings")
    a.fill("#url", url)
    a.fill("#model", "test-model")
    a.fill("#secret", secrets.token_hex(18))
    click(a, "test")
    expect(a.locator("dialog .error")).to_contain_text("连接成功")
    click(a, "save")
    expect(a.locator("dialog")).not_to_be_visible()
    expect(a.locator("#settings")).to_have_attribute("title", "回复风格 · 严谨 / 个人 API")
    send(a, "一起看 @助手 试试")
    expect(b.locator(".bubble").last).to_have_text("answer:试试")
    assert server.calls[-1][2]["messages"][-1]["content"] == "试试"
    assert "严谨" in server.calls[-1][2]["messages"][0]["content"]
    assert len(server.calls) == 2
    a.click("#settings")
    a.locator('[value="brief"]').check()
    click(a, "save")
    expect(a.locator("#settings")).to_have_attribute("title", "回复风格 · 简洁 / 个人 API")
    send(b, "@助手 有什么有意思的？")
    expect(b.locator(".bubble")).to_have_count(8)
    assert "本地灵感卡" in b.locator(".message").last.inner_text()
    assert len(server.calls) == 2
    a.click("#settings")
    expect(a.locator("#secret")).to_have_value("")
    a.click("#connector summary")
    click(a, "forget")
    expect(a.locator("#settings")).to_have_attribute("title", "回复风格 · 简洁 / 本地灵感卡")
    a.click("#forum-tab")
    click(a, "post")
    a.fill("#postText", "有谁周末想去海边看日落？")
    click(a, "publish:")
    b.click("#forum-tab")
    expect(b.locator("article")).to_have_count(1)
    b.locator("article .person button").click()
    click(b, "find")
    note = "你好，周末我也想去！"
    b.fill("#note", note)
    capture(b, "leave")
    b.locator('dialog [data-action^="start:"]').click()
    a.click("#chat-tab")
    expect(a.locator("#contact-request-count")).to_have_text("1")
    a.click("#chat-notes-open")
    a.locator(".thread").first.click()
    expect(a.locator(".thread small").first).to_have_text("留言内容已隐藏")
    accept = a.get_by_role("button", name="同意接收", exact=True)
    expect(accept).to_be_visible()
    expect(a.locator("#composer")).to_be_hidden()
    assert note not in a.content()
    capture(a, "consent")
    a.set_viewport_size({"width": 390, "height": 844})
    expect(accept).to_be_visible()
    capture(a, "consent-mobile")
    click(a, "ignore")
    expect(a.locator("#contact-request-count")).to_be_hidden()
    a.click("#chat-notes-open")
    click(a, "ignored")
    a.locator(".thread").first.click()
    expect(accept).to_have_count(0)
    assert note not in a.content()
    click(a, "recover")
    expect(a.locator("#contact-request-count")).to_have_text("1")
    a.locator(".thread").first.click()
    expect(accept).to_be_visible()
    assert note not in a.content()
    accept.click()
    expect(a.locator(".bubble")).to_have_text(note)
    expect(a.locator("#composer")).to_be_visible()
    expect(b.locator("#composer")).to_be_hidden()
    capture(a, "received")
    a.set_viewport_size({"width": 1380, "height": 880})
    send(a, "当然可以。")
    expect(b.locator(".bubble")).to_have_count(2)
    send(b, "@助手 来个两分钟就能玩的小游戏，给出第一题。")
    expect(a.locator(".bubble")).to_have_count(4)
    b.click("#back-conversations")
    b.click("#night")
    b.locator(".thread").first.click()
    capture(b, "dark")
    for w in [320, 390, 760, 1024]:
        b.set_viewport_size({"width": w, "height": 800})
        assert b.evaluate("document.documentElement.scrollWidth<=innerWidth"), w
    assert not errors, errors
    chrome.close()
    print("PASS desktop/mobile, group, direct, board, personal settings, upstream routing.")


with TemporaryDirectory() as tmp:
    server = ThreadingHTTPServer(("127.0.0.1", 0), Upstream)
    server.calls = []
    threading.Thread(target=server.serve_forever, daemon=True).start()
    url = "http://127.0.0.1:%s/v1" % server.server_port
    process = Popen(
        [sys.executable, "app.py"],
        cwd=ROOT,
        stdout=PIPE,
        text=True,
        env={**os.environ, "PORT": "0", "IHW_DATA": tmp, "IHW_LOCAL_MODEL": url},
    )
    try:
        origin = process.stdout.readline().split()[-1]
        with sync_playwright() as pw:
            check(pw, origin, server, url)
    finally:
        process.terminate()
        process.wait(timeout=5)
        server.shutdown()
        server.server_close()
