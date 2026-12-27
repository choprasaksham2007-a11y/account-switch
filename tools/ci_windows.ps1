# Provision only a temporary Windows runner. No signing or deployment credentials.
[CmdletBinding()]
param([switch]$Rust, [switch]$Browser, [switch]$WebView)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$ProgressPreference = 'SilentlyContinue'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or !$IsWindows) {
    throw 'This helper is only for disposable GitHub-hosted Windows runners.'
}
if ($Browser) {
    python --version
    node --version
    python -m pip install --disable-pip-version-check --only-binary=:all: 'playwright==1.63.0'
    python -m playwright install chromium
}
if ($Rust) {
    $toolchain = '1.101.0-x86_64-pc-windows-gnu'
    rustup toolchain install $toolchain --profile minimal --component rustfmt --component clippy --no-self-update
    $env:RUSTUP_TOOLCHAIN = $toolchain
    "RUSTUP_TOOLCHAIN=$toolchain" | Add-Content -LiteralPath $env:GITHUB_ENV
    $target = Join-Path $env:GITHUB_WORKSPACE 'connector\target'
    "CARGO_TARGET_DIR=$target" | Add-Content -LiteralPath $env:GITHUB_ENV
    if (!(Get-Command windres.exe -ErrorAction SilentlyContinue)) {
        $bin = @('C:\msys64\ucrt64\bin', 'C:\mingw64\bin', 'C:\msys64\mingw64\bin') |
            Where-Object { Test-Path -LiteralPath (Join-Path $_ 'windres.exe') } | Select-Object -First 1
        if (!$bin) { throw 'MinGW-w64 windres was not found.' }
        $env:PATH = "$bin;$env:PATH"
        $bin | Add-Content -LiteralPath $env:GITHUB_PATH
    }
    rustc --version
    cargo --version
    gcc -dumpmachine
    windres --version
}
if ($WebView) {
    # GNU builds link to the loader distributed with webview2-com-sys.
    $data = cargo metadata --manifest-path connector/Cargo.toml --locked --features desktop --format-version 1 --filter-platform x86_64-pc-windows-gnu |
        ConvertFrom-Json -AsHashtable
    $crate = $data.packages | Where-Object { $_.name -eq 'webview2-com-sys' } | Select-Object -First 1
    $loader = Join-Path (Split-Path -Parent $crate.manifest_path) 'x64\WebView2Loader.dll'
    if ((Get-FileHash -LiteralPath $loader -Algorithm SHA256).Hash -ne '86545b66cdb0603bc26b626fb9ad610cb6e71f28d468f5ea66df23b03dda96d5') {
        throw 'Unexpected WebView2 loader. Check the SDK before updating the pin.'
    }
    Split-Path -Parent $loader | Add-Content -LiteralPath $env:GITHUB_PATH
}
