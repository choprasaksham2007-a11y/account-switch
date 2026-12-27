"""Build universal Codex and Antigravity Account Switcher Desktop and Chrome packages on a Mac."""
import argparse
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import sys

from package import CONNECTOR, DEV_ID, ROOT, VERSION, source, extension, sha
from github_release import third_party, REPOSITORY

ARCHES = ("aarch64-apple-darwin", "x86_64-apple-darwin")
MAC_ZIP = "Codex-and-Antigravity-Account-Switcher-Chrome-macOS-universal.zip"
APP_ZIP = "Codex-and-Antigravity-Account-Switcher-Desktop-macOS-universal.zip"
DESKTOP = "Codex and Antigravity Account Switcher"
SETUP = "Codex and Antigravity Account Switcher Setup"
BUNDLE = "com.accountswitch"
CHECKS = "SHA256SUMS-macOS.txt"


def run(*args, **kwargs):
    subprocess.run(list(map(str, args)), check=True, **kwargs)


def local_js(js):
    # Match the simple static named imports used by our offline demo.
    result = re.sub(r"^import \{[^\n]+", "", js, flags=re.M)
    result = result.replace("export function ", "function ").replace("export const ", "const ")
    if re.search(r"^(?:import|export) ", result, re.M):
        raise ValueError("Unexpected JS import in local Mac frontend")
    # Both the transport and the dashboard use this guard. In the demo even
    # the status call in the hidden self-test must stay inside JavaScript.
    return re.sub(r"new URLSearchParams\(location\.search\)\.get\('demo'\)\s*===\s*'1'",
                  "location.pathname.endsWith('/demo.html')", result)


def dashboard(web):
    web.mkdir(parents=True, exist_ok=False)
    public = ROOT / "extension"
    for name in ("popup.css", "setup.svg", "symbols.svg", "fonts/dm-sans.woff2",
                 "fonts/OFL.txt", "icons/128.png", "assets/summit.jpg", "assets/tide.jpg",
                 "assets/dune.jpg", "assets/grove.jpg", "assets/aurora.jpg"):
        dest = web / name
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(public/name, dest)
    # No module loader, remote resources, remote scripts or localhost listener.
    def read(name):
        return (public/name).read_text(encoding="utf-8")
    js = "\n".join(read(n + ".js") for n in ("translation","locale","insights","photos","demo","release","trends","vault"))
    bridge = (ROOT/"desktop/bridge.js").read_text("utf-8")
    js += "\n;(()=>{\n" + bridge + "\n})();\n" + read("popup.js")
    js = local_js(js)
    assert js.count("location.pathname.endsWith('/demo.html')") == 2
    (web/"dashboard.js").write_text('"use strict";\n(()=>{\n'+js+'\n})();\n',encoding="utf-8")
    policy = ("default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; "
              "font-src 'self'; img-src 'self' data: blob:; connect-src 'none'; object-src 'none'; "
              "frame-src 'none'; form-action 'none'; base-uri 'none'")
    template = read("popup.html").replace('<title>Codex and Antigravity Account Switcher</title>',
        f'<meta name="app-version" content="{VERSION}">\n  <title>Codex and Antigravity Account Switcher</title>')
    template = template.replace('<meta charset="utf-8">',
        f'<meta charset="utf-8">\n  <meta http-equiv="Content-Security-Policy" content="{policy}">')
    template = template.replace('<script type="module" src="popup.js"></script>', '<script defer src="dashboard.js"></script>')
    for name in ("index.html", "demo.html"):
        (web/name).write_text(template,encoding="utf-8")
    check = (ROOT/"desktop/check.js").read_text("utf-8")
    check = check.replace("location.search.includes('demo=1')", "location.pathname.endsWith('/demo.html')")
    check = check.replace("chrome.webview.postMessage", "window.webkit.messageHandlers.accountSwitch.postMessage")
    check = "setTimeout(()=>{\n"+check+"\n},400);"
    (web/"check.js").write_text(check,encoding="utf-8")


def fat(source_files, output):
    output.parent.mkdir(parents=True, exist_ok=True)
    run("/usr/bin/lipo", "-create", *source_files, "-output", output)
    run("/usr/bin/lipo", output, "-verify_arch", "x86_64", "arm64")
    output.chmod(0o755)


def sign(target, identity):
    flags = ["--timestamp", "--options", "runtime"] if identity != "-" else []
    run("/usr/bin/codesign", "--force", "--sign", identity, *flags, target)
    run("/usr/bin/codesign", "--verify", "--strict", "--verbose=2", target)


def build(folder, target, env, desktop, config):
    label = DESKTOP if desktop else SETUP
    app = folder / (label+".app")
    contents = app / "Contents"
    resources = contents / "Resources"
    resources.mkdir(parents=True)
    binary = contents / "MacOS" / ("account-switch-engine" if desktop else "account-switch")
    flags = ["--features", "desktop"] if desktop else []
    files = []
    for triple in ARCHES:
        run("cargo", "build", "--locked", "--release", "--target", triple,
            "--target-dir", target, *flags, env=env, cwd=CONNECTOR)
        files.append(target/triple/"release"/"account-switch")
    fat(files, binary)
    executable = binary.name
    if desktop:
        sign(binary, config.identity)
        executable = DESKTOP
        swift = []
        for arch in ("arm64", "x86_64"):
            output = target / ("AccountSwitch-" + arch)
            run("xcrun","swiftc","-swift-version","5","-O","-target",arch+"-apple-macosx14.0",
                ROOT/"desktop/AccountSwitch.swift","-o",output)
            swift.append(output)
        fat(swift, contents/"MacOS"/executable)
        dashboard(resources/"dashboard")
    info = {
        "CFBundleExecutable": executable,
        "CFBundleIdentifier": BUNDLE + (".desktop" if desktop else ".setup"),
        "CFBundleName": label, "CFBundlePackageType":"APPL",
        "CFBundleInfoDictionaryVersion":"6.0", "CFBundleShortVersionString":VERSION,
        "CFBundleVersion":VERSION, "LSMinimumSystemVersion":"14.0",
        "LSUIElement":not desktop, "NSHighResolutionCapable":True,
        "CFBundleIconFile":"AppIcon.icns"
    }
    iconset = target/(label+".iconset")
    iconset.mkdir(exist_ok=True)
    for px in [16,32,128,256,512]:
        for scale in (1,2):
            name=f"icon_{px}x{px}"+("@2x" if scale==2 else "")+".png"
            run("/usr/bin/sips","-z",px*scale,px*scale,ROOT/"extension/icons/128.png",
                "--out",iconset/name,stdout=subprocess.DEVNULL)
    run("/usr/bin/iconutil","-c","icns",iconset,"-o",resources/"AppIcon.icns")
    (contents/"Info.plist").write_bytes(plistlib.dumps(info))
    shutil.copyfile(ROOT/"LICENSE",resources/"LICENSE.txt")
    crates=json.loads(subprocess.check_output(["cargo","metadata","--locked","--format-version","1",
                      "--filter-platform",ARCHES[0],*flags],cwd=CONNECTOR,env=env))["packages"]
    (resources/"Third-party.txt").write_bytes(third_party(crates))
    sign(app,config.identity)
    run("/usr/bin/codesign","--verify","--deep","--strict",app)
    check=json.loads(subprocess.check_output([binary,"--check"],timeout=45))
    assert check["version"]==VERSION and check["extension"]==config.extension_id
    assert check["edition"]==("desktop" if desktop else "connector")
    if desktop:
        for mode in ("--check-ui","--check-demo"):
            run(contents/"MacOS"/executable,mode,timeout=60)
    return app


def notarize(app, temp, profile):
    payload = temp/(app.stem+"-submission.zip")
    run("/usr/bin/ditto","-c","-k","--keepParent",app,payload)
    run("xcrun","notarytool","submit",payload,"--keychain-profile",profile,"--wait")
    run("xcrun","stapler","staple",app)
    run("xcrun","stapler","validate",app)
    run("/usr/sbin/spctl","--assess","--type","execute",app)


def main():
    cli=argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--extension-id",default=DEV_ID)
    cli.add_argument("--out",type=Path,default=ROOT/"build"/"macos")
    cli.add_argument("--identity", default="-",help="Developer ID Application identity, or '-' for local ad hoc builds")
    cli.add_argument("--notary-profile",help="Existing notarytool Keychain profile. Sends the signed apps to Apple.")
    config=cli.parse_args()
    if sys.platform!="darwin":
        cli.error("Use macOS with Xcode command-line tools and Rust.")
    if config.extension_id!=DEV_ID:
        cli.error("The GitHub edition must use the extension ID derived from the packaged manifest.")
    if config.notary_profile and config.identity=="-":
        cli.error("Apple notarization requires a Developer ID Application identity.")
    output=config.out.resolve()
    output.mkdir(exist_ok=True,parents=True)
    target=output/"target"
    env=dict(os.environ,ACCOUNT_SWITCH_EXTENSION_ID=config.extension_id,MACOSX_DEPLOYMENT_TARGET="14.0")
    sums=[]
    for desktop, archive in ((True,APP_ZIP),(False,MAC_ZIP)):
        folder=output/("Desktop" if desktop else "Chrome")
        folder.mkdir()
        app=build(folder,target,env,desktop,config)
        if config.notary_profile:
            notarize(app,target,config.notary_profile)
        if desktop:
            steps="Move Codex and Antigravity Account Switcher.app to Applications and open it. Chrome is optional."
        else:
            files=extension(source(),REPOSITORY+"/releases/download/v"+VERSION+"/Account-Switch-Setup.exe")
            for name,data in files.items():
                path=folder/"extension"/name
                path.parent.mkdir(exist_ok=True, parents=True)
                path.write_bytes(data)
            steps=("Keep this folder. In Chrome, load the extension subfolder using Load unpacked in "
                   "Developer mode. Open Codex and Antigravity Account Switcher Setup.app once to approve the local connection.")
        signature="Developer ID signed and notarized" if config.notary_profile else "Developer build without Apple notarization"
        (folder/"README.txt").write_text(f"Codex and Antigravity Account Switcher {VERSION} for macOS 14 or later. {signature}.\n"
            f"{steps}\nIf macOS blocks opening, keep Gatekeeper on. Use a trusted signed build or build locally.\n"
            "Finish work before switching. Codex Desktop restarts and its tasks can stop.\n"
            "New stores use a local Keychain key. Quit other managers first. Use only your own authorized accounts.\n"
            f"{REPOSITORY}/blob/main/docs/MACOS.md\n",encoding="utf-8")
        zip_path=output/archive
        run("/usr/bin/ditto","-c","-k","--norsrc",folder,zip_path)
        run("/usr/bin/unzip","-tq",zip_path)
        sums.append(sha(zip_path.read_bytes())+"  "+archive)
    (output/CHECKS).write_text("\n".join(sums)+"\n",encoding="utf-8")
    print("\n".join(sums))

if __name__=="__main__":
    main()
