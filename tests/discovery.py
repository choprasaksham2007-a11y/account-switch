"""Read-only Windows Store discovery benchmark. Neither side runs Codex."""

import argparse
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import time


# MIT © 2026 liuzhao1225. The fixed PowerShell command from DiscoverAsync in
# windows/CodexAccountSwitcher.Core/DesktopController.cs at 129fc96f546a.
# Never execute text downloaded or extracted from a checkout at runtime.
DISCOVER = (
    "[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false); "
    "$p = Get-AppxPackage -Name OpenAI.Codex | Select-Object -First 1; "
    "if ($p) { [xml]$m = Get-Content -LiteralPath (Join-Path $p.InstallLocation 'AppxManifest.xml'); "
    "$a = @($m.Package.Applications.Application)[0]; "
    "@{ executable = (Join-Path $p.InstallLocation $a.Executable); "
    "appId = ($p.PackageFamilyName + '!' + $a.Id) } | ConvertTo-Json -Compress }"
)


def measure(argv):
    start = time.perf_counter_ns()
    # Windows can still be registering the Store package just after a CI
    # install. Keep slow samples in the timing set while bounding a hung tool.
    proc = subprocess.run(
        argv, stdin=subprocess.DEVNULL, capture_output=True, timeout=45,
        creationflags=subprocess.CREATE_NO_WINDOW, check=False,
    )
    elapsed_ms = (time.perf_counter_ns() - start) / 1e6
    if proc.returncode != 0 or not proc.stdout.strip():
        raise SystemExit("Discovery failed. Check the release build and the Codex Store installation.")
    return elapsed_ms, json.loads(proc.stdout)


def main():
    if sys.platform != "win32":
        raise SystemExit("Run on Windows with Codex Desktop installed from Microsoft Store.")
    root = Path(__file__).resolve().parents[1]
    target = Path(os.environ.get("CARGO_TARGET_DIR", root / "connector" / "target"))
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--connector", type=Path, default=target / "release" / "account-switch.exe")
    parser.add_argument("--pairs", type=int, default=9, choices=range(3, 32, 2), metavar="ODD_3_TO_31")
    args = parser.parse_args()
    exe = args.connector.resolve(strict=True)
    ps = Path(os.environ["SystemRoot"]) / "System32/WindowsPowerShell/v1.0/powershell.exe"
    samples = {k: [] for k in ("powershell", "rustCheck", "rustFirstLookup", "rustSevenLookupMedian")}
    for i in range(args.pairs + 1):
        pair = {}
        for rust in ((False, True) if i % 2 else (True, False)):
            if rust:
                elapsed, data = measure([exe, "--check"])
                if data.get("desktop") is not True or data.get("cli") is not True:
                    raise SystemExit("Connector could not find Desktop and CLI.")
                pair["rustCheck"] = elapsed
                pair["rustFirstLookup"] = data["discoveryColdUs"] / 1000
                pair["rustSevenLookupMedian"] = data["discoveryMedianUs"] / 1000
            else:
                elapsed, data = measure([ps, "-NoProfile", "-NonInteractive", "-Command", DISCOVER])
                if not data.get("appId") or not Path(data["executable"]).is_file():
                    raise SystemExit("PowerShell could not verify the installed Store app.")
                pair["powershell"] = elapsed
        if i:  # Discard one warm-up pair.
            for key, value in pair.items():
                samples[key].append(value)
    summary = {
        key: {stat: round(fn(seq), 3) for stat, fn in
              [("min", min), ("median", statistics.median), ("max", max)]}
        for key, seq in samples.items()
    }
    print(json.dumps({"pairs": args.pairs, "milliseconds": summary}, indent=2))


if __name__ == "__main__":
    main()
