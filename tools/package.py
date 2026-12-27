"""Build paired private Windows and Chrome packages without uploading anything."""
import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tomllib
from urllib.parse import urlsplit
from zipfile import ZipFile, ZIP_DEFLATED

ROOT=Path(__file__).resolve().parents[1]
CONNECTOR=ROOT/"connector"
EXTENSION=ROOT/"extension"
EXE="Account-Switch-Setup.exe"
VERSION=tomllib.loads((CONNECTOR/"Cargo.toml").read_text("utf-8"))["package"]["version"]
MANIFEST=json.loads((EXTENSION/"manifest.json").read_text("utf-8"))
DEV_ID=hashlib.sha256(base64.b64decode(MANIFEST["key"])).hexdigest()[:32].translate(
    str.maketrans("0123456789abcdef","abcdefghijklmnop"))
def sha(data):
    return hashlib.sha256(data).hexdigest()

def archive(file, payload):
    with ZipFile(file,"w",compression=ZIP_DEFLATED,compresslevel=9) as z:
        for name, data in sorted(payload.items()):
            z.writestr(name,data)
    with ZipFile(file) as z:
        assert z.testzip() is None
    print(file.name, file.stat().st_size, sha(file.read_bytes()))

def source():
    # Inclusion list prevents incidental publication of build folders or databases.
    payload={}
    for area,patterns in {
        ".":["LICENSE","README.md",".gitignore"],
        ".github/workflows":["*.yml"],
        ".github/ISSUE_TEMPLATE":["bug_report.md"],
        "desktop":["*.js","*.txt","*.swift","windows.iss"],
        "connector":["Cargo.toml","Cargo.lock","app.rc","build.rs","icon.ico","src/**/*.rs"],
        "docs":["*.md","windows-*.png","Dashboard.png","Narrow.png","Personalize.png","Usage.png"],"tools":["*.py","*.ps1"],"tests":["*.py","*.js"],
        "extension":["*.js","*.json","*.css","*.html","*.svg","icons/*.png","assets/*.jpg","fonts/dm-sans.woff2","fonts/OFL.txt"],
        "store":["publisher.template.json","*.md","images/*.png","*.py","*.html","*.css","*.svg"]
    }.items():
        for pattern in patterns:
            for p in (ROOT/area).glob(pattern):
                if p.is_file() and not p.is_symlink():
                    payload[p.relative_to(ROOT).as_posix()]=p.read_bytes()
    return payload

def extension(src, url, *, store=False, digest=""):
    files={n.removeprefix("extension/"):d for n,d in src.items() if n.startswith("extension/")}
    manifest=MANIFEST.copy()
    if store:
        manifest.pop("key")
        if not url:
            # Reserve the first real version for the paired store-ID build.
            manifest["version"]="0.0.1"
    if url.startswith("https://") and digest:
        if not re.fullmatch(r"[0-9a-f]{64}",digest):
            raise ValueError("Missing published setup digest")
        origin="https://"+urlsplit(url).netloc
        manifest["host_permissions"]=[origin+"/*"]
        manifest["permissions"]=manifest["permissions"]+["storage"]
        manifest["optional_permissions"]=manifest["optional_permissions"]+["downloads"]
        policy=manifest["content_security_policy"]["extension_pages"].replace("connect-src 'none'","connect-src "+origin)
        manifest["content_security_policy"]={"extension_pages":policy}
    files["manifest.json"]=json.dumps(manifest,indent=2).encode()
    files["release.js"]=(
        "export const installer = "+json.dumps(url)+";\n"
        "export const expectedConnector = "+json.dumps(VERSION)+";\n"
        "export const installerSha256 = "+json.dumps(digest)+";\n"
    ).encode()
    files["LICENSE.txt"]=src["LICENSE"]
    return files

def demo(src):
    """A standalone file for inspecting the interface without any installation."""
    def read(p):
        return src["extension/"+p].decode("utf-8")
    def embed(p,mime):
        return "data:"+mime+";base64,"+base64.b64encode(src["extension/"+p]).decode("ascii")
    page=read("popup.html")
    page=page.replace('<link rel="stylesheet" href="popup.css">','<style>'+read("popup.css")+'</style>')
    page=page.replace("fonts/dm-sans.woff2",embed("fonts/dm-sans.woff2","font/woff2"))
    # The standalone demo ships without the ZIP's separate license files.
    notice=(src["LICENSE"].decode("utf-8")+"\n\n"+read("fonts/OFL.txt")).replace("--","- -")
    page=page.replace("</head>",'<!-- '+notice+' -->\n</head>')
    symbols=read("symbols.svg").replace('<svg ','<svg style="display:none" aria-hidden="true" ',1)
    page=page.replace("<body>","<body>"+symbols)
    logic="\n".join(read(n) for n in ("translation.js","locale.js","insights.js","photos.js","demo.js","release.js","trends.js","vault.js","popup.js"))
    logic=re.sub(r"^import [^\n]+","",logic,flags=re.M).replace("export function ","function ").replace("export const ","const ")
    for asset in ("assets/summit.jpg","assets/dune.jpg","assets/tide.jpg","assets/grove.jpg","assets/aurora.jpg"):
        logic=logic.replace(asset,embed(asset,"image/jpeg"))
    logic=logic.replace("globalThis.chrome","undefined").replace("symbols.svg#","#")
    logic=logic.replace("let demo=new URLSearchParams(location.search).get('demo')==='1';","let demo=true;")
    assert "let demo=true;" in logic and "globalThis.chrome" not in logic
    page=page.replace('<script type="module" src="popup.js"></script>','<script type="module">'+logic+'</script>')
    page=page.replace("icons/128.png",embed("icons/128.png","image/png")).replace("setup.svg",embed("setup.svg","image/svg+xml"))
    # Git may check out the source as CRLF on Windows. Normalize before
    # writing the single HTML document so text mode cannot double the CR.
    return page.replace("\r\n","\n").replace('<meta charset="utf-8">','''<meta charset="utf-8">
  <meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; img-src data: blob:; font-src data:; base-uri 'none'; form-action 'none'">''')

def verify_signature(exe,thumbprint):
    # Bind automatic download support to a known publisher and signed release.
    # Use environment variables to keep paths out of the PowerShell source.
    env=dict(os.environ,AS_SIGNED_PATH=str(exe),AS_SIGNER=thumbprint)
    checking="""$ErrorActionPreference='Stop'
$s=Get-AuthenticodeSignature -LiteralPath $env:AS_SIGNED_PATH
if ($s.Status -ne 'Valid' -or !$s.TimeStamperCertificate -or $s.SignerCertificate.Thumbprint -ne $env:AS_SIGNER) {exit 3}
"""
    checked=subprocess.run(["powershell.exe","-NoProfile","-NonInteractive","-Command",checking],
                           env=env,capture_output=True,timeout=40)
    if checked.returncode:
        raise SystemExit("Signed updates require the selected publisher's valid, timestamped Windows executable.")

def binary(args, *, desktop=False):
    env=os.environ.copy()
    env["ACCOUNT_SWITCH_EXTENSION_ID"]=args.store_id or DEV_ID
    if not args.binary:
        # Cargo dependency diagnostics otherwise embed the developer's Windows
        # user name and checkout path in a stripped executable.
        flags=env.get("CARGO_ENCODED_RUSTFLAGS")
        flags=flags.split("\x1f") if flags else env.get("RUSTFLAGS","").split()
        for base,label in [(Path.home(),"user"),(ROOT,"project"),
                           (Path(env.get("CARGO_HOME",Path.home()/".cargo")).resolve(),"cargo")]:
            flags.append(f"--remap-path-prefix={base}={label}")
        env["CARGO_ENCODED_RUSTFLAGS"]="\x1f".join(flags)
        cmd=["cargo","build","--locked","--release"]
        if desktop:
            cmd.extend(["--features","desktop"])
        subprocess.run(cmd,cwd=CONNECTOR,env=env,check=True)
    target=Path(env.get("CARGO_TARGET_DIR",CONNECTOR/"target"))
    if not target.is_absolute():
        target=CONNECTOR/target
    exe=args.binary.resolve() if args.binary else target/"release"/"account-switch.exe"
    if args.publisher:
        verify_signature(exe,args.publisher)
    check=json.loads(subprocess.check_output([str(exe),"--check"],timeout=20))
    if check.get("edition")!=("desktop" if desktop else "connector"):
        raise SystemExit("The executable is for the wrong edition.")
    if check["version"]!=VERSION or check["extension"]!=env["ACCOUNT_SWITCH_EXTENSION_ID"]:
        raise SystemExit("Mismatched native connector version or extension ID.")
    data=exe.read_bytes()
    for encoding in ("utf-8","utf-16-le"):
        if str(Path.home()).lower().encode(encoding) in data.lower():
            raise SystemExit("Local home directory embedded in the connector. Remap build paths before distribution.")
    return data

def main():
    cli=argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--out",type=Path,default=ROOT/"dist")
    cli.add_argument("--store-id")
    cli.add_argument("--url")
    cli.add_argument("--binary",type=Path,help="Use a locally built trusted, optionally signed Windows executable.")
    cli.add_argument("--publisher",help="Enable opt-in hosted updates using this verified Authenticode signer thumbprint.")
    args=cli.parse_args()
    if args.publisher and (not args.store_id or not args.binary or not re.fullmatch("[0-9a-fA-F]{40}",args.publisher)):
        cli.error("Supply a paired store build, its signed --binary and a 40-character publisher certificate thumbprint.")
    if bool(args.url)!=bool(args.store_id):
        cli.error("Supply both --url and --store-id for a paired release build.")
    if args.store_id:
        url=urlsplit(args.url)
        if not re.fullmatch("[a-p]{32}",args.store_id) or args.store_id==DEV_ID:
            cli.error("Use the Chrome Web Store assigned ID.")
        if (url.scheme!="https" or not url.hostname or url.hostname in ("localhost","127.0.0.1","::1")
            or url.username or url.password or url.query or url.fragment or not url.path.endswith("/"+EXE)
            or any(c.isspace() for c in args.url)):
            cli.error("Use a stable public HTTPS address ending in /"+EXE)
    if MANIFEST["version"]!=VERSION:
        cli.error("Manifest and Cargo versions must match.")
    out=args.out.resolve()
    out.mkdir(parents=True,exist_ok=True)
    src=source()
    exe=binary(args)
    digest=sha(exe)
    (out/EXE).write_bytes(exe)
    (out/(EXE+".sha256")).write_text(digest+"  "+EXE+"\n",encoding="ascii")
    if args.store_id:
        archive(out/"Account-Switch-Store.zip",extension(src,args.url,store=True,digest=digest if args.publisher else ""))
    else:
        url=f"http://127.0.0.1:52743/{digest}/{EXE}"
        (out/"Account-Switch-Demo.html").write_bytes(demo(src).encode("utf-8"))
        chrome=extension(src,url,digest=digest)
        # A separate, flat ZIP makes the extraction directory itself the
        # Chrome root. The Windows kit can keep its EXE outside this root.
        archive(out/"Account-Switch-Chrome.zip",chrome)
        files={"extension/"+n:d for n,d in chrome.items()}
        files[EXE]=exe
        files["preview.py"]=src["tools/preview.py"].replace(b"PREVIEW_SHA256",digest.encode())
        files["Start download preview.cmd"]=b'@echo off\r\npython "%~dp0preview.py"\r\nif errorlevel 1 pause\r\n'
        files["Preview Codex wallpapers.cmd"]=b'@echo off\r\necho Bring Codex to the front. Five click-through pictures will appear for 8 seconds each.\r\necho Switching away pauses the preview. It ends within one minute. No installation or login changes.\r\n"%~dp0Account-Switch-Setup.exe" --preview-wallpaper\r\n'
        files["START HERE.txt"]=(f"""Codex and Antigravity Account Switcher   /   Windows x64   /   Private preview

Want to try just the Windows wallpaper? Extract this ZIP, verify the
included setup and open Preview Codex wallpapers.cmd. Bring Codex to the
front. Five images appear for eight seconds each and vanish automatically.
No install, login access or settings change is needed for the preview.

Version {VERSION} uses the same private Chrome ID and local profile store.
For an upgrade, disable the older unpacked extension in Chrome, close its
tabs, and run the new setup. Update your unpacked folder with the files in
the extension subfolder and re-enable it. Keep a single copy enabled.
Setup leaves your active login alone. 0.1.x cannot read all new settings.

1. Extract the whole ZIP to a permanent folder. Open chrome://extensions in
   Chrome, enable Developer mode and choose Load unpacked. Choose the
   extension subfolder. Pin Account Switcher in the Chrome toolbar.

2. For normal private use open the included Account-Switch-Setup.exe once.
   Check the origin in the confirmation against the extension ID below.
   The private preview is unsigned. Only run a copy you trust.
   No Python, administrator privileges or permanent service are required.

   Optional download test instead of opening the included file
   With Python 3 installed, run Start download preview.cmd and wait for
   Ready. Click Connect Codex in the popup within three minutes. Verify the
   downloaded file against the SHA-256 below before opening it. The local
   server stops after one download. No public download is configured.
   Use only the bundled setup if the preview server isn't running.

3. Reopen Account Switcher and choose Add account. Register the current login
   first. Add another account using the normal Codex browser sign-in. To
   preview the UI without the connector, choose Try demo on the setup screen.

4. Stop other profile managers before registering or switching. Save your
   work before a switch. See Settings for verification, launch and delay.
   Five-hour reset times appear on the account list when available.
   Closing Codex can stop tasks. Leave force close
   off unless you accept possible unsaved work loss. A new sign-in may
   require the provider's normal verification. Use only your own accounts.

5. Use the picture button beside any account to personalize it. Pick a
   preset or local image. Show image over Codex is an optional Windows layer.
   Save 0 to 50 percent opacity per account. Zero hides the overlay.
   The picture stays on visible areas of Codex behind other apps.
   Enable Match Codex colors for the next switch if you want them.
   Hide personal details pauses the image. Leave Chrome open for the layer.

6. Settings > Security & backups can protect saved copies with Windows.
   A PIN protects access through the app. The active Codex login stays with
   Codex. Backups are sensitive even when encrypted. Keep the passphrase safe.

7. To disconnect, remove the extension and run the original setup file
   with --uninstall. Saved profiles are kept. After closing the connector,
   remove only %LOCALAPPDATA%\\Account Switch\\data if you also intend to
   erase all saved copies and settings. Keep your active Codex home intact.

Extension ID  """+DEV_ID+"\nSetup SHA-256  "+digest+"\n").encode()
        files["SHA256SUMS.txt"]="".join(f"{sha(d)}  {n}\n" for n,d in sorted(files.items())).encode()
        archive(out/"Account-Switch-Windows.zip",files)
        archive(out/"Account-Switch-Store-DRAFT.zip",extension(src,"",store=True))
    archive(out/"Account-Switch-Source.zip",{"AccountSwitch/"+n:d for n,d in src.items()})
    if any(n.startswith("store/") for n in src):
        archive(out/"Account-Switch-Store-Kit.zip",{n:d for n,d in src.items() if n.startswith("store/") and n.endswith((".md",".png","publisher.template.json"))})

if __name__=="__main__":
    main()
