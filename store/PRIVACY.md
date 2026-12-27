# Account Switch privacy policy

This draft covers the private 0.2.1 Chrome extension and Windows connector. The publisher must add a real support contact and identify any public installer host before publication.

Account Switch complies with the [Chrome Web Store User Data Policy](https://developer.chrome.com/docs/webstore/program-policies/policies), including its [Limited Use requirements](https://developer.chrome.com/docs/webstore/program-policies/limited-use). Account Switch uses data only to provide or improve its account management features. It does not use or transfer data for advertising, lending or credit assessments.

## What happens on the computer

Account Switch manages the Codex and Antigravity CLI sessions you choose to register. The extension communicates with a matching connector through Chrome native messaging. Setup registers it for the current Windows user. Installation alone leaves provider sign-ins unchanged.

The offline demo uses fictional data in memory. The separate Windows preview reads five bundled pictures and checks whether Codex is in front. It runs for at most one minute without an installation or saved login. An existing extension installation can continue its own regular background checks independently.

| Data | How it is used |
| --- | --- |
| Profile names, email, account and workspace references, plan and validity information | Identify accounts and restrict changes to the selected profile. |
| Provider login files with usable identity, access and refresh credentials | Keep a local copy, update it when the provider renews it, and activate a selected profile. The connector never sends provider login files or tokens to the extension. |
| Remaining percentages, credit amounts, model group names, reset dates and provider responses | Show available usage, estimate how long it may last and determine when to notify or carry out optional actions. Dates and percentages can become stale. |
| Generated profile IDs, activity entries, errors, timing, labels, notes, favorites, organization and preferences | Display and order profiles, switch back and provide local history. Hashed reset references and attempt times help avoid repeat reset requests. |
| Photos, colors and appearance settings | The extension resizes selected images locally. The connector stores the resulting JPEGs and supplies them to the extension and optional Windows overlay. Matching colors updates the light and dark Chrome-theme entries in Codex settings. A recovery journal keeps those entries. |
| Process identity, window class, foreground state, visibility, stacking order, client bounds, DPI, package location and supported configuration | Identify Codex, position the separate overlay, check compatibility, close and reopen Desktop when switching. The layer does not capture the screen or intercept typing or clicks. While the picture is active, the companion listens for changes in focus and checks the order of windows. This keeps the picture on visible parts of Codex when other applications overlap it. It does not log other window titles or activity. |
| Optional project folder | Open the selected folder after activation. Only its configured status is returned to Chrome. |
| App PIN, Windows Hello result and backup passphrase | Authenticate the manager and protect the exported backup. PIN and passphrase are sent through the local extension channel to Rust. The app stores a Windows-protected verifier. Windows performs Hello verification. The connector receives a verification result and has no biometric template. |

## Local storage and access

Chrome saves three yes/no choices for confirmed switches in the extension’s local storage. They control usage verification, starting a closed Codex on Windows and the dashboard cancellation delay. This entry contains no account details. The extension never saves forced-exit consent. You can turn these choices off in Settings. Removing the extension clears this local preference entry. The demo keeps changes in memory only.

The Windows store is `%LOCALAPPDATA%\Account Switch\data`. All Chrome profiles belonging to the same Windows user can share it. Keep it on a private local drive. Use only accounts and pictures you are authorized to manage.

Windows protection starts on for new stores in the paired Windows release and off in the private preview. Upgrades retain the previous setting. When protection is off, profile copies include readable credentials restricted by file permissions. With protection enabled, the connector uses per-user [Windows Data Protection](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata) for saved login copies. The provider's active sign-in remains at its normal location. Some provider operations need temporary readable files. The connector restricts and removes those working folders, including interrupted staging folders during the next unlocked write transaction. Metadata, photos, configuration and usage history remain readable to software running as your Windows user.

The PIN restricts operations through this manager. It cannot protect the operating-system session or block other software acting as you. The manager can lock after a configured interval since its last interactive action. Scheduled polling does not extend it. Locking hides profiles, stops automatic checks and dismisses the companion. Privacy mode hides identifying details and the wallpaper. It leaves accounts available. A badge, widget or Windows notification may reveal usage to someone looking at your screen. System notification history and screenshots can outlive an app session.

The Codex home folder and Antigravity CLI credential location or OS keyring remain separate from Account Switch. Providers can maintain their own data. Keep personal details and secrets out of account notes.

## Network activity and choices

- Provider logins, status queries, refreshes and reset actions use the installed provider software and normal provider services. Browser sign-in may require verification. Check usage polling in Settings. New Windows store installations start with polling off. The private preview starts with it on. Upgrades preserve existing choices. When enabled, the normal interval is five minutes while Chrome is running, subject to scheduling. The optional expiring-reset feature can check more often and can consume banked resets during manual or scheduled refresh.
- Switching can restart Desktop and interrupt tasks. One-click switching, automatic switching on exhaustion and automatic reset use start disabled. A project folder can be passed to the installed Codex app when you enable that feature.
- The private download helper uses a temporary loopback endpoint on this device. A public build can open a fixed publisher URL. A paired signed distribution can optionally request access to that download host, Chrome downloads and a local checksum record. Verified downloads require permission. The server receives normal connection details such as IP address and browser headers. The updater sends no profile data, requests the installer without credentials and checks its bytes against the packaged digest. Windows installation still requires your approval.
- Account Switch has no publisher account database, analytics, remote error reporting or advertising integrations. It does not sell data, read web pages, cookies or browser history, or upload your login files or photos to the publisher. You can download a local diagnostic report. Inspect it before you choose to share it.

## Retention and deletion

- Saved profiles, photos, settings and cached usage persist until you update or remove them. Local history retains up to 100 activity entries, 3,100 usage samples and 300 switch records. Samples and switches older than 90 days are filtered from views and pruned on history writes. Reset records can remain until a new attempt or profile deletion.
- Remove a saved login by switching away, opening its details and confirming removal. To clear the manager, use **Settings → Security & backups → Erase local profiles**. Your active provider login, exported backup and any reports you saved remain. File deletion is ordinary filesystem removal.
- The encrypted backup at `%LOCALAPPDATA%\Account Switch\data\backups\Account-Switch.asbackup` contains sensitive login copies, preferences, attachments and account metadata. A successful export replaces the previous backup. Keep its separate passphrase private. Remove this file and any other copies separately to discard the backup.
- To undo managed colors, switch to a profile with matching disabled before disconnecting. Removing the extension or unregistering the connector preserves data. Run the original installer with `--uninstall` to unregister. If deliberately deleting all retained files, remove only the Account Switch data directory after disconnecting. Use provider sign-out or account management to revoke provider sessions.

## Contact

For this private preview, contact the person who supplied your copy. Do not send account files, passwords, backup passphrases, PINs, tokens or personal screenshots.
