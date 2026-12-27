# Codex and Antigravity Account Switcher

[![Windows tests](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/actions/workflows/windows-tests.yml/badge.svg?branch=main)](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/actions/workflows/windows-tests.yml)
[![Mac tests](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/actions/workflows/mac-tests.yml/badge.svg?branch=main)](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/actions/workflows/mac-tests.yml)

**See your Codex and Antigravity CLI accounts in one place.** Compare remaining usage and reset times, then switch profiles from the desktop app or Chrome. Both editions use the same local Rust engine.

**Save your work first.** Switching a running Codex Desktop closes and reopens it. Active tasks can stop. Refreshing usage leaves Codex open.

![Account Switcher displaying fictional profiles, local reset times and usage limits](docs/windows-dashboard.png)

## Downloads

| Platform | Desktop | Chrome | Checksums |
| --- | --- | --- | --- |
| Windows x64 | [Standalone app](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.1/Codex-and-Antigravity-Account-Switcher-Desktop-Windows-x64.zip) | [Extension and Rust connector](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.1/Codex-and-Antigravity-Account-Switcher-Chrome-Windows-x64.zip) | [SHA-256](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.1/SHA256SUMS.txt) |
| macOS 14+, Apple silicon and Intel | [Desktop preview](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.1/Codex-and-Antigravity-Account-Switcher-Desktop-macOS-universal.zip) | [Chrome preview](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.1/Codex-and-Antigravity-Account-Switcher-Chrome-macOS-universal.zip) | [SHA-256](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.1/SHA256SUMS-macOS.txt) |

The Windows builds are unsigned. The Mac previews are ad hoc signed and lack Apple notarization. Check the hashes and use software you trust. Keep your OS security protections enabled. The Chrome extension is currently distributed unpacked through GitHub. [Release notes](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/tag/v0.4.1) · [Build from source](docs/RELEASE.md) · [Privacy](store/PRIVACY.md)

## What’s new in 0.4.1

- **Watch usage arrive account by account.** Up to five independent checks can run at once. The active and pinned accounts get priority. One slow profile no longer hides the results from the others. Failed checks leave the last reading visible with an error.
- **Speed up repeat checks.** In Settings, turn on **Faster repeat refreshes** to keep up to five local Codex processes ready for 60 seconds. Each click fetches fresh results. The option starts off and pauses with PIN protection, live subscription checks or automatic resets.
- **Keep the last reading if a Windows save is blocked.** The app retries a busy file briefly and preserves the old copy if it still cannot write.
- **See the reset directly on each card.** Compare five-hour countdowns, weekly and 30-day reset dates, credits and banked resets where the provider reports them. Optional live subscription checks show supported plan, renewal and payment information separately from the sign-in snapshot.
- **Recognize your workspace.** Choose Summit, Tide, Dune, Grove, Aurora or a local photo for each profile. On Windows set wallpaper opacity from 0% to 50%. At 0% the overlay disappears and the photo stays saved. Matching Codex colors are independent.
- **Use the tray or menu bar.** Pick the allowance the percentage should represent, set a low-usage threshold and opt into launch at login. Windows also offers a floating widget, a tray-only mode and a brief pointer highlight after a manual switch.
- **Know when a release is available.** Desktop can check the project’s GitHub Releases page on request or hourly with permission. Installation remains manual.

[First launch](docs/windows-first-run.png) · [Dark mode](docs/windows-dark.png) · [Compact view](docs/windows-narrow.png) · [Side panel](docs/Narrow.png) · [Wallpaper editor](docs/Personalize.png) · [Usage](docs/Usage.png)

## Keeping accounts organized

- Save up to 64 profiles. Search by name, address or note. Pin favorites, assign shortcuts, organize folders and reorder accounts within each provider. Switch back to the previous profile.
- Review usage history, separate allowance averages, the reset calendar and a suggested account. Check freshness before relying on a recommendation.
- Choose a confirmation delay, verify the selected login or open a saved project on Windows. The red forced-exit checkbox starts unchecked on every confirmation. Automatic switching uses graceful close only.
- Monitoring starts off in new stores. One-click switching, automatic switching at zero allowance and spending expiring reset credits each require an opt-in. Automatic actions can interrupt work or spend a reset without another prompt.
- Use local saved-login protection, a PIN, idle lock, optional Windows Hello, privacy mode and a password-encrypted backup. Read the [feature and compatibility guide](docs/FEATURES.md) before enabling automation.

## Get started

Use one manager at a time. For Codex, use a supported file-backed ChatGPT sign-in with the installed Codex CLI or a compatible Desktop bundle. For Antigravity, install its CLI. The demo works with fictional profiles.

### Standalone Windows app

1. Extract the entire desktop ZIP to a permanent folder. Keep `WebView2Loader.dll` next to `Account-Switch-Desktop.exe`.
2. Open **Account-Switch-Desktop.exe** from File Explorer. The app uses the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). You do not need Chrome, Rust or administrator access.
3. Choose **Try the demo** or **Add account**. Leave the app open or enable its tray mode for wallpaper, reminders and monitoring.

### Chrome on Windows

1. Extract the Chrome ZIP. Open `chrome://extensions` in Chrome 120 or later, turn on **Developer mode**, select **Load unpacked** and choose the **extension** subfolder containing `manifest.json`.
2. Open **Account-Switch-Setup.exe** once, or click **Connect Codex** to request the [same setup file](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.1/Account-Switch-Setup.exe) from GitHub. Verify the file and approve installation yourself. Chrome cannot install the native connector silently.
3. Pin **Codex and Antigravity Account Switcher** in Chrome. Choose **Check connection** if prompted. The unpacked extension ID is `jkdfnpbkfdcmohlndmmjalfaoablnfbn`. Keep the extension folder in place.

### macOS preview

Read the [Mac setup and compatibility guide](docs/MACOS.md) before using either Mac archive. The desktop app uses AppKit and WebKit. The Chrome archive includes the matching setup app. The Codex picture overlay and floating widget require Windows.

### Your first switch

1. Choose **Add account → Codex → Save current login** for your current account, then **Sign in with browser** for another account. Complete any verification the provider requests.
2. Refresh usage and check the account and workspace names. Choose the picture button to set each account's wallpaper, opacity and colors.
3. **Save work and finish running tasks. Switching a running Codex Desktop closes and restarts it.** Use the switch arrow and confirm. Leave forced exit unchecked unless you accept the risk of losing unsaved work.
4. Check the new identity in Codex. If a restart fails, the new login can already be active. Reopen Codex and verify it before trying again.

### If a switch stops

| Message | What to do |
| --- | --- |
| The connector is running under Desktop | Close Account Switcher and open **Account-Switch-Desktop.exe** directly from File Explorer. Launching it from inside Codex can put the switcher in the group of processes it needs to close. |
| Current Codex login does not match this saved account | Check which account and workspace are actually open in Codex. If you recognize them, choose **Add account → Codex → Save current login**. This updates the matching saved profile. Check the active account again before switching. |
| Codex is still running | Finish active work and quit Codex from its tray menu. Retry the switch and reopen Codex if needed. Forced exit can discard unsaved work. |

## How fast is it?

In a Windows test with five simulated profiles and encrypted storage, the first batch took **0.60 s**. With **Faster repeat refreshes** enabled, a repeat took **0.56 s**. The original took **0.62 s** initially and **0.54 s** on repeat. These are medians from nine rounds. A real refresh of five accounts on the earlier 0.4.0 build took **2.55 s** from reader startup to saving the results. Network and provider latency vary. [Measurements and reproduction steps](docs/BENCHMARKS.md)

## How it works

The Windows desktop app uses a Rust Win32 window, WebView2 and bundled HTML, CSS and JavaScript. The Mac preview wraps the dashboard in AppKit and WebKit. The browser edition uses a Manifest V3 extension with a Rust native messaging connector. Neither edition needs a local HTTP server. The same Rust code handles profile storage, identity checks, usage queries, file replacement and the Codex restart.

On Windows the picture inside Codex is a separate click-through overlay. Account Switcher does not patch the Codex executable. Quitting the manager removes the overlay. Optional matching colors can remain in Codex settings. Switch to an account with color matching disabled to restore the previous entries.

## Updates, backups and removal

Earlier versions were named **Account Switch**. The storage directories, extension ID, native host and Windows executable names are unchanged so an upgrade finds the same local profiles.

- **Upgrading from an older build** — Check your protection settings first. Existing stores keep their previous settings. If you use backups, export one before upgrading and keep the passphrase safe. Close the desktop app or disable the old extension before updating. Extract the new app to a new folder, or install the new connector and load the matching extension. Avoid running older builds against upgraded data.
- **Storage** — The Windows editions share `%LOCALAPPDATA%\Account Switch\data`. The Mac editions share `~/Library/Application Support/Account Switch/data`. The manager protects saved login copies separately from the provider's active login. Metadata, history and photos remain accessible to your operating-system user. A PIN locks the manager. Use a separate OS account on a shared computer.
- **Backups** — An export replaces `backups\Account-Switch.asbackup` in the data folder. Restore into an empty manager and register the current login again afterward. Keep backups and diagnostic reports private.
- **Removal** — To clear the manager first, choose **Settings → Security & backups → Erase local profiles**. Your active provider login and exported backup remain. Close and remove the desktop folder, or remove the Chrome extension and run `.\Account-Switch-Setup.exe --uninstall`. Removing an edition by itself preserves the data folder.

[Privacy and retention](store/PRIVACY.md) · [Verification](docs/TESTING.md) · [Architecture and features](docs/FEATURES.md) · [Build and release](docs/RELEASE.md) · [Report a problem](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/issues)

Please use fictional data in public issues. Never post login files, personal screenshots, PINs, backups or tokens.

## Credits

Derived from the MIT-licensed [Codex Account Switcher at revision 129fc96](https://github.com/liuzhao1225/codex-account-switcher/tree/129fc96f546a2d85af5e940a6bef1b68616e365e) by liuzhao1225. See [LICENSE](LICENSE). The packages include dependency notices and the DM Sans license. This independent project is unaffiliated with OpenAI, Google and the upstream author.
