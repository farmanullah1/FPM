<!-- DRAFT for card V9-27. Replace the Screenshots section with real FPM captures (Light + Dark) from docs/images/.
     Do not use or reference screenshots of other companies' products. List a feature as available only after it ships. -->
# FPM — Farmanullah PC Manager

A free, open-source, privacy-first PC manager for Windows 10 and 11, built with WPF. Warm amber design, safe cleanup you can review and undo, and tools you use every day in one place.

> **Not affiliated with Microsoft.** FPM is an independent project. It does not use Microsoft code, art or trademarks.

## Highlights (available in the current build)
- **Home dashboard** with one-click Boost and clear status tiles.
- **Deep cleanup** that scans first, shows what it found and why, and deletes only what you approve — with quarantine and undo.
- **Startup and process managers** with a back-arrow page layout and pop-out windows.
- **Floating toolbar** with live system tiles that can stay on your desktop.
- **Optional debloat** tools for Windows and Android (off by default, hidden until enabled; **experimental** until verified on real devices).
- **No telemetry. No account.** See [PRIVACY.md](PRIVACY.md).

## Roadmap (not available yet)
Audio Guard (mute on earphone disconnect or low battery), a built-in Downloads manager, deeper cleanup of leftover files from uninstalled apps, richer Process view, and a document viewer/editor. See the plan in `docs/`.

## Install
Download `FPM-Setup-<version>.exe` (or the portable zip) from the **Releases** page and verify its SHA-256 against `SHA256SUMS.txt`:
```
Get-FileHash .\FPM-Setup-<version>.exe -Algorithm SHA256
```
> **Unsigned installer.** FPM v1.x installers are not code-signed, so Windows SmartScreen may warn. Choose *More info → Run anyway* only if the checksum matches.

## Build from source
```
dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore
cd app && dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false
powershell -NoProfile -ExecutionPolicy Bypass -File .\build-installer.ps1 [-Portable]
```
See [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/dev/RECOVERY.md](docs/dev/RECOVERY.md).

## Safety model
Scan (read-only) → review → explicit approval → typed action → verify → log → undo. FPM never touches Windows critical processes, never uses registry "cleaners" or RAM tricks, and never runs scripts it downloads.

## Author
![Farmanullah A. — Software Engineer](docs/branding/author-logo.png)

**Farmanullah A.** — Software Engineer · .NET, React.js & Docker
[Portfolio](https://farmanullah1.github.io/My-Portfolio) · [LinkedIn](https://linkedin.com/in/farmanullah-ansari) · [GitHub](https://github.com/farmanullah1)
<!-- Add the email link here once the owner supplies the address. -->

## Licence
GPL-3.0-or-later. Third-party components are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
