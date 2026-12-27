# macOS source preview

The distributed setup and the **Connect Codex** download support Windows x64. The macOS connector is an experimental source build. The popup still describes the Windows installer. On a Mac, build and run the local setup separately, then choose **Check connection**.

## Build on a Mac

Use a Mac with the Xcode command-line tools, a current stable Rust toolchain managed by rustup, Python 3.11 or later and Google Chrome. Run these commands from the source directory.

```sh
rustup target add x86_64-apple-darwin aarch64-apple-darwin
cargo check --manifest-path connector/Cargo.toml --locked --target x86_64-apple-darwin --target aarch64-apple-darwin
python3 tools/macos.py
```

The script builds both release targets, combines them with Apple's `lipo`, verifies both architectures and writes a local setup bundle under `build/macos/`. Use `--out` to select a new folder for a repeat build. The script performs no distribution signing, notarization, upload or installation. Use a trusted local source build for development. Leave system protections enabled.

## Private test plan

1. Use a separate macOS test user. Load the source `extension` folder in Chrome Developer mode. Try the demo first.
2. Verify the setup binary with `"build/macos/Account Switch Setup 0.2.1.app/Contents/MacOS/account-switch" --check`. Compare the reported extension ID with the ID in Chrome. The default comes from the development manifest key. For an independently assigned ID build with `--extension-id` and the exact matching value.
3. Open the locally built setup bundle, verify the extension ID and approve the per-user installation. Reopen the popup and check the connection. Test cancellation before registering a login.
4. With an authorized test profile, verify registration of a single file-based ChatGPT login, provider sign-in and usage. Leave automatic reset use off. Finish tasks before testing a confirmed Desktop restart. Start with forced exit disabled. Verify the selected account in Desktop and a new CLI session. Test Antigravity separately using the CLI and Keychain.
5. Remove test profiles where possible. Run the **original setup binary** with `--uninstall` to unregister the connector. This preserves saved profile copies and the live provider logins. If needed, remove only the Account Switch data directory after closing the connector.

## Storage and limitations

- The Windows overlay, tray, usage widget, DPAPI, PIN, Windows Hello and startup folder picker are unavailable on this Mac build. The Chrome interface can still display profile pictures and charts. Native color support depends on the app version. Test it on a Mac before relying on it.

- Chrome’s per-user native host manifest is `~/Library/Application Support/Google/Chrome/NativeMessagingHosts/com.accountswitch.connector.json`.
- The installed executable and saved profiles are under `~/Library/Application Support/Account Switch/connector` and `~/Library/Application Support/Account Switch/data`, respectively. Login files contain usable credentials. The connector uses restrictive file permissions, with no separate encryption of profile copies.
- Cross-target type checking does not test linking, bundle launch, AppKit automation, Keychain access, Chrome registration, provider sign-in, usage, Desktop restart or removal. Test those on actual Macs before offering a macOS release.
- A Mac release also needs platform-specific setup text, a verified download path, distribution signing and notarization, a matching store ID, updated privacy disclosures and a full round of release testing.
