"""Build, verify and checksum the two Windows x64 editions locally. No upload."""
from argparse import ArgumentParser, Namespace
import json
import os
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory
from zipfile import ZipFile

from package import ROOT, CONNECTOR, MANIFEST, EXE, DEV_ID, VERSION, archive, binary, demo, extension, sha, source

REPOSITORY = "https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher"
DESKTOP = "Account-Switch-Desktop.exe"
DEMO = "Account-Switch-Demo.html"
DLL = "WebView2Loader.dll"
# Microsoft.Web.WebView2 1.0.3800.47, build/native/x64/WebView2Loader.dll.
LOADER_SHA = "86545b66cdb0603bc26b626fb9ad610cb6e71f28d468f5ea66df23b03dda96d5"
DESKTOP_ZIP = "Codex-and-Antigravity-Account-Switcher-Desktop-Windows-x64.zip"
CHROME_ZIP = "Codex-and-Antigravity-Account-Switcher-Chrome-Windows-x64.zip"

def metadata(desktop):
    cmd = ["cargo", "metadata", "--locked", "--format-version", "1",
           "--filter-platform", "x86_64-pc-windows-gnu"]
    if desktop:
        cmd += ["--features", "desktop"]
    return json.loads(subprocess.check_output(cmd, cwd=CONNECTOR))["packages"]

def third_party(crates):
    text = [
        "Rust dependency licenses and notices for Codex and Antigravity Account Switcher " + VERSION,
        "Source for each unmodified dependency is available at the address below.",
        "The Rust toolchain is available from https://www.rust-lang.org/.",
    ]
    for item in sorted(crates, key=lambda x:(x["name"], x["version"])):
        name, version = item["name"], item["version"]
        if name == "account-switch":
            continue
        base = Path(item["manifest_path"]).parent
        files = sorted(f for f in base.iterdir() if f.is_file() and
                       f.name.lower().startswith(("license", "notice", "licence", "copyright", "unlicense", "copying")))
        if name in {"webview2-com", "webview2-com-macros", "webview2-com-sys"}:
            files.append(ROOT/"desktop"/"webview2-rs-LICENSE.txt")
        if not files:
            raise SystemExit(f"Supply a license notice for {name} {version}")
        text += ["\n"+"="*68, f"{name} {version}   {item['license']}",
                 f"https://crates.io/api/v1/crates/{name}/{version}/download"]
        for file in files:
            text += [file.name, file.read_text("utf-8").strip()]
    return ("\n\n".join(text)+"\n").encode("utf-8")

def loader(crates):
    crate = next(c for c in crates if c["name"]=="webview2-com-sys")
    data = (Path(crate["manifest_path"]).parent/"x64"/DLL).read_bytes()
    if sha(data)!=LOADER_SHA:
        raise SystemExit("Unexpected WebView2 loader. Check the SDK version before distributing.")
    return data

def guide(repo, desktop, setup_hash, signer=None):
    trust = ("Windows publisher certificate " + signer + "." if signer
             else "The Account Switcher executables are unsigned.")
    boilerplate = f"""
Codex and Antigravity Account Switcher {VERSION} for Windows x64 | {repo}
Independent open-source project. {trust}
Use only files you trust. Check SHA256SUMS.txt on the release page before running.
Use your own accounts and follow each provider's rules. Never share login files,
PINs or backup passphrases. Read the privacy notes before adding accounts at
{repo}/blob/v{VERSION}/store/PRIVACY.md

You need Codex Desktop and its CLI to switch Codex profiles. Both editions use
the same per-user data folder. Run one manager at a time. Add your current
login first, then add other accounts through the provider's own sign-in flow.
New Windows stores protect saved login copies with Windows DPAPI. Check
Settings on upgrades. A switch can close and restart Codex, ending active
tasks. Save work first. Forced exit is optional and can lose unsaved data.
"""
    if desktop:
        steps = f"""CODEX AND ANTIGRAVITY ACCOUNT SWITCHER  /  WINDOWS DESKTOP

1. Extract the whole ZIP to a permanent folder. Keep {DLL} beside
   {DESKTOP}. The Microsoft Edge WebView2 Runtime is required.
   https://developer.microsoft.com/microsoft-edge/webview2/
2. Open {DESKTOP}. No Chrome extension, setup or administrator
   access is required. Choose Try the demo to explore with fictional profiles.
3. Keep Account Switcher open or minimized for the wallpaper overlay, widget,
   tray and optional usage monitoring. You can also enable Keep running in the
   tray when closed. Choose Quit in the tray to stop it completely.
4. To update, quit the app and extract the new version to a fresh folder.
   Re-enable launch at login if you move it. Deleting the app folder leaves
   your saved profiles on the PC.
"""
    else:
        steps = f"""CODEX AND ANTIGRAVITY ACCOUNT SWITCHER  /  CHROME EXTENSION AND RUST CONNECTOR

1. Extract the whole ZIP to a permanent folder. In Chrome 120 or later, open
   chrome://extensions, enable Developer mode and choose Load unpacked.
   Select the extension folder directly containing manifest.json.
   Expected extension ID: {DEV_ID}
2. Open the included {EXE} once for the same Windows user,
   or click Connect Codex to request the same file from this GitHub release.
   Chrome cannot run the installer for you. Confirm the Windows setup prompt.
   Setup SHA-256: {setup_hash}
3. Open Account Switcher from Chrome's Extensions menu and check the connection.
   Keep the extension folder in place. If updating, disable the old unpacked
   copy, run the new connector setup, then load the matching extension folder.
4. To remove, remove the extension from Chrome and run the included setup with
   --uninstall. This keeps the saved accounts. See the README for data removal.

This is the unpacked GitHub distribution. It has no Chrome Web Store listing
or automatic executable updates. No website access permission is needed.
"""
    return (steps + boilerplate).replace("\n","\r\n").encode("utf-8")

def unpack_checked(package, destination):
    """Resolve the Windows temp directory and its members in the same namespace."""
    # TEMP can contain a short (8.3) directory name on Windows runners.
    destination.mkdir(parents=True, exist_ok=True)
    root = destination.resolve(strict=True)
    seen = set()
    with ZipFile(package) as z:
        for name in z.namelist():
            path = Path(name)
            target = (root/path).resolve()
            if path.anchor or ".." in path.parts or target == root or not target.is_relative_to(root):
                raise ValueError(f"Unexpected ZIP path: {name}")
            if target in seen:
                raise ValueError(f"Duplicate ZIP path: {name}")
            seen.add(target)
        if z.testzip() is not None:
            raise ValueError("Corrupt ZIP member")
        z.extractall(root)
    return root

def verify(out):
    with TemporaryDirectory(prefix="as-release-") as tmp:
        # Keep editions separate so a dependency in one cannot mask a missing
        # dependency in the other.
        desktop = unpack_checked(out/DESKTOP_ZIP, Path(tmp)/"desktop")
        chrome = unpack_checked(out/CHROME_ZIP, Path(tmp)/"chrome")
        assert (chrome/EXE).read_bytes() == (out/EXE).read_bytes()
        assert sha((desktop/DLL).read_bytes())==LOADER_SHA
        manifest = json.loads((chrome/"extension/manifest.json").read_bytes())
        assert manifest["version"]==VERSION and manifest["key"]==MANIFEST["key"]
        assert "host_permissions" not in manifest
        for exe,edition in [(chrome/EXE,"connector"), (desktop/DESKTOP,"desktop")]:
            data = json.loads(subprocess.check_output([exe,"--check"],cwd=exe.parent,timeout=35))
            assert (data["edition"],data["version"],data["extension"])==(edition,VERSION,DEV_ID)
        for kind in ("desktop","demo"):
            data = json.loads(subprocess.check_output([desktop/DESKTOP,"--check-"+kind],cwd=desktop,timeout=50))
            assert data == {"demo":kind=="demo","desktop":True,"passed":True,"version":VERSION}
    print("Verified both editions and the isolated WebView2 dashboard and demo.")

def signed_pair(folder, publisher, dll):
    """Verify a matched, timestamped pair before running either executable.

    Only the two fixed basenames enter a clean directory. Never launch a
    signed program beside unverified DLLs in the publisher's signing folder.
    """
    if not publisher or not re.fullmatch(r"[a-fA-F0-9]{40}", publisher):
        raise SystemExit("Supply the Windows publisher certificate thumbprint.")
    with TemporaryDirectory(prefix="as-signed-") as tmp:
        clean = Path(tmp)
        (clean/DLL).write_bytes(dll)
        for name in (EXE, DESKTOP):
            path = folder / name
            if not path.is_file() or path.is_symlink() or path.stat().st_size > 128*1024*1024:
                raise SystemExit("Expected the two signed Windows executables.")
            (clean/name).write_bytes(path.read_bytes())
        args = Namespace(store_id=None, binary=clean/EXE, publisher=publisher)
        setup = binary(args)
        args.binary = clean/DESKTOP
        desktop = binary(args, desktop=True)
        return setup, desktop


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--out",type=Path,default=ROOT/"dist"/("github-"+VERSION))
    parser.add_argument("--repo",default=REPOSITORY,help="HTTPS GitHub repository that will host the setup")
    parser.add_argument("--signed-dir",type=Path,help="Folder containing the two timestamped Account Switcher executables")
    parser.add_argument("--publisher",help="Windows signer certificate thumbprint for the pair")
    args = parser.parse_args()
    if bool(args.signed_dir) != bool(args.publisher):
        parser.error("Use --signed-dir and --publisher together.")
    if os.name != "nt" or not re.fullmatch(r"https://github\.com/[A-Za-z0-9][A-Za-z0-9-]*/[A-Za-z0-9._-]+",args.repo):
        raise SystemExit("Use a Windows x64 build machine and a GitHub repository URL.")
    if MANIFEST["version"]!=VERSION:
        raise SystemExit("Manifest version does not match the Rust version.")
    if "x86_64-pc-windows-gnu" not in subprocess.check_output(["rustc","-vV"],text=True):
        raise SystemExit("These release packages require the x86_64-pc-windows-gnu toolchain.")
    out = args.out.resolve()
    out.mkdir(parents=True,exist_ok=True)
    src = source()
    setup_url = f"{args.repo}/releases/download/v{VERSION}/{EXE}"
    chrome = extension(src, setup_url)
    params = Namespace(store_id=None, binary=None, publisher=None)
    crates = metadata(True)
    dll = loader(crates)
    # GNU builds dynamically link the loader. It must also be present to run --check.
    search = Path(os.environ.get("CARGO_TARGET_DIR",CONNECTOR/"target"))
    if not search.is_absolute():
        search = CONNECTOR/search
    release = search/"release"
    release.mkdir(parents=True,exist_ok=True)
    if args.signed_dir:
        setup, desktop = signed_pair(args.signed_dir, args.publisher, dll)
    else:
        setup = binary(params)
        (release/DLL).write_bytes(dll)
        desktop = binary(params,desktop=True)
    (out/EXE).write_bytes(setup)
    common = {"LICENSE.txt":src["LICENSE"],"DM-Sans-OFL.txt":src["extension/fonts/OFL.txt"]}
    archive(out/DESKTOP_ZIP, {
        **common, DESKTOP:desktop, DLL:dll, "START HERE.txt":guide(args.repo,True,None,args.publisher),
        "THIRD-PARTY-NOTICES.txt":third_party(crates),
        "WebView2-LICENSE.txt":src["desktop/WebView2-LICENSE.txt"],
        "WebView2-NOTICE.txt":src["desktop/WebView2-NOTICE.txt"],
    })
    archive(out/CHROME_ZIP, {
        **common, EXE:setup, "START HERE.txt":guide(args.repo,False,sha(setup),args.publisher),
        "THIRD-PARTY-NOTICES.txt":third_party(metadata(False)),
        **{"extension/"+n:b for n,b in chrome.items()},
    })
    (out/DEMO).write_bytes(demo(src).encode("utf-8"))
    verify(out)
    sums = "".join(f"{sha((out/n).read_bytes())}  {n}\n" for n in (DESKTOP_ZIP,CHROME_ZIP,EXE,DEMO))
    (out/"SHA256SUMS.txt").write_text(sums,"ascii",newline="\n")
    print(sums,end="")

if __name__=="__main__":
    main()
