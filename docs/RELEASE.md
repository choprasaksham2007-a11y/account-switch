# Build and release guide

Use a clean output directory for each distribution. Local builds never submit store listings. The optional signing and notarization steps contact the chosen timestamp service or Apple. GitHub Actions stores successful Mac packages as workflow artifacts.

## Build the two Windows GitHub packages

On a Windows x64 machine with Python 3.11+, Rust stable for `x86_64-pc-windows-gnu`, MinGW-w64, and the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/), run the following from the project root. Put Cargo, GCC and the MinGW resource compiler on PATH.

```powershell
python -B tools/github_release.py --out dist/github
```

The script builds the connector first and the standalone application with `--features desktop` second. It checks version and edition, pins the x64 WebView2 loader from the [Microsoft SDK](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47), bundles notices, runs isolated tests and generates SHA-256 checksums. The standalone app needs its adjacent loader DLL. The default build creates unsigned executables. Use the full packaging script for the desktop edition, since bare Cargo builds on GNU do not copy that DLL automatically.

| Output | Contents |
| --- | --- |
| `Codex-and-Antigravity-Account-Switcher-Desktop-Windows-x64.zip` | Standalone EXE with embedded UI, WebView2 loader, license notices and instructions. |
| `Codex-and-Antigravity-Account-Switcher-Chrome-Windows-x64.zip` | Unpacked extension folder, native setup, instructions and notices. |
| `Account-Switch-Setup.exe` | Byte-for-byte copy of the bundled connector for the Connect Codex button. |
| `Account-Switch-Demo.html` | Self-contained offline dashboard with fictional profiles, bundled assets and license notices. |
| `SHA256SUMS.txt` | SHA-256 digests of both Windows ZIPs, the setup file and the offline demo. |

The download link points to the versioned asset in this repository. Forks can use `--repo https://github.com/OWNER/REPO` to change the host at build time. A separately distributed fork should also use its own Chrome identity, native host, and storage folder. Set up a different store signing flow for the Chrome Web Store. Never submit the GitHub ZIP as a store package.

The desktop switch engine runs inside the same process as the native Win32 shell. The embedded page uses a restricted local origin. Use `Account-Switch-Desktop.exe --demo` for fictional accounts, or `--check-desktop` and `--check-demo` to run the hidden startup checks without changing saved profiles.

## Windows Desktop installer

Desktop users can [download one installer](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.3/Account-Switch-Desktop-Setup.exe). The portable archive and the browser edition remain separate downloads. Only the browser edition uses `Account-Switch-Setup.exe`.

The installer for 0.4.3 wraps the existing Windows Desktop ZIP. This [installer recipe](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/tree/cd8cd3f7fd53e1a69fcbc706c0583b3736238910) was added after the app was tagged. The original ZIP, app version, application bytes, checksums and source tag are unchanged. Compare the setup executable with [SHA256SUMS-Desktop-Setup.txt](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.3/SHA256SUMS-Desktop-Setup.txt). Neither the installer nor the app is signed.

### Rebuild with Inno Setup

On a Windows build machine, install [Inno Setup 6.3 or later](https://jrsoftware.org/isinfo.php) and Python 3.11 or later. Start with a trusted Windows Desktop ZIP whose SHA-256 you have checked. From the installer revision, use the following example for 0.4.3.

```powershell
$archive = "dist/github/Codex-and-Antigravity-Account-Switcher-Desktop-Windows-x64.zip"
$digest = "0113bab4bd1a9dd78a80a54f71765ae9a86f0b26ebece9caa74c178f9237eac5"
python -B tests/windows_installer_qa.py $archive --sha256 $digest
python -B tools/windows_installer.py $archive --sha256 $digest --out dist/setup
```

For your own builds supply the digest for your verified archive. The packager requires a clean output location for the installer and checksum. It uses the application icon and seven files from the portable ZIP, excluding the portable extraction instructions. It verifies the WebView2 loader, includes the license notices, and leaves the native browser host out of the installer.

The [Desktop installer workflow](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/actions/workflows/desktop-installer.yml) downloads the published Windows Desktop ZIP matching the source version. For a later release, run the workflow manually against its packaging revision and enter the verified ZIP digest. The workflow has read-only repository access. It exercises the installer on a fresh Windows VM and provides two files for a maintainer to review and attach to the matching release. Builds can have different timestamps. Verify the downloaded executable against the checksum from the same build.

### Installation layout

Setup checks for the [WebView2 Evergreen Runtime](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution) and installs for the current Windows user under `%LOCALAPPDATA%\Programs\Codex and Antigravity Account Switcher\Desktop`. It creates one Start menu shortcut and one Installed apps entry. Existing portable copies and the shared profile folder remain separate. Uninstall removes a launch-at-login command only when it points to this installed executable.

## Signed Windows releases

Use the publisher’s own Windows code-signing certificate and a trusted timestamp service. Run `tools/sign_windows.ps1` separately on the extracted `Account-Switch-Desktop.exe` and the companion `Account-Switch-Setup.exe`, using the same `-OutputFolder`, `-Thumbprint`, `-TimestampUrl` and `-SignTool`. The script writes new signed copies and refuses to replace existing files.

```powershell
python -B tools/github_release.py --out dist/signed-github --signed-dir dist/signed-pair --publisher $env:AS_SIGNER
```

The packager stages both binaries in an isolated directory with the pinned WebView2 loader. It checks Windows trust, certificate thumbprint, timestamp, version, extension ID and edition. Compare checksums and test the extracted archives before publishing. Never ship signing keys in an archive.

## Mac packages

Follow [the Mac build guide](MACOS.md) on a Mac with Xcode and both Rust targets. The Mac workflow checks native Intel and Apple silicon, compiles the two universal bundles, verifies code integrity and runs the WebKit checks against an empty store and a fictional demo. The default artifacts are development previews with ad hoc signatures.

## Rebuild the private Windows package

Use Windows x64, stable Rust with Cargo and Python 3.11 or later. The verified build used Rust 1.101.0 on the `x86_64-pc-windows-gnu` toolchain and MinGW-w64 with `gcc` and `windres` on PATH. That target embeds the existing Windows icon and version resource. For the optional UI suites use Node 20 or newer, Playwright for Python and its Chromium build. Python and Node are development tools. End users can open the extracted Windows setup directly.

From the source root run the following commands in PowerShell.

```powershell
cargo fmt --manifest-path connector/Cargo.toml --check
cargo clippy --manifest-path connector/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path connector/Cargo.toml --locked
python tools/package.py --out dist/private
python -B tools/guide.py dist/private
```

The packager builds the optimized executable and checks the reported version and origin. It generates a private ZIP, the matching setup EXE with a separate SHA-256 file, the self-contained offline demo, a source ZIP, a listing kit and a Web Store draft. See [test instructions](TESTING.md).

| Artifact | Use |
| --- | --- |
| `Start.html` | Local guide linking the tested files and the privacy preview. Keep the generated files together. |
| `Account-Switch-Chrome.zip` | Extension alone with the manifest at its root. Extract this and select the extracted folder directly in **Load unpacked**. Keep the folder in place. |
| `Account-Switch-Windows.zip` | Private unpacked Chrome build plus Windows setup. Includes the development extension, a single-download loopback helper and a timed wallpaper preview. Keep the extension assets next to setup when invoking the preview. |
| `Account-Switch-Setup.exe` | Same private file carried inside the Windows ZIP. No silent install option. |
| `Account-Switch-Demo.html` | Local preview with fictional accounts. Contains no network client or native host. |
| `Account-Switch-Store-DRAFT.zip` | Initial dashboard draft with manifest at ZIP root, no development key, no native binary and no installer URL. The draft uses version 0.0.1 to reserve the release version for the paired build. |
| `Account-Switch-Store-Kit.zip` | Listing text, privacy policy, reviewer instructions, five screenshots, two promotional images and store icon. |
| `Account-Switch-Source.zip` | Source and tests for rebuilding. Includes the MIT license and the Rust lockfile. |

The registered host lives under `%LOCALAPPDATA%\Account Switch\connector`. Setup writes the default value of `HKCU\Software\Google\Chrome\NativeMessagingHosts\com.accountswitch.connector` to the per-user manifest path. The allowed origin is the exact paired Chrome extension. See [Chrome native messaging](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging).

## Prepare a production pair when publication is authorized

1. Choose a developer account and complete the publisher details. Upload only the draft ZIP as an unpublished item. Record the permanent ID. An unpacked extension normally has a different origin. See [Chrome's extension ID guidance](https://developer.chrome.com/docs/extensions/reference/manifest/key) and [publishing steps](https://developer.chrome.com/docs/webstore/publish/).
2. Choose a public, versioned HTTPS location controlled by the publisher. Its direct download URL must end in `/Account-Switch-Setup.exe`. Choose a stable address without embedded credentials, parameters or fragments. Do not point this to the original upstream project's installer.
3. Build both sides using that ID. Supply real values for the two PowerShell variables.

```powershell
$extensionId = Read-Host 'Chrome Web Store item ID'
$setupUrl = Read-Host 'HTTPS setup file URL'
python tools/package.py --out dist/paired --store-id $extensionId --url $setupUrl
```

4. Sign and timestamp the compiled Windows executable with the publisher's trusted code-signing identity before broad distribution. Keep private signing material out of the project and extension. After signing, preserve the signed file and repackage to refresh its digest. The binary option executes the file's local diagnostic command, so use only a trusted build from this project.

```powershell
python tools/package.py --out dist/signed --store-id $extensionId --url $setupUrl --binary dist/paired/Account-Switch-Setup.exe
Get-AuthenticodeSignature -LiteralPath dist/signed/Account-Switch-Setup.exe
Get-FileHash -LiteralPath dist/signed/Account-Switch-Setup.exe -Algorithm SHA256
```

For optional verified update downloads use the included signer helper on a publisher workstation. It signs a new copy of the paired installer and checks its timestamp and certificate. It requires a real signing credential already available to [Microsoft SignTool](https://learn.microsoft.com/en-us/windows/win32/seccrypto/signtool) and contacts the issuer’s timestamp service. Run it only when authorized. Provide the full path to the trusted Windows SDK executable and the issuer's RFC 3161 timestamp address.

```powershell
$thumbprint = Read-Host 'Publisher certificate thumbprint'
$timestamp = Read-Host 'HTTPS timestamp service'
$signTool = Read-Host 'Path to the Windows SDK signtool.exe'
.\tools\sign_windows.ps1 -Setup dist/paired/Account-Switch-Setup.exe -OutputFolder dist/timestamped -Thumbprint $thumbprint -TimestampUrl $timestamp -SignTool $signTool
python tools/package.py --out dist/signed --store-id $extensionId --url $setupUrl --binary dist/timestamped/Account-Switch-Setup.exe --publisher $thumbprint
```

The `--publisher` option checks the Authenticode signer and timestamp before packaging. This variant pins the installer bytes in the packaged extension, allows the specific HTTPS host, remembers only the last verified download digest and offers [optional download permission](https://developer.chrome.com/docs/extensions/reference/api/downloads). A failed or interrupted verification never triggers installation. Without the flag the paired distribution has only the manual download route. The private ZIP and store draft have neither external host permission nor a remote updater.

5. Run the local production check below. Verify the publisher and final bytes. Host the matched EXE and checksum outside the extension. Use an attachment response and verify the final download from a clean Windows profile. Check that the setup prompt identifies the assigned ID. The private development EXE will reject the store origin.
6. Publish a reviewed privacy policy with the real publisher contact and download provider. Complete permission justifications and the [Web Store privacy disclosure](https://developer.chrome.com/docs/webstore/cws-dashboard-privacy). Keep the companion dependency visible in the description and images. Check current [store policies](https://developer.chrome.com/docs/webstore/program-policies/policies) for the final build.
7. Replace the draft with `dist/signed/Account-Switch-Store.zip` and verify the production pair in an authorized test distribution. Run the live checklist in [REVIEW.md](../store/REVIEW.md), including provider sign-in, account identity after restarting and uninstallation on a clean machine. Resolve any defects and review the store's warnings. Submit only after publisher approval.

Chrome review and acceptance are separate from building and testing. The current private package has no hosted release, publisher signature, permanent item ID or approval. For future paired versions update the Cargo version and lockfile, Windows resource, extension manifest, demo version and source release constants together. The packager takes its release version from Cargo.

## Generate the privacy page and check release files

Create a local preview without contact details or a signer.

```powershell
python -B tools/publisher.py --preview dist/private/Privacy-Preview.html
python -B tests/publisher_qa.py dist/private
```

For a real release, copy `store/publisher.template.json` outside this source folder. Enter the public contact details, the actual download provider, and a precise account of what that host logs and how long it retains data. Use the same HTTPS setup URL, Chrome item ID and signing certificate thumbprint used for the production build. Leave private keys, passwords, account files and review credentials out of the configuration. Use an HTTPS host with a simple domain and path.

```powershell
$publicMetadata = Read-Host 'Path to completed publisher JSON'
python -B tools/publisher.py --folder dist/signed --config $publicMetadata
```

The tool checks the timestamped Authenticode signature before running the connector's diagnostic mode. It checks the item ID, native host name, version, setup digest and every file in the packaged Chrome ZIP against the local sources and expected permissions. A missing or mismatched input stops preparation. Use a clean directory to avoid confusing old output with a new check.

Review the generated `privacy.html`, `release-check.json` and `Account-Switch-Hosting.zip`. Serve the extracted EXE, its checksum and the privacy page at their respective publisher-controlled locations. Keep the hosting ZIP separate from the Chrome ZIP. Independently confirm the support mailbox works, review the host disclosure, fetch the public installer in Chrome and compare its final bytes to the check report before testing the store installation. The local check does not upload files, contact the download host or assess store approval.

