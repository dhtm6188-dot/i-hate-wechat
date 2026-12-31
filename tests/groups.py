"""Offline browser checks for creating a group and finding a user by number."""
from playwright.sync_api import sync_playwright, expect
from pathlib import Path
import re, sys
import tempfile

workspace = tempfile.TemporaryDirectory()
out = Path(workspace.name)
with sync_playwright() as pw:
    b = pw.chromium.launch(channel="chrome")
    for w in [int(a) for a in sys.argv[1:]] or (1360, 390, 320, 768):
        mob = w <= 760
        ctx = b.new_context(
            offline=True,
            is_mobile=mob,
            has_touch=mob,
            viewport={
                "width": w,
                "height": 960 if w == 1360 else 690 if w == 320 else 860,
            },
        )
        p = ctx.new_page()
        p.set_default_timeout(1800)
        errors = []
        p.on("pageerror", lambda e: errors.append(str(e)))

        def click(cmd):
            area = p.locator(".modal-card") if p.locator(".modal-card").count() else p
            try:
                area.locator('[data-act="' + cmd + '"]:visible').first.click()
            except:
                print("FAILED", cmd, errors)
                shot("error")
                raise

        def shot(n):
            p.mouse.move(0, 0)
            p.wait_for_timeout(100)
            p.screenshot(path=out / f"{n}{w}.png")

        def back():
            if mob:
                click("back")

        def text(t):
            expect(p.locator("#screen")).to_contain_text(t)

        def modal():
            return p.locator(".modal-card")

        def number(el):
            return re.search(r"(?<!\d)[1-9]\d{5}(?!\d)", el.inner_text())[0]

        p.goto(Path("product.html").resolve().as_uri())
        expect(p.locator(".account")).to_be_visible()
        me = number(p.locator(".account"))
        click("me")
        click("save-local")
        expect(p.locator('.desk [data-act="save-local"]')).to_contain_text("关闭本机保存")
        click("chat")
        click("groups")
        click("new-group")
        click("theme-2")
        shot("new")
        assert p.locator(".theme-grid button").count() == 6
        assert p.locator(".invite-choices button").count() == 2
        assert not p.evaluate(
            """[...document.querySelectorAll('.theme-grid,.group-fields,.modal-card,.theme-grid button,.group-expiry,.account')].some(e=>e.scrollWidth>e.clientWidth+1)"""
        )
        p.fill(".group-name textarea", "一起拍日落")
        click("limit-6")
        click("week")
        click("invite-0")
        click("invite-1")
        p.fill("#group-limit", "2")
        click("create")
        text("需 3 个名额")
        p.fill("#group-limit", "3")
        click("create")
        text("1/3 人")
        text("2 人待接受")
        click("card")
        gid = number(modal())
        text("群号")
        click("sample-join-0")
        text("2/3 人")
        click("manage-group")
        click("limit-8")
        click("create")
        text("2/8 人")
        click("card")
        click("sample-join-1")
        text("3/8 人")
        shot("details")
        click("close")
        back()
        click("new-group")
        click("keep")
        p.fill(".group-name textarea", "不邀请直接建")
        click("create")
        text("1/12 人")
        back()
        click("direct")
        click("new")
        shot("contact")
        code = number(modal().locator(".contact-option").first)
        p.fill(".find-number", code)
        click("find")
        click("card")
        assert code == number(modal())
        click("close")
        back()
        click("plaza")
        shot("square")
        author = p.locator(".post-head").first
        assert code == number(author)
        assert "#" not in author.inner_text()
        p.fill(".board-search input", code)
        click("search")
        expect(p.locator(".post")).to_have_count(1)
        click("author-0")
        assert code == number(modal())
        shot("profile")
        click("close")
        click("chat")
        click("work")
        wid = number(p.locator(".account"))
        click("groups")
        click("new-group")
        assert "小满" not in modal().inner_text()
        text("周老师")
        click("close")
        click("life")
        p.reload()
        assert number(p.locator(".account")) == me
        click("groups")
        p.get_by_role("button", name="一起拍日落", exact=False).first.click()
        text("3/8 人")
        click("card")
        assert gid == number(modal())
        assert len(set([me, wid, gid, code])) == 4
        assert not errors, errors
        print("PASS", w, flush=True)
        ctx.close()
    b.close()

workspace.cleanup()
