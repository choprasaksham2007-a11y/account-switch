# Account Switch

**0.2.1 · Windows x64 private preview**

Use a Chrome popup, side panel or dashboard to manage Codex and Antigravity CLI profiles you are authorized to use. The Rust connector handles provider logins and local operations. **Switching a running Codex Desktop restarts it. Save work and finish tasks first.** Changing an account’s picture alone does not restart Codex.

![Account Switch with fictional profiles](docs/Dashboard.png)

## What changed in 0.2.1

The account list shows the five-hour reset in local time with a live countdown. Weekly and 30-day limits include the reset date and time when supplied by the provider. A missing reset stays blank or displays a dash. When a reset is due, refresh usage to check the new allowance.

Open a profile’s picture button to choose its own wallpaper and opacity. On Windows the installed wallpaper stays on the visible part of Codex while you work in another app. A window covering Codex stays in front of its picture. Update both the extension and connector for this change.

## Try the wallpapers first

- Open **Account-Switch-Demo.html** in your browser for a fully offline demo. Select **Personalize** on the mountain card, try a different scene, edit the name, then save. Switch to **Personal** and back to see the saved picture. Reload the file to start over. All demo data is fictional.
- For a temporary preview on actual Codex, extract the complete **Account-Switch-Windows.zip**. Check that you trust the included unsigned setup. Open **Preview Codex wallpapers.cmd** and bring Codex to the front. The setup runs only its preview mode. Summit, Tide, Dune, Grove and Aurora appear at about 9% opacity for eight seconds each. Switching away hides the layer. It exits after the sequence or at one minute. It uses no login, changes no settings and performs no installation.

## Connect Chrome

1. Extract **Account-Switch-Windows.zip** to a permanent folder. In Chrome 120 or later, open `chrome://extensions`, enable Developer mode and select **Load unpacked**. Choose the extracted **extension** subfolder containing `manifest.json`. If using **Account-Switch-Chrome.zip** separately, select its extracted folder directly. The folder picker can hide files and show only `assets` and `icons`. Stay one level above those folders.
2. Check the SHA-256 of the included **Account-Switch-Setup.exe** against the trusted release checksum. This private build is unsigned. Open the setup file once and confirm that the Chrome extension ID is `jkdfnpbkfdcmohlndmmjalfaoablnfbn`. Setup registers the native connector for this Windows user. No administrator permission, server or Rust installation is needed.
3. Pin **Account Switch** and reopen it. Use **Check connection** if needed. Quit any other account manager. For a new store, select **Add account → Codex → Save current login**. For additional accounts, choose **Sign in with browser** and complete any verification requested by the provider. **Move your accounts** walks through this process.
4. Refresh usage, review the account and workspace, and finish your current tasks. Choose the switch arrow and confirm. The single red **Allow forced exit if needed** option starts unchecked on every attempt. In **Settings**, choose whether to verify usage, launch a closed Codex on Windows or give yourself 10 seconds to cancel in the full dashboard. Chrome saves these three choices locally for confirmed switches. Keep the tab visible for the countdown. Closing or hiding it cancels a pending switch. **Verify live usage after switching** queries the new identity and usage. Leave forced closure unchecked unless you accept the risk of losing unsaved work.

**Upgrading from 0.2.0 or 0.1.x** uses the same local store and private Chrome ID. Keep only one copy enabled. Close Account Switch tabs, disable the old extension, run the new setup after its old host exits, then update the old unpacked folder with the matching extension files and reload it at `chrome://extensions`. Alternatively remove the old extension and load the new extracted folder. Previously registered profiles appear automatically. Older connectors may reject the new format after the first write. Keep a protected recovery copy or be ready to sign in again before upgrading. Never put login files in shared or cloud-synced folders.

## Give each Codex login a distinct appearance

![Editing a wallpaper and Codex colors](docs/Personalize.png)

1. Choose **Personalize** or the picture button next to an account. Its percentage shows the saved opacity when the overlay is enabled. Pick Summit, Tide, Dune, Grove or Aurora, or upload a JPEG, PNG or WebP up to 16 MB. Images are resized on this device. Choose an accent or use **Match image**.
2. Enable **Show image over Codex** for a click-through Windows layer. Opacity ranges from 1% to 50%. Start around 5–8% and increase only if text stays readable. At 50% the image may make text difficult to read. Use the eye button in Chrome to hide personal details and pause the wallpaper. It sits over the app content and can affect contrast. It follows the verified Codex window while the correct login is active, including in the background. It hides when you minimize Codex, lock Account Switch or turn on privacy mode. Keep Chrome running. The temporary preview still pauses when Codex loses focus.
3. Enable **Match Codex colors** to apply accent, background and text colors when switching to that profile or launching it from a closed state. Account Switch saves the previous theme entries in a local journal. Switch to a profile with matching off to restore them. Independent theme edits take priority.
4. Save. Repeat for each login. The image changes when the selected profile becomes active. You can disable the image and keep matching colors, or use only the image.

These are independent features. The image is a separate window. Colors use Codex settings and depend on the installed version. Account Switch leaves Codex application files untouched.

The extension bundles DM Sans locally under the [SIL Open Font License](extension/fonts/OFL.txt). The offline demo embeds the same font.

## Useful controls

| Goal | Where to start |
| --- | --- |
| Choose the next login | **Smart Switch** ranks profiles with fresh limits by their lowest remaining percentage. **Switch back** returns to the previous profile. |
| Compare usage | **Usage** shows day, week and month charts, separate averages per period, reset calendar, trend estimates and switch history. Allowances remain separate. |
| Work from Chrome | Open the side panel or dashboard. Use **Alt+Shift+S** for the popup and **Ctrl+Shift+8** for a recommendation where available. Assign the three favorite slots in Personalize and bind them at `chrome://extensions/shortcuts`. |
| Tidy the list | Search, assign a folder, add photos and notes, pin or reorder profiles. Try compact or dashboard layout, glass and blur. English, Italian, Simplified Chinese, Spanish and Hindi are available. |
| See usage outside Chrome | In Settings, enable the Windows tray or floating widget. Drag the widget or right-click for its menu. Optional notifications can warn when remaining quota is low. |
| Start a project | Select a local startup folder for an account and turn on **Open startup folder**. Opening a folder starts a workspace and cannot recover an interrupted task. |
| Protect saved logins | In **Settings → Security & backups**, enable Windows encryption, set a PIN, choose the lock interval and optionally enable Windows Hello. Create an encrypted local backup with a separate passphrase. |
| Fix a connection | Open **Connection check** for a minimal report and registration repair. If disconnected entirely, run the trusted matching setup again. |

When enabled, background checks normally run every five minutes while Chrome runs. In a new paired Windows store build, Windows protection for saved logins starts on and background checks start off. The private preview defaults to file permissions and enables monitoring. Upgrades retain your choices. Automatic use of eligible banked resets, one-click switching and automatic switching on exhaustion are **off by default**. Enabling reset use can spend a reset on any saved Codex account during a scheduled or manual refresh. One-click and automatic switching can interrupt tasks without another confirmation. Neither forces an exit. Sleep, stale limits, provider errors and locks can delay or prevent these actions.

## Private installer test

The private build has no public installer location. To try **Connect Codex** on a machine without a paired host, run **Start download preview.cmd** in the extracted Windows folder using Python 3. Wait for **Ready** and click **Connect Codex** within three minutes. This loopback server serves one matched installer and closes. Verify the download with `Get-FileHash -Algorithm SHA256 -LiteralPath '.\Account-Switch-Setup.exe'` and compare it with the checksum from the trusted kit. Open the file yourself to approve Windows setup. Ordinary installation from the kit does not need Python.

## Recovery and removal

- The active label is the last registered or switched identity. After an external login change, verify it in Codex, then save the current login again. If post-switch verification fails, the new account can already be active. Reopen Desktop if needed, check the identity, and refresh usage.
- The connector stores sensitive data under `%LOCALAPPDATA%\Account Switch\data`. Until you turn on Windows protection, saved credentials are readable files with restricted permissions. The PIN locks the manager. It does not secure the whole Windows account or the provider’s active login.
- An encrypted backup at `%LOCALAPPDATA%\Account Switch\data\backups\Account-Switch.asbackup` is replaced on each successful export. Restore into an empty manager only. Register the active Codex login again afterwards. The backup passphrase cannot be recovered.
- To remove everything the manager lists, use **Erase local profiles**. This keeps the provider’s active login and the exported backup. Delete the backup separately if you intend to discard it. Restore original Codex colors before uninstalling by switching to a profile with matching disabled.
- Remove the extension and run `.\Account-Switch-Setup.exe --uninstall` from its original folder. Uninstalling unregisters the connector and keeps saved profiles. Never send login files, PINs or backups to support.

## Development and release

[Feature map](docs/FEATURES.md) · [Build and release](docs/RELEASE.md) · [Test results](docs/TESTING.md) · [Measurements](docs/BENCHMARKS.md) · [Mac source](docs/MACOS.md) · [Privacy](store/PRIVACY.md) · [Reviewer guide](store/REVIEW.md)

Derived from the MIT-licensed [Codex Account Switcher at revision 129fc96](https://github.com/liuzhao1225/codex-account-switcher/tree/129fc96f546a2d85af5e940a6bef1b68616e365e). See [LICENSE](LICENSE). This is an independent project with no affiliation or endorsement from OpenAI, Google or the upstream author.
