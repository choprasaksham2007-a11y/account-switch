# Codex and Antigravity Account Switcher reviewer instructions

## Inspect the interface with fictional accounts

This route requires no provider login, connector installation or account credentials.

1. Open Account Switcher from the Chrome toolbar in a fresh environment. Choose **Try the demo**. If the connector is already installed, open `chrome-extension://EXTENSION_ID/popup.html?demo=1` using the actual extension ID in place of `EXTENSION_ID`.
2. Confirm the **Demo** label is visible. Look for **Design studio** as the active Codex account, plus **Personal**, **Research** and an Antigravity CLI profile. Read the five-hour reset time and countdown on each row, check the weekly date, then open **Design studio** to see credit and reset details.
3. Go back, choose the arrow next to **Personal**, check that the only checkbox is the red forced-exit option and cancel. Confirm the next attempt starts unchecked. The active profile stays the same. Repeat and confirm the simulated switch. Use **Switch back** to return to the previous profile.
4. Choose **Manage**. Pin a profile, reorder it within the same service and edit its account note. Return to the dashboard and search for the new note.
5. Select **Personalize** and choose Tide. Try the opacity slider and **Match image**, save, and confirm that only the selected account changed. Explore **Usage**, the chart and the reset calendar. In **Settings**, switch appearance, try the five interface languages and return to English. Select three accounts per page, return to the dashboard and test the page arrows.
6. Open **Add account**, select a service and choose an add option. The demo uses fictional entries. Close the popup to discard changes.

Demo actions affect memory only. The demo does not run sign-in, switch a real profile, restart software, request notification access, spend resets or update the connector. The real service worker can still perform its normal scheduled checks if real profiles were already configured. A fresh Windows test account avoids this interaction.

## Test the production connector

Use the matched release build in an isolated Windows x64 test account with Chrome 120 or newer. Use only provider accounts authorized for testing. Keep other account managers closed.

1. Open Account Switcher and choose **Connect Codex**. Chrome should start a Windows setup download. Opening the file and accepting the per-user setup are separate user decisions. Verify that the extension ID shown by setup matches the installed extension. Cancel once to test that choice.
2. Run the verified setup again and approve it. Reopen the popup. If necessary select **Check connection**. A clean installation shows **Add your first account**.
3. Use installed Codex with a single file-backed ChatGPT sign-in. Choose **Add account → Codex → Save current login**, read the disclosure and confirm. Add a second authorized profile with **Sign in with browser**. Complete the provider's sign-in and return to the popup. The original profile should still be active.
4. Choose **Refresh usage**. Inspect the results or any provider errors. Check the toolbar percentage and individual profile details. In **Settings**, choose a low quota reminder to exercise the optional permission prompt. Turn background refresh off to end scheduled checks. Keep **Use expiring resets** off to avoid spending banked credits.
5. Finish all Codex work and save files. Choose another profile and cancel the confirmation once. To perform the switch, confirm with forced exit unchecked. A running Codex Desktop may need to close and reopen. Verify the selected account in Codex and in a new CLI session. If the app cannot close normally, stop and inspect the warning.
6. For Antigravity, use an installed compatible CLI and independently authorized test accounts. Save the current Antigravity login before adding another via the browser. Confirm the new identity in a fresh CLI session. Codex Desktop should stay open.
7. Remove an inactive profile in **Account details**. Reopen the extension and verify that the local copy is gone. For full cleanup see [retention and deletion](PRIVACY.md#retention-and-deletion).

## Check faster repeat refreshes

On a fresh test account, open Settings and check that **Faster repeat refreshes** starts off. Cancel the confirmation and verify that the switch stays off. Turn it on and refresh twice within a minute. Each refresh requests current readings. Turn it off to close the additional readers. The feature pauses when a PIN, live subscription checks or automatic reset use is enabled.

## Check usage and billing

Use a fresh local store. Live billing and monitoring should both be off. Run a manual refresh on authorized test accounts. Each completed reading appears independently and repeated clicks during the same check share the running batch. Cancel the optional live billing consent dialog and verify the option stays off. If you authorize the test, enable it and verify that the native connector requests subscription information only from chatgpt.com. Turn it off to clear the live cache. A provider can withhold plan details.

## Check new profile features

- Open the real side panel and dashboard. Set a distinct preset for each test profile. Turn on **Show image over Codex** on only one of them. Bring Codex to the front, click through the picture, resize, switch to another program and return. Check privacy mode and locking. Leave a smaller app in front of Codex and check that only the visible part of Codex keeps its image. Minimizing Codex, privacy mode and locking must all hide it. Confirm that settings for one profile stay independent of the other.
- Enable **Match Codex colors** on one account only. With work saved, switch to it and then back to the other profile. Inspect actual colors, verify the earlier colors return, and check that unrelated Codex settings are preserved. If you modify colors directly in Codex, check that your edit is retained.
- Leave one-click, automatic switch and automatic reset use disabled during normal review. Check their warnings and cancel. A real automatic switch can end running work. Test it only in an isolated, authorized environment.
- Use **Security & backups** on a clean test user with fictional or disposable accounts. Test Windows encryption, PIN timeout, Windows Hello cancellation and a separate encrypted export. Confirm that an incorrect passphrase leaves the empty destination unchanged. Never remove a real user's profiles for testing.
- Verify the local diagnostic report excludes identity, notes, usage, login details, internal paths and photos. Where hosted updates are enabled, check denial of the downloads permission, rejection of a mismatched file and the final signed installer's filename. Windows approval must remain a separate step.

## Packaging notes for the publisher

Keep the private and production tests separate.

- The **private Windows preview** pairs a fixed development ID with a locally served installer. Follow `START HERE.txt` in that package. Its optional preview server binds to the local computer, serves a single file and exits. It has no public endpoint.
- The **store draft** omits the development key and download URL. Its setup action provides guidance if the connector is missing. Use it to obtain the permanent extension ID. Do not submit that draft for public review.
- The **production package** needs the permanent Web Store ID, a matching connector and a fixed HTTPS installer URL under publisher control. Verify the final download, publisher identity, signature or digest, permissions and contact details from a clean Windows environment. Repeat the release checks and record results before submitting. Host the reviewed privacy policy and complete the [privacy fields](https://developer.chrome.com/docs/webstore/cws-dashboard-privacy). Consult the [extension ID guidance](https://developer.chrome.com/docs/extensions/reference/manifest/key), [native messaging documentation](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging) and [publishing instructions](https://developer.chrome.com/docs/webstore/publish/).

For reviewer access, share the production test steps and any required access arrangements through approved private review channels. Exclude personal credentials, access tokens, account files and private release artifacts from the public listing.

## Verify the optional Windows picture

With Codex in front, check that the selected account's picture is visible. Partially cover Codex with another app. Confirm the picture remains visible only on exposed parts of Codex. Check the opacity at a low value and at 50%. Set it to 0%, save and reopen the editor. Confirm the overlay is off and the image is still available. Restore a low value. Edit a different account and close its editor without saving, then confirm that the first picture remains. The active window should receive all typing and clicks. When switching profiles, confirm that the new picture follows the selected identity. Use **Hide personal details** to pause all pictures. In Settings, enable the optional ten-second countdown in the full dashboard and cancel once before the live restart.

