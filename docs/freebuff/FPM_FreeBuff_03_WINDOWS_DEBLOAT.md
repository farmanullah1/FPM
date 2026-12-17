# 03 — WINDOWS DEBLOAT (port of Win11Debloat, MIT) — cards D1–D5
Reference: owner's reference folder (find `Win11Debloat.ps1`, `Config/`, `Regfiles/`, `Scripts/`, `Schemas/`, `Tests/`) + upstream README. **Read the reference code first and list every feature/parameter into `docs/dev/win11debloat-feature-map.md` (feature → reference file → FPM tweak ID).** Copy **all** features; add improvements listed here. Works on **Windows 10 and Windows 11** (gate each tweak by OS build).

## Rules
- Native C# port. **Never** execute the reference PowerShell script, never `irm | iex`, never download code. Ported *data* (app list, registry values) lives in `Assets/debloat/*.json` with the MIT notice for Win11Debloat in `THIRD_PARTY_NOTICES.md` (copyright line preserved).
- Everything is a **typed tweak** executed by the elevated helper (v7 §12): closed command set `ApplyTweak(id)`, `RevertTweak(id)`, `DetectTweak(id)`, `RemoveAppx(fullName)`, `ProvisionedRemove(name)`, `SetOptionalFeature(name,on)`; helper validates IDs against the embedded catalog — **no free-form registry paths/commands from the UI**.
- Preview → explicit approval → apply → verify → log → **undo**. Same SafetyGuard philosophy as cleanup.

## D1 — Catalog port
`Assets/debloat/catalog.json` (schema-validated, embedded, versioned). Each tweak:
`id, category, title, description, risk (Low|Medium|High), os {win10: minBuild?, win11: minBuild?}, requiresReboot, requiresExplorerRestart, appliesTo (CurrentUser|AllUsers|DefaultUser), actions[] (typed), revert[] (typed), detect (how to read current state), tags, referenceFile`.
Action types: `RegistrySet {hive, path, name, type, value}`, `RegistryDelete`, `PolicySet` (same as registry, flagged policy), `ServiceStartType`, `ScheduledTaskState`, `AppxRemove`, `ProvisionedAppxRemove`, `WingetUninstall {id}`, `OptionalFeature {name, enable}`, `ExplorerRestart`, `FileOp` (only whitelisted known paths). Hives allowed: `HKCU`, `HKLM`, `HKU\Default` (sysprep). Path allow-list by prefix.
**Categories & features to port (from the upstream README; confirm each against the reference code and add any extra the code has):**
1. **App removal** — catalog of preinstalled apps (Appx names, friendly names, description, recommended/optional/never-remove flags, per-OS availability), for current user / all users / specific user; removes provisioned package so new users don't get it back; some via WinGet where Appx isn't enough. Protected denylist (never offer): Microsoft Store, ShellExperienceHost, StartMenuExperienceHost, Windows Security, core frameworks, etc. (derive from reference + your own review).
2. **Privacy & suggested content** — telemetry/diagnostic data, activity history, app-launch tracking, targeted ads/advertising ID; tips/suggestions/ads on Windows, lock screen, Edge; location services, app location access, Find My Device; Microsoft 365 ads / hide Settings Home.
3. **AI features** — disable/remove Copilot, Recall, Click to Do; stop `WSAIFabricSvc` autostart; disable AI in Edge, Chrome, Paint, Notepad.
4. **System** — classic Win10 context menu; disable mouse acceleration (Enhance Pointer Precision); disable Sticky Keys shortcut; disable Storage Sense auto-cleanup; remove startup-apps delay; disable fast startup; disable BitLocker auto device encryption; disable network during Modern Standby.
5. **Windows Update** — defer feature/quality updates; no auto-restart while signed in; disable driver updates via WU; disable Delivery Optimization sharing; block auto-install of OEM companion apps.
6. **Appearance** — dark mode; disable transparency/animations/visual effects; hide "Learn about this picture" / disable Spotlight background.
7. **Start menu & search** — remove pinned apps, hide recommendations, customize All Apps; disable Phone Link in Start; disable Bing web search / Copilot / Store suggestions in search; reduce search memory (disable WebView2 rendering).
8. **Taskbar** — alignment; hide/show search, task view, etc.; disable widgets (taskbar + lock screen); enable "End Task" in context menu; Last Active Click; button grouping/labels.
9. **File Explorer** — default open location; show extensions; show hidden files/folders/drives; hide Home/Gallery/OneDrive in nav pane; hide duplicate removable drives; restore common folders to This PC; drive letter position/visibility.
10. **Multitasking** — disable window snapping / Snap Assist / Snap Layouts suggestions; tabs in snap/Alt+Tab.
11. **Optional features** — enable Windows Sandbox, WSL.
12. **Other** — disable Xbox Game Bar + game/screen recording (+ `ms-gamingoverlay`/`ms-gamebar` popups); Brave browser bloat (AI, crypto, news).
13. **Advanced** — run for another user; **Sysprep** (Default user profile).
Add FPM improvements: per-tweak "why/what changes/what breaks" text, risk badge, "currently applied?" badge from `detect`, search, tag filters.

## D2 — Engine
- `IDebloatCatalog`, `IDebloatPlanner` (selection → ordered plan, dependency & conflict check, OS gating), `IDebloatExecutor` (via helper), `IDebloatJournal`.
- **Journal (undo):** before applying, snapshot each affected registry value/service/task/app state into `%LOCALAPPDATA%\FPM\debloat\journal\<timestamp>.json` (no secrets). **Revert** restores exact previous values (including "value did not exist → delete"). Appx removals are revertable by reinstall: open the Store page / `winget install` for the recorded ID, or re-register via `Add-AppxPackage -Register` only if the manifest still exists (typed, validated); otherwise show reinstall guidance.
- Offer a **System Restore point** before any High/Medium risk plan (reuse `IRestorePointService`), and an exported `.reg` backup of touched keys in `backups\`.
- Apply is idempotent; per-tweak result `APPLIED | ALREADY | SKIPPED_OS | SKIPPED_PROTECTED | FAILED:<reason> | DRYRUN`. Failure of one tweak never aborts the rest. Log to `debloat_log.txt` (append-only, rotated).
- After apply: restart Explorer only when flagged and only with confirmation; list "reboot required" items.
- `--dry-run` supported.

## D3 — UI (nav **Debloat → Windows tab**)
- Header: OS name/build detected, "Create restore point" toggle, **Preset** dropdown (**Recommended safe**, **Privacy focus**, **Performance**, **Minimal (reference defaults)**, **Custom**) + Import/Export JSON (reference-compatible where feasible).
- Left: category list with counts; right: searchable list of tweaks with 3D category icons, risk badge, description, toggle/checkbox, "applied" badge.
- **Apps tab:** searchable list of installed preinstalled apps (detected live), filter Recommended / All / Installed-for-all-users, multi-select, "target: current user / all users / other user".
- Bottom bar: selected count, risk summary, **Review changes** → full **diff preview** (what will change: old → new), then **Apply** with final confirm; progress per item (animated tick); final report (applied/skipped/failed, reboot needed) + **Undo this run** + **View log**.
- **History** panel: past runs from the journal with Undo.
- Empty/error/permission states; helper UAC prompt explained before it appears. Fully keyboard accessible; motion per 01-U4.

## D4 — Advanced
- **Other user:** list local profiles; load their `NTUSER.DAT` hive under `HKU\FPM_<id>` (helper, typed), apply user-scope tweaks, **always unload the hive** (try/finally) — refuse if the user is logged in unless via their live hive.
- **Sysprep/Default user:** apply user-scope tweaks to `C:\Users\Default\NTUSER.DAT` (loaded as `HKU\FPM_Default`) with strong warning; Windows version gate.
- **CLI:** `FPM.exe --debloat --preset <name> [--apps <ids>] [--tweaks <ids>] [--user <name>] [--dry-run] [--silent]` mirroring the reference CLI parameters where sensible; `--silent` requires `--accept-risk`. CLI uses the same planner/journal/log; exit codes documented.
- **Config export/import** (`fpm-debloat-preset.json`): includes tweak IDs + app IDs only; schema validated; unknown IDs ignored with a warning.
- Optional: scheduled "drift check" that re-detects reverted tweaks after Windows updates (**report only**, never auto-reapply without consent).

## D5 — Tests
Catalog schema validation; every tweak has `revert` and `detect`; OS gating; planner conflicts; journal write/restore on a **fake registry abstraction** (`IRegistry`) — never touch the real registry in unit tests; hive load/unload cleanup on failure; denylist apps never offered; helper rejects unknown IDs/paths; `--dry-run` writes nothing; preset import/export round-trip; reference-parity test: every reference tweak maps to a catalog ID or is listed as `intentionally-excluded` with reason in the feature map.
