"""Render local Chrome Web Store artwork from the real interface with sample data.

Run python -B store/render.py with Playwright and its Chromium build installed.
No normal browser profile, Chrome extension, provider or native host is used.
Every page, photo, icon, script and typeface is served from this source tree.
"""
import argparse
import datetime
import json
import mimetypes
from dataclasses import dataclass
from pathlib import Path
from urllib.parse import urlsplit

from playwright.sync_api import expect, sync_playwright


BASE = Path(__file__).resolve().parent
EXTENSION = BASE.parent / "extension"
ART = BASE / "images"
VERSION = json.loads((EXTENSION / "manifest.json").read_text("utf-8"))["version"]
ORIGIN = "http://preview.invalid/"
NOW = datetime.datetime(2027, 2, 9, 10, 30, tzinfo=datetime.timezone.utc)


@dataclass(frozen=True)
class Shot:
    name: str
    mode: str
    landscape: str
    shade: str
    accent: str
    headline: str
    highlight: str
    detail: str
    panel: tuple = ()  # Chrome side panel size, otherwise use the toolbar popup.


# Keep the original image names and order used by LISTING.md. The picture behind
# each popup is a different wallpaper that ships with the extension.
PAGES = [
    Shot("profiles", "light", "grove", "6,36,29", "#b1f7cc",
         "Switch Codex<br>accounts", "from Chrome.",
         "See when each 5-hour limit resets. Save your work before switching, as Codex Desktop will restart."),
    Shot("usage", "dark", "tide", "7,37,43", "#a8efdf",
         "Track usage", "over time.",
         "See daily, weekly and monthly usage trends and how long your current allowance may last."),
    Shot("organize", "light", "dune", "54,24,25", "#ffcea9",
         "A wallpaper for", "each account.",
         "Choose a scene or upload your own photo. Adjust the opacity over Codex separately for each profile.",
         panel=(464, 688)),
    Shot("reminders", "dark", "summit", "7,25,55", "#bee2ff",
         "Plan around", "reset times.",
         "Check the calendar for upcoming resets. Get a low quota alert while Chrome is open.",
         panel=(382, 566)),
    Shot("connect", "light", "aurora", "24,15,47", "#e1c5ff",
         "Connect once", "on Windows.",
         "Open the downloaded connector and approve setup. You can try the demo first with sample accounts."),
]


def workspace(browser, html, width, height, scheme="light"):
    """A fresh, deterministic, isolated browser context for each output file."""
    page = browser.new_page(viewport={"width": width, "height": height},
                            color_scheme=scheme, locale="en-US", timezone_id="UTC",
                            reduced_motion="reduce", service_workers="block")
    page.set_default_timeout(8000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))

    def local(route):
        url = route.request.url
        if url == ORIGIN:
            return route.fulfill(content_type="text/html; charset=utf-8", body=html)
        if url.startswith(ORIGIN):
            name = urlsplit(url).path.lstrip("/")
            path = (EXTENSION / name).resolve()
            if path.is_relative_to(EXTENSION) and path.is_file():
                types = {".js": "text/javascript", ".woff2": "font/woff2",
                         ".svg": "image/svg+xml", ".html": "text/html; charset=utf-8"}
                media_type = types.get(path.suffix) or mimetypes.guess_type(path)[0]
                return route.fulfill(body=path.read_bytes(), content_type=media_type)
        errors.append("Unknown preview resource " + url[:120])
        route.abort()

    page.route("**/*", local)
    page.clock.set_fixed_time(NOW)
    # Use the same empty first-run screen as a missing connector. In demo mode
    # even this local stub is unnecessary. Reject any other native request.
    page.add_init_script("""window.chrome={...window.chrome,runtime:{
        getManifest:()=>({version:%s}),
        sendMessage:async({op})=>{ if(op!=='status') throw Error('Unexpected operation');
            return {ok:false,disconnected:true} }
    }}""" % json.dumps(VERSION))
    page.goto(ORIGIN)
    return page, errors


def layout(row):
    width, height = row.panel or (398, 590)
    source = "side.html" if row.panel else "popup.html"
    if row.name != "connect":
        source += "?demo=1"
    return f"""<!doctype html>
    <html lang="en"><head><meta charset="utf-8">
    <style>
      @font-face{{font-family:DM;src:url('/fonts/dm-sans.woff2') format('woff2');font-weight:100 1000}}
      *{{box-sizing:border-box}}
      html,body{{margin:0;width:100%;height:100%;overflow:hidden}}
      body{{position:relative;background:rgb({row.shade});font:27px/1.4 DM,sans-serif;color:white;
        -webkit-font-smoothing:antialiased;isolation:isolate;--shade:{row.shade}}}
      .panorama,.shade{{position:absolute;inset:0;width:100%;height:100%;object-fit:cover;z-index:-1}}
      .shade{{background:linear-gradient(96deg,rgba(var(--shade),.94) 0%,rgba(var(--shade),.78) 33%,rgba(var(--shade),.22) 64%,transparent 99%),
        linear-gradient(0deg,rgba(var(--shade),.64),transparent 55%)}}
      header,footer{{position:absolute;left:75px;display:flex;align-items:center;gap:14px}}
      header{{top:66px;font-size:28px;font-weight:720;letter-spacing:-1px;line-height:1.03}} header small{{display:block;font-size:18px;font-weight:540;letter-spacing:-.4px;margin-bottom:4px;color:#e5f6ef}}
      header img{{width:51px;height:51px;border-radius:14px;outline:1px solid #ecfff643}}
      article{{position:absolute;top:49%;left:75px;width:600px;transform:translateY(-50%)}}
      h1{{font-size:80px;line-height:1.012;letter-spacing:-.059em;font-weight:690;margin:0 0 28px}}
      h1 span{{color:{row.accent}}}
      p{{font-weight:460;font-size:27px;letter-spacing:-.025em;color:#f7faf6;line-height:1.37;
        margin:0;max-width:539px;text-wrap:pretty}}
      footer{{bottom:67px;gap:12px;font-size:20px;font-weight:540;letter-spacing:-.35px}}
      footer svg{{width:22px;height:22px;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round}}
      iframe{{position:absolute;right:76px;top:46px;width:{width}px;height:{height}px;transform:scale({708/height});
        transform-origin:top right;border:0;border-radius:18px;outline:1px solid #ffffff4d;
        box-shadow:0 24px 58px #070d0f4a,0 4px 8px #070d0f18}}
    </style></head><body>
    <img class="panorama" alt="" src="assets/{row.landscape}.jpg"><div class="shade"></div>
    <header><img alt="" src="icons/128.png"><div><small>Codex and Antigravity</small>Account Switcher</div></header>
    <article><h1>{row.headline}<br><span>{row.highlight}</span></h1>
      <p>{row.detail}</p></article>
    <footer><svg viewBox="0 0 24 24"><rect x="2" y="3" width="20" height="14" rx="2"/>
      <path d="M8 21H16M12 21V17"/></svg>Windows x64 &nbsp;·&nbsp; Local connector required</footer>
    <iframe src="{source}" title="Codex and Antigravity Account Switcher"></iframe></body></html>"""


def settle(body):
    body.evaluate("""async () => {
      await document.fonts.ready;
      await new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(done)));
      await Promise.all([...document.images].filter(i=>i.src && !i.hidden).map(i=>i.decode()));
    }""")


def render(browser, i, row, out=None):
    out = out or ART
    page, errors = workspace(browser, layout(row), 1280, 800, row.mode)
    try:
        popup = page.frame_locator("iframe")
        popup.locator(".welcome" if row.name == "connect" else ".dashboard").wait_for()
        if row.name == "profiles":
            # Use the real filter to fit all Codex profiles and their clocks.
            popup.get_by_role("searchbox").fill("Codex")
            popup.locator("header h1").click()
            popup.locator(".hero .painted-wallpaper").wait_for()
            focus = [".hero .five .stamp", ".profile:not(.active) .five .stamp"]
        elif row.name == "usage":
            popup.get_by_role("button", name="Usage", exact=True).first.click()
            popup.locator(".graph-key").first.wait_for()
            popup.locator("select[name=historyAccount]").select_option(label="Research")
            popup.locator("select[name=historyRange]").select_option(value="month")
            popup.get_by_role("button", name="7 days", exact=True).click()
            popup.locator(".usage-history").first.evaluate("n=>n.scrollIntoView({block:'start'})")
            focus = [".usage-history .graph-inner", ".forecast strong"]
        elif row.name == "organize":
            popup.get_by_role("button", name="Personalize", exact=True).first.click()
            popup.locator('.scene[data-preset="dune"]').click()
            popup.locator('.scene[data-preset="dune"][aria-pressed=true]').wait_for()
            opacity = popup.locator("input[name=intensity]")
            opacity.fill("24")
            popup.locator(".style-native").evaluate("n=>n.scrollIntoView({block:'start'})")
            focus = [".style-native .opacity-field", ".scene-list"]
        elif row.name == "reminders":
            popup.get_by_role("button", name="Usage", exact=True).first.click()
            day = popup.locator(".day-cell[aria-current=date]")
            day.click()
            day.evaluate("n=>n.closest('.calendar').scrollIntoView({block:'start'})")
            focus = [".calendar .day-grid", ".calendar .event-list"]
        else:
            focus = [".welcome .primary", ".onboard-actions"]
        page.mouse.move(0, 0)
        settle(popup.locator("body"))
        settle(page.locator("body"))
        assert page.evaluate("document.fonts.check('690 80px DM')"), "Missing local font"
        assert page.locator("article").evaluate("""el=>{
          const rect=el.getBoundingClientRect();
          return rect.top>137 && rect.bottom<674 && el.scrollWidth<=el.clientWidth &&
             el.querySelector('h1').scrollWidth<=el.clientWidth
        }"""), "Check headline wrapping or spacing"
        assert popup.locator("#app .alert").count() == 0
        for selector in focus:
            expect(popup.locator(selector).first).to_be_in_viewport(ratio=0.98)
        assert not errors, errors
        page.screenshot(path=out / f"{i:02d}-{row.name}.png", animations="disabled")
    finally:
        page.close()


def promo(w, h):
    """A fan of three actual landscapes with the extension's two-way mark."""
    ratio = h / 280
    wide = w > 440
    return f"""<!doctype html><html><head><meta charset="utf-8"><style>
    *{{box-sizing:border-box}}
    body{{height:100vh;width:100vw;margin:0;overflow:hidden;position:relative;background:#113e35}}
    .back,.tone{{position:absolute;inset:0;width:100%;height:100%;object-fit:cover}}
    .tone{{background:linear-gradient(125deg,#082c24b8,#12423222),linear-gradient(0deg,#0b2d27a1,transparent)}}
    main{{position:absolute;top:50%;left:50%;width:440px;height:280px;
      transform:translate(-50%,-50%) scale({ratio});transform-origin:center}}
    .card{{position:absolute;top:{59 if wide else 52}px;width:{214 if wide else 167}px;height:166px;
      object-fit:cover;border:3px solid #fcfff8;border-radius:16px;
      box-shadow:0 15px 24px #0019125c,0 2px 9px #00191225}}
    .left{{left:{-10 if wide else 34}px;transform:rotate(-12deg);object-position:73% 50%}}
    .right{{right:{-10 if wide else 34}px;transform:rotate(12deg);object-position:74% 50%}}
    .center{{left:50%;top:34px;transform:translateX(-50%);object-position:84% center}}
    .logo{{position:absolute;bottom:30px;left:50%;transform:translateX(-50%);width:{70 if wide else 76}px;aspect-ratio:1;
      border-radius:22px;box-shadow:0 5px 14px #03180e44;background:#fbfff9;padding:3px}}
    </style></head><body>
    <img class="back" src="assets/grove.jpg" alt=""><div class="tone"></div><main>
    <img class="card left" src="assets/tide.jpg" alt="">
    <img class="card right" src="assets/dune.jpg" alt="">
    <img class="card center" src="assets/summit.jpg" alt="">
    <img class="logo" src="icons/128.png" alt=""></main></body></html>"""


def render_all(out):
    out.mkdir(parents=True, exist_ok=True)
    with sync_playwright() as pw:
        browser = pw.chromium.launch()
        try:
            for i, row in enumerate(PAGES, 1):
                render(browser, i, row, out)
            for w, h, name in ((440, 280, "promo-small"), (1400, 560, "promo-marquee"),
                               (128, 128, "store-icon")):
                art = promo(w, h) if w != 128 else (
                    '<!doctype html><body style="margin:0;overflow:hidden">'
                    '<img alt="" style="display:block;width:96px;height:96px;margin:16px" src="icons/128.png"></body>')
                page, errors = workspace(browser, art, w, h)
                settle(page.locator("body"))
                assert not errors, errors
                page.screenshot(path=out / (name + ".png"), omit_background=w == 128)
                page.close()
        finally:
            browser.close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=ART, help="Local output directory")
    render_all(parser.parse_args().out)
