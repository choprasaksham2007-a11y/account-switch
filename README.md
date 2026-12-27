# Account Switch

[![Windows tests](https://github.com/choprasaksham2007-a11y/account-switch/actions/workflows/windows-tests.yml/badge.svg?branch=main)](https://github.com/choprasaksham2007-a11y/account-switch/actions/workflows/windows-tests.yml)

**Switch Codex accounts on Windows, see when your limits reset and recognize each workspace by its wallpaper.** Choose the standalone Windows app or the Chrome extension. Both editions run the same local Rust engine.

| [Windows desktop](https://github.com/choprasaksham2007-a11y/account-switch/releases/download/v0.3.0/Account-Switch-Desktop-Windows-x64.zip) | [Chrome extension + Windows connector](https://github.com/choprasaksham2007-a11y/account-switch/releases/download/v0.3.0/Account-Switch-Chrome-Windows-x64.zip) |
| --- | --- |
| A dedicated Windows app. Extract it and open `Account-Switch-Desktop.exe`. No Chrome extension or setup required. | Manage profiles from the toolbar, side panel or full dashboard. Includes the one-time Rust connector setup. |
| [First launch](docs/windows-first-run.png) · [Dark mode](docs/windows-dark.png) · [Compact view](docs/windows-narrow.png) | [Side panel](docs/Narrow.png) · [Wallpaper editor](docs/Personalize.png) · [Usage](docs/Usage.png) |

[Release 0.3.0](https://github.com/choprasaksham2007-a11y/account-switch/releases/tag/v0.3.0) · [SHA-256 checksums](https://github.com/choprasaksham2007-a11y/account-switch/releases/download/v0.3.0/SHA256SUMS.txt) · [Privacy](store/PRIVACY.md) · [Build from source](docs/RELEASE.md)

**Windows x64. The Account Switch executables are unsigned.** Only run software you trust. You can try the built-in demo with fictional profiles before saving any logins.

![Account Switch for Windows showing fictional profiles, remaining usage and upcoming resets](docs/windows-dashboard.png)

## What you can do

- **Switch and switch back.** Save up to 64 profiles, see the active workspace, pin favorites, add labels and notes, group accounts in folders and search across them. A single red checkbox lets you allow forced exit for one switch. It starts unchecked.
- **See your next reset at a glance.** Each account shows the local reset time and a live countdown for the five-hour window. Weekly and 30-day limits, credits, plan details and dates appear when supplied by the provider.
- **Give each profile its own look.** Pick Summit, Tide, Dune, Grove or Aurora, or choose a local photo. Set an avatar, accent color and wallpaper opacity from 1% to 50% per account. The optional Windows overlay stays over the visible part of Codex while other apps overlap it. Matching Codex colors are a separate option.
- **Plan your next session.** Compare remaining allowances, review usage history and the reset calendar, inspect the local activity log and see a recommended profile. Smart Switch considers the lowest remaining allowance. A recommendation can be stale until you refresh.
- **Choose what happens after a switch.** Verify the new identity and usage, open Codex if closed, reopen a selected folder or add a ten-second cancellation window in the dashboard. The tray and floating usage widget are optional.
- **Control background activity.** New Windows profiles start with monitoring off. One-click switching, automatic switching on exhaustion and spending expiring banked resets are separate opt-ins. Automatic switches use graceful shutdown and can still interrupt work.
- **Protect saved profiles.** New Windows stores encrypt saved login copies with per-user Windows DPAPI. Choose a PIN, idle lock, Windows Hello where available, privacy mode, password-protected backup or restore into an empty manager. Upgrades preserve existing choices.
- **Use your language and layout.** English, Hindi, Spanish, Italian and Chinese are included, with light and dark themes. Chrome adds keyboard shortcuts, a quota badge and optional notifications.

Experimental Antigravity CLI profile management is included. Its login, quota and switching paths have been tested with fictional fixtures only. [See the full feature map and limitations](docs/FEATURES.md).

## Get started

Use accounts you are authorized to manage. Install Codex Desktop and make sure its CLI is available. Quit any other account manager first. The two editions share the same Windows user data, so keep one manager running at a time.

### Option 1 · Standalone Windows app

1. [Download the desktop ZIP](https://github.com/choprasaksham2007-a11y/account-switch/releases/download/v0.3.0/Account-Switch-Desktop-Windows-x64.zip) and extract everything to a folder you control.
2. Open **Account-Switch-Desktop.exe**. Keep `WebView2Loader.dll` beside it. The app uses the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) to display its bundled interface.
3. Choose **Try the demo** or **Add account**. Leave the app running or minimized to keep the overlay, tray, widget and optional background checks active.

### Option 2 · Chrome extension

1. [Download the Chrome ZIP](https://github.com/choprasaksham2007-a11y/account-switch/releases/download/v0.3.0/Account-Switch-Chrome-Windows-x64.zip) and extract it to a permanent folder.
2. In Chrome 120 or later, open `chrome://extensions`, turn on **Developer mode**, click **Load unpacked** and select the **extension** subfolder containing `manifest.json`. This GitHub build is distributed unpacked. It has no Chrome Web Store listing.
3. Run **Account-Switch-Setup.exe** from the extracted folder once. Alternatively, **Connect Codex** requests the [same setup file](https://github.com/choprasaksham2007-a11y/account-switch/releases/download/v0.3.0/Account-Switch-Setup.exe) from GitHub. Check the release checksum and confirm the Windows prompt yourself. The expected extension ID is `jkdfnpbkfdcmohlndmmjalfaoablnfbn`.
4. Pin **Account Switch** in Chrome and reopen it. Choose **Check connection** if prompted. The connector runs under your Windows user. No Rust installation or administrator access is required.

### Your first switch

1. Choose **Add account → Codex → Save current login** for your current account, then **Sign in with browser** for another account. Complete any verification the provider requests.
2. Refresh usage and check the account and workspace names. Choose the picture button to set each account's wallpaper, opacity and colors.
3. **Save work and finish running tasks. Switching a running Codex Desktop closes and restarts it.** Use the switch arrow and confirm. Leave forced exit unchecked unless you accept the risk of losing unsaved work.
4. Check the new identity in Codex. If a restart fails, the new login can already be active. Reopen Codex and verify it before trying again.

### If a switch stops

| Message | What to do |
| --- | --- |
| The connector is running under Desktop | Close Account Switch and open **Account-Switch-Desktop.exe** directly from File Explorer. Launching it from inside Codex can put the switcher in the group of processes it needs to close. |
| Current Codex login does not match this saved account | Check which account and workspace are actually open in Codex. If you recognize them, choose **Add account → Codex → Save current login**. This updates the matching saved profile. Check the active account again before switching. |
| Codex is still running | Finish active work and quit Codex from its tray menu. Retry the switch and reopen Codex if needed. Forced exit can discard unsaved work. |

## How fast is it?

On one Windows x64 laptop, the original PowerShell discovery command took a median **845 ms**. The Rust check took **28 ms** across nine alternating pairs. The local login-file change took **10.4 ms** in 31 trials with fictional profiles. Closing Codex, reopening it and verifying the login take additional time. We have no end-to-end speed comparison. [Measurements and reproduction steps](docs/BENCHMARKS.md)

## How it works

The standalone app uses a Rust Win32 window, WebView2 and bundled HTML, CSS and JavaScript. The browser edition uses a Manifest V3 extension with a Rust native messaging connector. Neither edition needs a local HTTP server. The same Rust code handles profile storage, identity checks, usage queries, file replacement and the Codex restart.

The picture inside Codex is a separate click-through overlay. Account Switch does not patch the Codex executable. Closing the manager removes the overlay. Optional matching colors can remain in Codex settings. Switch to an account with color matching disabled to restore the previous entries.

## Updates, backups and removal

- **Upgrading from an older build** — Check your protection settings first. Existing stores keep their previous settings. If you use backups, export one before upgrading and keep the passphrase safe. Close the desktop app or disable the old extension before updating. Extract the new app to a new folder, or install the new connector and load the matching extension. Avoid running older builds against upgraded data.
- **Storage** — Both editions use `%LOCALAPPDATA%\Account Switch\data`. The manager protects saved login copies separately from the provider's active login. Metadata, history and photos remain accessible to your Windows user. A PIN locks the manager. Use a separate Windows account on a shared computer.
- **Backups** — An export replaces `backups\Account-Switch.asbackup` in the data folder. Restore into an empty manager and register the current login again afterward. Keep backups and diagnostic reports private.
- **Removal** — To clear the manager first, choose **Settings → Security & backups → Erase local profiles**. Your active provider login and exported backup remain. Close and remove the desktop folder, or remove the Chrome extension and run `.\Account-Switch-Setup.exe --uninstall`. Removing an edition by itself preserves the data folder.

[Privacy and retention](store/PRIVACY.md) · [Verification](docs/TESTING.md) · [Architecture and features](docs/FEATURES.md) · [Build and release](docs/RELEASE.md) · [Report a problem](https://github.com/choprasaksham2007-a11y/account-switch/issues)

Please use fictional data in public issues. Never post login files, personal screenshots, PINs, backups or tokens.

## Credits

Derived from the MIT-licensed [Codex Account Switcher at revision 129fc96](https://github.com/liuzhao1225/codex-account-switcher/tree/129fc96f546a2d85af5e940a6bef1b68616e365e) by liuzhao1225. See [LICENSE](LICENSE). The Windows packages include dependency notices and the DM Sans license. This independent project is unaffiliated with OpenAI, Google and the upstream author.
