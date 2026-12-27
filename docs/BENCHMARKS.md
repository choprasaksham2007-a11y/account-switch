# Codex and Antigravity Account Switcher performance

## 0.4.3 usage refresh on Windows x64

A pre-release Desktop 0.4.3 build checked five authorized Codex profiles on one Windows laptop. With the faster option enabled, the median first refresh took **1.09 s** and the median repeat took **0.77 s**. All 50 requests returned fresh readings. These are usage checks. The app left Codex open and did not switch accounts.

The reference was the [original Windows 0.2.7 engine](https://github.com/liuzhao1225/codex-account-switcher/releases/tag/v0.2.7). It attempted all five profiles each time and returned 40 of 50 readings. Its [weekly usage parser](https://github.com/liuzhao1225/codex-account-switcher/blob/129fc96f546a2d85af5e940a6bef1b68616e365e/Sources/SwitcherCore/WeeklyUsageNormalizer.swift#L17-L31) requires a 6–8 day window. One profile had only a 30-day limit. There is no complete five-profile time for the reference.

| Attempt | Rust Desktop 0.4.3 · 5 readings | Original 0.2.7 · 4 readings |
| --- | ---: | ---: |
| First refresh 1 | 1.08 s | 1.22 s |
| First refresh 2 | 1.38 s | 1.78 s |
| First refresh 3 | 1.14 s | 1.14 s |
| First refresh 4 | 1.09 s | 1.20 s |
| First refresh 5 | 1.05 s | 1.13 s |
| **Median** | **1.09 s** | **1.20 s** |
| Repeat 1 | 0.92 s | 1.22 s |
| Repeat 2 | 0.60 s | 0.86 s |
| Repeat 3 | 0.67 s | 1.12 s |
| Repeat 4 | 0.77 s | 1.00 s |
| Repeat 5 | 0.96 s | 1.07 s |
| **Median** | **0.77 s** | **1.07 s** |

### How to read these numbers

- Each first refresh started in a new manager process with no existing usage readers. Desktop ran first in trials 1, 3 and 5. The reference ran first in trials 2 and 4. Repeats followed the first and fifth trials at matching intervals of about 9–10 seconds. After three first checks, one pair was within 3 ms. Two more trials of each kind were added and all are shown.
- Desktop used its own timer from starting the manual operation through saving the results and recording local history. Each profile's update time advanced every time. The reference used its initialization or refresh command through the updated usage file in an isolated store with matching sign-ins. Both timings exclude opening the interface. The reference timing excludes subsequent subscription checks.
- Using the recorded millisecond values before rounding, the median elapsed times were 9.1% lower for the first refresh and 28.2% lower for repeats. Starting the reference clock when its first CLI reader appeared would give a first median of 1.15 s. The direct path started no CLI readers. One laptop and five paired trials cannot predict other networks, providers or operating systems.
- This test used an existing file-backed Windows store. New stores use saved-login protection. Monitoring, billing, switching and automatic resets were off. The final review added upgrade consent, made identity errors take precedence over an incompatible usage format and adjusted wallpaper handling. These timings predate those fixes.
- To compare on another machine, use only accounts you control. Compare the same installed CLI, plan types, protection settings, sample sizes and intervals. Count fresh successes and errors separately. Time a fresh launch and repeated checks independently. Avoid running two managers against the same login at the same time. Keep login files, screenshots, and account details private.

## 0.4.1 compared with 0.4.0 and the original Windows engine

We timed a batch of five simulated Codex profiles, then repeated it with the same manager process. The table shows median time until all five results were saved. Every worker made a new request on every refresh.

| Engine and storage | First batch | Repeat | New CLI processes on repeat |
| --- | ---: | ---: | ---: |
| [Original 0.2.7](https://github.com/liuzhao1225/codex-account-switcher/releases/tag/v0.2.7), files | 617 ms | 543 ms | 0 |
| Account Switch 0.4.0, encrypted | 619 ms | 618 ms | 4 |
| Account Switcher 0.4.1, encrypted, default settings | 601 ms | 605 ms | 4 |
| Account Switcher 0.4.1, encrypted, **Faster repeat refreshes** on | 602 ms | 563 ms | 0 |
| Account Switcher 0.4.1, legacy file storage, **Faster repeat refreshes** on | 590 ms | 550 ms | 0 |

The original finished repeat checks sooner in this test. With Windows protection on, enabling reader reuse saved about 42 ms relative to the new default. The 13 ms gap between the two storage modes on repeat is small. Keep protection enabled. None of these figures measures a real account switch.

### How the comparison worked

- We ran the original Swift worker from its Windows release. All 41 runtime components matched the official 0.2.7 distribution. We used optimized builds of the Rust engines with a test entry point that selected a temporary store. The original uses files. The new Windows store uses DPAPI by default. We also measured a legacy file store using fictional accounts.
- Both engines used the same local executable standing in for the provider CLI. One profile waited 520 ms, four waited 180 ms. Every profile had a distinct workspace. The harness supplied no usable login and made no live billing or usage requests. The original could not construct a billing request without an access token. The comparison stopped at the quota save.
- We started each manager worker before timing. The first request triggered the original host's initialization and automatic refresh, or the Rust engine's manual refresh on a prepared store. The second request used each host's normal manual refresh command. The harness observed file timestamps every 2 ms and validated the saved rows and request counts. Application startup, final screen rendering and account switching are excluded.
- One warm-up round preceded nine measured rounds. We rotated the execution order. These are observations on one Windows x64 laptop with a separate local test harness. Small differences can change with system load. The sample times do not establish a general performance ranking.

<details>
<summary>Raw timings in milliseconds, first / repeat</summary>

| Run | Original | 0.4.0 | 0.4.1 default | 0.4.1 reuse | 0.4.1 file reuse |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 617.24 / 542.65 | 614.95 / 625.31 | 600.44 / 632.48 | 601.81 / 562.92 | 581.91 / 549.58 |
| 2 | 616.48 / 604.61 | 622.80 / 612.95 | 605.45 / 609.65 | 603.08 / 569.12 | 598.86 / 549.50 |
| 3 | 613.60 / 542.14 | 616.65 / 611.14 | 593.29 / 594.73 | 609.75 / 563.30 | 590.19 / 547.00 |
| 4 | 615.91 / 542.22 | 619.40 / 620.18 | 600.76 / 610.22 | 603.79 / 559.32 | 591.08 / 547.87 |
| 5 | 616.89 / 542.47 | 612.91 / 612.81 | 595.06 / 598.47 | 599.19 / 559.34 | 590.36 / 548.84 |
| 6 | 621.91 / 541.88 | 624.66 / 617.52 | 604.70 / 609.12 | 602.30 / 560.33 | 585.39 / 551.67 |
| 7 | 617.45 / 548.00 | 630.08 / 627.35 | 598.82 / 604.68 | 592.33 / 564.25 | 588.97 / 551.94 |
| 8 | 616.58 / 543.19 | 617.69 / 618.09 | 602.68 / 600.86 | 603.41 / 565.90 | 584.27 / 547.16 |
| 9 | 618.48 / 543.75 | 626.58 / 610.96 | 609.07 / 602.30 | 598.84 / 562.69 | 591.55 / 552.11 |

</details>

### Reproduce the included offline test

The bundled Rust test measures serial and parallel reads within Account Switcher. It also checks five process reuses, a changed login, idle expiry, protected file cleanup and retaining the last good reading on failure. The separate cross-project measurement above is not part of this command.

```powershell
cargo test --manifest-path connector/Cargo.toml --features desktop --locked five_profile_refresh -- --nocapture
```

## 0.4.0 observed live refresh

One manual refresh in the Windows desktop build returned updated readings for all five saved Codex profiles without any profile errors. The first completed reading came **2.16 seconds** after the active account’s Codex CLI process started. The last reading was saved at **2.55 seconds**. This interval is measured from the OS process creation time to the account timestamps and the local index write. It excludes time before the reader starts and the final UI paint. The interface timer was unavailable. No second live refresh or direct comparison with another app was performed.

No account was switched. Live billing, automatic resets, monitoring and automatic switching were disabled. Individual results depend on the network and provider.

## 0.4.0 usage refresh on Windows x64

The same Rust engine read five fictional profiles on one Windows laptop. A disposable provider executable used the usual JSON Lines protocol, waiting 180 ms for four replies and 520 ms for the fifth. The control ran the same accounts individually. The parallel run started a full batch and polled the Rust state every 15 ms. Both used the real file store, credential checks, Windows DPAPI staging and process launches. The first result here is the first partial state observed by the benchmark. The 0.4.0 interface polled every 120 ms. In 0.4.1 a completed reading wakes the waiting dashboard.

| Run | Serial control | First result in parallel | All five in parallel |
| --- | ---: | ---: | ---: |
| 1 | 1,746 ms | 268 ms | 632 ms |
| 2 | 1,747 ms | 266 ms | 629 ms |
| 3 | 1,751 ms | 254 ms | 661 ms |
| Median | **1,747 ms** | **266 ms** | **632 ms** |

That is 63.8% less elapsed time in the simulated workload. The control uses our own code. The upstream switcher can also overlap independent requests. This exercise measures neither program against a live provider. Network conditions, provider limits, token renewal and system load affect real readings.

Run this from the repository root with Rust installed.

```powershell
cargo test --manifest-path connector/Cargo.toml --features desktop --locked five_profile_refresh -- --nocapture
```

The fixture also checks that a second click makes a fresh request, a changed login file retires the warm process, and a failed account keeps its last reading without interfering with the active login. The test has no provider connection and does not need a real account.


## 0.3.0 GitHub release

Measurements on one Windows x64 laptop with the Microsoft Store edition of Codex. The two editions use the same Rust discovery and switch functions. The released connector was used for the timed process checks. Nine alternating pairs were measured after warm-up. Individual systems will vary.

| Operation | Samples | Min ms | Median ms | Max ms |
| --- | ---: | ---: | ---: | ---: |
| Original PowerShell discovery command | 9 | 771.836 | 845.375 | 957.442 |
| Full Rust `--check` process | 9 | 25.018 | 27.863 | 36.920 |
| First Rust lookup in a new process | 9 | 4.427 | 4.826 | 7.153 |
| Median of seven native lookups | 9 | 0.452 | 0.562 | 0.919 |
| Synthetic local login change | 31 | 9.354 | 10.422 | 12.632 |

On this computer, launching the Rust check was about **30× faster** than launching the [reference discovery command](https://github.com/liuzhao1225/codex-account-switcher/blob/129fc96f546a2d85af5e940a6bef1b68616e365e/windows/CodexAccountSwitcher.Core/DesktopController.cs). The timing includes process startup. This comparison covers the discovery step only. It does not measure the full upstream app, including any cached results.

The optimized local transaction uses fictional files, validates the active identity, swaps the login, and verifies the result after two warm-up iterations. It excludes UI time, the encrypted vault, history writes, the actual restart, provider calls and optional live verification. No end-to-end speedup was measured. The two benchmarks measure different operations and should not be added together.

## 0.2.0 private release tests

Windows x64 with the Store version of Codex installed. The discovery figures below come from nine alternating pairs. The transaction figure is a separate optimized Rust test with fictional accounts.

| Operation | Samples | Min ms | Median ms | Max ms |
| --- | ---: | ---: | ---: | ---: |
| Upstream PowerShell discovery command | 9 | 859.783 | 898.605 | 960.455 |
| Full Rust `--check` process | 9 | 31.388 | 33.197 | 40.121 |
| First native lookup in a new process | 9 | 5.217 | 6.342 | 7.176 |
| Median of seven native lookups | 9 | 0.536 | 0.837 | 1.005 |
| Synthetic login change | 31 | 8.680 | 9.529 | 10.691 |

The following measurements cover the 50% wallpaper revision on the same Windows computer. Each set of synthetic switches used 31 measured samples with temporary files. The two runs are reported separately to show variability.

| Operation | Samples | Min ms | Median ms | Max ms |
| --- | ---: | ---: | ---: | ---: |
| Upstream PowerShell discovery command | 9 | 639.625 | 652.900 | 714.051 |
| Full Rust `--check` process | 9 | 22.778 | 26.195 | 28.202 |
| First native lookup in a new process | 9 | 4.013 | 4.571 | 5.026 |
| Median of seven native lookups | 9 | 0.399 | 0.611 | 0.692 |
| Synthetic login change, run 1 | 31 | 12.241 | 15.788 | 44.070 |
| Synthetic login change, run 2 | 31 | 18.558 | 19.980 | 22.016 |

The local transaction test does not exercise profile enrichment, optional DPAPI operations, color matching, usage history, browser messaging or restarting Desktop. The foreground check and wallpaper rendering run on a separate native port. There is no end-to-end live switch timing for version 0.2.0. The automatic preview uses five bundled scenes and has no account-change capability.

## 0.1.2 live switch

One confirmed switch from the Chrome extension on Windows x64 took **2.143 seconds** in the connector. This includes closing the running Codex Desktop, activating the selected login and detecting the replacement Desktop process. A subsequent live usage check confirmed the new login. Timing excludes Chrome messaging, the usage check and the wait for the new window to become interactive. A single sample cannot establish average performance or a speed advantage over the original app.

## 0.1.0 component measurements

Account Switch 0.1.0, Windows x64 build 26300, Microsoft Store Codex Desktop installed, Rust 1.101.0 GNU release build. All measurements are in milliseconds on a single machine.

| Operation | Samples | Min | Median | Max |
| --- | ---: | ---: | ---: | ---: |
| Upstream PowerShell discovery process | 9 | 999.241 | 1036.969 | 1172.051 |
| Full Rust `--check` process | 9 | 33.950 | 39.432 | 43.924 |
| First native lookup per Rust process | 9 | 7.211 | 10.079 | 11.368 |
| Median of seven native lookups per Rust process | 9 | 0.705 | 0.990 | 1.155 |
| Synthetic local switch transaction | 31 | 15.306 | 18.402 | 23.145 |

## What the results cover

The discovery test runs the [upstream C# controller’s PowerShell command](https://github.com/liuzhao1225/codex-account-switcher/blob/129fc96f546a2d85af5e940a6bef1b68616e365e/windows/CodexAccountSwitcher.Core/DesktopController.cs#L27-L53) and the Rust connector’s `--check` command as child processes. Timing starts before launch and ends after process exit and output capture. Validation and JSON decoding happen after timing. One warm-up pair is discarded. The next nine pairs alternate execution order.

PowerShell checks the package manifest and reports the executable and app ID. The full connector command performs seven native lookups and checks CLI availability. The two inner rows summarize the first lookup and the seven-lookup median reported by each new connector. Windows file and package caches remain enabled. Neither command reads a login or starts Codex.

The local switch test alternates between two small synthetic profiles in a temporary directory. It runs real validation, file locks, atomic replacement and read-back. The previous snapshot already matches the live fixture. It simulates Desktop shutdown, relaunch and the profile index commit. Two warm-ups are excluded.

These component measurements exclude Chrome messaging, the full upstream application, user confirmation, network validation, token renewal and real Desktop startup. Discovery timing alone cannot predict how soon a user can resume work.

## Reproduce

With the Microsoft Store desktop app installed, run from the Account Switcher source directory in PowerShell. Use a release build from this source tree.

```powershell
Set-Location connector
cargo build --release --locked
python ../tests/discovery.py
cargo test --release --locked codex::tests::benchmark_local_switch -- --exact --ignored --nocapture
```

Python 3 uses the standard library. If the build uses a non-default target directory, set `CARGO_TARGET_DIR` or pass `--connector` with the path of your trusted release executable.
