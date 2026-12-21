# Prerequisites, dependencies and required tools

Compatibility rule: **confirm the version on this machine before installing anything**; never
assume a tool exists. Baseline versions are in `BASELINE.md`.

## 1. Required for every card

| Tool | Required version | Compatibility check | Status |
|---|---|---|---|
| .NET SDK | 8.0.x or newer that can target net8.0 | `dotnet --list-sdks` shows 8.0.428 and 10.0.404 | ✅ |
| Windows PowerShell | 5.1+ | `powershell -NoProfile -Command "$PSVersionTable.PSVersion"` | ✅ |
| Git | 2.4x+ | `git --version` → 2.56.0 | ✅ |
| Windows 10/11 x64 | 10.0.19041+ for the shell's Windows SDK APIs | runtime check; product supports both | ✅ |
| Display at 100–200 % DPI | needed for U2/U10/W1 verification | currently only 125 % verified | ⚠️ gap |

## 2. Required for specific cards

| Card | Tool / dependency | Notes |
|---|---|---|
| U2/U3 | `tools/IconGen` (`dotnet run --project tools/IconGen -- --check`) | repo-local; no install |
| R2/R4 | `dotnet-project-licenses` or equivalent license report | optional; notices may be written manually from `dotnet list package` |
| R3 | **Inno Setup 6** (`iscc`) | not installed/verified yet; Windows-only |
| R3 | `dotnet publish -r win-x64 --self-contained true` | works with the installed SDK |
| R4 | GitHub Actions, `gh` CLI (optional for local release) | owner's account; never print tokens |
| R5 | screenshot capture script (UIA + PrintWindow) | repo-local `tools/` scripts, DPI-aware |
| D1–D5 | Win11Debloat reference source at `reference/win11debloat` | present, read-only |
| A1–A7 | Android platform-tools `adb` (user-consented download, Google-signed) | A1 pins **35.0.2** (`platform-tools_r35.0.2-win.zip`, SHA-256 `2975a3ea…300bb9`); never bundled; A1 tests use a fake runner, no device |
| A2 | UAD package list reference at `reference/universal-android-debloater` | pinned commit `11f27c671cba278d71296cdef4c5a5dba06add5e`; embedded GPL data SHA-256 `e25a5087…`; updates use the official raw GitHub URL only on explicit user action |
| T2 | `LibreHardwareMonitorLib` NuGet (MPL-2.0) | licence review required before adding |
| W2 | COM `IVirtualDesktopManager` | documented API only |
| R4 | `gitleaks` **8.30.1** via `tools/secret-scan.ps1` | Installed and checksum-verified; CI downloads the same pinned release |
| R4 | `actionlint` **1.7.12** | Installed for local workflow validation |
| V10-02 | `gitleaks` **8.30.1** | Installed via `tools/secret-scan.ps1` to `%LOCALAPPDATA%\FPM\tools\gitleaks\gitleaks.exe`; 497 commits, 0 leaks after `.gitleaks.toml` Spacing.xaml allowlist (2026-12-21) |
| V10-02 | `cargo-audit` **0.23.0** | Installed with `cargo install --locked cargo-audit` to `%USERPROFILE%\.cargo\bin`; run with `RUSTUP_TOOLCHAIN=stable` locally because the pinned 1.100.0 toolchain manifest is incomplete |
| V10-02 | `cargo-deny` **0.22.3** | Installed with `cargo install --locked cargo-deny`; same local toolchain note; `cargo deny check` exit 0 with 10 warnings |
| V10-02 | `gh` CLI | **Not installed**; remote checks use public GitHub API when unauthenticated |

## 3. NuGet and runtime dependencies already in use

Read from the solution (`dotnet list package` verifies exact resolved versions; pin there, do not
guess here):

- `CommunityToolkit.Mvvm` 8.3.x — MVVM source generators.
- `Microsoft.Extensions.DependencyInjection` 8.0.x — composition root.
- `Microsoft.Extensions.Hosting` abstractions where used.
- `System.Management` — WMI reads (sparingly).
- `xunit`, `Moq`, `FluentAssertions` — tests.
- `Microsoft.Toolkit.Uwp.Notifications` — toasts (verify presence before using).

Rules: add packages only with `dotnet add package <name>` and accept the resolved version; check
the licence against GPL-3.0-or-later compatibility; record new dependencies in
`THIRD_PARTY_NOTICES.md` (R2).

## 4. Install/verification procedure (before installing anything)

1. `command -v <tool>` / `Get-Command` → is it already present? Use the present version.
2. Read the version and compare with the requirement above.
3. Confirm the licence and redistribution terms (especially platform-tools, LibreHardwareMonitor,
   Inno Setup, and any code-signing service).
4. Install only if the card needs it, with an explicit, recorded command.
5. Re-run the version check and paste both outputs into `PROGRESS_LOG.md`.

## 5. Not to be installed or bundled

- Microsoft PC Manager files, the installer, or any Microsoft binary/asset.
- Win11Debloat's PowerShell script (port the data/logic instead).
- Google platform-tools in the repo or installer (download only after consent + Authenticode check).
- Rust, a second GUI toolchain, or a WPF UI package (`Wpf.Ui` is explicitly excluded).
- Telemetry/analytics SDKs.
