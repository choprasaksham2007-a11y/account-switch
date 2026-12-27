"""Windows, Python 3.11+, Playwright Chromium. Tests a trusted locally built ZIP.

Never runs the installer. Creates only temporary HKCU native host entries with
random names for the optional --native check. Does not register any accounts.
The published extension ID or host name is never registered by this script.
"""
import argparse
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
from tempfile import TemporaryDirectory
from uuid import uuid4
from zipfile import ZipFile
from playwright.sync_api import sync_playwright

PROD="com.accountswitch.connector"
ID="jkdfnpbkfdcmohlndmmjalfaoablnfbn"
ORIGIN=f"chrome-extension://{ID}/"
SETUP="Account-Switch-Setup.exe"
def digest(data):
    return hashlib.sha256(data).hexdigest()

@contextmanager
def temporary_host(root, name):
    import winreg
    manifest=root/"probe.json"
    manifest.write_text(json.dumps({
        "name":name, "description":"Codex and Antigravity Account Switcher private isolated smoke check",
        "path":str(root/SETUP),"type":"stdio","allowed_origins":[ORIGIN]
    }),encoding="utf-8")
    owned=[]
    try:
        for browser in [r"Google\Chrome",r"Google\Chrome for Testing","Chromium"]:
            path="Software\\"+browser+"\\NativeMessagingHosts\\"+name
            try:
                winreg.OpenKey(winreg.HKEY_CURRENT_USER,path).Close()
                raise RuntimeError("Unexpected pre-existing test registration.")
            except FileNotFoundError:
                pass
            with winreg.CreateKey(winreg.HKEY_CURRENT_USER,path) as k:
                owned.append(path)
                winreg.SetValueEx(k,"",0,winreg.REG_SZ,str(manifest))
        yield
    finally:
        for path in reversed(owned):
            with winreg.OpenKey(winreg.HKEY_CURRENT_USER,path) as k:
                assert winreg.QueryValueEx(k,"")[0]==str(manifest)
            winreg.DeleteKey(winreg.HKEY_CURRENT_USER,path)
            try:
                winreg.OpenKey(winreg.HKEY_CURRENT_USER,path).Close()
                raise AssertionError("Failed to clear test registration")
            except FileNotFoundError:
                pass
        print("PASS temporary native host registrations removed")

def probe(root):
    payload=b'{"op":"status"}'
    data=struct.pack("<I",len(payload))+payload
    def invoke(url):
        return subprocess.run([root/SETUP,url,"--parent-window=0"],input=data,timeout=12,capture_output=True)
    denied=invoke("chrome-extension://"+"a"*32+"/")
    assert denied.returncode!=0 and not denied.stdout
    result=invoke(ORIGIN)
    assert result.returncode==0 and len(result.stdout)>4
    size,=struct.unpack("<I",result.stdout[:4])
    assert len(result.stdout)==size+4
    msg=json.loads(result.stdout[4:])
    assert msg["ok"] and not msg["state"]["accounts"]
    print("PASS native release framing, origin rejection and empty status")

def browser(root,pw,name,online=False):
    ext=root/"extension"
    userdir=root/("test-connected" if online else "test-download")
    profile=pw.chromium.launch_persistent_context(str(userdir),channel="chromium",
        args=[f"--disable-extensions-except={ext}",f"--load-extension={ext}",
            "--disable-background-networking","--disable-sync","--no-first-run","--lang=en-US"],
        headless=True,accept_downloads=True,locale="en-US")
    try:
        worker=profile.service_workers[0] if profile.service_workers else profile.wait_for_event("serviceworker",timeout=6000)
        assert worker.url==ORIGIN+"background.js",worker.url
        page=profile.pages[0]
        page.set_default_timeout(9000)
        page.goto(ORIGIN+"popup.html")
        if online:
            if not page.get_by_text("Add your first account").is_visible():
                page.wait_for_timeout(850)
            if not page.get_by_text("Add your first account").is_visible():
                error=worker.evaluate("""name=>new Promise(resolve=>{
                chrome.runtime.sendNativeMessage(name,{op:'status'},r=>{
                resolve(chrome.runtime.lastError?.message||r?.ok||'unknown');});})""",name)
                print("Diagnostic native status",error)
            page.get_by_text("Add your first account").first.wait_for()
            resp=page.evaluate("()=>chrome.runtime.sendMessage({op:'status'})")
            assert resp["ok"] and not resp["state"]["accounts"]
            invalid=page.evaluate("()=>chrome.runtime.sendMessage({op:'remove',id:'invalid',confirmed:false})")
            assert invalid["ok"]==False and "state" not in invalid
            print("PASS Chromium > MV3 worker > Windows native messaging > Rust > connected popup")
            return
        button=page.get_by_role("button",name="Connect Codex",exact=True)
        button.wait_for()
        downloads=root/"downloads"
        downloads.mkdir()
        cdp=profile.browser.new_browser_cdp_session()
        cdp.send("Browser.setDownloadBehavior",{"behavior":"allow","downloadPath":str(downloads),"eventsEnabled":True})
        file=downloads/SETUP
        server=subprocess.Popen([sys.executable,str(root/"preview.py")],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        try:
            ready=server.stdout.readline().strip()
            assert ready.startswith("Ready"),ready
            button.click()
            for _ in range(160):
                if file.is_file() and file.stat().st_size==(root/SETUP).stat().st_size:
                    break
                page.wait_for_timeout(80)
            if not file.is_file():
                raise RuntimeError(f"No download file. Server {server.poll()}, {list(downloads.iterdir())}, popup {page.locator('body').inner_text()[:420]}")
            assert server.wait(timeout=5)==0
            assert file.read_bytes()==(root/SETUP).read_bytes()
            print("PASS Connect Codex, loopback download matched every byte",digest(file.read_bytes()))
        finally:
            if server.poll() is None:
                server.terminate()
                server.wait(timeout=4)
    finally:
        profile.close()

def main():
    cli=argparse.ArgumentParser(description=__doc__)
    cli.add_argument("package",type=Path)
    mode=cli.add_mutually_exclusive_group()
    mode.add_argument("--native",action="store_true")
    mode.add_argument("--download-only",action="store_true",help="Random unregistered host, no native calls to an installed connector or any binary.")
    args=cli.parse_args()
    if not args.download_only and (Path(os.environ["LOCALAPPDATA"])/"Account Switch"/"data"/"index.json").exists():
        raise SystemExit("Use a clean Windows test user without registered profiles.")
    with TemporaryDirectory(prefix="AccountSwitch-qa-") as tmp, sync_playwright() as pw:
        root=Path(tmp)
        with ZipFile(args.package) as z:
            assert z.testzip() is None
            z.extractall(root)
        for line in (root/"SHA256SUMS.txt").read_text().splitlines():
            expected,filename=line.split("  ",1)
            assert digest((root/filename).read_bytes())==expected,filename
        print("PASS package integrity")
        if args.download_only:
            name="com.accountswitch.qa_"+uuid4().hex
            file=root/"extension"/"background.js"
            body=file.read_text("utf-8")
            assert body.count(PROD)==1
            file.write_text(body.replace(PROD,name),encoding="utf-8")
            browser(root,pw,name)
            return
        probe(root)
        # The unmodified release is used for download QA on a clean machine.
        browser(root,pw,PROD)
        if args.native:
            name="com.accountswitch.qa_"+uuid4().hex
            file=root/"extension"/"background.js"
            body=file.read_text("utf-8")
            assert body.count(PROD)==1
            file.write_text(body.replace(PROD,name),encoding="utf-8")
            with temporary_host(root,name):
                browser(root,pw,name,True)
if __name__=="__main__":
    main()
