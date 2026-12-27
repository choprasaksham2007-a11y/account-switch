# Codex and Antigravity Account Switcher for macOS

Version 0.4.3 includes a Mac desktop preview and a separate Chrome preview. Both require macOS 14 or later. The universal archives contain native Apple silicon and Intel code. The desktop app uses AppKit, WebKit and a Rust worker connected through private pipes.

**The preview is ad hoc signed.** It has no Developer ID signature or Apple notarization. A successful integrity check establishes that a bundle matches its signature. It does not establish the publisher’s identity. If macOS blocks a downloaded preview, keep Gatekeeper enabled and build from reviewed source or wait for a notarized release.

## Choose one edition

- **Desktop** — Verify `SHA256SUMS-macOS.txt`, extract `Codex-and-Antigravity-Account-Switcher-Desktop-macOS-universal.zip` and move **Codex and Antigravity Account Switcher.app** to Applications. Open it and use the demo with fictional profiles before adding your own. Use the menu bar to reopen the window, refresh usage or quit. When enabled, launch at login is managed by macOS Login Items.
- **Chrome** — Verify and extract `Codex-and-Antigravity-Account-Switcher-Chrome-macOS-universal.zip`. Keep the extracted directory in place. In `chrome://extensions` enable Developer mode, choose **Load unpacked** and select the **extension** directory. The expected extension ID is `jkdfnpbkfdcmohlndmmjalfaoablnfbn`. Open **Codex and Antigravity Account Switcher Setup.app** once to register the per-user Chrome connector. Choose **Check connection** in the extension.

The two editions share `~/Library/Application Support/Account Switch/data`. Quit other managers before switching accounts. Use independent provider sign-ins. Save your work before switching because Codex Desktop can restart. A usage refresh can run while Codex stays open. Notifications, login items and Keychain access are subject to macOS permission prompts.

The Mac app supports saved profiles, a menu-bar allowance, low-usage alerts, billing checks by consent, usage history, local images in Account Switcher and encrypted backups. The in-Codex wallpaper overlay, floating widget, pointer indicator and Windows Hello require Windows. Mac previews have no in-place updater.

## Storage and removal

New Mac stores protect saved login copies with an encryption key stored in the user’s login Keychain. With **Faster repeat refreshes** enabled, the CLI can keep sign-ins in memory for 60 seconds. After consent, manual checks can also use the [ChatGPT usage service](../store/PRIVACY.md#network-activity-and-choices). For encrypted accounts the temporary login files are removed before the idle interval. The working directories are removed when the readers close. The provider's active credential files stay where the provider manages them. The account index, images and usage history are readable to the current user. The browser bridge accepts structured commands from the bundled page and returns profile details without raw provider credentials.

To remove the Chrome edition, remove the extension and run the included setup binary with `--uninstall` from the directory where the setup app was extracted.

```sh
"Codex and Antigravity Account Switcher Setup.app/Contents/MacOS/account-switch" --uninstall
```

Unregistering preserves accounts. To erase saved profiles, use **Settings → Security & backups → Erase local profiles** before uninstalling. Keep any backups you need safe. Removing the Keychain entry while you still have protected saved copies can prevent access to them. Disable launch at login before deleting the desktop app.

## Build and check

Use a Mac with Xcode, Python 3.11 or later and Rust stable. From the repository root, use a new build directory.

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo test --manifest-path connector/Cargo.toml --locked --features desktop
cargo test --manifest-path connector/Cargo.toml --locked
python3 -B tools/macos.py --out build/macos
cd build/macos
shasum -a 256 -c SHA256SUMS-macOS.txt
```

The [Mac workflow](../.github/workflows/mac-tests.yml) runs on separate Intel and Apple silicon hosts. It compiles the Swift shell with the macOS SDK, exercises Rust with both feature sets, combines both architectures, signs and verifies bundles and checks the extracted desktop app with a fresh empty store and the isolated demo. The checks do not exercise real provider logins, account changes, protected Keychain access across upgrades or a real user’s Login Items.

## Distribution with a publisher identity

`tools/macos.py` accepts `--identity` for a Developer ID Application certificate and `--notary-profile` for an existing Keychain profile. The latter sends the signed applications to Apple, waits for the result, staples the ticket and verifies it. Keep the signing credentials outside the repository. Use the [Apple notarization guide](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution) and test the final downloaded archives on a clean Mac before broad distribution.
