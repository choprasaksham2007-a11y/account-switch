# Codex and Antigravity Account Switcher • private listing draft

Use this copy for the Windows x64 distribution after the production connector and policy are hosted and verified. The private build is for local testing. Keep this file out of the public listing.

## Suggested fields

| Field | Value |
| --- | --- |
| Name | Codex and Antigravity Account Switcher |
| Category | Developer Tools |
| Language | English |
| Short description | Switch local Codex and Antigravity profiles, personalize your workspace and track usage. Desktop connector required. |
| Single purpose | Manage and switch the user’s local Codex and Antigravity CLI sign-ins, with the usage information needed to choose a profile. |

## Long description

Switch between your own Codex and Antigravity CLI profiles from Chrome. Open Account Switcher to see the active login, check remaining usage and choose a saved profile. Use Switch back to return to the previous account.

Real accounts require Windows x64 and a separate local connector. In Chrome, choose Connect Codex, open the downloaded Windows setup file and approve the installation. You can explore Try the demo with fictional profiles before installing the connector.

Save your current login first, then add another account through your provider’s sign-in page. Only add accounts you are authorized to use. Codex requires a supported file-based ChatGPT login. Install the relevant provider software for sign-in and usage checks.

Save your work and finish running tasks before you confirm a Codex switch. Codex Desktop can close and reopen. Forced exit is a separate option that can interrupt tasks and lose unsaved work. Start a new CLI session to use the selected account.

• Give each profile a picture, color, folder, name and shortcut. Search by name, email or note. Pin favorites or reorder profiles.
• On Windows, show one of five pictures or your own image at 0–50% opacity over your Codex window. Set opacity separately for each profile. When another app is in front, the picture stays on the visible part of Codex. You can still click through it. Use a low opacity for readability. Matching Codex colors apply when you switch.
• Refresh up to five profiles at once. Results appear as they arrive, even if another account is slow. An optional setting keeps up to five local Codex processes ready in memory for 60 seconds after a manual refresh.
• Open the dashboard or side panel for usage charts, upcoming resets, profile health and recommendations. Each account has separate limits. Time estimates depend on recent usage.
• See the five-hour reset clock and countdown on each account. Check weekly and 30-day reset dates, remaining allowances and available credits when reported. Read sign-in snapshots or enable optional live subscription checks. The connector contacts chatgpt.com directly for supported plan dates, renewal and payment status.
• Optionally verify live Codex usage after switching, with the result saved in the local activity log.
• Show the remaining percentage on the toolbar and choose an optional low quota reminder.
• Use the tray or a floating usage widget while Chrome runs. Mask personal details when sharing your screen.
• Choose system, light or dark appearance in English, Italian, Spanish, Hindi or Simplified Chinese.
• Open the popup with Alt+Shift+S when Chrome has assigned that shortcut.

The connector stores usable sign-in credentials under your Windows user account. A new Windows store installation encrypts saved copies by default. Existing users keep their settings. With encryption disabled, copies rely on Windows file permissions. Choose PIN protection, Windows Hello and a separate encrypted backup in Settings. The active Codex login stays under the provider’s control. Background checks start off on new Windows store installations. If enabled in Settings, they can contact the provider for every saved account. Optional automatic use of expiring Codex resets starts off. Enabling it can spend eligible banked resets permanently. One-click and zero-quota switching are separate options, both disabled initially. Enabling them can restart Codex and interrupt work without another prompt.

Removing the Chrome extension leaves the connector and saved profiles on the computer. See the privacy policy for removal instructions.

Account Switcher is an independent project. OpenAI and Google do not sponsor or endorse it.

## Dashboard permission explanations

| Requested access | Explanation for the dashboard |
| --- | --- |
| `nativeMessaging` | Send user actions and receive profile information over Chrome’s local connection to the Account Switcher Windows connector. The connector handles installed provider tools, saved sign-ins, the Windows appearance layer and user-authorized Codex restarts. |
| `alarms` | Schedule usage checks and enforce the badge and UI timeout for the profile PIN. Background refresh can be disabled in Settings. |
| `notifications` (optional) | Show an active account’s remaining percentage and service when usage falls to the threshold the user selects. Requested only when the reminder feature is enabled. |
| `sidePanel` | Keep the account and usage controls available beside the current tab. The extension does not read the web page. |
| Host permissions | None in the private version or draft. The signed update variant limits requests to the installer host declared at build time. |
| `downloads` (optional in a signed hosted build) | With permission, save a matched SHA-256-checked Windows installer for manual approval. Never run it from the extension. |
| `storage` (signed hosted build) | Keep only the last downloaded installer digest to avoid duplicate automatic downloads. |
| Remotely hosted code | All extension logic ships in the extension package. A user can download and separately install a Windows executable from a fixed address. The companion runs as a native application and exchanges structured local messages. Chrome does not load it as an extension script. |

## Privacy dashboard preparation

Review the final software, distribution host and [current dashboard definitions](https://developer.chrome.com/docs/webstore/cws-dashboard-privacy) before completing the publisher certifications. Account Switcher handles information locally as well as through the provider tools. The [Chrome user data FAQ](https://developer.chrome.com/docs/webstore/program-policies/user-data-faq) covers local processing.

- **Personally identifiable information** includes email, account name, local profile IDs, workspace and account identifiers. The release download service also receives an ordinary network request.
- **Authentication information** includes provider login files, identity, access and refresh tokens used by the local companion. Chrome receives display data and accepts the local PIN or backup passphrase when the user chooses those actions. A provider’s browser sign-in page handles provider login and verification.
- **Financial and payment information** should be reviewed for subscription status, plan, expiration and available credit balances. Disclose those details conservatively. The product does not access bank or card details.
- **User activity** should be reviewed for the local event history of profile actions and reset attempts. Account Switcher does not record browsing activity or page interactions.
- Disclose locally entered profile notes, selected pictures, colors, settings, usage history and the optional local project folder. Account Switcher does not inspect website content or track web history. Check how the final host handles IP addresses, request logs, cookies, analytics and inferred location before certifying any additional category.
- Host the reviewed [privacy policy](PRIVACY.md) on a public HTTPS page you control. Identify the actual file host and its data handling there. Provide a monitored developer contact and support URL. Confirm the [Limited Use statement](https://developer.chrome.com/docs/webstore/program-policies/limited-use) matches the final distribution.

## Graphics

The images follow [Chrome’s listing artwork guidance](https://developer.chrome.com/docs/webstore/images). Upload the numbered screenshots in order. Each shows the product’s local preview with fictional information or the actual first-run interface.

| File in `images/` | Purpose | Pixels |
| --- | --- | --- |
| `store-icon.png` | Store icon with transparent edges | 128 × 128 |
| `01-profiles.png` | Switch profiles | 1280 × 800 |
| `02-usage.png` | View usage details | 1280 × 800 |
| `03-organize.png` | Choose profile pictures and accents | 1280 × 800 |
| `04-reminders.png` | Inspect the reset calendar | 1280 × 800 |
| `05-connect.png` | Connect on Windows | 1280 × 800 |
| `promo-small.png` | Small promotional tile | 440 × 280 |
| `promo-marquee.png` | Marquee promotional tile | 1400 × 560 |

To regenerate graphics from source, run `python store/render.py` from the project directory with Python Playwright and Chromium available. The script serves only local extension assets in memory. It does not load the installed extension or connect to a native host.
