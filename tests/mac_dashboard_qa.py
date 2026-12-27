"""Exercise the exact file-based Mac bundle with a fake, credential-free bridge."""
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

from playwright.sync_api import sync_playwright

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from macos import dashboard, VERSION  # noqa: E402

BRIDGE = """
window.calls = [];
window.selfTest = null;
window.webkit = { messageHandlers: { accountSwitch: {
    async postMessage(body){
        if ('test' in body) { window.selfTest = body.test; return; }
        window.calls.push(body.request?.op);
        if(body.request?.op !== 'status') throw new Error("Unexpected command");
        return { ok:true, state:{accounts:[], platform:'macos', version:VERSION_HERE,
            settings:{language:'en', monitor:false, tray:false, autoReset:false, rows:5},
            capabilities:{billing:true, nativeDesktop:true, fastRefresh:true, macProtection:true},
            security:{pin:false, encrypted:true}, locked:false, log:[]}};
    }
} } };
""".replace("VERSION_HERE", repr(VERSION))

def main():
    with TemporaryDirectory() as tmp, sync_playwright() as pw:
        web = Path(tmp) / "dashboard"
        dashboard(web)
        browser = pw.chromium.launch()
        for name in ("index.html", "demo.html"):
            page = browser.new_page(viewport={"width": 1180, "height": 860}, locale="en-US")
            page.set_default_timeout(10000)
            errors, remote = [], []
            page.on("pageerror", lambda e: errors.append(str(e)))
            page.on("request", lambda r: remote.append(r.url) if r.url.startswith(("https:", "http:")) else None)
            page.add_init_script(BRIDGE)
            page.goto((web/name).as_uri())
            page.evaluate((web/"check.js").read_text("utf-8"))
            try:
                page.evaluate("""() => new Promise(resolve => {
                    let remaining = 175;
                    const poll = () => {
                        if (window.selfTest !== null || --remaining <= 0) return resolve();
                        setTimeout(poll, 50);
                    };
                    poll();
                })""")
                assert page.evaluate("window.selfTest") is True, page.locator("body").inner_text()[:340]
                calls = page.evaluate("window.calls")
                if name == "demo.html":
                    assert not calls, calls
                else:
                    assert calls and set(calls) == {"status"}, calls
                    assert not page.locator(".profile").count()
                assert not errors and not remote, (errors,remote)
            finally:
                if errors or remote:
                    print(name, errors, remote)
                page.close()
        browser.close()
        print("PASS Mac dashboard and demo from disk, native requests isolated, no network")

if __name__ == "__main__":
    main()
