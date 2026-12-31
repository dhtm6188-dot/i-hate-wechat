"""Render the same SVG for transparent, touch-icon and presentation use."""
from pathlib import Path
from playwright.sync_api import sync_playwright

base = Path(__file__).resolve().parent
web = base.parent / "web"
with sync_playwright() as pw:
    browser = pw.chromium.launch(channel="chrome")
    page = browser.new_page()
    for filename, pixels, margin in [
        (base / "mark.png", 1024, 0),
        (base / "app-icon.png", 1024, 105),
        (web / "icon-180.png", 180, 18),
    ]:
        page.set_viewport_size(dict(width=pixels, height=pixels))
        page.goto((web / "logo.svg").as_uri())
        page.evaluate("""([size, pad])=>{
          const el=document.documentElement
          el.setAttribute('width',size)
          el.setAttribute('height',size)
          if(pad){
            const inset=512*pad/(size-2*pad)
            el.setAttribute('viewBox',[-inset,-inset,512+2*inset,512+2*inset].join(' '))
            el.style.backgroundColor='#fff'
          }
        }""", [pixels, margin])
        page.screenshot(path=str(filename), omit_background=not margin)
    page.set_viewport_size(dict(width=1080, height=388))
    page.goto((base / 'preview.html').as_uri())
    page.screenshot(path=str(base / 'preview.png'))
    browser.close()
