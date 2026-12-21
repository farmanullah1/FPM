# UI Framework Spike — V10-R0-06

Date: **2026-12-21** · Branch: `main` · Machine: Windows 10 Home 22H2 (build 19045), AMD Ryzen 5 5500U, 32 GB RAM, 1920×1080 @ **60 Hz**, 120 DPI (125 %), Rust **1.100.1** (stable; pinned 1.100.0 manifest missing locally), WebView2 runtime **159.0.4402.72**.

This document records the measured prototypes and nine-item weighted scorecard from `FPM_Master_Plan_v10.md` §6 so the owner can make **Q-V10-01** (UI toolkit for the Rust port). **This card recommends; the owner decides.**

All prototypes, `target/` output, logs, and screenshots live under git-ignored `artifacts/ui-spike/` and are never committed.

## 1. Verified candidate versions, licences, and URLs (2026-12-21)

Versions, licences, and repositories were verified from each crate's `Cargo.toml` in the local Cargo registry (and crates.io search for `tauri`).

| Candidate | Crate version(s) | Licence (verbatim) | GPL-3.0-or-later compatibility | Repository / homepage |
|---|---|---|---|---|
| **egui / eframe** | `egui =0.38.1`, `eframe =0.38.1` | `MIT OR Apache-2.0` | Compatible | `https://github.com/emilk/egui` |
| **Slint** | `slint =1.19.1`, `slint-build =1.19.1` | `GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0` | Compatible under `GPL-3.0-only` (combined distribution becomes GPL-3.0-only) or Royalty-free 2.0 (desktop attribution terms; read full licence before shipping) | `https://github.com/slint-ui/slint` / `https://slint.rs` |
| **iced** | `iced =0.14.0` (`advanced-shaping`, `tokio`) | `MIT` | Compatible | `https://github.com/iced-rs/iced` / `https://iced.rs` |
| **Tauri 2 + WebView2** | `tauri =2.13.1`, `tauri-build =2.8.1`, `wry =0.58.2`, `tao =0.38.0` | `Apache-2.0 OR MIT` | Compatible (uses OS-installed WebView2 runtime) | `https://github.com/tauri-apps/tauri` |

Verified from `reference/misterdownloadmanager/crates/app/Cargo.toml`: **MDM's desktop app (`mdm-app`) uses `eframe` + `egui` + `egui-winit` + `egui_extras`** (with `unicode-bidi`, `DirectWrite`, and `egui_system_font_provider` for text shaping/BiDi).

## 2. Measured prototype results

Each prototype rendered: custom title-bar buttons (Minimize/Maximize/Close), Light/Dark toggle, Reduce-motion toggle, `Name` text input (`Selection and undo test`), Urdu + digits string **`فارمان اللہ پی سی منیجر 123`**, animated `Start scan` progress bar (3 s), `Auto-scroll 10k` button, and a 10,000-row virtualized list.

| Metric | egui / eframe 0.38.1 | Slint 1.19.1 | iced 0.14.0 | Tauri 2.13.1 + WebView2 |
|---|---:|---:|---:|---:|
| Release binary size | **6.88 MB** (7,212,032 B) | 15.11 MB (15,840,256 B) | 10.49 MB (10,997,248 B) | 7.98 MB (8,371,200 B) + OS WebView2 |
| Build time (logged) | 1.91 s incremental (1 warning: deprecated `Ui::id`) | 9.02 s incremental (1 warning: unused `weak`) | 260.5 s clean (0 warnings) | 211.2 s clean (146.2 s + 65.0 s after adding `icon.ico`, 0 warnings) |
| Startup to UIA window | 2,420.6 ms | **1,020.9 ms** | 1,914.4 ms | **308.4 ms** (host window only; web content settles after) |
| Idle private memory | 108.6 MB | **103.5 MB** | 133.0 MB | **143.8 MB total** (host 4.8 MB + 6 `msedgewebview2.exe` 139.0 MB) |
| Idle working set | **65.7 MB** | 69.0 MB | 117.8 MB | 292.8 MB total (host 21.9 MB + WebView2 270.9 MB) |
| UIA descendant elements | 31 | 27 | **0** | **43** |
| UIA `InvokePattern("Start scan")` | **PASS** (`invoked: Start scan`) | **PASS** (`invoked: Start scan`) | **FAIL** (`not found`) | **PASS** (`invoked: Start scan`) |
| UIA naming quality | `Edit` named `Name`; `List` flattened to `Text` rows | `LineEdit` and `List` have empty default `Name` (needs `accessible-label`) | None (no AccessKit feature in `iced 0.14.0`) | Full ARIA/UIA roles (`Edit='Name'`, `List='Sample rows'`, `ListItem='Row N...'`) |
| Urdu shaping (`فارمان اللہ پی سی منیجر 123`) | Joined **only** after loading `arial.ttf`; **BiDi reversed `123` → `321`** | **Clean shaping + `123` correct order** (system fallback) | **Clean shaping + `123` correct order** (`cosmic-text` `advanced-shaping`) | **Clean shaping + `123` correct order** (`dir="auto"` auto-right-aligned) |
| Scan frame pacing (60 Hz) | n=176, **p50 16.70 ms, p95 17.77 ms, worst 18.28 ms, 0 > 33 ms** | Not measured (CSV hook not wired) | Not measured (CSV hook not wired) | Not measured (CSV hook not wired) |
| 10k-row scroll pacing (60 Hz) | n=235, **p50 16.63 ms, p95 17.78 ms, worst 18.91 ms, 0 > 33 ms** | Not measured (visually virtualized) | Not measured (manual slice) | Not measured (CSS stacking bug in spike HTML) |

### Reference: C# WPF baseline (`docs/dev/PERF_BASELINE.md`, V10-R0-04)

Startup runs 2–6: p50 **1,696.4 ms** / p95 **1,721.3 ms** (first launch after rebuild 3,043.6 ms). Idle full shell private **85.8–88.8 MB** (toolbar-only **57.3–65.4 MB**). Synthetic 10k-row WPF `ListBox` scroll: 0 frames > 33 ms (worst 32.99 ms). Note: the spike prototypes measured idle private memory with ~103–144 MB **before** stripping debug/feature overhead or comparing equivalent shell states; a real slim shell must be re-measured in R1.

### Screenshot observations

- `artifacts/ui-spike/shots/egui-light.png` & `egui-dark.png`: clean crisp layout and Light/Dark switch; **`321`** instead of **`123`** confirms egui 0.38.1 does not apply BiDi reordering to mixed Urdu + digits out of the box.
- `artifacts/ui-spike/shots/slint-light.png`: clean Urdu shaping with **`123`** in exact LTR order; the inner progress bar rectangle needed `x: 0px` (fixed in `spike.slint`); owner's floating toolbar overlapped the top-right during `CopyFromScreen`.
- `artifacts/ui-spike/shots/iced-light.png`: clean Urdu shaping with **`123`** in exact LTR order via `cosmic-text` with zero manual font loading; zero UIA elements.
- `artifacts/ui-spike/shots/tauri-light.png`: best Urdu rendering (`dir="auto"` right-aligned, clean shaping, **`123`** correct); spike HTML had a CSS positioning overlap inside the virtualized list viewport.

## 3. Nine-item weighted scorecard (`FPM_Master_Plan_v10.md` §6)

Each criterion is scored **0–5** and multiplied by its §6 weight. Maximum total: **150**.

| # | Criterion (weight) | egui 0.38.1 | Slint 1.19.1 | iced 0.14.0 | Tauri 2.13.1 |
|---|---|---:|---:|---:|---:|
| 1 | UIA exposure for `tools/audit-*-uia.ps1`, named controls, focus order [×5] | 4 (**20**) | 4 (**20**) | 0 (**0**) | 5 (**25**) |
| 2 | Urdu text shaped + RTL/BiDi correct [×4] | 1 (**4**) | 4 (**16**) | 4 (**16**) | 5 (**20**) |
| 3 | Custom title bar, Snap Layouts + flyout mode, DWM corners, DPI [×4] | 2 (**8**) | 2 (**8**) | 2 (**8**) | 2 (**8**) |
| 4 | Frame pacing (60 Hz), 10k-row scroll without frame > 33 ms [×4] | 5 (**20**) | 3 (**12**) | 3 (**12**) | 3 (**12**) |
| 5 | Animation kit (spring/ease, reduced motion), hover effects [×3] | 4 (**12**) | 5 (**15**) | 3 (**9**) | 5 (**15**) |
| 6 | Text editing (IME, selection, undo) for Documents [×3] | 2 (**6**) | 3 (**9**) | 2 (**6**) | 5 (**15**) |
| 7 | Theme token pipeline (Light/Dark/high contrast), SVG icons [×3] | 4 (**12**) | 4 (**12**) | 4 (**12**) | 5 (**15**) |
| 8 | Binary size, build time, idle memory [×1] | 4 (**4**) | 4 (**4**) | 3 (**3**) | 2 (**2**) |
| 9 | Reuse of MDM's UI code under FPM theme [×3] | 5 (**15**) | 1 (**3**) | 1 (**3**) | 1 (**3**) |
| | **Total (max 150)** | **101** | **99** | **69** | **115** |

## 4. Recommendation (for owner decision Q-V10-01)

- **Raw highest weighted score:** **Tauri 2.13.1 + WebView2 (115 / 150)**. However, plan §6 notes Tauri is **not a "fully Rust UI"** (HTML/CSS/JS front end), carries **143.8 MB private / 292.8 MB WS** across 7 processes, enlarges the attack surface (L22), and cannot reuse MDM's `egui` UI code.
- **Recommended pure-Rust option:** **`egui` / `eframe` 0.38.1 (101 / 150)** — beats Slint by 2 points on the §6 scorecard specifically because of **MDM UI reuse [×3]** and **measured 0 > 33 ms frame pacing**, while passing UIA `InvokePattern` and keeping a 6.88 MB binary. **Mandatory mitigation before R1:** port a BiDi/DirectWrite layer (the exact approach MDM itself uses with `unicode-bidi` + `DirectWrite` + `egui_system_font_provider`) so Urdu + digits never reverse `123` → `321`.
- **Strong alternative pure-Rust option:** **`Slint` 1.19.1 (99 / 150)** — fastest native Rust startup (**1,021 ms**), lowest idle private (**103.5 MB**), **correct Urdu + `123` out of the box**, and declarative XAML-like animations. Choose Slint if you prefer skipping BiDi plumbing and don't need to reuse MDM's `egui` widgets (note: confirm GPL-3.0-only vs Royalty-free 2.0 terms).
- **Not recommended:** **`iced` 0.14.0 (69 / 150)** — fails the highest-weighted gate (`0` UIA elements, no AccessKit feature).

## 5. Not checked

- Owner's previous **40 Hz** display mode (current panel reports **60 Hz**).
- Custom title-bar Win32 `WM_NCHITTEST` subclassing for Snap Layouts (`HTMAXBUTTON`) vs FPM maximize flyout (`HTCLIENT`), DWM rounded corners, and per-monitor DPI transitions.
- Full RTL mirrored layouts, IME composition (Urdu/CJK), Windows high-contrast theme, and Narrator/NVDA screen-reader sessions.
- CSV scroll/scan frame pacing for Slint, iced, and Tauri 2 (only egui emitted `egui-scan.csv` and `egui-scroll.csv`).
- Clean cold build times for egui and slint (only incremental logs were preserved from the earlier run).
- Actually compiling/reusing any MDM `mdm-app` widget module under FPM tokens.
- Slint Royalty-free 2.0 full legal text review by counsel.
- Tauri 2 CSP/script lockdown and IPC security hardening (L22).
