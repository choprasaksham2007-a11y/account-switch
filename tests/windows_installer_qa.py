"""Check a portable ZIP and, on a disposable Windows runner, exercise its installer."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import warnings
from zipfile import ZipFile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from windows_installer import DESKTOP, DLL, PAYLOAD, SETUP, SUMS, VERSION, inspect_archive, sha256

TITLE = "Codex and Antigravity Account Switcher"
DISPLAY = TITLE + " Desktop"
APP_ID = "{A73484A2-3BF3-4D57-A3C1-69088713BC44}_is1"
UNINSTALL_KEY = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\" + APP_ID
RUN = r"Software\Microsoft\Windows\CurrentVersion\Run"
STARTUP = "Account Switch Desktop"
CHROME = r"Software\Google\Chrome\NativeMessagingHosts\com.accountswitch.connector"


def check_input(archive, digest):
    expected = inspect_archive(archive, digest)
    assert len(expected) == 7
    original = {**expected, "START HERE.txt": f"Account Switcher {VERSION} for Windows x64".encode()}
    with tempfile.TemporaryDirectory() as temp:
        bad = Path(temp) / "bad.zip"
        for kind in ("hash", "traversal", "connector", "duplicate", "missing", "loader", "version"):
            members = dict(original)
            if kind == "traversal":
                members["../unexpected.exe"] = b"rejected"
            if kind == "connector":
                members["Account-Switch-Setup.exe"] = b"rejected"
            if kind == "missing":
                del members["LICENSE.txt"]
            if kind == "loader":
                members[DLL] = b"rejected"
            if kind == "version":
                members["START HERE.txt"] = b"wrong release"
            with ZipFile(bad, "w") as z:
                for name, data in members.items():
                    z.writestr(name, data)
                if kind == "duplicate":
                    with warnings.catch_warnings():
                        warnings.simplefilter("ignore", UserWarning)
                        z.writestr(DESKTOP, b"rejected")
            try:
                inspect_archive(bad, "0" * 64 if kind == "hash" else sha256(bad.read_bytes()))
            except ValueError:
                continue
            raise AssertionError("Accepted unsafe input: " + kind)
        assert not (Path(temp) / "unexpected.exe").exists()
    print("PASS verified Desktop payload and rejected 7 malformed packages")
    return expected


def run_installer_tests(folder, payload):
    if (os.name != "nt" or os.environ.get("GITHUB_ACTIONS") != "true"
            or os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted" or not __debug__):
        raise SystemExit("Installation tests require a disposable GitHub-hosted Windows runner.")
    import winreg as reg

    def value(key, name):
        try:
            with reg.OpenKey(reg.HKEY_CURRENT_USER, key) as handle:
                return reg.QueryValueEx(handle, name)[0]
        except FileNotFoundError:
            return None

    def set_startup(command):
        with reg.CreateKey(reg.HKEY_CURRENT_USER, RUN) as handle:
            reg.SetValueEx(handle, STARTUP, 0, reg.REG_SZ, command)

    local = Path(os.environ["LOCALAPPDATA"])
    app = local / "Programs" / TITLE / "Desktop"
    exe = app / DESKTOP
    shortcut = (Path(os.environ["APPDATA"]) / "Microsoft/Windows/Start Menu/Programs" /
                (DISPLAY + ".lnk"))
    store = local / "Account Switch" / "data"
    sample = store / "fixture.txt"
    setup = folder / SETUP
    opts = ["/VERYSILENT", "/NORESTART", "/SUPPRESSMSGBOXES", "/SP-"]
    assert (folder / SUMS).read_text().strip() == sha256(setup.read_bytes()) + "  " + SETUP
    assert not app.exists() and not shortcut.exists() and not store.exists()
    assert value(UNINSTALL_KEY, "DisplayName") is None and value(CHROME, "") is None
    assert value(RUN, STARTUP) is None
    store.mkdir(parents=True)
    sample.write_text("fictional profile", encoding="utf-8")

    def install():
        subprocess.run([setup, *opts], timeout=90, check=True)
        assert value(UNINSTALL_KEY, "DisplayName") == DISPLAY
        assert value(UNINSTALL_KEY, "DisplayVersion") == VERSION
        assert shortcut.is_file()
        actual = subprocess.check_output([
            "pwsh", "-NoProfile", "-NonInteractive", "-Command",
            "$s=(New-Object -ComObject WScript.Shell).CreateShortcut($env:TEST_LNK);"
            "if($s.Arguments){throw 'Unexpected shortcut arguments'};"
            "[Console]::Write($s.TargetPath)"
        ], text=True, env=dict(os.environ, TEST_LNK=str(shortcut)), timeout=30)
        assert Path(actual.strip()) == exe
        for name in PAYLOAD:
            assert (app / name).read_bytes() == payload[name], name
        assert {p.name for p in app.iterdir()} == {*PAYLOAD, "uninstall"}
        assert sample.read_text(encoding="utf-8") == "fictional profile"
        assert value(CHROME, "") is None
        print("PASS per-user install, shell shortcut, original bytes, profiles and Chrome isolation")

    def remove():
        uninstaller = app / "uninstall" / "unins000.exe"
        assert Path(value(UNINSTALL_KEY, "UninstallString").strip('"')) == uninstaller
        subprocess.run([uninstaller, *opts], check=True, timeout=90)
        for _ in range(100):
            if not exe.exists() and not shortcut.exists() and not uninstaller.exists():
                break
            time.sleep(.1)
        assert not shortcut.exists() and not uninstaller.exists()
        assert not any((app / n).exists() for n in PAYLOAD)
        assert value(UNINSTALL_KEY, "DisplayName") is None
        assert value(CHROME, "") is None and sample.read_text(encoding="utf-8") == "fictional profile"

    install()
    assert value(RUN, STARTUP) is None
    for flag in ("--check", "--check-desktop", "--check-demo"):
        info = json.loads(subprocess.check_output([exe, flag], cwd=exe.parent, timeout=65))
        assert info["version"] == VERSION
        if flag == "--check":
            assert info["edition"] == "desktop"
        else:
            assert info["demo"] == (flag == "--check-demo") and info["passed"] and info["desktop"]
    print("PASS launched installed Desktop dashboard and offline demo in isolated stores")
    set_startup('"' + str(exe) + '"')
    install()
    assert value(RUN, STARTUP) == '"' + str(exe) + '"'
    remove()
    assert value(RUN, STARTUP) is None
    print("PASS reinstall and uninstall remove only Desktop's own startup command")
    portable = '"C:\\Portable Example\\Account-Switch-Desktop.exe"'
    set_startup(portable)
    install()
    remove()
    assert value(RUN, STARTUP) == portable
    print("PASS unrelated startup entry and simulated account data survived removal")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--sha256", required=True)
    parser.add_argument("--install-from", type=Path)
    args = parser.parse_args()
    verified = check_input(args.archive, args.sha256)
    if args.install_from:
        run_installer_tests(args.install_from.resolve(), verified)
