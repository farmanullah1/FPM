# Build status snapshot

Snapshot date: **2026-12-18**. Branch: **`main`** at base commit **`2f8ed21`** (plus this docs
handoff commit). This file records only what was executed on this development machine. Full card
evidence and every "not checked" list are in `docs/readiness/PROGRESS_LOG.md`; the live handoff is
`AGENT_STATE.md`.

## Gates (fresh run for this snapshot)

| Gate | Command | Result |
|---|---|---|
| Build (Debug) | `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings, 0 errors** |
| Build (Release) | `dotnet build app/PCManager.sln -c Release --no-restore -nodeReuse:false -m:1 -warnaserror` | **0 warnings, 0 errors** |
| Tests | `cd app && NO_PROXY=127.0.0.1,localhost dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | **1123 passed**, 0 failed, `net10.0-windows` |
| XAML lint | `powershell -NoProfile -ExecutionPolicy Bypass -File tools/lint-xaml.ps1 -Strict` | **0** literal spacing/colour values above the baseline |
| Internationalization | `powershell -NoProfile -ExecutionPolicy Bypass -File tools/lint-i18n.ps1` | **82 XAML files; 1177 keys resolve; 0 literals** |
| Contrast | `powershell -NoProfile -ExecutionPolicy Bypass -File tools/contrast-check.ps1` | every documented pair meets its ratio in Light and Dark |
| Icons | `dotnet run --project tools/IconGen -- --check` | **113 icons, 213 geometries, up to date** |
| Repo audit | `python tools/repo-audit.py` | **0 errors** (264 wording-review warnings) |
| Ignore check | `python tools/ignore-check.py` | **0 problems** (1134 source files) |
| Audit-tool tests | `python -m unittest tools/tests/test_audit_tools.py` | **4 / 4 passed** |
| Rust format | `cd rust && cargo fmt --check` | pass |
| Rust tests | `cd rust && cargo test --workspace` | pass (exit 0) |
| Rust lint | `cd rust && cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings` | pass |
| Rust supply chain | `cargo deny check`; `cargo audit` | **Not run** — tools are not installed on this PC |

Toolchain: .NET SDK 10.0.404; six C# projects under `app/` plus the Rust workspace under `rust/`
(pinned 1.100.0); Windows PowerShell 5.1; Git 2.56.0; 1310 tracked files at the base commit.

## Identity in this build

- Assembly `FPM`; version **`1.0.0`** from `app/Directory.Build.props` (single source of truth).
- Data root `%LOCALAPPDATA%\FPM`; portable `.\Data`; dev instance `%LOCALAPPDATA%\FPM-dev`.
- Installer script is `installer.iss` at the repo root; build entry is `build-installer.ps1`.

## Live UI checks (fresh run)

| Check | Result |
|---|---|
| `tools/smoke.ps1` | **3 / 3 cycles passed** (Light 360, Dark 640, Light 1280) |
| `tools/a11y-smoke.ps1` | passed — 0 unnamed focusable on sampled surfaces |
| `tools/audit-features-uia.ps1` | **32 / 32 rows** in 2 consecutive runs — 16 pages × Light/Dark × 4/4 widths, 0 unnamed |
| `tools/audit-reduced-motion-uia.ps1` | **32 / 32 rows PASS** — all pages, Light/Dark, 0 unnamed, responsive |
| `tools/audit-keyboard-uia.ps1` | **32 / 32 rows PASS** — 20 Tab presses per page/theme stayed inside, 0 null focus |
| `tools/audit-dialogs-uia.ps1` | **92 / 92 rows** — Onboarding, ExitDialog and 11 pop-outs; 0 unnamed, 0 out-of-bounds, focus inside all |
| `tools/audit-popups-uia.ps1` | **18 / 18 rows** — Command Palette and Help sheet; 0 unnamed, in bounds, Esc closes, empty state passes |
| `docs/readiness/FEATURE_AUDIT.md` | **0 status cells** marked `Not checked`; remaining `PARTIAL` results list future or unsafe live flows |

## Not executed in this snapshot

Not claimed: `cargo deny`, `cargo audit`, a fresh Inno Setup installer build (`ISCC.exe` is not
installed), owner-gated history rewrite (V9-01b), tag/merge/PR/release and GitHub settings, the
`docs/legal/DOC_LIBS.md` and `docs/readiness/HISTORY_REWRITE.md` templates, live browser/device/
hardware/network/elevated/destructive flows, and a new human visual review of screenshots or
animations. See `docs/readiness/HANDOFF_VERIFICATION.md` and `docs/readiness/PROGRESS_LOG.md`.
