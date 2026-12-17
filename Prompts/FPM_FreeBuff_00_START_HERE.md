# FPM × FreeBuff (DeepSeek) — START HERE
Put all six `FPM_FreeBuff_0*.md` files in the repo folder `docs/freebuff/` (they are git-ignored, see 05). Tell FreeBuff exactly:

> **"Read `docs/freebuff/FPM_FreeBuff_00_START_HERE.md` and follow it. Work one task card at a time."**

This plan **extends** `FPM_Master_Plan_v7.md` (identity, safety laws, cleanup engine, helper, design tokens, REA gate). Do not contradict v7. If v7 and these files conflict, **these files win** for the topics they cover.

---

## 1. HOW YOU (the agent) MUST WORK — DeepSeek-safe protocol
1. **Small steps.** One card at a time (§5). Read only: this file's §1–§4 + the card's section in the linked file. Never paste or re-read all six files.
2. **Keep `AGENT_STATE.md`** (git-ignored) in the repo root: current card, done cards, next 3 cards, decisions, blockers, last build/test output (last 20 lines). Update after every card. If your context is >70 % full: write a handoff (done / half-done / exact next command) and stop.
3. **Never invent APIs, NuGet versions, file paths or numbers.** Add packages with `dotnet add package <name>` and use the version it resolves. Verify every API by compiling. If you are not sure something exists, search the web or the reference folder first.
4. **Build after every card:** `cd app && dotnet build PCManager.sln -nodeReuse:false -m:1` → **0 warnings, 0 errors**, then `dotnet test`. Paste the last lines of output into `AGENT_STATE.md`. **Never claim success without build output.**
5. **Files < 400 lines.** Split big XAML/C# into partials, resource dictionaries, user controls. No giant single-shot rewrites.
6. **No stubs, no `TODO`, no fake data, no hard-coded sample numbers** (v7 L2). Unavailable data shows "Unavailable" + reason.
7. **Commit after each green card** with a clear message (`feat(ui): splash screen`). Never commit secrets, installers, reference code or Microsoft binaries (see 05).
8. **Ask the owner only for irreversible/destructive choices** (e.g. rewriting git history, changing the repo name). Everything else is decided below.
9. Preserve what works. Refactor only what blocks a card. Do not rename `PCManager.*` projects.
10. Every new UI string goes through localization resources (English + Urdu RTL keys).

## 2. INPUTS
- Repo (WPF .NET 8, `app/PCManager.sln`), `FPM_Master_Plan_v7.md`, `PROJECT_SPEC.md`, `BUILD_STATUS.md`, `CHANGELOG.md`.
- **Reference folder(s) added by the owner** containing Win11Debloat and Universal Android Debloater source. Locate them first: `Glob **/*ebloat*` and `Glob **/*uad*` / `**/Cargo.toml` / `**/Win11Debloat.ps1`. Record exact paths in `AGENT_STATE.md`. They are **read-only references** — never edit them, never build them into FPM, never commit them.
- Upstream (for attribution): `github.com/raphire/win11debloat` (MIT), `github.com/0x192/universal-android-debloater` (GPL-3.0).

## 3. BINDING DECISIONS (final)
| Topic | Decision |
|---|---|
| License | **FPM is licensed GPL-3.0-or-later.** Reason: the Android debloat lists/logic come from a GPL-3.0 project; GPL-3.0 can also include MIT code (Win11Debloat). Keep upstream copyright notices in `THIRD_PARTY_NOTICES.md`. *(Owner may change this only if the Android lists/code are removed.)* |
| Rust | **Do not add Rust.** Re-implement the UAD features natively in C#/WPF inside FPM (one toolchain, one UI, one installer). Use UAD's package list data + behavior as the reference. |
| Win11Debloat | **Do not run, bundle or download the PowerShell script.** Never use `irm … \| iex`. Port its catalog (apps, features, registry changes) to typed C# tweaks with revert. |
| ADB | **Do not bundle** Google platform-tools (redistribution restricted). Detect existing `adb`, or download from the official Google URL after explicit user consent, verify the file is Authenticode-signed by Google, store in `%LOCALAPPDATA%\FPM\tools\`. |
| Safety | New features follow FPM's laws: preview → explicit approval → apply → verify → log → **undo**. Closed set of typed actions through the elevated helper; no arbitrary scripts/commands. |
| 3D icons | In-house **`Icon3D`** layered-vector system (§01-U2) — not raster packs, no runtime downloads. |
| Toolbar after close | Closing the main window **never** kills the toolbar (§02-W3). |
| Taskbar pin | There is **no supported silent API** to pin an app. Do not use hacks (§05-R3). |
| Installer runtime | Installer ships **self-contained** win-x64 build (no .NET prerequisite). |
| Repo rename | Do **not** rename the GitHub repo. Update description/topics only. |

## 4. DEFINITION OF DONE (every card)
Builds clean · tests green · works in Light **and** Dark · works at 360 / 560 / 1280 px widths · reduced-motion respected · keyboard accessible with automation names · no hard-coded colors/spacings (tokens only) · real data · documented in `CHANGELOG.md` · committed.

## 5. TASK CARDS (do in order; one per session)
| ID | Card | File §
|---|---|---|
| G0 | Re-baseline: build/test green, read v7 §3, find reference folders, create `AGENT_STATE.md` | this file |
| R1 | `.gitignore` audit + repo hygiene + secret scan (**do early so nothing sensitive is committed**) | 05-R1 |
| U1 | Spacing + color token upgrade, lint script | 01-U1 |
| U2 | `Icon3D` control + generator + icon inventory | 01-U2 |
| U3 | Apply 3D icons to every nav item, card, button, tool, Memory | 01-U3 |
| U4 | Motion kit (reusable animation primitives) | 01-U4 |
| U5 | Splash screen | 01-U5 |
| U6 | Page transitions + animated nav indicator | 01-U6 |
| U7 | **Boost animation** (shared component) | 01-U7 |
| U8 | Scan / cleanup / progress / toast / toggle animations | 01-U8 |
| U9 | Smooth scrolling + navigation system | 01-U9 |
| U10 | Padding/margin/gap pass on every page | 01-U10 |
| U11 | Existing-feature improvement sweep | 01-U11 |
| U12 | App cleanup (dead code, duplicates, analyzers) | 01-U12 |
| W1 | `FpmWindow` base chrome + pop-ups (min/max/close) | 02-W1 |
| W2 | Follow user across virtual desktops | 02-W2 |
| W3 | Toolbar survives app close (tray + toolbar-only mode) | 02-W3 |
| W4 | Toolbar edge-docking | 02-W4 |
| W5 | Toolbar Boost animation (shared) | 02-W5 |
| T1 | Sensor service + battery % / time | 02-T1 |
| T2 | CPU / GPU / laptop temperature | 02-T2 |
| T3 | Toolbox widget add/remove + toolbar tiles | 02-T3 |
| T4 | Memory page icon + polish | 02-T4 |
| D1 | Windows debloat: catalog port | 03-D1 |
| D2 | Windows debloat: engine (apply / detect / revert) | 03-D2 |
| D3 | Windows debloat: UI | 03-D3 |
| D4 | Windows debloat: advanced (other user, sysprep, CLI, presets) | 03-D4 |
| D5 | Windows debloat tests | 03-D5 |
| A1 | Android: ADB service | 04-A1 |
| A2 | Android: package lists | 04-A2 |
| A3 | Android: package engine | 04-A3 |
| A4 | Android: UI | 04-A4 |
| A5 | Android: backup, restore, log, export/import | 04-A5 |
| A6 | Android: multi-user, multi-device, wireless | 04-A6 |
| A7 | Android tests | 04-A7 |
| R2 | LICENSE, notices, community files | 05-R2 |
| R3 | Professional installer | 05-R3 |
| R4 | CI + GitHub release | 05-R4 |
| R5 | README + logo + real screenshots | 05-R5 |
| R6 | Repo description + topics | 05-R6 |

## 6. NAVIGATION CHANGE (applies to D3/A4)
Add a new top nav item **Debloat** (3D icon) between **Apps** and **AI Tools**, containing two tabs: **Windows** and **Android**. Compact mode: it goes in the More sheet. Also add a card on the Apps hub.

**Begin with G0.**
