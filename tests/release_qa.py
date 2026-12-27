"""Check a private distribution directory. No provider calls or account data."""
import hashlib
import json
import struct
import re
import tomllib
from pathlib import Path
import sys
from zipfile import ZipFile
from playwright.sync_api import sync_playwright

folder=Path(sys.argv[1]).resolve()
root=Path(__file__).resolve().parents[1]
version=tomllib.loads((root/'connector/Cargo.toml').read_text('utf-8'))['package']['version']
for name in ("Source","Store-DRAFT","Store-Kit","Windows","Chrome"):
    with ZipFile(folder/("Account-Switch-"+name+".zip")) as z:
        assert z.testzip() is None
        assert all(".." not in Path(n).parts and not n.startswith("/") for n in z.namelist())
        assert not any(n.endswith(("auth.json",".pem",".key",".pfx",".crx",".pyc",".env","index.json","transaction.lock"))
                       or "__pycache__" in n or "/target/" in n for n in z.namelist())
        assert len(z.namelist())==len(set(z.namelist()))
        for entry in z.namelist():
            data=z.read(entry)
            for enc in ["utf-8","utf-16-le"]:
                assert str(Path.home()).lower().encode(enc) not in data.lower(), entry
                assert Path.home().as_posix().lower().encode(enc) not in data.lower(), entry
        if name in ("Chrome","Store-DRAFT"):
            assert z.read("fonts/dm-sans.woff2").startswith(b"wOF2")
            assert b"SIL OPEN FONT LICENSE" in z.read("fonts/OFL.txt").upper()
        if name=="Store-DRAFT":
            manifest=json.loads(z.read("manifest.json"))
            assert manifest["manifest_version"]==3 and "key" not in manifest
            assert manifest["version"]=="0.0.1"
            assert set(manifest["permissions"])=={"nativeMessaging","alarms","sidePanel"}
            assert manifest["optional_permissions"]==["notifications"]
            assert not any(k in manifest for k in ("host_permissions","content_scripts","externally_connectable"))
            assert b'installer = ""' in z.read("release.js")
            assert all(n.endswith((".css",".js",".html",".svg",".png",".jpg",".txt",".json",".woff2")) for n in z.namelist())
            assert not any(b"http://127.0.0.1:" in z.read(n) for n in z.namelist())
        elif name=="Chrome":
            manifest=json.loads(z.read("manifest.json"))
            assert manifest["manifest_version"]==3 and "key" in manifest
            assert manifest["version"]==version
            assert set(manifest['permissions'])=={'nativeMessaging','alarms','sidePanel'}
            assert manifest['side_panel']['default_path']=='side.html' and 'side.html' in z.namelist()
            assert manifest['options_ui']['page'] in z.namelist()
            assert 'host_permissions' not in manifest and 'externally_connectable' not in manifest
            assert 'downloads' not in manifest.get('optional_permissions',[])
            assert {n for n in z.namelist() if n.startswith('assets/')}=={'assets/summit.jpg','assets/tide.jpg','assets/dune.jpg','assets/grove.jpg','assets/aurora.jpg'}
            for script in ('background.js','popup.js','insights.js','photos.js','trends.js','vault.js','locale.js'):
                text=z.read(script).decode("utf-8")
                for dep in re.findall(r"""from ['"]\./([^'"]+)['"]""",text):
                    assert dep in z.namelist(),dep
            assert manifest["action"]["default_popup"] in z.namelist()
            assert manifest["background"]["service_worker"] in z.namelist()
            assert all(s in z.namelist() for s in manifest["icons"].values())
            with ZipFile(folder/"Account-Switch-Windows.zip") as full:
                assert {n:z.read(n) for n in z.namelist()}=={
                    n.removeprefix("extension/"):full.read(n)
                    for n in full.namelist() if n.startswith("extension/")}
        elif name=="Store-Kit":
            assert len([n for n in z.namelist() if n.endswith(".png")])==8
            expected={'store-icon.png':(128,128),'promo-small.png':(440,280),'promo-marquee.png':(1400,560)}
            for file in [f for f in z.namelist() if f.endswith('.png')]:
                assert struct.unpack('>II',z.read(file)[16:24])==expected.get(Path(file).name,(1280,800))
            for n in ("LISTING","PRIVACY","REVIEW"):
                assert len(z.read("store/"+n+".md"))>100
        elif name=="Windows":
            setup="Account-Switch-Setup.exe"
            payload=z.read(setup)
            assert (folder/setup).read_bytes()==payload
            digest=hashlib.sha256(payload).hexdigest()
            assert (folder/(setup+".sha256")).read_text().split()[0]==digest
            assert digest in z.read("extension/release.js").decode()
            assert b'--preview-wallpaper' in z.read('Preview Codex wallpapers.cmd')
            assert f"Version {version}".encode() in z.read("START HERE.txt")
            for line in z.read('SHA256SUMS.txt').decode().splitlines():
                expected,filename=line.split('  ',1)
                assert hashlib.sha256(z.read(filename)).hexdigest()==expected,filename
        else:
            for entry in z.namelist():
                assert entry.startswith('AccountSwitch/')
                assert (root/entry.removeprefix('AccountSwitch/')).read_bytes()==z.read(entry),entry
            for n in ("LICENSE","README.md","connector/Cargo.lock","connector/src/main.rs","connector/src/companion/windows.rs","connector/src/store/theme.rs","tools/package.py","tools/sign_windows.ps1","tests/flow_qa.py","tests/hosted_qa.py","tests/update_qa.js"):
                assert "AccountSwitch/"+n in z.namelist()
        print("PASS",name,len(z.namelist()),"files")

demo=folder/"Account-Switch-Demo.html"
assert b"\r\r\n" not in demo.read_bytes()
assert (root/"LICENSE").read_text("utf-8").strip() in demo.read_text("utf-8")
if len(sys.argv)>2:
    assert demo.read_bytes()==Path(sys.argv[2]).read_bytes()

with sync_playwright() as pw:
    browser=pw.chromium.launch(headless=True)
    try:
        for w,h in [(1024,760),(320,540)]:
            page=browser.new_page(viewport={"width":w,"height":h},locale="en-US",offline=True)
            page.set_default_timeout(4000)
            errors=[]
            page.on("pageerror",lambda e:errors.append(str(e)))
            page.on("request",lambda r: errors.append("external URL") if r.url.startswith(("https:","http:")) else None)
            page.goto(demo.as_uri())
            page.locator(".profile.active").filter(has_text="Design studio").wait_for()
            page.locator(".profile").filter(has_text="Personal").locator(".quick").click()
            page.get_by_role("button",name="Switch account",exact=True).click()
            page.locator(".profile.active").filter(has_text="Personal").wait_for()
            page.get_by_role("button",name="Switch back").click()
            page.get_by_role("button",name="Switch account",exact=True).click()
            page.locator(".profile.active").filter(has_text="Design studio").wait_for()
            assert page.locator("body").evaluate("el=>el.scrollWidth<=el.clientWidth")
            assert not errors,errors
            page.close()
            print("PASS offline demo switch and return at",w,h)
    finally:
        browser.close()
