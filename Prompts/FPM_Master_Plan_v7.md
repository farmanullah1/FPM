# FPM — MASTER PLAN & BUILD PROMPT v7 (Windows 10/11)
### One merged prompt: Microsoft PC Manager parity (verified with REA) + solar-gold minimal design + safe AI-IDE/dev/Windows cleanup + One-Click Cleanup + RAM & storage intelligence + desktop toolbar + speed.

Merges: Farmanullah master prompt v1, v5, v6 (FPM rename) and the 2026-11-23 requirements. Where older text conflicts with this file, **this file wins** (see §3).

---

## 0. HOW TO USE (READ FIRST — built with Antigravity / Freebuff)

These agents have limited context. Do **not** re-read this whole file every turn.

1. **Always read:** §0–§4 and the **current task card** in §21, plus only the sections that card links to.
2. Keep `AGENT_STATE.md` in the repo root: current phase/card, done cards, next 3 cards, open blockers, last build/test result, decisions made. Update it after every card.
3. Work **one task card at a time**. Keep files under ~400 lines (split otherwise). After each card: `cd app && dotnet build PCManager.sln -nodeReuse:false -m:1` → 0 warnings, 0 errors; run tests; commit.
4. If context is ~70 % full: write a handoff block in `AGENT_STATE.md` (what is done, what is half-done, exact next step) and stop. Do not start a card you cannot finish.
5. **Give the agent:** this file, `PROJECT_SPEC.md`, `BUILD_STATUS.md`, `CHANGELOG.md`, the repository, and `Microsoft PC Manager Installer.exe` in the repo root.
6. Status legend for every feature: `[DONE]` (real data, tested), `[PARTIAL]`, `[MISSING]`, `[DEVIATION-SAFETY]` (intentionally safer than Microsoft's behavior, documented).

---

## 1. MISSION

Finish **FPM** (formerly "Farmanullah PC Manager"), a native Windows utility that:
1. matches every observable feature of **Microsoft PC Manager** (verified with REA, §4);
2. wears its own **solar-gold / amber** identity with a minimal, premium, responsive UI (§8);
3. runs a **safe two-phase cleanup engine** for caches, temp, logs and leftovers from **Google Antigravity, Freebuff, Omnirush**, other AI IDEs/agents, dev tools, browsers and Windows (§10);
4. offers **One-Click Cleanup**: one click scans everything, one consolidated review, one final confirm, one verified report (§10.7);
5. adds real **RAM diagnostics** and **storage intelligence** (§13, §14);
6. adds the **"Show toolbar on the desktop"** floating toolbar with live network speed (§15);
7. is **fast** (§17).

The owner will uninstall Microsoft PC Manager later, so FPM must fully replace it. Until then both run side by side and **must never conflict** (§5). Microsoft PC Manager is installed as MSIX `Microsoft.MicrosoftPCManager_3.23.3.0_x64__8wekyb3d8bbwe`.

---

## 2. LAWS (non-negotiable)

- **L1 Extend, don't restart.** Working code stays. Refactor only what blocks a requirement.
- **L2 No stubs, no `TODO`, no fake/sample data.** Every number shown was measured. Example values in this file (`46%`, `29 Apps`, `174.3GB`, `11/18/2026`, `0KB`) are **presentation examples only**.
- **L3 Scan is read-only. Delete only an approved plan.** No scan, Boost, Smart Boost, Health Check, schedule or CLI call deletes anything without the approval flow in §10.
- **L4 Safety > parity > polish.** If Microsoft's behavior is riskier, FPM keeps the safe behavior and marks `[DEVIATION-SAFETY]`.
- **L5 No telemetry, ads, accounts or remote execution.** Only user-started network actions (speed test, update check).
- **L6 Never touch Microsoft PC Manager** (processes, files, registry, tasks).
- **L7 When unsure, don't delete.** Report, explain, let the user decide after a fresh review.
- **L8 Honest wording:** "Potential recovery" before cleanup; "Space released" only after re-measurement; no promise that cleaning makes the PC faster.
- **L9 No RAM-cleaner tricks, registry cleaners, driver updaters, undocumented tweaks** (§13.4).
- **L10 Windows blocks something → implement the safe subset,** say so in the UI and README.

---

## 3. BINDING DECISIONS & CONFLICT RESOLUTIONS (final — do not re-ask)

| Topic | Decision |
|---|---|
| Product name | **FPM** everywhere user-facing. Old name only in migration code/tests/history. |
| Namespaces/projects | Keep `PCManager.sln` and `PCManager.*` projects. Only identity strings change (§5). |
| UI toolkit | Hand-written Fluent XAML, **no Wpf.Ui package**; styles in `Styles/Controls.xaml`. |
| Palette | The user's exact palette in §8.1 (supersedes v5 `#F8F7F2` neutrals). Contrast fixes in §8.2. |
| Boost vs deletion | Boost = measure + **Memory Relief suggestions** + temp-file release **only after an inline one-tap confirmation** ("Release 312 MB of temporary files?"). Never silent. Uses the same engine/SafetyGuard/log as cleanup. |
| Bulk RAM tricks | Removed: no bulk working-set trim, no standby-list purge, no forced GC (§13.4). Boost's memory part = user-selected app closing (Memory Relief). |
| Default window | First run **Standard 560×780** (matches reference); remembered per monitor; min 360×520. |
| Parity meaning | Behavior-level parity for the tested reference build, not "identical" binary/assets/code. |
| Store/MSIX apps | Listed read-only; uninstall via `Remove-AppxPackage` (current user) with confirmation; frameworks/system packages hidden. |
| Duplicates | Recycle Bin only, never the last copy, full SHA-256 first. |
| Elevation | Main exe `asInvoker`; separate helper (§12). |
| Legacy `--clean --ids` | Removed. CLI uses a scan manifest + approved plan only. |
| Scheduled auto-clean | Scan-only by default. Safe-tier auto-clean only if the user separately opts in. |
| GitHub URL | Keep verified `github.com/farmanullah1/Farmanullah-PC-Manager` until a real rename is confirmed. |
| Version | FPM shows its own semantic version from build metadata (`3.23.3` is Microsoft's). |

---

## 4. PHASE −1 — REA PARITY GATE (RUN FIRST, BEFORE ANY OTHER WORK)

Goal: verify, with **Reverse Engineer Anything (REA)**, that FPM's features and behavior match the tested build of `Microsoft PC Manager Installer.exe` (repo root). Fix mismatches **before** redesign or new features.

**4.1 Reference validation.** Find the exact file in the root. Record path, size, SHA-256, architecture, file/product version, Authenticode status, publisher, installer type. Do **not** substitute another installer.

**4.2 Isolation.** Static inspection first. Runtime only in **Windows Sandbox or a disposable VM** with no personal accounts, projects, keys or writable host mappings; networking off unless a feature needs it (record it). Never run it on the owner's everyday session.

**4.3 Legal/ethical limits.** Observe behavior and documented interfaces only. No bypassing licensing/anti-tamper. Copy **no** Microsoft code, icons, text, branding. Build independent equivalents.

**4.4 What to exercise and record** (observed / inferred / not testable):
- Every page, card, button, menu, dialog, tooltip, toast, toggle, empty/error state: Home (Boost, Smart boost, Health check, Process, Deep cleanup, Startup, tips, Circle to Act), Protection (virus scan, Windows update, default browser, taskbar repair, restore default apps, pop-up management, network check), Storage (disk breakdown, Disk analysis, Deep cleanup, Downloaded files, Large files, Duplicate files, Storage sense), Apps (Process management, Deep uninstall, Store), AI Tools (hotkey, text selection toolbar, **Show toolbar on the desktop**, all tools), Restore, Agents (sandbox), Settings, Feedback.
- **Desktop toolbar**: contents, network speed display, drag/snap/collapse, default state, persistence.
- Tray icon + context menu, hotkeys, startup behavior, close/minimize behavior, window sizes, DPI, keyboard navigation.
- Exact operations Boost/Smart boost/deep cleanup perform; units, update cadence, value sources; permission-denied / locked-file / service-stopped behavior.

**4.5 Deliverable `REA_REFERENCE_AUDIT.md`:** reference hash/version, environment, date, screenshots, steps, and a row per feature:
`Feature | Reference behavior observed | FPM behavior | Evidence | Status [MATCH / PARTIAL / MISSING / NOT TESTABLE / DEVIATION-SAFETY] | Required fix | Verification`.

**4.6 Fix order.** Fix every actionable `PARTIAL`/`MISSING` row that is legal and safe **before** Phase 0. Where Microsoft does something riskier (e.g. aggressive memory trimming, ending processes without review), keep FPM's safe version and record `DEVIATION-SAFETY` with the reason.

**4.7 Blocked?** If the installer/REA is missing, corrupt or unusable: stop, report exactly what is missing, claim **no** parity, and continue only when the owner supplies it or approves an alternative audit.

---

## 5. IDENTITY, COEXISTENCE & MIGRATION (FPM)

### 5.1 Canonical identity
| Surface | Value |
|---|---|
| Display name | `FPM` (short description "Windows PC Manager"; tagline "Clean smarter. Keep control." used sparingly) |
| Executables | `FPM.exe`, `FPM.Helper.exe` (never `MSPCManager*`, `PCManager.exe`, `PCMgr*`) |
| Install dir | `{autopf}\FPM` (per-user fallback `{localappdata}\Programs\FPM`) |
| Data / temp | `%LOCALAPPDATA%\FPM\` (`settings.json`, `logs\`, `cleanup\`, `feedback\`, `whitelist.json`, `backups\`, `quarantine\`) / `%TEMP%\FPM\` |
| Registry | `HKCU\Software\FPM\` (baselines, scheduler markers, drift snapshots); Run value `FPM` only |
| Mutex / AUMID | `Global\FPM_SingleInstance_8A4F2C1E` / `FPM.Desktop.8A4F2C1E` |
| Pipe | `\\.\pipe\FPM.Helper.<UserSID>` (ACL: current user only) |
| Tasks | Task Scheduler folder `\FPM\` only |
| URI | none unless required; then `fpm-pc:` per-user, removable. Never `mspcmanager:`/`pcmanager:` |
| Tray | keep the already-shipped fixed GUID |
| Hotkeys | Circle to Act `Ctrl+Alt+Shift+Y`, Boost `Ctrl+Alt+Shift+B`, Quick Scan `Ctrl+Alt+Shift+S`. **Never `Ctrl+Shift+A`.** `RegisterHotKey` failure → "hotkey in use", no crash |
| Installer | `installer/FPM.iss`, **preserve the shipped AppId GUID** (in-place upgrade) |

### 5.2 Coexistence (code-enforced)
1. Read-only detection of Microsoft PC Manager (package + `MSPCManager*` processes). Home info card: *"Microsoft PC Manager is installed. Both apps can run together; remove it from Windows Settings when you are ready."*
2. Hard-coded protected list: Process Manager can't end them, Startup Manager can't toggle them, cleanup can't touch their folders, Deep Uninstall refuses (shows "Remove from Windows Settings"), Boost skips them.
3. **Migration helper** (Settings): opens `ms-settings:appsfeatures` with instructions. Never uninstalls it.
4. FPM's uninstaller/"Reset app data" removes only FPM artifacts.
5. **Simultaneous-run test:** both apps run 10 min (boost, tray, startup toggles in each) with no cross-effects; record in `BUILD_STATUS.md`.

### 5.3 Migration from the old `FarmanullahPCManager` identity (transactional)
Legacy sources: `%LOCALAPPDATA%\FarmanullahPCManager\`, `%TEMP%\FarmanullahPCManager\`, `HKCU\Software\FarmanullahPCManager\`, old Run value, old exe/helper, old `\Farmanullah\` task root, old URI if it points to this app.
1. Read-only preflight → show what was found and what will be copied.
2. Create `%LOCALAPPDATA%\FPM\` with current-user ACLs.
3. Copy **only allow-listed state:** validated settings/theme/layout, whitelist, schedule prefs, cleanup history, logs, exported reports, supported backup manifests. Validate schema first. Unknown files → `NOT_MIGRATED_UNKNOWN`. Never copy temp, caches, executables, downloads.
4. DPAPI values only if still valid for the same user/machine; never log decrypted values; otherwise ask to re-enter.
5. Write a migration manifest (source, destination, hashes, outcome, rollback info; no secrets).
6. Start FPM on migrated config, verify, **then** create new Run/task entries. Remove legacy entries only when ownership is proven (exact path + known task ID).
7. Keep legacy data ≥ 30 days or until the user picks **Finish migration and remove legacy data**. Cleanup treats the legacy folder as **protected migration data**.
8. On failure: keep source, offer retry/rollback, never leave half-migrated startup state. Detect old+new mutex/process so two copies never run.

---

## 6. CURRENT STATE (as of commit `9a56711`, 2026-11-22 — verify in Phase 0)

- Solution `app/PCManager.sln`: `PCManager.Core` (net8.0), `PCManager.Services`, `PCManager.ViewModels`, `PCManager` (shell) (net8.0-windows). C# 12, nullable on, `CommunityToolkit.Mvvm` 8.3.2, DI 8.0.1. Build: `cd app && dotnet build PCManager.sln -nodeReuse:false -m:1`.
- **Done:** identity layer (`Core/AppInfo.cs`), single instance, six-screen shell, honest PC Boost, Smart Boost, Defender/Update status, repair cards, 5-category deep cleanup (checkboxes), large-file scan, read-only duplicate detection, Storage Sense toggle, process list + protected End Task, startup manager (Run/RunOnce/Startup folders/Task Scheduler), Win32 app list, floating toolbar, toolbox tools, settings, Light/Dark dictionaries, logging.
- **Gaps to close:** Dark theme never verified; no Store/MSIX list; no cleanup categories A/C/D; no in-app approval protocol; no runtime SafetyGuard; no elevation helper; no tests; no duplicate delete; toolbar position not persisted; tray not visually verified; **AI Tools/Restore/Agents/Feedback/Memory/Cleanup Center screens missing**; no scheduler, whitelist, portable mode, localization, restore point, standard cleanup log; slow Task Scheduler scan; `calc.exe` can be a stub (fallback `ms-calculator:`).

---

## 7. ARCHITECTURE & STACK

- .NET 8, C# 12, WPF, MVVM (`CommunityToolkit.Mvvm` source generators), DI. Win32 P/Invoke in `Services/Interop/NativeMethods.cs`; `System.Management` (sparingly); `UseWindowsForms` only for tray `NotifyIcon`. OCR needs `net8.0-windows10.0.19041.0` on the shell project.
- Dependency chain: `Core` ← `Services` ← `ViewModels` ← `PCManager`. New projects: `PCManager.Helper` (references `Core` only), `PCManager.Tests` (`xunit`, `Moq`, `FluentAssertions`). Add `Microsoft.Toolkit.Uwp.Notifications` for toasts. Keep `AppLogger` unless Serilog replaces it cleanly. Pin versions.
- Quality: nullable warnings = errors in Core/Services/ViewModels; analyzers on; no empty `catch`; every long task cancellable.
- **Existing interfaces** (keep names): `IPcBoostService, IMemoryOptimizer, IProcessManager, IProcessService, IStartupManager, IAppStartupService, IDeepCleanupService, IStorageAnalyzer, IStorageService, IDuplicateFinderService, IInstalledAppService, ISystemRepairService, IDefaultBrowserService, IDefenderStatusService, IWindowsUpdateStatusService, IProtectionService, ITempFileCleaner, IBrowserCacheCleaner, IRecycleBinService, IStorageSenseService, IToolboxService, IToolLauncher, ISettingsService, IAppLogger, IThemeService, IFloatingToolbarHost, INavigationService`.
- **New:** `ISafetyGuard, IScanner, ICleaner, ICleanupCatalog, ICleanupCommandParser, ICleanupReportService, IUnifiedCleanupCoordinator, ICleanupProfileService, IApplicationIdentityService, IAiToolDiscoveryService, IRestorePointService, IQuarantineService, ISchedulerService, IWhitelistService, IElevationService, IAppxService, IBaselineService, IRestoreDriftService, IPopupGuardService, IHostsBlocklistService, INetworkService, ISpeedTestService, INetworkThroughputService, IOcrService, IScreenCaptureService, IHotkeyService, ILocalizationService, IUsageTrackerService, ISandboxService, IFeedbackService, IPortableModeService, ICoexistenceService, ILegacyIdentityMigrationService, IMemorySnapshotService, IMemoryPressureAnalyzer, IMemoryReliefPlanner, IStorageMapService, IStorageTrendService, IDriveHealthService, IDiskMaintenanceService, IResourceHistoryService, IScanPerformanceService, IActivityLogService, ICommandPaletteService, IBootTimeService, IFocusModeService`.
- Scanners and cleaners live in **separate namespaces/assemblies**; scanner code references no delete/move API (enforced by reflection test).

---

## 8. DESIGN SYSTEM — SOLAR GOLD, MINIMAL, RESPONSIVE (match this almost exactly)

Reimagine the Microsoft PC Manager layout with the **entire blue system replaced** by warm golden-yellow/amber. Brushes live in `Styles/Themes/Light.xaml` / `Dark.xaml`, swapped by `ThemeService`, always consumed via `DynamicResource`; **no hex in views**.

### 8.1 Tokens
| Token | Sunlit Light (default) | Obsidian & Gold Dark |
|---|---|---|
| `App.Backdrop` | `#FFFDF7` @ 92 % over Mica/Acrylic | `#121214` |
| `App.Rail` | `#FFFBEB` | `#171719` |
| `App.Card` | `#FFFFFF` | `#1C1C1F` |
| `App.CardHover` | `#FFFBEB` | `#26262A` |
| `App.Border` | `#F3E8C8` (1 px) | `#3B3730` |
| `App.Text` / `App.Subtle` | `#18181B` / `#625B4D` | `#F9FAFB` / `#C8C5BE` |
| `App.Accent` (primary fill) | `#F59E0B` | `#FACC15` |
| `App.AccentHover` | `#D97706` | `#F59E0B` |
| `App.AccentPressed` | see §8.2-D4 | `#D97706` |
| `App.AccentText` (on gold) | `#18181B` bold | `#18181B` |
| `App.Link` (links, metrics, active labels) | `#B45309` | `#FCD34D` |
| `App.AccentSoft` / `App.Selection` | `#FEF3C7` | `#3A3016` |
| Semantic **fills** (bars, dots, icons) | Emerald `#10B981`, Amber `#F59E0B`, Coral `#EF4444` | `#34D399`, `#FBBF24`, `#F87171` |
| Semantic **text** | `#047857`, `#B45309`, `#B91C1C` | same as dark fills |
| `App.Track` | `#E5E7EB` + 1 px outline | `#3F3F46` |

Storage segments: User `#D9485F`, Apps `#D97706`, System `#A16207`, Recycle Bin `#15803D`, Other `#6B6250` (brighter dark variants). Emblem: `#FACC15`, `#F59E0B`, `#D97706`.
Settings → Appearance: **Sunlit Light Mode** (default), **Obsidian & Gold Dark Mode**, optional **System**. Live switch, no restart.

### 8.2 Issues found in the requested design — and the fixes (mandatory)
| # | Issue | Fix |
|---|---|---|
| D1 | `backdrop-blur`/CSS blur doesn't exist in WPF | Use DWM `SystemBackdropType` (Mica/Acrylic) on Win11; solid `#FFFDF7` fallback on Win10, remote sessions, disabled transparency, battery saver. Blur only at window level (cards stay opaque). |
| D2 | Example values (`0KB`, `46%`, `29 Apps`, `174.3GB`, `11/18/2026`) would ship as fake data | All live. Before any boost show "No cleanup performed yet" or the real last result + timestamp. |
| D3 | Emerald/amber/coral and `#F59E0B` **fail text contrast on white**; bright fills fail 3:1 against `#E5E7EB` | Fills only for bars/dots/icons, **always with a text label and icon**. Use the "semantic text" colors for words. Give bar tracks a 1 px outline; if the contrast script fails, darken the fill to `#D97706`. |
| D4 | Pressed button `#B45309` with charcoal text ≈ 3.3:1 (fails 4.5:1) | Choose the pressed fill with the contrast script so charcoal text stays ≥ 4.5:1 (slightly darker than hover, not `#B45309`). Never white text on bright yellow. |
| D5 | "Glowing" lightbulb/borders conflict with "minimal" | Static soft badge; hover glow = 1 px `#F59E0B` border + subtle shadow only. |
| D6 | Hover lift can cause layout jitter / ignores accessibility | `RenderTransform` (not margins); disabled for reduced-motion and touch. |
| D7 | Custom chrome breaks Windows 11 Snap Layouts | `WindowChrome` + `WM_NCHITTEST` returns `HTMAXBUTTON` over the maximize button; caption buttons 46×36 px; double-click title toggles maximize. |
| D8 | 9 destinations don't fit a 360 px bottom bar | Bottom bar shows Home, Protection, Storage, Apps + **More** sheet (AI Tools, Restore, Agents, Settings, Feedback). Nothing unreachable. |
| D9 | Hotkey badge hard-codes a shortcut (Microsoft's is `Ctrl+Shift+A`) | Badge shows the **actual configured** hotkey (default `Ctrl+Alt+Shift+Y`). |
| D10 | Auto-advancing carousel is hostile to keyboard/reduced-motion users | Pause on hover/focus; no auto-advance under reduced motion; arrows, dots, dismiss all keyboard operable; dismissal persisted and reversible in Settings; "Discover more tips ›" opens a real tips list. |
| D11 | Storage bar color thresholds undefined | `<75 %` gold, `75–89 %` dark amber `#D97706`, `≥90 %` coral; text "88 % used" always shown; thresholds configurable. |
| D12 | Status dot alone ("Good") is color-only | Dot + word + icon; status derived from the latest real health scan. |
| D13 | Animating window resize fights native resize | Animate content only, never window geometry. |
| D14 | Tabular numbers may not render | `Typography.NumeralAlignment="Tabular"` on Segoe UI Variable; verify; bundle Inter only if licensed, else Segoe UI. |
| D15 | Acrylic + shadows + effects can be slow | Freeze brushes; avoid `DropShadowEffect` on lists; pre-rendered shadows; pause effects when hidden/low-resource. |
| D16 | Palette conflicted across older prompts | One table (§8.1) is canonical. Remove old `#C98A00`/blue remnants. |

**Contrast gate:** script checks every foreground/background pair (hover, focus, disabled, badges, charts) in both themes: ≥ 4.5:1 body text, ≥ 3:1 large text and meaningful graphics. Color is never the only signal.

### 8.3 Branding & window chrome
- Top-left: **"FPM"** next to an **original** glossy four-part geometric emblem (`#FACC15`/`#F59E0B`/`#D97706`), legible at 16 px, tray size and hero size; not Microsoft-like. Vector `Path` + `.ico` (16–256), tray light/dark variants.
- Top-right: Minimize (—), Maximize/Restore (□), Close (×). Hover: soft amber tint; Close hover `#EF4444`. Each has an automation name.
- Surface: Windows 11 Fluent warm Mica/Acrylic (see D1), cards `#FFFFFF` with 1 px `#F3E8C8`, soft ambient shadow, radius 12 (utility cards), 10 (hero buttons), 8 (action cards).

### 8.4 Responsive modes (fluid, no clipping, no horizontal scroll)
| Mode | Width | Navigation | Content |
|---|---|---|---|
| Compact / Mini | 360–430 | Bottom nav (4 + More) or icon drawer | 1 column; 2×2 → one-column list or tight 2-col tiles only if readable; PC Boost = single-row status bar + prominent **Boost** |
| Transition | 431–479 | Compact rail or bottom nav | 1 column |
| Standard Panel | 480–640 | **72 px** rail, icon + 11 px micro-label | Hero cards (Tips, PC Boost, Circle to Act) single column + balanced 2×2 grid (1 column if cards would be cramped) |
| Mid | 641–959 | 72 px rail | 1–2 columns |
| Expanded Desktop | 960–1440+ | **220 px** sidebar: horizontal icon+label, **3 px golden left-edge indicator**, system-status summary at bottom | 12-column Bento: **left** = enhanced PC Boost telemetry (live sparkline of the last 60 s + radial gauges); **right** = 2×2 utility cards, Tips carousel, AI/Capture card side by side. Content max-width ~1600 centered. |
Use `ActualWidth` + adaptive templates; scroll vertically on short windows; never shrink text below accessible sizes.

### 8.5 Navigation
Top: **Home** (active = solid amber-gold icon, `#FEF3C7` pill, bold `#B45309` label), **Protection, Storage, Apps, AI Tools, Restore, Agents**. Bottom group anchored: **Settings, Feedback**, divider `#F3E8C8` (dark equivalent visible). Memory/Cleanup Center/Activity/Privacy/Diagnostics are reached from Home, Storage, Settings and the command palette (§16).

### 8.6 Home dashboard (exact hierarchy; real data only)
1. **Smart Tips carousel** — gradient `#FFFBEB → #FEF3C7`; lightbulb badge; title **"Switch between open Windows"**; copy "Press Windows logo key + Tab to show and switch between open windows, apps, or virtual desktops."; link **"Discover more tips ›"** (`#B45309`); dots, prev/next arrows on hover/focus, dismiss ×. Built-in tips are static; storage/startup tips come from real scans only.
2. **PC Boost hero** — header: rocket + bold "PC boost" left; **"Set Smart boost"** pill with speedometer right (→ Settings). Status line "**0KB of temporary files were released**" is computed from the last verified action; after Boost, a green/gold confirmation toast. Two horizontal progress bars or dual radial micro-gauges: **Memory usage** (fill `#F59E0B`) and **Temporary files** (neutral track). Full-width **Boost** (10 px radius, `#F59E0B`, `#18181B` semibold, inner highlight, loading → checkmark animation, duplicate clicks disabled). Boost behavior per §3.
3. **2×2 utility grid** (12 px radius, 1 px border, hover −2 px lift + `#F59E0B` border, top-right chevron ›):
   - **Health check** — pulse icon, "Last check", amber bold date, status word + dot ("Good").
   - **Process** — app-window grid icon, "In progress", bold amber app count (e.g. "29 Apps") → Process management.
   - **Deep cleanup** — broom icon, "Local Disk (C:)", bold amber `used/total` (e.g. "174.3GB/197.9GB") + 4 px usage bar (D11).
   - **Startup** — power icon, two-line "Manage startup items in system settings" (+ enabled count/impact when measured) → Startup manager.
4. **Circle to Act card** — full width, gold/amber gradient square icon, bold title, "OCR, Image translate, Smart copy to PPT", shortcut badge (real hotkey), right-aligned secondary **Capture** (white fill, 1 px `#E5E7EB`, hover `#FEF3C7`). Disable only unavailable sub-actions with a reason; never fake success.
5. **Primary entry:** **One-Click Cleanup** button (broom, subtitle "Scan, review and clean supported junk"), plus Memory status and Storage status chips. One primary gold action per viewport.

### 8.7 Typography & motion
Segoe UI Variable (Inter only if bundled/licensed). Tabular numerals on all RAM/storage/size/network/time metrics so numbers never jitter. Page title 22 Bold, card header 15 SemiBold, secondary 12–13. Transitions **200 ms** cubic-bezier-like for hover lifts, progress fills, button press; navigation 140–200 ms; short progress interpolation tied to real progress. Respect Windows reduced-motion + app "Reduce motion" setting; pause animation when hidden/minimized. No perpetual glow/rotation/confetti; loading animation only while work is active.

### 8.8 Icons ("proper 3D", but minimal)
- **2.5D hero icons** (original, one family, soft bevel, upper-left light, restrained depth): app logo, One-Click Cleanup, PC Boost, Memory, Storage, Protection, Circle to Act, empty states.
- **Crisp vector line icons** for nav, tables, toolbar, settings. No emoji, no runtime-downloaded packs.
- 16–24 px use simplified variants; 32–64 medium detail; large 3D art only in hero cards/empty states. Test at 100/125/150/200 % scaling. Provide vector fallback for any raster asset. Icons never replace labels or automation names.
- Minimal rules: 4-px spacing scale (4/8/12/16/20/24/32/40), one border token, one shadow level, one primary action per page, progressive disclosure (summary first, details on demand), consistent empty/loading/partial/error/success states, no placeholder charts.

---

## 9. SCREENS

All figures real. No promos/ads/remote content.

**Home** — §8.6, plus Coexistence card, **Health Check page** (async categories with checkboxes → sizes → **Proceed** into the approval flow; dashboard: CPU, RAM, per-disk usage/IO, GPU %, temps where exposed, battery health, uptime, top-5 apps, app-usage trend, **real boot time** from Windows diagnostics events; **Health Score 0–100** with each deduction explained).

**Protection** — vertical action cards:
1. Virus & threat protection: **Scan** → `Start-MpScan -ScanType QuickScan` (fallback `MpCmdRun.exe -Scan -ScanType 1`), progress/result, `windowsdefender:` link.
2. Windows update: last-updated + Available/Up to date via WUA COM; chevron → `ms-settings:windowsupdate`.
3. **Default browser guard:** baseline in `HKCU\Software\FPM\Baselines`, check at startup + every 15 min; change → toast + Restore item. Never forge `UserChoice`; guide to `ms-settings:defaultapps`.
4. Taskbar repair: Explorer restart + icon/thumbnail cache clear (confirm).
5. Restore default apps: `ms-settings:defaultapps` with explanation.
6. Pop-up management: heuristic monitor (unexpected top-level windows from non-whitelisted background processes, per-app Allow, local 30-day counter); optional hosts blocklist via helper (backup first, block between `# BEGIN FPM`…`# END FPM`, reversible); UI states its limits.
7. Network check: adapters, gateway/DNS ping, reachability, **speed test** (user-started, configurable endpoint), troubleshoot (flush DNS, renew, Winsock reset; each confirmed; helper if admin).

**Storage** — drive card (used/total, multi-segment bar User/Apps/System/Recycle Bin/Other + legend, drive dropdown), **Disk analysis ›** (treemap/folder explorer), **Deep cleanup** (→ Cleanup Center), **Downloaded files** (sort/filter, Old >90 d), **Large files** (chips 50/100/500 MB/1 GB, category filter, Open folder, Recycle Bin; 200-row cap kept), **Duplicate files** (scope dropdown, keep newest/oldest/in-folder, SHA-256), **Storage Sense**, **One-Click Cleanup** card, Drive Health & Optimize (§14).

**Apps** — hub: **Process management (N running)**, **Deep uninstall**, **Microsoft Store** (`ms-windows-store:`), **Startup apps**.
- Process management (back arrow in title bar): "End app processes to help your PC run faster"; collapsible "End these apps if needed"; 28×28 icons; "Memory usage: X.XGB / XXX.XMB"; CPU %; outlined **End** (graceful `CloseMainWindow()` first; End Task only after separate confirmation); search, sort, "Show background processes". Protected: `System, Idle, Registry, smss, csrss, wininit, winlogon, services, lsass, svchost, dwm, explorer, fontdrvhost, MsMpEng, SecurityHealthService, audiodg`, all `FPM*`, `MSPCManager*`, legacy `Farmanullah*` while migration pending.
- Startup manager: Run/RunOnce (display), Startup folders, `StartupApproved` toggles (preserve entries; byte 0 `02` enabled / `03` disabled + FILETIME), Task Scheduler logon tasks, publisher (Authenticode), impact (measured, else heuristic labelled), HKLM via helper, baseline → Restore.
- Deep uninstall: Win32 + MSIX; run uninstaller, **wait**, refresh, then read-only **Leftover Scan** (`%APPDATA%`, `%LOCALAPPDATA%`, `%PROGRAMDATA%`, Program Files remnants, orphan `Software\<Publisher>` keys); user ticks; every registry deletion exported to `.reg` in `backups\` first.

**AI Tools** — collapsible settings: Circle-to-Act hotkey (conflict detection), Text Selection Toolbar (default Off), **Show toolbar on the desktop** (§15). 3×4 grid: Circle to Act, Translate, OCR text & table, Screenshot folder, Captions, Notepad, Edge/Quick links, Bing/Translator, Currency converter, Weather, Image search, Calendar. OCR: DPI-aware multi-monitor region overlay → `Windows.Media.Ocr` offline → Copy / Translate / Search / copy table as CSV/TSV. Translate/Currency/Weather/Image search: user-configurable providers, open-in-browser fallbacks, **no hard-coded keys** (DPAPI), caching, offline state. Captions: `ms-settings:easeofaccess-captions`/`LiveCaptions.exe`. Calendar: `outlookcal:` → `ms-clock:`. Calculator: detect stub → `ms-calculator:`.

**Restore** — "These default settings were changed": default browser, PDF/image handlers, taskbar/Start pins, hosts, proxy, new startup entries. Expandable items with description + **Restore** (open the right Settings page or restore **FPM's own backup** for proxy/hosts), "Recommend restoring N items", "Manual reset", per-item "Accept current state as baseline".

**Agents (Preview badge `#FEF3C7`/`#92400E`)** — "Agent Management": **Agent Security Sandbox** card, isometric two-cube light-gold vector, **Create sandbox and deploy** via **Windows Sandbox**: detect feature; generate `.wsb` in `%TEMP%\FPM\` (user-chosen folders read-only by default, networking/clipboard toggles, vGPU off); `WindowsSandbox.exe <file>.wsb`; if missing, explain and offer `Enable-WindowsOptionalFeature -Online -FeatureName Containers-DisposableClientVM` via helper after confirmation (reboot). Lists detected AI agents/IDEs with "Run in sandbox" where applicable.

**Settings** — Performance (Smart boost + RAM threshold default 85 %, temp trigger ≥ 1 GB, cooldown, app-usage tracking local/deletable); General (Start with Windows via own Run value, Appearance, **Language** English/اردو (RTL)/Hindi/Arabic via `.resx`, minimize-to-tray, tray quick-boost, notifications, Reduce motion, Low Resource Mode); **Auto-Clean schedule** (Off/Daily/Weekly/Monthly, time, scan-only vs Safe-tier, idle/AC only, tasks in `\FPM\`, launches `FPM.exe --auto-clean`); **Whitelist Manager**; Dry-run; Updates (manual check against GitHub Releases, offline-safe); Portable mode; Migration helper; Privacy & Data; About.

**Feedback** — local-first: Problem type\* → Detail\* → Description\*, Upload screenshot (.png/.jpg), Submit (disabled until valid). Writes a reviewable bundle to `%LOCALAPPDATA%\FPM\feedback\`; offers "Open GitHub issue" / "Email report". No Microsoft links, no auto-upload; exports redact paths by default.

**New pages:** **Cleanup Center** (§10), **Memory** (§13), **Activity Center** (timeline of scans/approvals/cleanups/relief/failures, filter, redacted export), **Privacy & Data** (what is stored, exact paths, retention, reset), **Diagnostics** (FPM's own CPU/RAM/threads/scan workers/timers/recent exceptions).

**System tray** — tooltip `RAM: XX% · Free C: YY GB`; double-click restores; menu: Open, Quick Boost, Quick Scan, Show/Hide Toolbar, Pause auto-clean, Settings, Exit. Verify it actually appears in the notification area and record how.

---

## 10. CLEANUP ENGINE (the core feature)

Goal: **find and clean unwanted cache, temp, log and leftover files from Google Antigravity, Freebuff, Omnirush, other AI IDEs/agents, system and developer tools** to free storage. One rule catalog, one scanner set, one approval gate, one cleaner, one log — used by Cleanup Center, One-Click Cleanup, Health Check, Boost, scheduler and CLI.

### 10.1 Architecture
- **`ICleanupCatalog` rule** = `Id, ApplicationId, RulePackVersion, Category(A–K), Name, Roots(allow-list), IncludePatterns, ExcludePatterns, MinAge, Tier(Safe|Caution|OptIn|ReportOnly), RequiresElevation, RequiresApplicationClosed, DeleteMethod(Permanent|RecycleBin|Quarantine|OfficialTool), EstimatedRebuildCost, RebuildImpact, DetectionConfidence, PathKind, Description, SafetyNote, WhyKeepIt`. Rules are C# classes **and** declarative `cleanup-rules.json` (patterns/metadata only — **never executable code or commands**; validate schema, path length, regex complexity, IDs).
- **`IScanner`** read-only (metadata only, never reads contents except the separate, user-started duplicate hashing). **`ICleaner`** accepts only a validated `ApprovedPlan` produced by the parser. Reflection test proves scanners contain no `File.Delete/Directory.Delete/SHFileOperation/SHEmptyRecycleBin/Move`.
- **`ApplicationIdentity`:** id, vendor, exe names, install/data roots, detection source (registry, uninstall entry, process, shortcut, manifest, known folder, user-confirmed), version, running state, **confidence `Verified|Probable|Unverified`**, rule pack. A folder-name or Electron/Chromium look-alike is **evidence only, never permission**. `Unverified` = scan-only.
- **Antigravity / Freebuff / Omnirush:** explicit identities and rule packs; check case variants, dot-folders (`.antigravity`, `.freebuff`, `.omnirush`), nested vendor folders (`Google\Antigravity`), versioned dirs, and user-confirmed roots. **Do not assume** they share Electron/VS Code layouts or invent paths. If no supported target exists: "No supported cleanup target found" (never scan/delete the app root). **"Help identify this folder"** flow: user picks a folder → FPM inspects metadata + known cache-folder names → preview → user confirms identity → saved locally.
- **Discovery** enumerates children of `%APPDATA%`, `%LOCALAPPDATA%`, `%LOCALAPPDATA%\Programs`, `%USERPROFILE%` (+ dot-folders), matched against the known-app list **and** the generic detector, then scans **only** the junk subfolders in A.

### 10.2 Categories (all start read-only)
**A. AI IDEs & agents** (Antigravity, Freebuff, Omnirush, VS Code/Insiders, VSCodium, Cursor, Windsurf, Zed, JetBrains, Android Studio, Claude/ChatGPT/Gemini desktop, Ollama/LM Studio *caches only*, verified Electron apps). Junk subfolders **only:** `Cache, Code Cache, CachedData, CachedExtensionVSIXs, GPUCache, DawnGraphiteCache, DawnWebGPUCache, GrShaderCache, ShaderCache, Crashpad (reports/pending), logs, Service Worker\CacheStorage, Network\ temp (not cookies), tmp`, and **old update installers** (`*-updater`, `pending`, `inno_updater`, `*.exe/*.zip` in `updater`/`Update` dirs older than 7 days).
**Hard deny-list (checked even if a rule matches):** `settings.json, keybindings.json, User\ (settings/snippets/History), globalStorage, workspaceStorage, Local Storage, IndexedDB, Session Storage, Cookies, Login Data, Preferences, Local State, extensions\`, any name containing `token/auth/credential/secret/apikey/.env`, `*.sqlite/*.db/*.vscdb` chat/project DBs, MCP configs, model weights, SSH keys, project folders, API keys.
**B. Windows temp & caches:** `%TEMP%` (> 24 h; setting), `C:\Windows\Temp`, `MEMORY.DMP`, `Minidump`, `LiveKernelReports`, WER archives/queues, DirectX/GPU shader caches (`D3DSCache`, NVIDIA `DXCache|GLCache`, AMD `DxCache`), `thumbcache_*.db`/icon cache (supported workflow), Windows Update download cache (`SoftwareDistribution\Download`; helper stops/starts `wuauserv`,`bits` **only at execution**), Recycle Bin (shell API, per drive).
**C. Developer & browser caches:** npm (`%LOCALAPPDATA%\npm-cache`), yarn, pnpm store (Caution), Bun, pip (`%LOCALAPPDATA%\pip\Cache`), uv/Poetry/pipx/Conda **downloads** (never environments), NuGet `v3-cache`/temp (`.nuget\packages` Caution), Gradle/Maven (Caution), Cargo registry cache (Caution), Go build cache (Caution), Composer/Bundler/Pub, Visual Studio `ComponentModelCache`, **Docker build cache only if Docker responds** (`docker builder du` to scan, `docker builder prune` to execute — never images/containers/volumes/networks). Official tools via `ProcessStartInfo.ArgumentList`, fixed exe allow-list, version/availability check; if unverifiable, action disabled with reason. Browsers (Chrome/Edge/Brave/Opera/Vivaldi/Firefox): **every profile** (`Default`, `Profile *`); `Cache, Code Cache, GPUCache, Service Worker\CacheStorage`, Firefox `cache2` **only**; never cookies, passwords, history, bookmarks, autofill, extensions, sessions. If the browser is running: report size, skip at execution or "close it first" (never auto-closed).
**D. Large files** > 500 MB (setting), review-only. **E. Duplicates**: size → partial hash → full SHA-256 (user-started, selected scopes; skip < 1 MB, system/hidden/reparse); never all copies. **F. Old Downloads** > 90 days → Recycle Bin.
**G. Windows.old & Delivery Optimization:** Windows.old size/age (🔴, official `cleanmgr /sagerun` profile or DISM only, never raw delete); DO cache via supported API/`Delete-DeliveryOptimizationCache`.
**H. Prefetch & font cache:** `C:\Windows\Prefetch` (Caution, little benefit); `FontCache` (OptIn, service stop via helper).
**I. Extras:** installer/temp remnants, `Package Cache` orphans (Caution), `Installer\$PatchCache$` (ReportOnly), Teams/Slack/Discord/Spotify/Zoom cache folders only, Defender history logs (Caution), `Logs\CBS` old logs, `.log/.tmp/.old/.bak` in temp, empty folders & broken shortcuts (ReportOnly).
**J. NEW — AI model & virtual-disk review (ReportOnly):** Ollama/LM Studio model stores, WSL/Docker `.vhdx` sizes (with a copy-able official compaction hint, never executed by FPM), local AI datasets — shown so the user can decide; never selected.
**K. NEW — Project-aware review (ReportOnly by default):** stale `node_modules`, `bin/obj`, `target`, `.gradle`, `.dart_tool`, `build`, `.venv` found under **user-selected project roots** with detected project metadata and last-modified age; user chooses projects, sees rebuild cost, explicitly approves. Never inferred from folder names alone; never part of One-Click.

### 10.3 PHASE 1 — SCAN & REPORT ONLY (delete nothing)
Read-only scan of the categories above, cancellable, bounded, memory-efficient, never following reparse points out of roots, never hydrating cloud placeholders, never crossing network/removable drives unless selected. Present a **numbered table**:

`# | App / Category | Exact Folder Path | Size (MB / GB) | Description & Safety Impact`

(plus tier badge Safe/Caution/Opt-in/Report-only, confidence, app-running state, permission note in a compact sub-line; copy-path and Open folder actions). Stable item numbers for the life of the scan manifest (immutable `ItemId`; sorting/filtering never renumbers). Bottom line: **Total Recoverable Space** (unique bytes, hard-links de-duplicated, labelled *estimate*, complete/partial flag, Safe/Caution/Opt-in sub-totals). Export `.md`/`.csv` (paths redacted by default). *Format example only — never ship it as data:*

```
| # | App / Category | Exact Folder Path | Size | Description & Safety Impact |
|---|----------------|-------------------|------|-----------------------------|
| 1 | ‹App› – Cache  | ‹exact path›      | ‹MB› | ‹what it is; rebuilt on next launch; Safe› |
Total Recoverable Space (estimate): ‹GB›
```

### 10.4 STOP — approval gate (GUI command box + checkboxes + CLI)
After the table **stop**. Show: *"Reply with: `proceed` (delete all listed), `only 1, 2` (delete only #1 and #2), or `keep 1, 2` (skip #1 and #2, delete the rest)."*
- `proceed` = all **eligible** rows (Safe + selected Caution); Opt-in rows only if individually ticked + extra warning; Report-only never.
- Grammar: case-insensitive, tolerant of spaces/commas, ranges (`only 3-7`, `keep 3-7`), rejects out-of-range/duplicates.
- **Ambiguous input ("remove 1 and 2") → delete nothing and ask:** *"Do you mean delete only #1 and #2, or keep #1 and #2 and delete the rest?"*
- Before executing: echo "You are about to delete N items, X GB" with names, paths, tier warnings, delete method; require final **Confirm**. Typed command and checkboxes resolve to the **same typed plan**.
- Approval is bound to scan ID + manifest + rule-pack version + item IDs; expires (configurable), invalidated by restart/rule update/changed scan; replay/tamper rejected.

### 10.5 PHASE 2 — EXECUTE APPROVED & VERIFY
1. Record free space per affected drive (before).
2. **Offer a restore point** (default ON if Caution/Opt-in/system items): `Checkpoint-Computer -RestorePointType MODIFY_SETTINGS` via helper; handle 24-hour limit/disabled protection gracefully; never imply it backs up files.
3. Delete **only approved items**; before each: revalidate canonical path, reparse status, existence, size/mtime vs manifest, whitelist, running-app state, SafetyGuard. Changed → `STALE_RESCAN_REQUIRED`.
4. **Skip individual locked/in-use files** (IOException, access denied, sharing violation) without failing the job; never close user apps; optional retry-on-reboot (`MoveFileEx`) for temp locations only. Failure isolation per item.
5. Methods: Recycle Bin for user files; permanent delete only for rule-approved cache/temp; official tools for system components; optional **Quarantine** (manifest: original path, quarantine path, time, SHA-256, size, reason; user-only ACL; retention/size limits; restore never overwrites; not a backup).
6. Log every item to `cleanup_log.txt` (append-only, rotated 5 MB): timestamp, scan ID, item #, path, bytes, result `DELETED | SKIPPED_LOCKED | SKIPPED_PROTECTED | SKIPPED_WHITELISTED | SKIPPED_ELEVATION | STALE_RESCAN_REQUIRED | FAILED:<reason> | DRYRUN`.
7. **Verify:** re-measure folders and free space. **Final report:** cleaned vs skipped items (with reasons), **total space actually freed**, **free storage before vs after per drive**, actual deleted bytes vs free-space delta (explain differences: compression, hard links, delayed deletion), duration, export.

### 10.6 Profiles (selection presets only)
Quick Clean (Safe temp/cache), AI & Developer Clean, Browser & App Cache, Windows Storage Clean, **Full Cleanup Review (default; nothing pre-approved)**, Custom. Profiles never bypass review, SafetyGuard, whitelist or approval.

### 10.7 ONE-CLICK CLEANUP (single entry point)
1. User presses **One-Click Cleanup** (Home, Storage, Cleanup Center, tray, toolbar, hotkey). If a scan is running the button becomes View/Cancel Scan.
2. `IUnifiedCleanupCoordinator` runs **all** read-only scanner modules (A–I, optional D/E by choice) in bounded parallel work, de-duplicating overlapping bytes, with staged progress (indeterminate unless the denominator is known) and cancel → partial report labelled **Incomplete scan**.
3. **One consolidated review** (the table above + category filters + summary cards).
4. **Clean Safe Items** selects only currently reviewed Safe rows from a *complete* scan (convenience, not approval). Caution unselected; Opt-in/Report-only never auto-selected.
5. One summary + one final **Confirm Cleanup** → one coordinated job → one final report.
6. One-Click never: closes apps, runs disk repair/optimize, uninstalls, empties the Recycle Bin, deletes Downloads/personal files or build outputs without their own approvals. Prior approvals never carry to future scans. Scheduled Safe-only cleanup (if opted in) obeys the same SafetyGuard/dry-run/log rules and never includes uncertain/changed items; first scheduled run is scan-only; toast says "Scan complete — review N candidates", never implies deletion.

### 10.8 Recommendations & ledger
Smart recommendations from measured data only (large cache, cache budget exceeded, low disk, large old downloads, possible duplicate group, "skipped because app is running", "no safe targets found") each with why / what happens / risk / how to recover. **Per-application cache ledger** (size over time, last scan/cleanup, rebuild warning). **Cleanup rule inspector** (which rule matched, version, roots, exclusions, why this tier, "why keep it?"). Scan A vs B comparison. Cleanup History.

---

## 11. SAFETY ENGINE (fail-closed; used by app and helper)

`ISafetyGuard` before **every** deletion: canonicalize paths and resolve junctions/symlinks; **never follow reparse points** out of an allowed root; reject `..`; per-rule allow-list roots; **hard deny-list** (drive roots, `C:\Windows` except named subfolders, `Program Files*`, `C:\Users\<user>`, Documents/Pictures/Videos/Desktop roots, `.ssh .aws .gitconfig .git`, credential/token/key/DB patterns, all `FPM*`, `Farmanullah*` legacy while migrating, `Microsoft.MicrosoftPCManager*`/`MSPCManager*`, `%LOCALAPPDATA%\Microsoft\*` except named WER/Explorer targets); whitelist always wins; dry-run (`--dry-run`) logs only; unknown version/ambiguous match/failed identity → scan-only or skip; handle-based validation against time-of-check/time-of-use swaps where possible; per-file failures logged, never thrown to the UI.
Never touch: user documents/photos/videos/source/project roots; `.git`; Docker/Podman images/containers/volumes; WSL distros and VM disks; OneDrive/Dropbox/Drive placeholders; Android SDKs/AVDs/keystores; model weights, datasets, chat/prompt histories; `WinSxS`, `Windows\Installer`, `$PatchCache$`, restore-point data, pagefile, hibernation file.
**Command safety:** no `cmd.exe /c`, no string-concatenated PowerShell; `ArgumentList`, fixed exe allow-list, typed arguments, timeout + cancellation, captured stdout/stderr; never run downloaded commands or commands from rule JSON.

---

## 12. ELEVATED HELPER

`FPM.Helper.exe` (`requireAdministrator`) launched on demand with `runas`; pipe per §5.1. **Closed set of typed commands:** `CleanWindowsTemp, CleanUpdateCache, CleanPrefetch, CleanFontCache, CreateRestorePoint, SetStartupHklm, WriteHostsBlock/RemoveHostsBlock, NetworkReset(Dns|Winsock|Renew), EnableSandboxFeature, RunCleanmgrProfile, DismAnalyze, DismCleanup`. It validates caller SID, message size, approved plan ID (reject replayed/expired/modified), takes only rule IDs and approved item IDs (no free-form paths/commands), re-runs SafetyGuard, exits after an idle timeout. UAC declined → `SKIPPED_ELEVATION` with reason. Optional (opt-in) read-only fast size index via the helper may be added in §17.

---

## 13. RAM & MEMORY CARE (real diagnostics, safe relief)

**13.1 Memory page** (also summary on Home/toolbar). Timestamped, defined in tooltips: installed/usable RAM, in-use, available, cached/standby (shown separately — not junk), commit charge/limit, paged/non-paged pool, per-process working set / private working set / private bytes / peak / CPU / age / publisher+signature; top consumers; history 1/5/15/60 min; GPU dedicated/shared memory **separate**, never added to RAM. Explain why per-process sums ≠ total RAM.
**13.2 Pressure** from multiple signals (available memory trend, commit pressure, paging) with hysteresis and cooldowns: Healthy / Moderate / High. Configurable thresholds. Recommendations only from real measurements ("process X uses 3.4 GB", "possible memory growth", "review startup apps"); never assume a big app is unwanted.
**13.3 Memory Relief** (separate from file cleanup, own approval): read-only snapshot → eligible user apps listed (nothing preselected) → user selects → "save your work" → `CloseMainWindow()` with a visible bounded wait → if it stays open, ask separately before **End Task** (never silent `Kill()`) → re-measure and report the observed difference. Excludes system/security/accessibility/FPM/Microsoft PC Manager/protected processes. Per-app policy: Never recommend / Ask every time (default) / Allow recommendation — never auto-terminate. Memory Pressure Troubleshooter (advisory). Snapshot export + two-snapshot compare.
**13.4 Prohibited:** standby-list purge/file-cache flush, undocumented memory APIs, bulk or all-process working-set trimming, forced GC in other processes, disabling compression/pagefile/SysMain/Search/Defender, killing by memory size alone, reporting "freed" without measuring. **Audit `IMemoryOptimizer` and remove/disable such code first.**
**13.5 Settings:** thresholds, sampling cadence, cooldown, pause/resume, delete history; store only numeric metrics + needed metadata (no command lines, env vars or contents).

---

## 14. STORAGE INTELLIGENCE & DISK MAINTENANCE

- **Overview per fixed volume:** label, filesystem, total/used/free/free %, time; category accounting (personal, apps, developer/project, caches/temp, system-managed, Recycle Bin, VM/container, **Unclassified**); measured vs Windows-reported vs estimated clearly distinguished; partial scans labelled; coverage indicator (unreadable/excluded/cloud/reparse/unscanned). Metadata only, never read document contents. Every chart has a table alternative.
- **Storage Map:** virtualized folder-size tree, top-N, drill-down, search, Open in Explorer.
- **Growth Watch & forecast:** optional local snapshots (retention 7/30/90/unlimited, pause/clear/export); unusual-growth alerts (alert only); low-space forecast with confidence, only with enough data; per-volume thresholds and budget alerts.
- **Windows system-space (read-only):** component store via `DISM /Online /Cleanup-Image /AnalyzeComponentStore`; Windows Update + Delivery Optimization; WER/dumps; restore/shadow storage; hibernation/pagefile (info only); reserved storage; Windows.old (report-only until the official workflow is chosen). Component cleanup = separate, typed, elevated, confirmed; never raw-delete `WinSxS`; never `/ResetBase` routinely.
- **Drive Health & Optimize:** model/media type (SSD/HDD/unknown), health/reliability/temperature/wear **only if exposed** (else "Not available from this device/driver" — never invent a score), TRIM status. Read-only **Analyze** first; SSD → Windows retrim only when verified; HDD → Windows optimize after analysis + approval; unknown/Storage Spaces → open Windows Optimize Drives. No forced defrag on SSD, no formatting/partitioning, no `chkdsk /f /r` silently; repairs are separate with reboot/lock warnings; none run during scans or schedules.
- **Storage Sense:** show settings, open native page, optional reminders; never change Storage Sense or delete Downloads without an explicit user setting.
- **Per-volume controls:** include/exclude fixed drives, pause/resume a scan; network/removable/cloud excluded by default.

---

## 15. "SHOW TOOLBAR ON THE DESKTOP" — FLOATING TOOLBAR WITH NETWORK SPEED

Parity-tested against the reference (REA) and implemented as a real overlay.
- Settings toggle **Show toolbar on the desktop** (persisted; default Off unless REA shows otherwise). Draggable, optional always-on-top, edge-snapping, collapsible, position persisted **per monitor and DPI**, `WS_EX_TOOLWINDOW` (not in Alt-Tab), never steals focus. Handles monitor disconnect/reconnect, DPI change, taskbar position, sleep/resume; off-screen saved position → primary monitor. Compact mode (key metrics) + expanded drawer; drag handle, pin, opacity within readable contrast, auto-hide, reset position, hide.
- **Live Download / Upload speed** from real NIC byte-counter deltas (KB/s, MB/s), smooth; adapter selection (auto-active, named, "All active" only when aggregation is reliable); handles VPN/virtual/disconnected/multiple adapters/counter resets; tooltip shows adapter, interval, last update. **Never labelled "Internet speed"**; the speed test is a separate, user-started action with a named endpoint.
- Optional CPU %, RAM % (green < 70, amber 70–85, red > 85, with text), disk activity — from the **shared** telemetry sampler.
- **Tool drawer** (reorder/pin/hide; only show implemented tools; unavailable → disabled with reason): One-Click Cleanup, Quick Boost, Quick Scan, Screenshot/Snipping Tool, screen recorder, Notepad, Calculator (fallback), Task Manager, Resource Monitor, network status/diagnostics, Cleanup Center, open FPM, Settings, Pause scheduled scans, Lock. No clipboard monitoring.
- Low CPU/RAM: modest configurable cadence; pause/lower when hidden, on battery or under pressure; record measured overhead in `BUILD_STATUS.md`.

---

## 16. ADDITIONAL FEATURES BEYOND MICROSOFT PC MANAGER (build after §4, §11, §10 are stable)

1. **Command palette** (`Ctrl+K`): jump to any page/action (Scan, Boost, Memory, Whitelist…); keyboard-first.
2. **First-run onboarding:** theme, coexistence note, toolbar opt-in, scan-only schedule choice, privacy summary; skippable.
3. **Quiet/Focus mode:** pause notifications and scans while a full-screen app/presentation runs (`SHQueryUserNotificationState`); separate low-disk / scan-complete / memory / cleanup-result alerts; quiet hours.
4. **Real boot-time tracking** from Windows diagnostics events; startup impact review (measured vs estimated labelled).
5. **Undo Center:** quarantine contents, restore instructions, recent Recycle Bin actions, whitelist and exclusions in one place.
6. **Maintenance readiness check:** helper version, permissions, rule-pack validity, log writability, free space for reports/quarantine, scheduler integrity (diagnostic only, modifies nothing).
7. **Cleanup Center** categories (AI & IDE, Developer Cache, Windows, Browser & App, Logs & Crash, Old Downloads, Large Files, Duplicates, Uninstall Leftovers, Custom Locations, History) — each a working list, none decorative; rule **coverage dashboard** (supported vs detected vs unsupported versions).
8. **AI Workspace Guardian:** tracks Antigravity/Freebuff/Omnirush/IDE cache growth and notifies when a user-set budget is crossed (recommendation only).
9. **Project-aware cleanup review** (K) and **AI model / VHDX review** (J).
10. **Stale-app finder:** apps not launched for N days (from the local usage tracker) as uninstall *suggestions*.
11. **Settings export/import** (non-secret), **portable privacy dashboard**, scan-history retention controls.
12. **Maintenance summary export** (HTML/Markdown, redacted by default).
13. **Resource pressure history** (correlation only, no causal claims) and **before/after observation** workflow (baseline → maintenance → settle → compare; may say "no measurable change").
14. **Declarative rule-pack import** (validated schema, user-initiated, no remote fetch, no code).
15. **Cleanup schedule preview:** next run, categories, scan-only vs Safe-tier, Pause Until / Skip Next / Run Scan Now.
16. **Storage bookmarks:** pinned folders tracked over time (never cleanup permission).
17. **Network-aware developer maintenance:** show likely re-download size before approving package-manager cache cleanup (no network calls unless the user acts).
18. **Low Resource Mode** (less polling, no decorative motion, lower scan concurrency) — never weakens SafetyGuard or logging.

---

## 17. PERFORMANCE ENGINEERING (speed is a feature)

**Budgets (measure on the owner's laptop; report p50/p95 with test conditions, never fake a pass):** interactive main window ≤ 2.5 s cold; idle tray RAM target < 50 MB (report real numbers if the WPF runtime makes it unrealistic); UI 60 fps during scans; no leaks over a 1-hour soak.
- **Startup:** show the shell first; lazy-load services; no full scan, process enumeration, scheduled-task parse or icon extraction at launch; `PublishReadyToRun`, tiered PGO, avoid heavy reflection/Hosting overhead, source-generated JSON; cache/lazy the slow Task Scheduler scan with a progress ring.
- **Scan engine:** enumerate only rule roots (never "search the whole drive for a guessed name"); `FindFirstFileEx` with large-fetch + manual stack (no recursive allocation of huge lists); bounded channels; per-volume parallelism tuned for HDD vs SSD/NVMe; stream and aggregate counters (never hold every path in memory); share discovery results between modules; de-dup hard links; coalesce/throttle progress events to the UI; prompt cancellation and handle cleanup. Optional **opt-in read-only MFT/USN size index** via the helper for very fast Storage Map (administrator, read-only, labelled).
- **Scan metadata cache:** a hint only (path, file ID, size, mtime, rule version), age-labelled; invalidated on mismatch; **every file is revalidated before deletion**; never presented as a fresh measurement.
- **UI:** virtualized lists, deferred/LRU-bounded icon cache, frozen brushes/geometry, avoid `DropShadowEffect` in lists, one shared telemetry sampler (Home/Memory/Performance/Toolbar), pause timers/animation when hidden, avoid frequent WMI (use counters/events).
- **Diagnostics page** shows FPM's own CPU/RAM/threads/queues/timers. Record scan files/sec, elapsed, CPU/RAM overhead, I/O impact, cache-cold/warm.

---

## 18. LOCALIZATION, ACCESSIBILITY, PRIVACY, RESILIENCE

- English, **اردو (RTL)**, Hindi, Arabic via `.resx`; every string/tooltip/error/notification externalized; Urdu font stack `Noto Nastaliq Urdu` → `Segoe UI`; culture-aware dates/numbers.
- Full keyboard navigation, `AutomationProperties.Name` everywhere, screen-reader announcements, high-contrast support, visible focus ≥ 3:1, DPI/multi-monitor correct, reduced motion.
- Privacy page: local data, exact paths, retention, network requests (only user-started), clear/reset actions. Never log file contents, tokens, env values or command-line secrets; redact path segments in exports by default.
- Global exception handler + crash log; never crash on locked files/permissions/disconnected drives/WMI-WUA failure; every button works or is disabled with a reason; every long task shows progress + Cancel; destructive dialogs name the exact operation, count and size.

---

## 19. INSTALLER, PORTABLE, BUILD

- Inno Setup `installer/FPM.iss`: preserved AppId, `{autopf}\FPM`, Start-menu shortcut, optional startup entry/task, uninstall removes **only FPM** artifacts, yellow wizard images. Upgrade in place from the old install; don't remove the old app before FPM launches and migration verifies.
- Portable: zip + `portable.flag` (or `--portable`): data under `.\Data\`, **no registry, Run value or tasks** (controls disabled with tooltip).
- README rewrite: overview, screenshots (Light **and** Dark), features, safety model, how to add a cleanup rule (`cleanup-rules.json` format), coexistence, troubleshooting (transient `MSB3026`: retry, `-m:1`), license. Commands:
```
cd app
dotnet restore PCManager.sln
dotnet build PCManager.sln -nodeReuse:false -m:1
dotnet test PCManager.sln
dotnet run --project src/PCManager/PCManager.csproj
dotnet publish src/PCManager/PCManager.csproj -c Release -r win-x64 --self-contained false -p:PublishSingleFile=true -o ../publish
iscc ..\installer\FPM.iss
```
- Keep `PROJECT_SPEC.md`, `BUILD_STATUS.md`, `CHANGELOG.md`, `REA_REFERENCE_AUDIT.md` current and truthful after every phase.

---

## 20. TEST PLAN (new `PCManager.Tests`)

Deny-list; `..\` traversal; junction/reparse escape; path swap between scan and execution; file changed after approval; approval expiry/replay/tamper; locked-file skip; whitelist precedence; **scanner-has-no-delete reflection test**; command parser (`proceed`, `only 1, 2`, `only 3-7`, `keep 1, 2`, ambiguous `remove 1 and 2`, out-of-range, empty); restore-point fallback; `StartupApproved` byte toggling; `ByteFormatter`; duplicate grouping; selection maths; unique-bytes de-duplication; **fixture folders** for Antigravity/Freebuff/Omnirush/VS Code/Cursor proving only junk subfolders are touched and settings/tokens/DBs/extensions survive; Electron look-alike false positives; multiple browser profiles; package manager missing/version mismatch; Docker never selects images/containers/volumes; project folders/`node_modules`/model weights protected; cloud placeholders and disconnected drives; cancellation mid-scan and mid-execution; partial reports; quarantine restore conflict; report redaction; migration (success, rollback, unknown files); Light/Dark resource completeness; RTL; keyboard navigation; accessible names; large-directory memory/concurrency limits; contrast script over all token pairs.

---

## 21. EXECUTION PLAN — TASK CARDS (do in order; one card per session)

| ID | Card | Done when |
|---|---|---|
| **R1** | REA audit of `Microsoft PC Manager Installer.exe` (§4) | `REA_REFERENCE_AUDIT.md` complete with evidence |
| **R2** | Fix actionable parity gaps from R1 | all fixable PARTIAL/MISSING → MATCH or DEVIATION-SAFETY, retested |
| **P0** | Re-baseline: read repo + 3 audit files, reconcile Feature Matrix, create `AGENT_STATE.md` | matrix matches code |
| **S1** | FPM identity constants + legacy migration preflight/manifest/rollback (§5) | migration tests green; old/new mutex guard |
| **S2** | `ISafetyGuard`, deny/allow lists, whitelist service, dry-run, `cleanup_log.txt`, scanner/cleaner split, test project | §20 safety tests green |
| **S3** | Memory code audit: remove bulk trim/purge (§13.4) | reflection/grep test clean |
| **H1** | Elevated helper + pipe + typed commands + `IElevationService` (§12) | Windows temp, update cache, HKLM startup, restore point work |
| **C1** | Rule catalog, `ApplicationIdentity`, Antigravity/Freebuff/Omnirush packs, discovery, "Help identify folder" | fixture tests green |
| **C2** | Scanners A (AI IDEs) + B (Windows) | read-only, numbered data, totals |
| **C3** | Scanners C (dev/browser) + G/H/I + D/E/F + J/K | all categories tiered |
| **C4** | Report UI (5 columns), manifest, command parser + approval gate (GUI + CLI) | `remove 1 and 2` clarifies, deletes nothing |
| **C5** | Executor, restore point, quarantine, verification, final report, history | per-item isolation, before/after free space |
| **C6** | Unified coordinator, profiles, **One-Click Cleanup**, recommendations, ledger | one scan → one review → one confirm |
| **D1** | Design tokens/themes (§8.1–8.2), contrast script, D1–D16 fixes | both themes pass contrast |
| **D2** | Shell: chrome (snap layouts), nav rail/sidebar/bottom nav, 5 breakpoints | no clipping 360–1440+ |
| **D3** | Home: tips carousel, PC Boost hero, 2×2 grid, Circle to Act, Bento layout | live data, animations, reduced-motion |
| **D4** | FPM logo, 2.5D hero icons, line icons, motion polish | tested at 100–200 % scaling |
| **M1** | Memory page, snapshots, pressure analyzer, Memory Relief (§13) | before/after measured |
| **T1** | Storage Map, growth watch, drive health, DISM analyze, Downloads, Large files, Duplicates delete | read-only by default |
| **A1** | Apps: Store/MSIX, deep uninstall + leftover scan + `.reg` backups, startup publisher/impact | refresh after uninstall |
| **N1** | Protection additions: real scan, guard, popup/hosts, network + speed test | confirmed actions only |
| **N2** | AI Tools (OCR, hotkeys, providers), Restore (drift), Agents (sandbox), Feedback | no fake success |
| **B1** | **Desktop toolbar + network speed + tool drawer + tray verification** (§15) | persists per monitor/DPI |
| **X1** | Settings: scheduler `\FPM\`, portable, localization (Urdu RTL), usage tracker, updates, migration helper, privacy, command palette, onboarding, focus mode | portable writes nothing |
| **V1** | Performance pass (§17) with measured numbers | recorded in `BUILD_STATUS.md` |
| **V2** | Dark + all-width screenshots, accessibility pass, simultaneous-run test, installer, README, audit docs | §22 complete |

---

## 22. FINAL ACCEPTANCE CHECKLIST (report each line with evidence)

**Parity & identity**
- [ ] REA run against the exact root installer; hash/version/environment/output recorded; actionable gaps fixed; no Microsoft code/assets copied; wording is "behavior parity", not "identical".
- [ ] FPM is the only product name in UI, tray, installer, About, notifications; old name only in migration code/tests.
- [ ] Runs 10 min side by side with Microsoft PC Manager, no shared process name, mutex, registry key, folder, hotkey, task, URI.
- [ ] Migration preserves settings, keeps rollback data, never cleans legacy folders while active; AppId preserved.

**Cleanup & safety**
- [ ] Phase-1 scan deletes nothing (reflection test + manual) and prints the 5-column numbered table + Total Recoverable Space.
- [ ] Stops after the table; `proceed`, `only 1, 2`, `keep 1, 2`, ranges work; "remove 1 and 2" asks to clarify and deletes nothing.
- [ ] Antigravity/Freebuff/Omnirush/VS Code/Cursor scans touch only cache/log/crash/update-installer folders; settings, tokens, extensions, chat/project DBs untouched (fixtures).
- [ ] Unverified app folders are scan-only; no guessed path is ever cleaned.
- [ ] Locked files skipped individually; every action in `cleanup_log.txt`; stale/changed/expired approvals rejected.
- [ ] Restore point offered; final report shows cleaned vs skipped, **space actually freed**, and **free storage before vs after** per drive.
- [ ] Browsers: every profile, cache only; cookies/passwords/history/bookmarks untouched. Docker: build cache only.
- [ ] **One-Click Cleanup** = one scan, one review, one confirm, one report; Safe rows only via Clean Safe Items; never closes apps/empties Recycle Bin/deletes personal files.
- [ ] Boost/Smart Boost/Health Check/schedule never delete without the approved flow; scheduled runs are scan-only by default.
- [ ] No registry cleaner, RAM cleaner, standby purge, bulk trim, forced GC or undocumented tweak.

**RAM & storage**
- [ ] Memory page shows real physical/available/committed/per-process data with definitions; GPU memory separate; relief is per-app, graceful-first, explicit End Task, before/after measured.
- [ ] Storage separates measured/estimated/unclassified, flags partial scans; component store analysis read-only; no raw delete of WinSxS/Installer/restore data; SSD/HDD handled correctly.

**Toolbar**
- [ ] "Show toolbar on the desktop" works, persists per monitor/DPI; download/upload from real counters and not labelled Internet speed; every tool works or is disabled with a reason.

**Design & UX**
- [ ] Palette, logo, chrome, nav, 5 responsive modes and Home components match §8 (live data; D1–D16 fixed); compact nav keeps everything reachable.
- [ ] Light and Dark verified with **real screenshots** of every screen at compact/standard/expanded; contrast script passes; reduced motion honored; 3D hero icons consistent, minimal UI, no fake charts or dead controls.

**Performance & quality**
- [ ] 0 warnings/0 errors, tests green; startup, scan throughput, CPU/RAM overhead measured and recorded; idle RAM reported honestly; UI responsive and lists virtualized.
- [ ] Portable mode writes nothing to registry/startup/tasks; installer installs/uninstalls without touching Microsoft PC Manager.
- [ ] README and `PROJECT_SPEC.md`/`BUILD_STATUS.md`/`CHANGELOG.md`/`REA_REFERENCE_AUDIT.md` are current and truthful.

**Final rule:** parity first, then safety, then measured discovery, then explicit approval, then verified execution, then polish. If the code cannot prove an item is safe, it reports it and skips it.

**Begin with card R1 (REA gate). Do not ask permission between cards; ask only for decisions that are destructive or irreversible.**
