<p align="center"><img src="docs/images/banner.png" alt="FPM banner" width="800"></p>

<p align="center"><img src="docs/images/logo.svg" width="160" alt="FPM emblem"></p>

# FPM

**A local-first Windows 10/11 PC manager for cleanup, memory, storage, protection and opt-in Windows/Android debloat.**

<p align="left">
  <a href="https://github.com/farmanullah1/FPM/releases"><img alt="Release" src="https://img.shields.io/github/v/release/farmanullah1/FPM"></a>
  <a href="https://github.com/farmanullah1/FPM/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/farmanullah1/FPM/total"></a>
  <a href="https://github.com/farmanullah1/FPM"><img alt="Build" src="https://img.shields.io/github/actions/workflow/status/farmanullah1/FPM/ci.yml?branch=main"></a>
  <a href="https://github.com/farmanullah1/FPM/actions/workflows/ci-rust-port.yml?query=branch%3Arust-port"><img alt="Rust port CI" src="https://img.shields.io/github/actions/workflow/status/farmanullah1/FPM/ci-rust-port.yml?branch=rust-port&label=rust-port"></a>
  <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue"></a>
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%2010%2F11-0078D4">
  <img alt=".NET" src="https://img.shields.io/badge/.NET-10-512BD4">
  <a href="CONTRIBUTING.md"><img alt="PRs welcome" src="https://img.shields.io/badge/PRs-welcome-brightgreen"></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/home-dark.png">
    <img src="docs/images/home-light.png" alt="FPM Home at the default 460x680 window, Light theme" width="460">
  </picture>
</p>

## Contents

- [Features](#features)
- [Status](#status)
- [Screenshots](#screenshots)
- [Download and install](#download-and-install)
- [Quick start](#quick-start)
- [Safety model](#safety-model)
- [Build from source](#build-from-source)
- [Architecture](#architecture)
- [Rust port](#rust-port)
- [Project structure](#project-structure)
- [Contributing](#contributing)
- [Roadmap](#roadmap)
- [FAQ and troubleshooting](#faq-and-troubleshooting)
- [Privacy](#privacy)
- [Licence](#licence)
- [Acknowledgements](#acknowledgements)
- [Disclaimer](#disclaimer)

## Features

FPM is a native C# / WPF application built around a **preview, approval, apply, verify, log and undo** safety model.
It uses real system measurements and keeps local state under `%LOCALAPPDATA%\FPM`.

**Home and Boost** — one status card per job, a Boost button whose rocket animation stays inside the button, and
measured memory and temporary-file figures instead of estimates.

**Health check** — a separate landscape window that runs seven read-only stages, can be cancelled into an
*Incomplete* report, and turns its findings into one review before anything is cleaned.

**Deep cleanup and One-Click Cleanup** — a portrait window with a mode chooser (One-Click, Quick, AI & Developer,
Browser & Apps, Windows, Custom), a numbered review with per-row tiers, a single Confirm, and a report with the real
before/after free space plus quarantine restore.

**Storage** — drive usage with a segmented breakdown, and a Disk analysis window with Map, Treemap, Growth and
Drive health tabs.

**Apps and Process** — an Apps hub (Process management, Deep uninstall, Store, Startup apps, App updates),
a Process page with Apps, Background and Memory tabs, and a Deep uninstall page that reads the real uninstall
registry and reviews leftovers.

**Memory** — physical, available and commit figures, graceful per-app relief, and snapshots.

**Protection and Troubleshoot** — Defender and Windows Update status, network and pop-up checks, plus a Troubleshoot
page whose fixes run as typed, confirmed helper commands.

**AI Tools and the desktop toolbar** — local tools (file hashing, image resize, unit conversion, text cleanup, colour
picker, Windows OCR), Capture & Act, and a dockable toolbar with a live memory ring, upload/download rates and an
editable set of metrics and tools.

**Restore and Undo** — a combined timeline of every FPM change with its real undo path, plus startup, hosts, Android
and restore-point entries.

**Agents** — read-only discovery of AI agents and IDEs, cache cleanup routed through the normal review, and a redacted
footprint report.

**Audio Guard (opt-in)** — off by default and hidden until enabled in Settings → Features. It watches for the
earphone disconnect you choose, mutes the apps you picked, restores what FPM muted, shows battery status with honest
`Unavailable` reasons, and keeps an undo journal.

**Downloads** — a built-in download manager backed by FPM's own Rust engine (`fpm-downloads.exe`): queue, browser
integration and Mark-of-the-Web handling. The advanced engine features are listed honestly under [Status](#status).

**Debloat (opt-in)** — Windows debloat is a typed catalog port of Win11Debloat behaviour and Android debloat uses a
typed first-party package catalog over ADB, with an optional UAD list file you can import yourself (never bundled or
downloaded). Both stay **off and invisible** until enabled in Settings → Features.

**Privacy** — no telemetry, no account, no background polling.

## Status

Checked 2026-12-22 against the code, `docs/readiness/FEATURE_AUDIT.md` and the plan's "planned, not built" list
(`FPM_Master_Plan_v10.md` §1.1). "Built" means the feature exists in the current C# v1.0.0 tree; some destructive
live paths were not exercised in the audit and are marked **PARTIAL** with evidence in the audit matrix.

| Area | State |
|---|---|
| C# app v1.0.0 (.NET 10 / WPF) — Home, Health check, Deep cleanup, Storage, Apps/Process/Deep uninstall/Startup, Memory, Protection/Troubleshoot, Toolbox/toolbar, Restore/Undo, Agents, Audio Guard, Downloads page + engine, opt-in Debloat, Settings, Feedback | **Built** and audited; every existing row in `FEATURE_AUDIT.md` has measured evidence (0 `Not checked` cells; several rows remain **PARTIAL** where a destructive live action was not induced safely) |
| Installer (`installer.iss`, `build-installer.ps1`) | **Build green** (Inno Setup 6.7.3, V10-03, version 1.0.0, checksums verified); clean-machine install/upgrade/uninstall test is **pending** (owner) |
| Downloads manager — advanced features | **Not integrated**: video/gallery downloads (yt-dlp/ffmpeg/gallery-dl), torrents, scheduler UI, bandwidth UI, link grabber, site rules UI, mirrors UI, statistics, mini mode, local API/MCP/CLI, import/export, update flow |
| About page | **Partial**: logo and name shown; contact email is hidden until the owner supplies one |
| Rust port (branch `rust-port`, pre-release line `v2.0.0-alpha.N`) | **In progress**: existing download-sidecar crates plus `fpm-win`, `fpm-golden`, `fpm-bench` and `fpm-alpha` (alpha identity and one-way v1 data import); Rust UI toolkit decision pending; no Rust UI or alpha installer yet |
| Deep Cleaner v2 (orphan scan, wider scope, rule/score "AI") | **Planned, not built** |
| Process v2 (app icons, grouping, insights) | **Planned, not built** |
| Maximize hover sizes, Toolbar v2, popup/scroll polish | **Planned, not built** (the v8 toolbar exists) |
| Organizer (favorites, modes, timeline) | **Planned, not built** (models only) |
| Toolbox v2 | **Planned, not built** beyond the 25 tools audited in v9 |
| Documents suite (editing, 17 families) | **Planned, not built** (placeholder removed in V10-00) |
| More cleanup features CL16–CL32 | **Planned, not built** |
| FPM's own auto-update | **Planned, not built** (only winget updates for other apps exist) |

## Screenshots

Every image below is a real capture of the running app, stored in [`docs/images/`](docs/images/). No mockups.

| Home (Light) | Home (Dark) | Storage |
|---|---|---|
| <img src="docs/images/home-light.png" alt="FPM Home in Light theme" width="300"> | <img src="docs/images/home-dark.png" alt="FPM Home in Dark theme" width="300"> | <img src="docs/images/storage-light.png" alt="FPM Storage in Light theme" width="300"> |

| Memory | Toolbar (docked) | Debloat — Windows |
|---|---|---|
| <img src="docs/images/memory-light.png" alt="FPM Memory page in Light theme" width="300"> | <img src="docs/images/toolbar-docked.png" alt="FPM desktop toolbar docked to a screen edge" width="300"> | <img src="docs/images/debloat-windows-light.png" alt="FPM Windows Debloat in Light theme" width="300"> |

| Debloat — Android | | |
|---|---|---|
| <img src="docs/images/debloat-android-light.png" alt="FPM Android Debloat in Light theme" width="300"> | | |

**Not captured yet, so not shown:** the Health check window (running and result), the Deep cleanup review and report,
the Process page, the Disk analysis window, the floating toolbar, the Settings page and the installer wizard. They are
listed here as missing rather than replaced with a drawing. Older captures from an earlier layout live in
[`app/screenshots/`](app/screenshots/) and are not used in this README.

Some platforms or devices intentionally show **Unavailable** instead of a fabricated value.

## Download and install

v1.0.0 is published on [Releases](https://github.com/farmanullah1/FPM/releases) and contains:

- `FPM-Setup-1.0.0.exe` — x64 Inno Setup installer (built with Inno Setup 6.7.3, V10-03; checksums verified)
- `FPM-portable-1.0.0.zip` — portable build containing `portable.flag`
- `SHA256SUMS.txt` — SHA-256 checksums
- `sbom.cdx.json` — CycloneDX 1.5 SBOM of the resolved NuGet packages; regenerate with
  `powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\generate-sbom.ps1`
- no build-provenance attestation is attached to v1.0.0; verify the SHA-256 against `SHA256SUMS.txt`

The owner's clean-machine install/upgrade/uninstall test is still pending (see [Status](#status)).

1. Download `FPM-Setup-1.0.0.exe` from [Releases](https://github.com/farmanullah1/FPM/releases).
2. Verify it before running:

   ```powershell
   Get-FileHash .\FPM-Setup-1.0.0.exe -Algorithm SHA256
   ```

   The hash must match the line for that file in `SHA256SUMS.txt`.
3. Run the setup and choose **for all users** (needs elevation, installs to `C:\Program Files\FPM`) or
   **only for me** (no elevation, installs to `%LOCALAPPDATA%\Programs\FPM`).

Silent and scripted installs:

```powershell
FPM-Setup-1.0.0.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CURRENTUSER
FPM-Setup-1.0.0.exe /VERYSILENT /TASKS="desktopicon"
```

Portable use: unpack `FPM-portable-1.0.0.zip` anywhere and run `FPM.exe`; the bundled `portable.flag` keeps every
write under `.\Data` and leaves the registry and `%LOCALAPPDATA%\FPM` untouched.

Uninstall from **Settings → Apps → Installed apps** or `unins000.exe` in the install folder. An interactive
uninstall asks whether to delete `%LOCALAPPDATA%\FPM` (settings, logs and app data); choose **Yes** for a clean slate
or **No** to keep them. Silent uninstall never deletes them. A legacy `%LOCALAPPDATA%\FarmanullahPCManager` folder
from older builds is not removed.

Earlier builds were round-tripped per user on the dev PC: silent install, upgrade over the older 3.23.3.0 build (one
entry, settings kept) and silent uninstall all exited 0. The current v1.0.0 build compiled cleanly (V10-03) and its
checksums pass; a clean-machine round trip is still pending. The **Rust port** will ship only as GitHub pre-releases
tagged `v2.0.0-alpha.N` with its own AppId, install folder `FPM Alpha` and data folder `%LOCALAPPDATA%\FPM Alpha`, so
a v1.0.x install is never overwritten — see [`docs/dev/ALPHA_POLICY.md`](docs/dev/ALPHA_POLICY.md).

### Unsigned installer

FPM's releases are **not code-signed**: a certificate costs money every year and this project does not have one, so
Windows cannot tell you who built the file. That is exactly why every release ships `SHA256SUMS.txt` — the hash is
the proof, and it is the only one you should trust.

1. Download the setup **and** `SHA256SUMS.txt` from the same release page.
2. Compare them:

   ```powershell
   Get-FileHash .\FPM-Setup-1.0.0.exe -Algorithm SHA256
   ```

   The `Hash` value must equal the line for that file in `SHA256SUMS.txt`. On Linux or macOS:
   `sha256sum -c SHA256SUMS.txt`.
3. If the hash does **not** match, delete the file and download it again; if it still does not match, do not run it
   and open an issue.
4. On first run Windows SmartScreen may show **"Windows protected your PC"** because the publisher is unknown.
   Choose **More info**, check that the file name and hash are the ones from the release, then **Run anyway**.

What signing would change: SmartScreen would show the publisher's name and the warning would disappear after
reputation builds. Until then, the checksum is the guarantee, and a mirror that does not publish one should not be
used. Never run an FPM build from a third party that you cannot verify this way.

If you build from source yourself, the same checksum recipe proves your build matches a published one. v1.0.0 has
no build-provenance attestation attached, so `gh attestation verify` will not find one; the SHA-256 check against
`SHA256SUMS.txt` is the verification for this release.

## Quick start

1. Open FPM; the first run offers **Show me around** (a nine-step tour) or **Skip**.
2. Press **Boost** on Home to release safe temporary files; the first run asks once and can remember your choice.
3. Open **Health check** to run the seven read-only stages, then review what it offers to clean.
4. Use **Deep cleanup** for a numbered review of everything else, with one Confirm.
5. Press `Ctrl+K` for the command palette, or `Ctrl+/` for the keyboard shortcuts.

## Safety model

1. **Scan** is read-only.
2. **Review** shows the exact typed change and risk.
3. **Approve** is explicit and destructive confirmations stay modal.
4. **Apply** uses closed helper commands and validates every id/path.
5. **Verify** re-reads state.
6. **Log** records the result; snapshots or reinstall guidance support undo.

FPM does not delete Microsoft PC Manager files, protected Windows processes or Android denylisted packages silently.
Android package removal requires the user to acknowledge the warning, and Unsafe packages require Expert mode plus
exact package confirmation. An action that cannot be undone says so before you approve it.

## Build from source

Prerequisites on Windows 10/11 x64:

- **.NET SDK 10** for the C# app and tests.
- **Rust** with the toolchain pinned in [`rust/rust-toolchain.toml`](rust/rust-toolchain.toml) (1.100.0, with
  `rustfmt` and `clippy`), plus the MSVC C++ build tools and Windows SDK that the vendored engine's C dependencies
  (`rquickjs`, `aws-lc-sys`) compile with. Details: [`docs/dev/BUILD_RUST.md`](docs/dev/BUILD_RUST.md).
- **Inno Setup 6** (`ISCC.exe`) only for building the installer.
- **Python 3** for the repository gates and tool tests.

C# app and tests:

```powershell
git clone https://github.com/farmanullah1/FPM.git
cd FPM
dotnet restore app/PCManager.sln
dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore
dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false
dotnet run --project app/src/PCManager/PCManager.csproj
```

Rust workspace (from `rust/`):

```powershell
cargo fmt --check
cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings
cargo clippy -p mdm-engine -p mdm-labserver --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
cargo audit
```

Repository gates (from the repo root):

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\lint-xaml.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\contrast-check.ps1
dotnet run --project tools/IconGen -- --check
python tools/repo-audit.py
python tools/ignore-check.py
python -m unittest discover -s tools/tests
python tools/unsafe-check.py --root .
```

Release packaging (needs Inno Setup 6; runs the C# and Rust tests, publishes, builds the setup and portable zip,
checksums and the SBOM into `installer-output\`):

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\build-installer.ps1 -Portable
```

All builds and gates must pass with **0 warnings and 0 errors**. Never raise a lint baseline or weaken a test to make
a change pass. More contributor detail is in [`CONTRIBUTING.md`](CONTRIBUTING.md).

## Architecture

```text
FPM.exe (C# WPF shell, .NET 10)
  ├─ Core / Services / ViewModels / Views (in-process MVVM, typed models)
  ├─ FPM.Helper.exe (separate elevated helper; typed commands over a named pipe)
  ├─ fpm-downloads.exe (Rust sidecar: download engine, MIT/GPL components listed in notices)
  ├─ browser extension (Chromium / Firefox) ── native messaging ── fpm-nmhost.exe
  ├─ contracts/v1 (JSON contracts shared by C# and Rust) + data/ (rules, catalogs, feature registry)
  └─ %LOCALAPPDATA%\FPM (settings, quarantine, journals, logs, undo history)

Rust workspace (rust/): existing sidecar crates (framing, ipc, atomic, store, motw, pipe, sidecar,
nmhost) + fpm-win (the only crate allowed unsafe), fpm-golden, fpm-bench, fpm-alpha, and the
vendored MDM engine/labserver. Port crates (fpm-core, fpm-rules, fpm-cleanup, fpm-system, …) are
planned in docs/dev/CRATES.md; behaviour stays in the C# oracle until the parity gate passes.
```

## Rust port

The Rust rewrite is developed on the `rust-port` branch; `main` stays the stable C# v1.0.x line. The plan is
[`FPM_Master_Plan_v10.md`](FPM_Master_Plan_v10.md), the inventory is
[`docs/dev/RUST_PORT_NOTES.md`](docs/dev/RUST_PORT_NOTES.md) and the crate map is
[`docs/dev/CRATES.md`](docs/dev/CRATES.md).

- **Parity gate:** the C# app is the oracle. Shared data and JSON contracts stay compatible, and golden vectors
  exported from C# are replayed by the Rust crates (law L36; format in `contracts/golden/README.md`). The merge
  checklist is [`docs/templates/PARITY.md`](docs/templates/PARITY.md) and intended differences go in
  [`docs/templates/PORT_DIFFERENCES.md`](docs/templates/PORT_DIFFERENCES.md).
- **Alpha beside stable:** pre-releases are `v2.0.0-alpha.N`, marked "pre-release" on GitHub, with a different Inno
  `AppId`, install folder `FPM Alpha` and data folder `%LOCALAPPDATA%\FPM Alpha`. The alpha imports a **copy** of v1
  data one way and never writes to `%LOCALAPPDATA%\FPM`. Rules and the verified import are in
  [`docs/dev/ALPHA_POLICY.md`](docs/dev/ALPHA_POLICY.md) and `rust/crates/alpha`.
- **UI toolkit:** four candidates were built and measured in the timeboxed spike
  ([`docs/dev/UI_FRAMEWORK_SPIKE.md`](docs/dev/UI_FRAMEWORK_SPIKE.md)); the owner's choice is still open, so no Rust
  UI exists yet.
- **Network and `unsafe`:** only allow-listed crates may use the network (the Downloads engine, update checks you
  start, loopback local AI); everything else is tested network-free. `unsafe` is forbidden workspace-wide except in
  the audited `fpm-win` crate.

## Project structure

```text
app/src/Core/       typed models and platform-independent logic
app/src/Services/   system, cleanup, Android and sensor services
app/src/ViewModels/ page and shell MVVM
app/src/PCManager/  WPF shell and XAML
app/src/Helper/     requireAdministrator typed helper
app/tests/          xUnit safety and behavior tests
rust/               Rust workspace: download sidecar, fpm-win, fpm-golden, fpm-bench, fpm-alpha
contracts/          shared JSON contracts and golden vectors
data/               rules, Windows debloat catalog, feature registry, i18n
tools/              lint, contrast, icon generation, SBOM, security and size gates
docs/               plan evidence, dev notes, legal notices, templates, real screenshots
installer.iss       Inno Setup script (repo root; built by build-installer.ps1)
```

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for prerequisites, build/test commands and code style. Every commit must be
signed off (`git commit -s`, Developer Certificate of Origin), keep the safety rules and include focused tests and
fresh evidence. Security reports follow [`SECURITY.md`](SECURITY.md), not a public issue.

## Roadmap

- Confirm the owner's clean-machine install/upgrade/uninstall test for v1.0.0 (still pending).
- Decide the Rust UI toolkit and continue the port crate by crate with the parity gate; first alpha pre-release after
  a Rust UI and separate alpha installer exist.
- Sign the installer and `FPM.exe` once a certificate is available.
- Hardware sensor support for CPU/GPU temperature, which needs an owner decision on the driver.
- Remaining accessibility evidence: screen-reader speech, 150/200 % display scaling, and a live virtual-desktop run.

## FAQ and troubleshooting

- **SmartScreen:** verify the SHA-256 checksum and use a signed installer when available.
- **Does FPM work offline?** Yes. Every feature except the Downloads engine you start, manual update checks you
  click, and the optional loopback-only local AI helper works with no network.
- **Where are my settings?** `%LOCALAPPDATA%\FPM` for the installed app, or `.\Data` beside `FPM.exe` in portable
  mode. The Rust alpha uses its own `%LOCALAPPDATA%\FPM Alpha` folder.
- **What is the alpha?** Pre-release Rust builds tagged `v2.0.0-alpha.N`, installed side by side with a different
  AppId and folder; they copy (never move or edit) v1 data on request. See
  [`docs/dev/ALPHA_POLICY.md`](docs/dev/ALPHA_POLICY.md).
- **ADB missing:** set an adb path or accept the pinned platform-tools download.
- **No sensor value:** FPM reports `Unavailable` with a reason; no live reading is invented.
- **UAC prompt:** decline or close it to leave the operation unchanged.
- **Portable mode:** a `portable.flag` beside `FPM.exe` (or `--portable`) puts every write under `.\Data` and leaves
  the registry and `%LOCALAPPDATA%\FPM` untouched. If that folder is not writable, FPM states why and stays on its
  per-user data folder instead of switching silently.
- **Debloat is missing from the rail:** it is off by default; enable it in Settings → Features.
- **Audio Guard is missing from the rail:** it is off by default; enable it in Settings → Features.

## Privacy

FPM has no telemetry and no account requirement. Settings, logs, snapshots and cleanup evidence stay under
`%LOCALAPPDATA%\FPM` (or `.\Data` in portable mode). Android action logs hash the device serial rather than storing
the raw serial. The only network users are the ones in
[`docs/legal/NETWORK_ALLOWLIST.md`](docs/legal/NETWORK_ALLOWLIST.md): the Downloads engine for the URLs you add,
manual "Check for updates" actions you click, and the optional local AI helper on `127.0.0.1` only. Everything else is
network-free by test.

## Licence

FPM is licensed **GPL-3.0-or-later**; see [`LICENSE`](LICENSE). The privacy note is in [`PRIVACY.md`](PRIVACY.md).

## Acknowledgements

- [Win11Debloat](https://github.com/Raphire/Win11Debloat) (MIT) — the Windows debloat catalog is a typed port of its
  behaviour; no script is executed.
- [Universal Android Debloater](https://github.com/Universal-Debloater-Alliance/universal-android-debloater-next-generation)
  (GPL-3.0-only) — earlier reference only; no UAD code or list is bundled. FPM rebuilds the features first-party and
  lets you import a UAD list file yourself.
- [Mister Download Manager](https://github.com/anefzaoui/misterdownloadmanager) (GPL-3.0-or-later) — its download
  engine and loopback test server are vendored under `rust/crates/engine` and `rust/crates/labserver` with the
  upstream commit and local changes recorded in `rust/UPSTREAM.md`; QuickJS (MIT) and AWS-LC/OpenSSL notices are in
  `THIRD_PARTY_NOTICES.md`.
- Audio Guardian — the owner's own earlier audio-mute app (MIT); Audio Guard is a first-party reimplementation, no
  upstream binary or source is bundled.
- Read-only reference snapshots used for catalog and behaviour checks are recorded in
  [`docs/legal/REFERENCE_SNAPSHOTS.md`](docs/legal/REFERENCE_SNAPSHOTS.md); none is built or executed by FPM.
- Every third-party component and its licence is listed in [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).

All FPM branding and artwork are original. No Microsoft or Google code, icons or branding are redistributed.

## Disclaimer


FPM is not affiliated with, endorsed by, or supported by Microsoft or Google. Windows and Microsoft PC Manager are
trademarks of Microsoft Corporation; Android is a trademark of Google LLC. Use FPM at your own risk: it changes
system state only after your explicit confirmation and keeps an undo path, but you remain responsible for the
changes you approve.
