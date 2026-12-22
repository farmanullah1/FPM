<p align="center"><img src="docs/images/logo.svg" width="160" alt="FPM emblem"></p>

# FPM

**A local-first Windows 10/11 PC manager for cleanup, memory, storage, protection and opt-in Windows/Android debloat.**

<p align="left">
  <a href="https://github.com/farmanullah1/FPM/releases"><img alt="Release" src="https://img.shields.io/github/v/release/farmanullah1/FPM"></a>
  <a href="https://github.com/farmanullah1/FPM/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/farmanullah1/FPM/total"></a>
  <a href="https://github.com/farmanullah1/FPM"><img alt="Build" src="https://img.shields.io/github/actions/workflow/status/farmanullah1/FPM/ci.yml?branch=main"></a>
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
- [Screenshots](#screenshots)
- [Download and install](#download-and-install)
- [Quick start](#quick-start)
- [Safety model](#safety-model)
- [Build from source](#build-from-source)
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

**Apps and Process** — an Apps hub (Process management, Deep uninstall, Microsoft Store, Startup apps, App updates),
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

**Debloat (opt-in)** — Windows debloat is a typed catalog port of Win11Debloat behaviour and Android debloat uses a
typed first-party package catalog over ADB, with an optional UAD list file you can import yourself (never bundled or
downloaded). Both stay **off and invisible** until enabled in Settings → Features.

**Privacy** — no telemetry, no account, no background polling.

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
listed here as missing rather than replaced with a drawing.

Some platforms or devices intentionally show **Unavailable** instead of a fabricated value.

## Download and install

Release artifacts, when produced:

- `FPM-Setup-x.y.z.exe` — x64 Inno Setup installer
- `FPM-portable-x.y.z.zip` — portable build containing `portable.flag`
- `SHA256SUMS.txt` — SHA-256 checksums
- `sbom.cdx.json` — CycloneDX 1.5 SBOM of the resolved NuGet packages; regenerate with
  `powershell -NoProfile -ExecutionPolicy Bypass -File .\tools\generate-sbom.ps1`

1. Download `FPM-Setup-x.y.z.exe` from [Releases](https://github.com/farmanullah1/FPM/releases).
2. Verify it before running:

   ```powershell
   Get-FileHash .\FPM-Setup-x.y.z.exe -Algorithm SHA256
   ```

   The hash must match the line for that file in `SHA256SUMS.txt`.
3. Run the setup and choose **for all users** (needs elevation, installs to `C:\Program Files\FPM`) or
   **only for me** (no elevation, installs to `%LOCALAPPDATA%\Programs\FPM`).

Silent and scripted installs:

```powershell
FPM-Setup-x.y.z.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CURRENTUSER
FPM-Setup-x.y.z.exe /VERYSILENT /TASKS="desktopicon"
```

Portable use: unpack `FPM-portable-x.y.z.zip` anywhere and run `FPM.exe`; the bundled `portable.flag` keeps every
write under `.\Data` and leaves the registry and `%LOCALAPPDATA%\FPM` untouched.

Uninstall from **Settings → Apps → Installed apps** (or `unins000.exe /VERYSILENT` in the install folder). Settings
and logs under `%LOCALAPPDATA%\FPM` are kept so a reinstall keeps your choices.

The per-user installer has been verified end to end on a clean profile: silent install, upgrade over the older
3.23.3.0 build (one entry, settings kept) and silent uninstall all exit 0.

### Unsigned installer

FPM's releases are **not code-signed**: a certificate costs money every year and this project does not have one, so
Windows cannot tell you who built the file. That is exactly why every release ships `SHA256SUMS.txt` — the hash is
the proof, and it is the only one you should trust.

1. Download the setup **and** `SHA256SUMS.txt` from the same release page.
2. Compare them:

   ```powershell
   Get-FileHash .\FPM-Setup-x.y.z.exe -Algorithm SHA256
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
exact package confirmation.

## Build from source

```powershell
git clone https://github.com/farmanullah1/FPM.git
cd FPM
dotnet restore app/PCManager.sln
dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore
dotnet test app/tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false
dotnet run --project app/src/PCManager/PCManager.csproj
```

Release packaging (needs Inno Setup 6; writes setup, portable zip, checksums and the SBOM to `installer-output\`):

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\build-installer.ps1 -Portable
```

## Project structure

```text
app/src/Core/       typed models and platform-independent logic
app/src/Services/   system, cleanup, Android and sensor services
app/src/ViewModels/ page and shell MVVM
app/src/PCManager/  WPF shell and XAML
app/src/Helper/     requireAdministrator typed helper
app/tests/          xUnit safety and behavior tests
tools/              lint, contrast, icon generation, SBOM and UI probes
docs/readiness/     card plan and verified progress
installer.iss       Inno Setup script (repo root; built by build-installer.ps1)
```

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md). Reports and fixes should preserve the safety rules, include focused tests
and provide fresh build/test evidence.

## Roadmap

- Sign the installer and `FPM.exe` once a certificate is available.
- Publish the first GitHub Release (setup, portable zip, checksums, SBOM) and verify a download-and-install from it.
- Hardware sensor support for CPU/GPU temperature, which needs an owner decision on the driver.
- Remaining accessibility evidence: screen-reader speech, 150/200 % display scaling, and a live virtual-desktop run.

## FAQ and troubleshooting

- **SmartScreen:** verify the SHA-256 checksum and use a signed installer when available.
- **ADB missing:** set an adb path or accept the pinned Google platform-tools download.
- **No sensor value:** FPM reports `Unavailable` with a reason; no live reading is invented.
- **UAC prompt:** decline or close it to leave the operation unchanged.
- **Portable mode:** a `portable.flag` beside `FPM.exe` (or `--portable`) puts every write under `.\Data` and leaves
  the registry and `%LOCALAPPDATA%\FPM` untouched. If that folder is not writable, FPM states why and stays on its
  per-user data folder instead of switching silently.
- **Debloat is missing from the rail:** it is off by default; enable it in Settings → Features.

## Privacy

FPM has no telemetry and no account requirement. Settings, logs, snapshots and cleanup evidence stay under
`%LOCALAPPDATA%\FPM`. Android action logs hash the device serial rather than storing the raw serial.

## Licence

FPM is licensed **GPL-3.0-or-later**; see [`LICENSE`](LICENSE).

## Acknowledgements

- [Win11Debloat](https://github.com/Raphire/Win11Debloat) (MIT) — the Windows debloat catalog is a typed port of its
  behaviour; no script is executed.
- [Universal Android Debloater](https://github.com/Universal-Debloater-Alliance/universal-android-debloater-next-generation)
  (GPL-3.0) — earlier reference; no UAD code or list is bundled. FPM rebuilds the features first-party and lets you
  import a UAD list file yourself.
- Every third-party component and its licence is listed in [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).

All FPM branding and artwork are original. No Microsoft or Google code, icons or branding are redistributed.

## Disclaimer

FPM is not affiliated with, endorsed by, or supported by Microsoft or Google. Windows and Microsoft PC Manager are
trademarks of Microsoft Corporation; Android is a trademark of Google LLC. Use FPM at your own risk: it changes
system state only after your explicit confirmation and keeps an undo path, but you remain responsible for the
changes you approve.
