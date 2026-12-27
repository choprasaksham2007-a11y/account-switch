# Codex and Antigravity Account Switcher

See which profile is active, how much usage you have left and when it resets. Switch between your own accounts from one desktop app.

## [Download Desktop for Windows x64 (.exe)](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.3/Account-Switch-Desktop-Setup.exe)

Open **Account-Switch-Desktop-Setup.exe**, click **Install**, then **Finish**. Find **Codex and Antigravity Account Switcher Desktop** in the Start menu.

**One download.** The installer includes the compiled Rust app. You do not need Chrome, the browser connector or a Rust installation. The Windows build is unsigned. [Verify the installer checksum](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.3/SHA256SUMS-Desktop-Setup.txt) before running it.

[Portable Windows ZIP](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.3/Codex-and-Antigravity-Account-Switcher-Desktop-Windows-x64.zip) · [macOS and optional Chrome edition](#downloads) · [Offline demo](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.3/Account-Switch-Demo.html) · [Privacy](store/PRIVACY.md)

![Account dashboard with five-hour and weekly allowances, local reset countdowns and a personalized active profile](docs/windows-dashboard.png)

**Refreshing usage keeps Codex open. Switching a running Codex Desktop closes and reopens it.** Finish any active tasks and save your work first.

## Downloads

Choose **Desktop** for the standalone app. Only the optional **Chrome** edition needs the local connector.

| Platform | Desktop | Optional Chrome edition | Checksums |
| --- | --- | --- | --- |
| Windows x64 | **[Installer](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.3/Account-Switch-Desktop-Setup.exe)** · [Portable ZIP](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.3/Codex-and-Antigravity-Account-Switcher-Desktop-Windows-x64.zip) | [Extension and Rust connector](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.3/Codex-and-Antigravity-Account-Switcher-Chrome-Windows-x64.zip) | [Installer](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.3/SHA256SUMS-Desktop-Setup.txt) · [Other files](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.3/SHA256SUMS.txt) |
| macOS 14+, Apple silicon and Intel | [Desktop preview](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.3/Codex-and-Antigravity-Account-Switcher-Desktop-macOS-universal.zip) | [Chrome preview](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.3/Codex-and-Antigravity-Account-Switcher-Chrome-macOS-universal.zip) | [SHA-256](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.3/SHA256SUMS-macOS.txt) |

The Windows builds are unsigned. The Mac previews are ad hoc signed and lack Apple notarization. Check the hashes and use software you trust. Keep your OS security protections enabled. The Chrome extension is currently distributed unpacked through GitHub. [Release notes](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/tag/v0.4.3) · [Build from source](docs/RELEASE.md) · [Privacy](store/PRIVACY.md)

Want to look around first? Open the [offline demo](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.3/Account-Switch-Demo.html) in a browser, choose **Personal**, then **Switch back**. It uses fictional profiles and needs no login or installation.

## What’s new in 0.4.3

- **Install Desktop in one step.** The Windows installer adds a Start menu shortcut and an uninstaller for your Windows user. The portable ZIP is still available.

- **Get a faster first reading.** Open **Settings → Automation → Faster repeat refreshes**. If you already enabled this in an earlier version, select **Speed up the first refresh** to review the new option. Your existing setting keeps using the installed CLI until you opt in.
- **Check five profiles at once.** Each manual refresh requests new data. For eligible accounts, the Rust app checks usage directly with ChatGPT and matches the workspace, user ID and email before saving a result. Incompatible responses go to the CLI. If the identity conflicts, the app stops that read and displays an error.
- **Keep other windows clear on Windows.** The overlay checks its position when you leave Codex and before it reappears behind another app.
- **Try both directions of a switch in the offline demo.** The HTML file contains the interface and sample data, and its checksum is included with the Windows downloads.

## What you can do

- **Read reset times on the account cards.** See five-hour, weekly and 30-day allowances where available, plus balances and banked resets. Watch results appear as each profile responds.
- **Tell profiles apart.** Choose a picture and matching colors for each profile. Windows can show a click-through picture over Codex at 0–50% opacity. Set it to zero to hide the overlay and keep your photo.
- **Work from the tray, menu bar or Chrome side panel.** Select the allowance window for the percentage, get low-usage alerts and review your usage history. Windows also offers a floating widget and a pointer highlight after switching.

[First launch](docs/windows-first-run.png) · [Dark mode](docs/windows-dark.png) · [Compact view](docs/windows-narrow.png) · [Side panel](docs/Narrow.png) · [Wallpaper editor](docs/Personalize.png) · [Usage](docs/Usage.png)

### Keeping accounts organized

- Save up to 64 profiles. Search by name, address or note. Pin favorites, assign shortcuts, organize folders and reorder accounts within each provider. Switch back to the previous profile.
- Review usage history, separate allowance averages, the reset calendar and a suggested account. Check freshness before relying on a recommendation.
- Choose a confirmation delay, verify the selected login or open a saved project on Windows. The red forced-exit checkbox starts unchecked on every confirmation. Automatic switching uses graceful close only.
- Monitoring starts off in new stores. One-click switching, automatic switching at zero allowance and spending expiring reset credits each require an opt-in. Automatic actions can interrupt work or spend a reset without another prompt.
- Use local saved-login protection, a PIN, idle lock, optional Windows Hello, privacy mode and a password-encrypted backup. Read the [feature and compatibility guide](docs/FEATURES.md) before enabling automation.

## Get started

Use one manager at a time. For Codex, use a supported file-backed ChatGPT sign-in with the installed Codex CLI or a compatible Desktop bundle. For Antigravity, install its CLI. The demo works with fictional profiles.

### Standalone Windows app

1. Quit any earlier copy of Account Switcher, including the tray app. [Download the Desktop installer](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.3/Account-Switch-Desktop-Setup.exe) and check its [SHA-256](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.3/SHA256SUMS-Desktop-Setup.txt).
2. Open **Account-Switch-Desktop-Setup.exe** and choose **Install**. Leave **Open Account Switcher** selected and click **Finish**. Setup installs for your Windows user without requesting administrator access.
3. Select **Try the demo** or **Add account**. Leave the app open or enable tray mode for wallpaper, reminders and monitoring.

The app uses the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). If Setup reports that it is missing, install the Evergreen Runtime from Microsoft and run Setup again.

**Prefer a portable app?** Extract the [Desktop ZIP](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.3/Codex-and-Antigravity-Account-Switcher-Desktop-Windows-x64.zip) to a permanent folder and open **Account-Switch-Desktop.exe**. Keep `WebView2Loader.dll` beside it.

### Chrome on Windows

Skip this section if you installed Desktop. **Account-Switch-Setup.exe** is the Chrome connector only.

1. Extract the Chrome ZIP. Open `chrome://extensions` in Chrome 120 or later, turn on **Developer mode**, select **Load unpacked** and choose the **extension** subfolder containing `manifest.json`.
2. Open **Account-Switch-Setup.exe** once, or click **Connect Codex** to request the [same setup file](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/releases/download/v0.4.3/Account-Switch-Setup.exe) from GitHub. Verify the file and approve installation yourself. Chrome cannot install the native connector silently.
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

## How fast is a usage refresh?

On one Windows laptop, a 0.4.3 test build with faster checks enabled returned **50 fresh readings out of 50** across five Codex profiles. The median first refresh took **1.09 s** and the median repeat took **0.77 s**. The original 0.2.7 engine returned four readings per attempt because the fifth profile used a 30-day allowance. Network timing varies. These measurements cover quota checks only. [See all ten trials and the test method](docs/BENCHMARKS.md)

## How it works

The Windows desktop app uses a Rust Win32 window, WebView2 and bundled HTML, CSS and JavaScript. The Mac preview wraps the dashboard in AppKit and WebKit. The browser edition uses a Manifest V3 extension with a Rust native messaging connector. Neither edition needs a local HTTP server. The same Rust code handles profile storage, identity checks, usage queries, file replacement and the Codex restart.

On Windows the picture inside Codex is a separate click-through overlay. Account Switcher does not patch the Codex executable. Quitting the manager removes the overlay. Optional matching colors can remain in Codex settings. Switch to an account with color matching disabled to restore the previous entries.

## Updates, backups and removal

Earlier versions were named **Account Switch**. The storage directories, extension ID, native host and Windows executable names are unchanged so an upgrade finds the same local profiles.

- **Upgrading from an older build** — Check your protection settings first. Existing stores keep their previous settings. If you use backups, export one before upgrading and keep the passphrase safe. Close the desktop app or disable the old extension before updating. Run the new Desktop installer, extract the portable app to a fresh folder, or update the Chrome connector and its matching extension. When switching from a portable copy, turn off launch at login in the old copy first and enable it in the new one if needed. Avoid running older builds against upgraded data.
- **Storage** — The Windows editions share `%LOCALAPPDATA%\Account Switch\data`. The Mac editions share `~/Library/Application Support/Account Switch/data`. The manager protects saved login copies separately from the provider's active login. Metadata, history and photos remain accessible to your operating-system user. A PIN locks the manager. Use a separate OS account on a shared computer.
- **Backups** — An export replaces `backups\Account-Switch.asbackup` in the data folder. Restore into an empty manager and register the current login again afterward. Keep backups and diagnostic reports private.
- **Removal** — To clear the manager first, choose **Settings → Security & backups → Erase local profiles**. Your active provider login and exported backup remain. Quit the app, then open **Windows Settings → Apps → Installed apps** and uninstall **Codex and Antigravity Account Switcher Desktop**. For a portable copy, remove the extracted folder. For Chrome, remove the extension and run `.\Account-Switch-Setup.exe --uninstall`. Removing an edition by itself preserves the data folder.

[Privacy and retention](store/PRIVACY.md) · [Verification](docs/TESTING.md) · [Architecture and features](docs/FEATURES.md) · [Build and release](docs/RELEASE.md) · [Report a problem](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/issues)

Please use fictional data in public issues. Never post login files, personal screenshots, PINs, backups or tokens.

## Help improve the project

[![Windows tests](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/actions/workflows/windows-tests.yml/badge.svg?branch=main)](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/actions/workflows/windows-tests.yml)
[![Mac tests](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/actions/workflows/mac-tests.yml/badge.svg?branch=main)](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/actions/workflows/mac-tests.yml)

If the switcher saves you time, a GitHub star helps others find it. For a useful [bug report](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/issues/new?template=bug_report.md), include your platform, edition, version, steps and expected result. The [test guide](docs/TESTING.md) explains how to work with fictional profiles.

## Credits

Derived from the MIT-licensed [Codex Account Switcher at revision 129fc96](https://github.com/liuzhao1225/codex-account-switcher/tree/129fc96f546a2d85af5e940a6bef1b68616e365e) by liuzhao1225. See [LICENSE](LICENSE). The packages include dependency notices and the DM Sans license. This independent project is unaffiliated with OpenAI, Google and the upstream author.
