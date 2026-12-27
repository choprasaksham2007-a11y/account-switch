# Account Switch privacy policy

This notice covers Account Switch 0.4.0 for Windows and the macOS preview, including the desktop app, unpacked Chrome extension and Rust connector. [GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) hosts the public source and downloads.

The extension is designed to follow the [Chrome Web Store User Data Policy](https://developer.chrome.com/docs/webstore/program-policies/policies), including its [Limited Use requirements](https://developer.chrome.com/docs/webstore/program-policies/limited-use). Account Switch uses data only to provide or improve its account management features. It does not use or transfer data for advertising, lending or credit assessments.

## What happens on the computer

Account Switch manages the Codex and Antigravity CLI sessions you choose to register. The Windows desktop app uses an embedded Microsoft WebView2 interface and an in-process Rust worker. The Mac desktop app uses AppKit and WebKit with a bundled Rust worker on private pipes. Its program assets are bundled locally. It does not launch a local web server. The extension communicates with a matching connector through Chrome native messaging. Setup registers it for the current operating-system user. Installation alone leaves provider sign-ins unchanged.

The offline demo uses fictional data in memory. Another window, the installed extension or the running desktop app can continue its own scheduled checks independently.

| Data | How it is used |
| --- | --- |
| Profile names, email, account and workspace references, plan and validity information | Identify accounts and restrict changes to the selected profile. |
| Provider login files with usable identity, access and refresh credentials | Keep a local copy, update it when the provider renews it, and activate a selected profile. The connector never sends provider login files or tokens to the extension. |
| Remaining percentages, credit amounts, model group names, reset dates and provider responses | Show available usage, estimate how long it may last and determine when to notify or carry out optional actions. Dates and percentages can become stale. |
| Generated profile IDs, activity entries, errors, timing, labels, notes, favorites, organization and preferences | Display and order profiles, switch back and provide local history. Hashed reset references and attempt times help avoid repeat reset requests. |
| Photos, colors and appearance settings | The selected interface resizes images locally. Rust stores the resulting JPEGs and supplies them to that interface and optional Windows overlay. Matching colors updates the light and dark Chrome-theme entries in Codex settings. A recovery journal keeps those entries. |
| Process identity, window class, foreground state, visibility, stacking order, client bounds, DPI, package location and supported configuration | Identify Codex, position the separate overlay, check compatibility, close and reopen Desktop when switching. The layer does not capture the screen or intercept typing or clicks. While the picture is active, the companion listens for changes in focus and checks the order of windows. This keeps the picture on visible parts of Codex when other applications overlap it. It does not log other window titles or activity. |
| Optional project folder | Open the selected folder after activation. Only its configured status is returned to Chrome. |
| App PIN, Windows Hello result and backup passphrase | Authenticate the manager and protect the exported backup. PIN and passphrase are sent through the local browser or WebView2 channel to Rust. The app stores a protected PIN verifier. Windows performs Hello verification. The connector receives a verification result and has no biometric template. |

## Local storage and access

Each edition saves three yes/no choices for confirmed switches in its own local browser storage. They control usage verification, starting a closed Codex on Windows and the dashboard cancellation delay. This entry contains no account details. Neither edition saves forced-exit consent. You can turn these choices off in Settings. Removing the extension clears its local preference entry. Desktop webview preferences are held under `%LOCALAPPDATA%\Account Switch\desktop-view`. WebView2 may also store standard local runtime data there. The demo keeps changes in memory only.

The data folder is `%LOCALAPPDATA%\Account Switch\data` on Windows and `~/Library/Application Support/Account Switch/data` on macOS. The desktop app and Chrome profiles belonging to the same operating-system user share it. Keep it on a private local drive. Use only accounts and pictures you are authorized to manage.

New stores start with protection on. Mac builds protect saved copies with a local key in the macOS login Keychain. Upgrades retain the previous setting. When protection is off, profile copies include readable credentials restricted by file permissions. With protection enabled, the connector uses per-user [Windows Data Protection](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata) for saved login copies. The provider's active sign-in remains at its normal location. Some provider operations need temporary readable files. The connector restricts and removes those working folders, including interrupted staging folders during the next unlocked write transaction. Metadata, photos, configuration and usage history remain readable to software running as your operating-system user.

The PIN restricts operations through this manager. It cannot protect the operating-system session or block other software acting as you. The manager can lock after a configured interval since its last interactive action. Scheduled polling does not extend it. Locking hides profiles, stops automatic checks and hides the wallpaper and widget. The tray or menu bar can still offer an option to reopen the manager. Privacy mode hides identifying details and the wallpaper. It leaves accounts available. A badge, widget or Windows notification may reveal usage to someone looking at your screen. System notification history and screenshots can outlive an app session.

The Codex home folder and Antigravity CLI credential location or OS keyring remain separate from Account Switch. Providers can maintain their own data. Keep personal details and secrets out of account notes.

## Network activity and choices

- Provider logins, status queries, refreshes and reset actions use the installed provider software and normal provider services. Browser sign-in may require verification. Check usage polling in Settings. New stores start with polling off. Upgrades preserve existing choices. When enabled, the normal interval is five minutes while the manager or Chrome is running, subject to scheduling. The optional expiring-reset feature can check more often and can consume banked resets during manual or scheduled refresh.
- A manual refresh can check up to five profiles concurrently. The active Codex CLI may stay ready for up to a minute for repeat checks when PIN protection and automatic resets are off. Every refresh requests a fresh reading. Temporary decrypted copies for inactive profiles are removed after use.
- **Optional live billing** sends the selected workspace ID and an authorization header to the fixed ChatGPT subscription service at `chatgpt.com` using the native Rust app. A full refresh can check each saved Codex account. The app caches recognized plan, validity, renewal and payment fields, dates and a status code. It does not return the authorization header to Chrome. A rejected inactive login can receive one renewal attempt through the official CLI. This feature starts off. Turning it off clears the live billing cache. The plan snapshot from sign-in can remain.
- **Desktop update checks** request the latest public release from `api.github.com` when you choose to check or opt into hourly checks. The request sends no provider account information. GitHub receives standard network information. Downloads and installation are manual.
- **Desktop conveniences** can register Account Switch to start when you sign in. On Windows, the optional pointer indicator reads the cursor position for about a second and draws a temporary ring. It does not move the mouse or store the location.
- Switching can restart Desktop and interrupt tasks. One-click switching, automatic switching on exhaustion and automatic reset use start disabled. A project folder can be passed to the installed Codex app when you enable that feature.
- The GitHub edition of Connect Codex opens a fixed HTTPS download on GitHub for the connector. GitHub and its file delivery infrastructure can receive normal request details such as the IP address and browser headers. The link contains no profile information. The same setup is included in the Chrome ZIP. Updates and installation are manual. WebView2 and Windows can also contact Microsoft independently according to their own settings.
- Account Switch has no publisher account database, analytics, remote error reporting or advertising integrations. It does not sell data, read web pages, cookies or browser history, or upload your login files or photos to the publisher. You can download a local diagnostic report. Inspect it before you choose to share it.

## Retention and deletion

- Saved profiles, photos, settings and cached usage persist until you update or remove them. Local history retains up to 100 activity entries, 3,100 usage samples and 300 switch records. Samples and switches older than 90 days are filtered from views and pruned on history writes. Reset records can remain until a new attempt or profile deletion.
- Remove a saved login by switching away, opening its details and confirming removal. To clear the manager, use **Settings → Security & backups → Erase local profiles**. Your active provider login, exported backup and any reports you saved remain. File deletion is ordinary filesystem removal.
- The encrypted backup at `backups/Account-Switch.asbackup` inside the data folder contains sensitive login copies, preferences, attachments and account metadata. A successful export replaces the previous backup. Keep its separate passphrase private. Remove this file and any other copies separately to discard the backup.
- To undo managed colors, switch to a profile with matching disabled before disconnecting. Removing the extension or unregistering the connector preserves data. Run the original installer with `--uninstall` to unregister. To remove retained local app files, close both editions and delete the Account Switch data and desktop-view directories after saving any backup you intend to keep. Use provider sign-out or account management to revoke provider sessions.

## Contact

For this GitHub release, use [GitHub Issues](https://github.com/choprasaksham2007-a11y/codex-and-antigravity-account-switcher/issues) for general questions. The issues are public. Never include login files, passwords, backup passphrases, PINs, tokens or personal screenshots.
