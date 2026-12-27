"""Wrap a verified portable Desktop ZIP in a per-user Inno Setup installer."""
import argparse
import hashlib
import io
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
from zipfile import ZipFile

from github_release import DESKTOP, DESKTOP_ZIP, DLL, LOADER_SHA, ROOT, VERSION

SETUP = "Account-Switch-Desktop-Setup.exe"
SUMS = "SHA256SUMS-Desktop-Setup.txt"
NOTICES = ("LICENSE.txt", "THIRD-PARTY-NOTICES.txt", "DM-Sans-OFL.txt",
           "WebView2-LICENSE.txt", "WebView2-NOTICE.txt")
PAYLOAD = (DESKTOP, DLL, *NOTICES)
MAX_BYTES = 64 * 1024 * 1024


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def inspect_archive(archive, expected):
    """Read the exact bytes checked. Reject extra, repeated and nested paths."""
    if not re.fullmatch(r"[a-fA-F0-9]{64}", expected):
        raise ValueError("Supply the trusted SHA-256 of the Desktop ZIP.")
    if archive.is_symlink() or not archive.is_file() or archive.stat().st_size > MAX_BYTES:
        raise ValueError("Unexpected Desktop ZIP.")
    data = archive.read_bytes()
    if sha256(data) != expected.lower():
        raise ValueError("Desktop ZIP checksum mismatch.")
    with ZipFile(io.BytesIO(data)) as z:
        names = [*PAYLOAD, "START HERE.txt"]
        if sorted(z.namelist()) != sorted(names):
            raise ValueError("Expected only the eight Windows Desktop ZIP entries.")
        if sum(e.file_size for e in z.infolist()) > MAX_BYTES:
            raise ValueError("Desktop payload too large.")
        if any(e.flag_bits & 1 or (e.external_attr >> 16) & 0o170000 == 0o120000
               for e in z.infolist()):
            raise ValueError("Encrypted or linked entries are not allowed.")
        if z.testzip() is not None:
            raise ValueError("Corrupt package.")
        # The ZIP's START HERE describes portable extraction, not installation.
        files = {name: z.read(name) for name in PAYLOAD}
        guide = z.read("START HERE.txt")
    if sha256(files[DLL]) != LOADER_SHA:
        raise ValueError("Unexpected WebView2 loader.")
    if not all(files.values()) or not files[DESKTOP].startswith(b"MZ"):
        raise ValueError("Invalid desktop payload.")
    if f"Account Switcher {VERSION} for Windows x64".encode() not in guide:
        raise ValueError("Archive version does not match the source.")
    return files


def find_compiler():
    for folder in ("ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"):
        base = os.environ.get(folder)
        if not base:
            continue
        if folder == "LOCALAPPDATA":
            base = Path(base) / "Programs"
        compiler = Path(base) / "Inno Setup 6" / "ISCC.exe"
        if compiler.is_file():
            return compiler
    raise SystemExit("Install Inno Setup 6.3 or newer, or specify --compiler.")


def build(archive, expected, output, compiler=None):
    if os.name != "nt" or not re.fullmatch(r"\d+\.\d+\.\d+", VERSION):
        raise SystemExit("Build on Windows from a numbered release.")
    payload = inspect_archive(archive, expected)
    compiler = (compiler or find_compiler()).resolve(strict=True)
    output = output.resolve()
    output.mkdir(exist_ok=True, parents=True)
    if (output / SETUP).exists() or (output / SUMS).exists():
        raise SystemExit("Choose an output directory without a previous setup or checksum.")
    with tempfile.TemporaryDirectory(prefix="account-switch-installer-") as tmp:
        work = Path(tmp)
        (work / "payload").mkdir()
        for name, content in payload.items():
            (work / "payload" / name).write_bytes(content)
        shutil.copyfile(ROOT / "desktop" / "windows.iss", work / "windows.iss")
        shutil.copyfile(ROOT / "connector" / "icon.ico", work / "icon.ico")
        subprocess.run([compiler, "/Qp", "/DReleaseVersion=" + VERSION, "windows.iss"],
                       cwd=work, check=True, timeout=180)
        exe = (work / "output" / SETUP).read_bytes()
    if not exe.startswith(b"MZ") or len(exe) > MAX_BYTES:
        raise SystemExit("Invalid setup build.")
    with (output / SETUP).open("xb") as f:
        f.write(exe)
    digest = sha256(exe) + "  " + SETUP + "\n"
    with (output / SUMS).open("x", encoding="ascii", newline="\n") as f:
        f.write(digest)
    print(digest, end="")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path, help=DESKTOP_ZIP)
    parser.add_argument("--sha256", required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--compiler", type=Path)
    opts = parser.parse_args()
    build(opts.archive, opts.sha256, opts.out, opts.compiler)
