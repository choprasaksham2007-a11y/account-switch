"""Verify the real Chrome toolbar layout with a synthetic, permission-free host.

Run with Python + Playwright Chromium. The temporary extension contains no
native messaging permission and uses a separate clean browser profile.
"""
import json
from pathlib import Path
import shutil
import tempfile
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1] / "extension"

with tempfile.TemporaryDirectory(prefix="account-switch-ui-") as scratch, sync_playwright() as pw:
    temp = Path(scratch)
    ext = shutil.copytree(ROOT, temp / "extension")
    manifest = json.loads((ext / "manifest.json").read_text(encoding="utf-8-sig"))
    manifest.pop("key", None)
    manifest["permissions"] = []
    manifest.pop("optional_permissions", None)
    (ext / "manifest.json").write_text(json.dumps(manifest), encoding="utf-8")
    (ext / "background.js").write_text(
        "chrome.runtime.onMessage.addListener((_,sender,reply)=>{"
        "reply({ok:false,error:'fixture',disconnected:true})});", encoding="utf-8")
    context = pw.chromium.launch_persistent_context(
        str(temp / "profile"), channel="chromium", headless=True,
        args=[f"--disable-extensions-except={ext}", f"--load-extension={ext}"])
    try:
        worker = context.service_workers[0] if context.service_workers else context.wait_for_event(
            "serviceworker", timeout=6000)
        worker.evaluate("()=>chrome.action.openPopup()")
        page = context.pages[0]
        page.wait_for_timeout(700)
        assert worker.evaluate("async()=>(await chrome.runtime.getContexts({contextTypes:['POPUP']})).length") == 1
        cdp = context.browser.new_browser_cdp_session()
        target = next(t for t in cdp.send("Target.getTargets")["targetInfos"]
                      if t["url"].endswith("/popup.html"))
        session = cdp.send("Target.attachToTarget", {"targetId":target["targetId"],"flatten":False})["sessionId"]
        received = {}
        def receive(event):
            if event["sessionId"] == session:
                payload = json.loads(event["message"])
                if "id" in payload:
                    received[payload["id"]] = payload
        cdp.on("Target.receivedMessageFromTarget", receive)
        for i, selector in enumerate((".welcome",".dashboard"),1):
            action = "" if i==1 else "document.querySelector('.onboard-actions .link:last-child').click();"
            expr = action + f"""(()=>{{
              const panel=document.querySelector('{selector}');
              return [document.body.offsetWidth,document.body.offsetHeight,panel.clientWidth,panel.scrollWidth];
            }})()"""
            cdp.send("Target.sendMessageToTarget", {"sessionId":session,"message":json.dumps({
                "id":i, "method":"Runtime.evaluate","params":{"expression":expr,"returnByValue":True}})})
            for _ in range(40):
                if i in received:
                    break
                page.wait_for_timeout(50)
            w,h,width,scroll = received[i]["result"]["result"]["value"]
            assert 360<=w<=440 and 350<=h<=600 and width>=320 and scroll<=width+1, (w,h,width,scroll)
            print(f"PASS real toolbar {selector} at {w} x {h}")
    finally:
        context.close()
