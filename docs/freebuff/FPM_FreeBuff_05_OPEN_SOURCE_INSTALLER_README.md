# 05 — OPEN SOURCE, .gitignore, INSTALLER, CI RELEASE, README (cards R1–R6)
Do **R1 early** (right after G0). Never push anything to GitHub yourself unless the owner confirms; prepare everything, run `gh` commands only if `gh auth status` shows the owner is logged in and the owner agreed. **Never store, print or commit tokens/keys.**

## R1 — Repo hygiene & `.gitignore` audit
1. Run `git status`, `git ls-files`, `git count-objects -vH`, and list files >1 MB (`git ls-files -z | xargs -0 ls -l` equivalent). Report in `docs/dev/REPO_AUDIT.md`.
2. **Must NOT be in the public repo** (add to `.gitignore`, then `git rm --cached -r <path>` for anything already tracked):
   - Proprietary/third-party material: `Microsoft PC Manager Installer.exe`, any installed Microsoft PC Manager files, REA outputs/screenshots of Microsoft's app (`REA_REFERENCE_AUDIT.md`, `/rea/`, sandbox artifacts), **the reference folders** containing Win11Debloat / UAD source (find exact names; ignore e.g. `/reference/`, `/refs/`), downloaded `platform-tools/`.
   - AI-agent working files: `AGENT_STATE.md`, `docs/freebuff/`, `FPM_Master_*.md` / `*_Master_Prompt*.md` prompt files (owner may opt in to publish them; default: ignored), `.antigravity/`, `.freebuff/`, `.omnirush/`, `.cursor/`, `.windsurf/`, `.codebuff/`, `.claude/`, `.gemini/`, `*.agent.log`.
   - Build/IDE output: `bin/`, `obj/`, `publish/`, `dist/`, `artifacts/`, `out/`, `.vs/`, `.idea/`, `*.user`, `*.suo`, `*.userprefs`, `TestResults/`, `*.trx`, `coverage/`, `*.nupkg` (unless releasing a lib), `*.snupkg`, `*.log`, `*.tmp`, `*.cache`.
   - Installer outputs: `installer/Output/`, `*.msi`, `Setup*.exe`, `FPM-Setup-*.exe`, `*.zip` (release artifacts are uploaded by CI, not committed).
   - Secrets/signing: `.env`, `.env.*`, `*.pfx`, `*.p12`, `*.snk`, `*.key`, `*.pem`, `secrets.json`, `appsettings.*.local.json`, `*.publishsettings`, certificates, `local.properties`.
   - Local app data produced while testing: `settings.json` user copies, `cleanup_log.txt`, `debloat_log.txt`, `android_actions.log`, `journal/`, `backups/`, `quarantine/`, `Data/` (portable data), scan caches, `*.wsb` temp files.
   - OS junk: `Thumbs.db`, `Desktop.ini`, `.DS_Store`.
   **Keep tracked:** source, `app/PCManager.sln`, `*.csproj`, `Directory.Build.props`, `.editorconfig`, `.gitattributes`, `installer/FPM.iss` + wizard images, `Assets/` (logo, icons, 3D icon XAML, debloat catalog, android lists), `docs/images/` (README screenshots), `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`, `CHANGELOG.md`, `CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, `.github/`, `tools/` (IconGen, lint scripts), tests and **small** test fixtures.
3. Start from the standard GitHub **VisualStudio** `.gitignore` template, then apply the lists above (don't ignore `*.sln`, `Assets`, fixtures). Add `.gitattributes` (`* text=auto`, `*.cs/*.xaml/*.md eol=lf` or consistent CRLF choice, mark `*.ico *.png *.webp *.exe` binary).
4. **Prove it:** `git check-ignore -v <sample paths>` for each rule; `git ls-files` must contain none of the forbidden items.
5. **Secret scan:** run `gitleaks detect` (or `trufflehog`) on the working tree **and history**. Also grep for `token|apikey|secret|password|C:\Users\<name>`. If a secret or forbidden large/proprietary file exists in **history**, STOP and tell the owner (history rewrite with `git filter-repo` is destructive and needs their approval); rotate any leaked secret.
6. Check that no machine-specific absolute paths or personal data are in tracked files (use `%LOCALAPPDATA%` etc.).

## R2 — License, notices, community files
- `LICENSE` = **GPL-3.0-or-later** (full text) with SPDX header lines in new source files (`// SPDX-License-Identifier: GPL-3.0-or-later`).
- `THIRD_PARTY_NOTICES.md`: Win11Debloat (MIT, copyright + permission notice verbatim), Universal Android Debloater (GPL-3.0, link), Microsoft Fluent UI System Icons (MIT) if used, LibreHardwareMonitor (MPL-2.0) if used, every NuGet dependency (generate with `dotnet-project-licenses` or similar), Google platform-tools note (downloaded by the user, not bundled).
- `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md` (Contributor Covenant), `SECURITY.md` (private reporting via GitHub Security Advisories), `.github/ISSUE_TEMPLATE/{bug,feature}.yml`, `.github/PULL_REQUEST_TEMPLATE.md`, `.github/dependabot.yml` (nuget + github-actions), `.github/CODEOWNERS`.
- Add a visible **"Use at your own risk / not affiliated with Microsoft or Google"** disclaimer in README and the app's About page. Don't use Microsoft/Google logos or trademarks.

## R3 — Professional installer (Inno Setup) `installer/FPM.iss`
Build: `dotnet publish app/src/PCManager/PCManager.csproj -c Release -r win-x64 --self-contained true -p:PublishReadyToRun=true -o publish` (also publish `FPM.Helper.exe` next to it; never `PublishSingleFile` for the helper if it breaks elevation), then `iscc installer\FPM.iss`.
Requirements:
- **Install to `C:\Program Files\FPM`** (`DefaultDirName={autopf}\FPM`, `PrivilegesRequired=admin`, `ArchitecturesAllowed=x64compatible`, `ArchitecturesInstallIn64BitMode=x64compatible`), lets the user change the folder.
- **Preserve the existing `AppId` GUID** from the current script (upgrade in place). `AppName=FPM`, `AppVersion` from build, `AppPublisher`, `AppPublisherURL`, `AppSupportURL`, `AppUpdatesURL`, `VersionInfoVersion`, `UninstallDisplayName=FPM`, `UninstallDisplayIcon`, `SetupIconFile`, `WizardStyle=modern`, yellow wizard images (`WizardImageFile`, `WizardSmallImageFile`), `LicenseFile=LICENSE`, `InfoBeforeFile`/`InfoAfterFile` (short notes), `Compression=lzma2/ultra64`, `SolidCompression=yes`, `OutputBaseFilename=FPM-Setup-{#Version}`, `DisableProgramGroupPage=no`.
- **Tasks (checkbox page):** ✔ Desktop shortcut (default checked), ✔ Start menu shortcut, ☐ Start FPM with Windows (writes only Run value `FPM`), ☐ Create scheduled-scan task (`\FPM\`, scan-only), ☐ Show floating toolbar at sign-in, and an informational "Pin to taskbar" note (below).
- **Shortcuts:** desktop + Start menu with `AppUserModelID` = `FPM.Desktop.8A4F2C1E` (use Inno `AppUserModelID` parameter in `[Icons]`) so toasts/taskbar grouping match.
- **Pin to taskbar — be honest:** Windows 10 (1809+)/11 provide **no supported silent API** to pin apps; hacks (shell verbs, editing `Taskband` registry blobs, third-party pinners) are fragile and treated as hostile. So: (1) the finish page tells the user how ("right-click FPM in Start → Pin to taskbar"), (2) the app's first-run onboarding shows a **Pin to taskbar** step: try the WinRT `Windows.UI.Shell.TaskbarManager` (`IsPinningAllowed`, `IsCurrentAppPinnedAsync`, `RequestPinCurrentAppAsync` — user-prompted) **only if it actually works for this unpackaged app with the AUMID** (test it; if it throws/unsupported, fall back to a how-to dialog that opens the Start menu entry), (3) never pin without the user's consent. Document the result in `BUILD_STATUS.md`.
- **Running instances:** `CloseApplications=yes`, plus `[Code]` that stops `FPM.exe`/`FPM.Helper.exe` (including `--toolbar-only`) gracefully before install/uninstall (via the named pipe "exit" message, then process wait; never kill unrelated processes).
- **Upgrade/migration:** detects old install (`Farmanullah PC Manager`/`FarmanullahPCManager`) per migration rules in v7 §5.3 — do **not** delete user data; show a note; first launch runs the migration.
- **Uninstaller:** removes `C:\Program Files\FPM`, shortcuts, Run value `FPM`, `\FPM\` scheduled tasks, URI registration if any, firewall rules if any. Asks (default **No**) whether to delete user data in `%LOCALAPPDATA%\FPM`. Never touches Microsoft PC Manager or any other vendor data. Reverts hosts-file block only if FPM wrote it (markers `# BEGIN FPM … # END FPM`) — ask first.
- **Add/Remove Programs** metadata complete (publisher, version, size, icon, help/support link). Silent install works: `FPM-Setup-x.y.z.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART` (and `/TASKS="desktopicon"`).
- Launch option on the finish page ("Run FPM").
- Languages: English (add Urdu only if an official/validated `.isl` is available; otherwise skip).
- **Code signing:** unsigned installers trigger SmartScreen. Document options (SignPath Foundation free OSS signing, Azure Trusted Signing, a standard cert). Wire an optional `signtool`/SignPath step in CI that is skipped when no secret is configured. Always publish `SHA256SUMS.txt`.
- Also produce the **portable zip** (`FPM-portable-x.y.z.zip`, contains `portable.flag`).
- Test matrix (record in `BUILD_STATUS.md`): clean Win10, clean Win11, upgrade from previous build, silent install, uninstall (verify nothing left except optional user data), run with Microsoft PC Manager installed.

## R4 — CI and release (GitHub Actions)
- `.github/workflows/ci.yml` (push/PR, `windows-latest`): restore, build (warnings as errors), test, `tools/lint-xaml.ps1`, format check, CodeQL (C#), dependency review.
- `.github/workflows/release.yml` (on tag `v*.*.*`): build + test, publish self-contained, install Inno Setup (`choco install innosetup -y`), `iscc`, create `SHA256SUMS.txt`, optional sign, `gh release create` with notes extracted from `CHANGELOG.md`, attach `FPM-Setup-x.y.z.exe`, portable zip, checksums. Pin action versions by SHA where practical; least-privilege `permissions:`.
- App's update check points to the repo's Releases (keep the verified URL; no telemetry).
- Local deploy (only with owner confirmation): `gh release create vX.Y.Z <files> --title "FPM X.Y.Z" --notes-file ...`.

## R5 — README.md (proper, with logo and real screenshots)
- Create `docs/images/logo.svg` (+ `logo.png` 512) from the app's emblem vector, and a banner; README top: centered logo, name **FPM**, one-line description, badges (release, downloads, license GPL-3.0, build status, platform Windows 10/11, .NET 8, PRs welcome).
- **Screenshots:** real captures of the running app (never mockups): Home (light + dark), Cleanup Center report, Storage, Memory, Debloat (Windows), Debloat (Android), floating toolbar docked, compact/mini mode, installer wizard. Produce them with a dev-only `--screenshot <page> <theme> <width>` mode (render via `RenderTargetBitmap`/`PrintWindow`) or scripted UI capture; save PNG/WebP < 300 KB each in `docs/images/`; use relative links, alt text, and `<picture>` for dark/light variants. If you cannot capture them, ask the owner to supply them — **do not fabricate**.
- Sections: What is FPM · Features (grouped, with the new Debloat/Android/Toolbar/Sensors) · Screenshots · Download & install (installer, silent, portable, winget later) · Quick start · **Safety model** (scan→review→approve→verify→undo; what is never touched) · Windows debloat (credits Win11Debloat) · Android debloat (credits UAD, how to enable USB debugging, ADB download consent) · Floating toolbar · Build from source (exact commands) · Project structure · Contributing · Roadmap · FAQ/Troubleshooting (SmartScreen, antivirus & sensor drivers, UAC) · Privacy (no telemetry) · License · Acknowledgements · Disclaimer.
- Coexistence note ("works alongside Microsoft PC Manager; not affiliated with Microsoft").
- Keep it scannable; table of contents; no marketing fluff; every claim true to the shipped build.

## R6 — GitHub description & topics
- **Description (≤350 chars):** `FPM — free, open-source Windows PC manager: safe cache/junk cleaner (AI IDEs, dev tools, browsers), RAM & storage insights, Windows & Android debloater, live temperature/battery toolbar. Local-first, no telemetry.`
- **Topics:** `windows`, `windows-11`, `windows-10`, `pc-manager`, `system-optimizer`, `cleaner`, `disk-cleanup`, `debloat`, `android-debloat`, `adb`, `privacy`, `system-monitor`, `wpf`, `dotnet`, `csharp`, `fluent-design`, `open-source`.
- Set website/homepage to the Releases page or docs. Social preview image (1280×640) from the logo.
- If `gh` is authenticated and the owner agreed: `gh repo edit <owner>/<repo> --description "…" --add-topic windows --add-topic …`. Otherwise print the exact commands for the owner. Do not rename the repo.
