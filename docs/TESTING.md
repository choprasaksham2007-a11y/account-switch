# Verification for Account Switcher 0.4.3

The local Windows checks used the current Rust connector, WebView2 dashboard and unpacked extension. All real-account observations were made locally. Automated suites use empty or fictional profiles.

## Windows Desktop installer

The [installer test run](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/actions/runs/52158600110) used the published 0.4.3 Desktop ZIP on a clean GitHub-hosted Windows machine. It compared all seven installed payload files byte for byte, checked the Start menu shortcut and Installed apps entry, launched the dashboard and demo in isolated stores, then reinstalled and removed the program. A sample profile file and an unrelated startup entry survived. The test also checked removal of Desktop's own startup entry and verified that the Chrome connector was never registered.

`tests/windows_installer_qa.py` validates the ZIP locally without launching it. Installation tests are limited to disposable GitHub-hosted Windows runners. See the [installer build guide](RELEASE.md#windows-desktop-installer).

## Current coverage

- **Windows** passed 100 tests for Desktop and 99 for the Chrome connector locally. The suites overlap. Five machine-dependent checks per edition are excluded from the default runs. The empty-home CLI check passed separately. Coverage includes matching identities and workspaces, rejecting changed logins, unsupported usage responses, the upgrade consent path and wallpaper placement for both visible and hidden layers.
- **Chrome and Desktop** use fictional profiles to exercise switching, restoration, the dashboard, refresh progress, stored-login protection, billing consent, privacy controls and the offline demo.
- **Live refresh in a 0.4.3 test build** returned 50 fresh readings across ten Windows checks. A later release review tightened error handling and added separate upgrade consent. The live measurements preceded those changes. [Timing and limitations](BENCHMARKS.md)
- **Mac** has separate native jobs on Apple silicon and Intel. They compile the Swift shell, run the Rust tests, build universal binaries, verify the extracted bundles and exercise the dashboard with an empty account store and the fictional demo.
- **Limits** include no live 0.4.3 account switch, Antigravity sign-in or production billing test. The Chrome distribution is unpacked, the Mac preview lacks notarization and an independent security audit has not been performed.

```powershell
python -B tests/dashboard_parity_qa.py
python -B tests/mac_dashboard_qa.py
cargo test --manifest-path connector/Cargo.toml --locked --features desktop five_profile_refresh -- --nocapture
```


## GitHub Actions

[Mac tests](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/actions/workflows/mac-tests.yml) covers macOS. [Windows tests](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/actions/workflows/windows-tests.yml) runs on pushes to `main`, pull requests targeting `main` and manual requests from the Actions tab. Every job uses a new GitHub-hosted Windows VM. The workflow reads the repository and has no release, store, signing or account credentials.

| Job | What runs |
| --- | --- |
| Rust / Desktop | Formatting, Clippy, Rust tests with the desktop feature, the desktop UI and a WebView2 switch-and-return fixture. |
| Rust / Chrome connector | Formatting, Clippy, Rust tests without desktop features and an optimized synthetic login switch benchmark. |
| Chrome / browser and service worker | JavaScript tests, headless Chromium, toolbar, popup, side panel, dashboard, translations, reset countdowns and store screenshot rendering. |
| Packages / Windows and Chrome | Build and extract the desktop and Chrome editions, check the loader, test five fictional profiles, native messaging, local download, offline demo, store draft and publishing guards. |
| Windows / Codex integration | Install the [official Windows package](https://learn.chatgpt.com/docs/enterprise/windows-deployment) in the VM only. Exercise process discovery, window detection, an empty CLI home, timing and the offscreen wallpaper layer. |

Five Rust tests normally marked ignored require a specific environment. The workflow calls them separately in the connector benchmark and Windows integration jobs. Window detection uses the real application without signing in. Switch tests substitute local test files and process markers to avoid changing a provider account. The workflow does not publish the packages it builds.

## Historical Windows x64 results for 0.3.0

| Area | Checks performed |
| --- | --- |
| Rust | Connector configuration passed 69 tests. Desktop configuration passed 70 tests. These overlap. Each suite left five environment-specific checks disabled. Formatting and Clippy with warnings denied passed for both configurations. |
| Standalone | The packaged executable started the embedded WebView2 dashboard against a temporary empty store and opened the isolated demo. A separate harness registered two fictional profiles and exercised the real Rust worker, per-profile opacity, encrypted copies, the confirmation dialog, switching and switching back. |
| Chrome | An isolated Chromium profile loaded the unpacked extension, registered a temporary native host, used five synthetic accounts and checked saved wallpapers, different opacities, reset data, a single unchecked force option, switch-back and cleanup. An offline verification left the committed identity active. |
| Interface | Toolbar, side panel, dashboard, first run, personalization, permissions, history, privacy, lock, dark mode and five language catalogs. A fixed-clock test covers reset times, midnight, countdowns and missing data. |
| Packaging | Extracted both ZIPs, compared installer bytes and the extension ID, checked the WebView2 loader digest, ran isolated startup checks and generated SHA-256 checksums. |

The automated switch tests use fictional profiles in temporary folders, simulated provider responses and markers for close and reopen events. The packaged self-checks use demo data or read-only access to a new empty store.

### Live Windows desktop test

The standalone 0.3.0 app completed a switch between two authorized Codex logins on a Windows x64 computer. Codex reopened, and the active on-disk login matched both the selected profile and the latest switch record. The regular close request timed out and left the login unchanged. The successful retry had **Allow forced exit if needed** enabled.

The test also confirmed that the app stopped safely when launched from inside Codex and when the current login differed from the saved selection. See [If a switch stops](../README.md#if-a-switch-stops) for recovery steps.

This result covers one desktop installation. It does not establish service availability after restart or a live Chrome switch on 0.3.0. The executables are unsigned. There has been no independent security audit or Chrome Web Store approval.

### Reproduce locally

Follow [Build and release](RELEASE.md) for dependencies. Use Windows x64, MinGW-w64, Python with Playwright Chromium installed, Node and the WebView2 Runtime. In PowerShell, from the project root, run the following.

```powershell
python -B tools/github_release.py --out dist/github
$env:Path = (Resolve-Path connector/target/release).Path + ";" + $env:Path
cargo test --manifest-path connector/Cargo.toml --locked
cargo test --manifest-path connector/Cargo.toml --locked --features desktop
python -B tests/desktop_ui_qa.py
python -B tests/desktop_flow_qa.py
python -B tests/flow_qa.py dist/github/Codex-and-Antigravity-Account-Switcher-Chrome-Windows-x64.zip
python -B tests/design_qa.py
python -B tests/toolbar_qa.py
python -B tests/popup_qa.py
python -B tests/ui_next_qa.py
node tests/insights_qa.js
node tests/worker_qa.js
node tests/update_qa.js
```

If Cargo uses a custom target directory, use its release folder on PATH for the desktop test loader. The Chrome fixture temporarily creates and removes an isolated native host registration under the current Windows user. See [benchmarks](BENCHMARKS.md) for the separate timing procedure.

## Historical results for the 0.2.1 private preview

### Checked on Windows x64 for 0.2.1

| Area | Evidence | Limits |
| --- | --- | --- |
| Rust | 68 standard tests passed. The code passed formatting, lint checks with warnings denied and optimized packaging. | The five environment-specific tests are run separately. |
| Installation | Temporary host registration, reinstall, matched Chrome origin, unregistration and cleanup through an isolated Rust harness. | Test registration uses a separate random host. Production installation should also be tested in a clean Windows session. |
| Switching | An isolated Chromium profile used Chrome native messaging to register five fictional Codex logins. Cancel, switch, reload, switch back, and verify were checked. The original login and settings returned after switching back. A simulated offline verification kept the selected login active. | The fixture substitutes event markers for Desktop closing and reopening and uses a synthetic usage response. The separate live test from 0.1.2 took 2.143 seconds in the connector. No live account change was required for the 0.2.1 regression tests. |
| Profile appearance | Actual Chrome editor and native message round trip for per-account images, accent and intensity. Five encrypted fictional profiles had separate saved login copies. After switching through all five in Chrome, each active picture matched the expected JPEG byte for byte at 50% opacity. The editor restored the correct selection on reload. An inactive account was changed to 17%, reopened, edited without saving and restored to 50% without changing any other profile. A simulated restart applied and restored appearance settings in a disposable Codex home. Manual changes survived. | The installed Desktop's response to color changes still needs a live restart check. All automated changes used isolated fixtures. |
| Windows overlay | Checked the Windows client area of a verified Codex process. Used three offscreen windows to test focus, overlapping apps, hidden system windows, resizing and hiding the target. Verified Windows hit-test transparency, no activation, a layer that temporarily moves to the top when the foreground app would obscure it, immediate demotion on loss of focus, cropping, and GDI pixel values. The earlier three-picture preview painted all three scenes over Codex at 9% and 18%. The updated renderer checks five different bundled scenes and maps 50% opacity to 128 out of 255. A separate Chromium-launched fixture confirmed that an offscreen, click-through surface at that alpha stayed above the verified Codex window. | Offscreen checks do not establish readability. The five-scene preview needs the Codex window in front. Check your own display before using a picture for long tasks. |
| Security | Tested real per-user DPAPI on temporary credentials. PIN gating, idle expiry, two open extension pages locking, image denial, backups, rejection of a wrong passphrase, empty restore, logout-independent erasure and cleanup passed. | Windows Hello, the folder picker and registration repair were tested through UI fixtures. Complete real hardware and user approval tests independently. |
| Usage | Local CLI protocol test in a temporary empty home. Synthetic provider replies tested limits including 30-day windows, error handling, forecasts, freshness, ranking and safeguards for banked resets. Checked zero-only automation, cooldown, no forced automatic exit and foreground task priority. | No provider banked resets were consumed. Live Antigravity login and billing accuracy remain unverified. |
| Chrome | Real headless Chromium toolbar at 398 × 510. Fictional profiles at a fixed local time verified resets across midnight, countdown changes, due and missing limits on the popup, side panel and dashboard. Checked that only one red force checkbox appears at confirmation and that consent resets. UI fixtures covered narrow panels, dashboard, editor, image upload, layouts, simulated settings, dark mode, shortcut confirmations, privacy, keyboard controls and five languages. | Actual global hotkey assignment, user permissions, Windows tray interaction and sleep or resume behavior need device testing. |
| Downloads | **Connect Codex** downloaded the local installer byte for byte. Service worker tests rejected changed data, redirects and interrupted saves. Headless Chromium saved the exact paired bytes using an in-memory response. | The automated browser override saved the data URL under the generic name `download`. The API request suggested `Account-Switch-Setup.exe`. Check the final filename and Windows signature in a normal Chrome release environment. |
| Non-Windows | Compiled checks for both Intel and ARM Apple targets. | No real Mac was used. See [Mac source build](MACOS.md). |
| Distribution | Verified package CRCs, extension root, paired installer digest, offline demo and private versus draft permissions. The store kit uses fictional profiles. | A local rehearsal used a synthetic extension ID and a reserved test URL. No signing, live publisher host, public release, Web Store submission or approval. |

### Repeat the private build checks

Use a trusted checkout with Rust, Python 3.11 or later, Node 20 or later, Python Playwright and its Chromium build. Run from the project directory.

```powershell
cargo fmt --manifest-path connector/Cargo.toml --check
cargo clippy --manifest-path connector/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path connector/Cargo.toml --locked
node tests/worker_qa.js
node tests/insights_qa.js
node tests/update_qa.js
python -B tests/popup_qa.py
python -B tests/toolbar_qa.py
python -B tests/design_qa.py
python -B tests/ui_next_qa.py --screenshots build/ui
python -B store/render.py
python -B tools/package.py --out dist/private
python -B tools/guide.py dist/private
python -B tests/release_qa.py dist/private
python -B tests/guide_qa.py dist/private
python -B tests/ui_next_qa.py --demo dist/private/Account-Switch-Demo.html
python -B tests/private_qa.py dist/private/Account-Switch-Windows.zip --download-only
python -B tests/flow_qa.py dist/private/Account-Switch-Windows.zip
python -B tests/hosted_qa.py dist/private/Account-Switch-Setup.exe
python -B tests/publisher_qa.py dist/private
```

`--download-only` checks a fresh test browser with an unregistered random host name. The default and `--native` modes of `tests/private_qa.py` require a clean Windows user with no saved profiles. The end-to-end fixture uses only temporary registry keys and a separate test host. Run the native messaging fixtures sequentially.

With the installed Codex application in front, these optional checks use the existing executable and a temporary empty CLI home or read-only process information. Keep them separate from the manual overlay preview.

```powershell
python -B tests/flow_qa.py dist/private/Account-Switch-Windows.zip --check-layer
cargo test --manifest-path connector/Cargo.toml --locked live_desktop -- --ignored --nocapture
cargo test --manifest-path connector/Cargo.toml --locked codex::rpc::tests::installed_cli_empty_home -- --exact --ignored
cargo test --manifest-path connector/Cargo.toml --locked --release codex::tests::benchmark_local_switch -- --exact --ignored --nocapture
```

The optional `--check-layer` run enables read-only recognition of a visible Codex window in the disposable test host. Its test picture stays entirely outside the virtual desktop. The assertion checks the native drawing result, stacking order, opacity, foreground identity and input transparency.

The extracted Windows folder includes the pictures required by `Account-Switch-Setup.exe --check-wallpaper`. This mode tests window recognition and drawing outside the visible desktop. The separate `--preview-wallpaper` mode shows the pictures over Codex for up to one minute. Running setup without arguments initiates interactive installation.

### Before a Web Store release

Use a separate Windows test user and an authorized test identity. Verify the publisher signature, first-run download name, setup cancellation, registration, verification prompts and uninstall. Check real login changes only after saving work. Test resizing and minimization, multiple DPI settings, Windows Hello cancellation, appearance restoration, provider alerts and recovery from disconnection. Recheck each supported browser and app version. Never send credential files or use a real user's accounts for a destructive test.

[Build and signing notes](RELEASE.md) · [Reviewer walkthrough](../store/REVIEW.md) · [Timings](BENCHMARKS.md)
