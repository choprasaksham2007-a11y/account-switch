"""Build a local universal macOS connector setup. No signing or publishing."""
import argparse
import os
from pathlib import Path
import plistlib
import re
import subprocess
import sys

from package import CONNECTOR, DEV_ID, ROOT, VERSION

ARCHES = ("x86_64-apple-darwin", "aarch64-apple-darwin")


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--extension-id", default=DEV_ID, help="Matching Chrome extension ID")
    cli.add_argument("--out", type=Path, default=ROOT / "build" / "macos")
    args = cli.parse_args()
    if sys.platform != "darwin":
        cli.error("Run on macOS with the Xcode command-line tools and Rust installed.")
    if not re.fullmatch("[a-p]{32}", args.extension_id):
        cli.error("Select one exact 32-character Chrome extension ID.")
    output = args.out.resolve()
    bundle = output / f"Account Switch Setup {VERSION}.app"
    if bundle.exists() or bundle.is_symlink():
        cli.error("The bundle already exists. Select a fresh output directory with --out.")
    target = output / "target"
    env = dict(os.environ, ACCOUNT_SWITCH_EXTENSION_ID=args.extension_id)
    inputs = []
    for triple in ARCHES:
        subprocess.run(["cargo", "build", "--locked", "--release", "--target", triple,
                        "--target-dir", str(target)], env=env, cwd=CONNECTOR, check=True)
        inputs.append(target / triple / "release" / "account-switch")
    bundle.mkdir()
    binary = bundle / "Contents" / "MacOS" / "account-switch"
    binary.parent.mkdir(parents=True)
    subprocess.run(["/usr/bin/lipo", "-create", *inputs, "-output", binary], check=True)
    subprocess.run(["/usr/bin/lipo", binary, "-verify_arch", "x86_64", "arm64"], check=True)
    binary.chmod(0o755)
    info = {
        "CFBundleExecutable": binary.name,
        "CFBundleIdentifier": "com.accountswitch.setup",
        "CFBundleName": "Account Switch Setup",
        "CFBundlePackageType": "APPL",
        "CFBundleInfoDictionaryVersion": "6.0",
        "CFBundleShortVersionString": VERSION,
        "CFBundleVersion": VERSION,
        "LSUIElement": True,
    }
    (bundle / "Contents" / "Info.plist").write_bytes(plistlib.dumps(info))
    resources = bundle / "Contents" / "Resources"
    resources.mkdir()
    (resources / "LICENSE.txt").write_bytes((ROOT / "LICENSE").read_bytes())
    print(f"Local test bundle {bundle}")
    print(f"Expected Chrome extension ID {args.extension_id}")


if __name__ == "__main__":
    main()
