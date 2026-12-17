# MASTER PROMPT v4 — "Farmanullah PC Manager" (Windows 10/11)
### Integrated continuation prompt: verify Microsoft PC Manager parity, finish the existing app, implement the responsive solar-gold design, and deliver the safe intelligent cleanup system

> **How to use:** Give this entire file to your coding agent (Antigravity / Gemini / any agent) together with the repository. Also give it `PROJECT_SPEC.md`, `BUILD_STATUS.md` and `CHANGELOG.md`. Those three files describe the code **as it exists today** (commit `9a56711`, 2026-11-22); this prompt describes where it must go.
>
> **Non-negotiable rules for the agent**
> 1. **Extend, do not restart.** Working code stays. Refactor only what blocks a requirement here.
> 2. Write every file in full. **No stubs, no `TODO`, no `// implement later`, no "...rest of code", no fake or sample data in shipped code.**
> 3. If something cannot be done safely or Windows blocks it, implement the safe subset, say so in the UI, and document it in the README. Never display a number the code did not measure.
> 4. After every phase: `dotnet build` with **0 warnings, 0 errors**, tests pass, and print a one-paragraph status plus the updated Feature Matrix (`[DONE] / [PARTIAL] / [MISSING]`).
> 5. Ask the owner only about decisions that are destructive or irreversible. Everything else is decided in Section 1.

---

## 0. ROLE & OBJECTIVE

You are a **Senior Windows Desktop Engineer, Windows-internals/security specialist and Fluent UI/UX designer**.

Finish **Farmanullah PC Manager**, a native Windows utility that:
1. matches **every feature of Microsoft PC Manager 3.23** (Home, Protection, Storage, Apps, AI Tools, Restore, Agents, Settings, Feedback, floating toolbar, tray, Smart Boost);
2. wears its **own warm yellow / honey identity** (same layout language as Microsoft PC Manager, golden instead of blue);
3. adds a **powerful, safe, two-phase cleanup engine** that hunts cache, temp, log and leftover junk from **Google Antigravity, Freebuff, Omnirush, other AI IDEs/agents, dev tools, browsers and Windows itself**.

The owner will **uninstall Microsoft PC Manager** when this app is complete, so this app must fully replace it. Until then both run side by side on the same laptop and **must never conflict**. Microsoft PC Manager is installed as MSIX `Microsoft.MicrosoftPCManager_3.23.3.0_x64__8wekyb3d8bbwe`.

---

## 1. STARTING STATE & BINDING DECISIONS

### 1.1 What already exists (do not rebuild)
- Solution `app/PCManager.sln`, four projects: `PCManager.Core` (`net8.0`), `PCManager.Services`, `PCManager.ViewModels`, `PCManager` (shell → `FarmanullahPCManager.exe`) (`net8.0-windows`). C# 12, nullable on. `CommunityToolkit.Mvvm` 8.3.2, `Microsoft.Extensions.DependencyInjection` 8.0.1, DI registered in `Services/DependencyInjection/ServiceCollectionExtensions.cs` plus WPF-only services in `App.xaml.cs`.
- Build passes with 0 warnings. Command: `cd app && dotnet build PCManager.sln -nodeReuse:false -m:1`.
- Done: identity layer (`Core/AppInfo.cs`), single-instance mutex, six-screen shell (Home, Protection, Storage, Apps, Toolbox, pinned Settings), PC Boost (honest measured results), Smart Boost, Defender/Update status, repair cards, 5-category deep cleanup (checkboxes), large-file scan, duplicate detection (read-only), Storage Sense toggle, process list + End Task with protected refusals, startup manager (Run/RunOnce/Startup folders/Task Scheduler with real toggles), Win32 installed-app list, floating toolbar, Toolbox tools, Settings, Light/Dark theme dictionaries, logging.
- Known gaps you must close (from the audit): Dark theme never visually verified; no Store/MSIX listing; no cleanup categories A/C/D; **no in-app two-phase approval protocol**; no runtime SafetyGuard/blocklist (safety is "by omission" today); no elevation helper; no automated tests; duplicate delete missing; floating-toolbar position not persisted; tray icon not visually verified; AI Tools / Restore / Agents / Feedback screens do not exist; no scheduler, whitelist, portable mode, localization, restore point, cleanup log file in the required format.

### 1.2 Decisions on the audit's open questions (final — do not re-ask)
| Open question | Decision |
|---|---|
| Wpf.Ui required? | **No.** Keep the hand-written Fluent XAML. Do **not** add the package. Add controls only as local styles in `Styles/Controls.xaml`. |
| AppUserModelID | **Keep** `FarmanullahPCManager.Desktop.8A4F2C1E` (already unique). Use it for toasts too. |
| Registry root | **Create and use** `HKCU\Software\FarmanullahPCManager\` for *state that must survive settings.json loss*: default-browser baseline, hosts/proxy baselines, startup-entry baseline, scheduler markers, restore-drift snapshots. Portable mode skips it. |
| Palette hexes | **Use the v4 Solar Yellow & Amber palette in §4.1.** It supersedes the older shipped honey token values; migrate all resources consistently and verify contrast. |
| Card radius | Keep base `Card=10`, `ActionCard=8`; use the explicitly specified 12 px radius for the Home utility tiles in §23. |
| Two-phase cleanup | **Must live inside the application** (numbered table + typed command + stop gate) *and* via CLI. Checkbox UI remains as the GUI path to the same engine. |
| Store/MSIX apps | **List them** via `Get-AppxPackage` (read-only), uninstall via `Remove-AppxPackage` for the current user with confirmation; framework/system packages hidden and refused. |
| Duplicate deletion | **In scope**, Recycle-Bin only, never delete the last copy, full-file SHA-256 confirmation before offering delete. |
| Elevated helper | **Ship it** (Section 8). Main app stays `asInvoker`. |
| Dark theme verification | **Required**: screenshots of all screens in Dark before sign-off. |
| Namespaces/projects | **Keep existing** `PCManager.*` names. Do not rename to `Farmanullah.PCManager.*`. Identity strings (exe, product, mutex, data folder, Run value) already carry the Farmanullah name. |
| Version | Keep `3.23.3` UI string; bump the semantic file version per phase (`0.2.0` …). |

---

## 2. CRITICAL CONSTRAINT — ZERO CONFLICT WITH MICROSOFT PC MANAGER

| Area | Value (unique to this app) | Rule |
|---|---|---|
| Executable | `FarmanullahPCManager.exe`; helper `FarmanullahPCManager.Helper.exe` | Never `MSPCManager*`, `PCManager.exe`, `PCMgr*` |
| Single-instance mutex | `Global\FarmanullahPCManager_SingleInstance_8A4F2C1E` | exists |
| AUMID | `FarmanullahPCManager.Desktop.8A4F2C1E` | exists |
| Data folder | `%LOCALAPPDATA%\FarmanullahPCManager\` (`settings.json`, `logs\`, `cleanup\`, `feedback\`, `whitelist.json`, `backups\`) | never under any `Microsoft` folder |
| Registry | `HKCU\Software\FarmanullahPCManager\`; startup Run value **`FarmanullahPCManager`** only | never touch another app's Run value; never write `HKCU\Software\Microsoft\PCManager\*` |
| Named pipe (helper IPC) | `\\.\pipe\FarmanullahPCManager.Helper.<UserSID>` ACL-restricted to current user SID | |
| URI scheme | `farmanullah-pcmanager:` (register only if needed, in HKCU, removable) | **never** `mspcmanager:`, `pcmanager:`, `ms-pcmanager:` (audit confirmed none present) |
| Global hotkeys | Circle to Act `Ctrl+Alt+Shift+Y`; Boost `Ctrl+Alt+Shift+B`; Quick Scan `Ctrl+Alt+Shift+S` | **Never `Ctrl+Shift+A`** (Microsoft's default). `RegisterHotKey` failure → UI says "hotkey in use", never crashes |
| Scheduled tasks | Task Scheduler folder `\Farmanullah\` (e.g. `\Farmanullah\AutoClean`) | create/remove only inside it |
| Temp | `%TEMP%\FarmanullahPCManager\` | |
| Tray icon | fixed GUID generated once and hard-coded | |
| Logs | `app-YYYYMMDD.log` + `cleanup_log.txt` inside own `logs\` | |

**Code-enforced coexistence safeguards**
1. **Detection (read-only):** at startup detect package `Microsoft.MicrosoftPCManager` (`Get-AppxPackage`) and processes `MSPCManager*`, `MSPCManagerService`, `MPCMDRUN`. Show an info card on Home: *"Microsoft PC Manager is installed. Both apps can run together; remove it from Windows Settings when you are ready."*
2. **Protected list** (hard-coded, already partly in `AppInfo.ProtectedProcessNames`): extend with `Microsoft.MicrosoftPCManager*` paths. Process Manager can never end them, Startup Manager never toggles them, Cleanup never deletes inside them, Deep Uninstall refuses them (shows "Remove from Windows Settings" instead). Boost skips them.
3. **Migration helper** (Settings): button opens `ms-settings:appsfeatures`, explains the removal steps. Never uninstalls Microsoft PC Manager automatically.
4. **Uninstaller / "Reset app data"** removes only Farmanullah keys, folders, tasks.
5. **Simultaneous-run test** (currently `[PARTIAL]`): add a documented manual + scripted check that both apps run together for 10 minutes (Boost in each, tray in each, startup toggles in each) with no cross-effects; record result in `BUILD_STATUS.md`.

---

## 3. TECH STACK & ARCHITECTURE (as built — extend)

- .NET 8, C# 12, WPF, MVVM with `CommunityToolkit.Mvvm` source generators, DI as above. Win32 P/Invoke in `Services/Interop/NativeMethods.cs`; WMI via `System.Management`; `System.Drawing.Common` for capture; `UseWindowsForms` only for the tray `NotifyIcon`.
- **Add packages only as needed** (pin versions): `Serilog` + `Serilog.Sinks.File` *only if* it replaces `AppLogger` cleanly (otherwise keep `AppLogger`); `Microsoft.Toolkit.Uwp.Notifications` (toasts); `TaskScheduler` (Task Scheduler wrapper, or keep PowerShell calls with `ArgumentList`); test stack `xunit`, `Moq`, `FluentAssertions`; for OCR target `net8.0-windows10.0.19041.0` on the shell project (needed for `Windows.Media.Ocr`).
- **Dependency chain stays one-way:** `Core` ← `Services` ← `ViewModels` ← `PCManager`. New projects: `PCManager.Helper` (elevated helper, console/windowless exe, `requireAdministrator` manifest) and `PCManager.Tests`. The helper references `Core` only.
- **Privileges:** main exe `asInvoker`. Admin-only work (see Section 8) goes through the helper launched with `runas` on demand.
- **Performance targets:** < 50 MB RAM idle in tray; all system queries async with `CancellationToken`; UI 60 fps; `DispatcherTimer`s paused while the window is hidden; file walkers use channels/`Parallel` with caps.
- **Quality bar:** nullable warnings = errors in `Core`, `Services`, `ViewModels`; analyzers on; no `catch {}` without a logged reason.
- **Publish:** `dotnet publish app/src/PCManager/PCManager.csproj -c Release -r win-x64 --self-contained false -p:PublishSingleFile=true -o publish`.

### Required service interfaces (add what is missing, keep names consistent with existing code)
Existing: `IPcBoostService`, `IMemoryOptimizer`, `IProcessManager`, `IProcessService`, `IStartupManager`, `IAppStartupService`, `IDeepCleanupService`, `IStorageAnalyzer`, `IStorageService`, `IDuplicateFinderService`, `IInstalledAppService`, `ISystemRepairService`, `IDefaultBrowserService`, `IDefenderStatusService`, `IWindowsUpdateStatusService`, `IProtectionService`, `ITempFileCleaner`, `IBrowserCacheCleaner`, `IRecycleBinService`, `IStorageSenseService`, `IToolboxService`, `IToolLauncher`, `ISettingsService`, `IAppLogger`, `IThemeService`, `IFloatingToolbarHost`, `INavigationService`.
**New:** `ISafetyGuard`, `IScanner`/`ICleaner` (split, see §6), `ICleanupCatalog` (rule registry), `ICleanupCommandParser`, `ICleanupReportService`, `IRestorePointService`, `ISchedulerService`, `IWhitelistService`, `IElevationService` (+ helper IPC client), `IAppxService`, `IBaselineService` (registry baselines), `IRestoreDriftService`, `IPopupGuardService`, `IHostsBlocklistService`, `INetworkService`, `ISpeedTestService`, `IOcrService`, `IScreenCaptureService`, `IHotkeyService`, `ILocalizationService`, `IUsageTrackerService`, `ISandboxService`, `IFeedbackService`, `IAiToolDiscoveryService`, `IPortableModeService`, `ICoexistenceService`.

---

## 4. VISUAL IDENTITY — YELLOW FLUENT

Same compact-utility layout as Microsoft PC Manager; **only the identity colour changes from blue to warm honey**. Brush keys are **already implemented** in `Styles/Themes/Light.xaml` / `Dark.xaml` and swapped at index 0 of the merged dictionaries by `ThemeService`. Every colour is consumed via `DynamicResource`; **no hard-coded hex in views**.

### 4.1 Canonical tokens — v4 Solar Yellow & Amber (supersedes the older v2/v3 honey tokens)
The following is the final palette. Replace the older `#C98A00` / blue-accent assumptions throughout XAML, resources, icons, charts, hover states, links, focus states, and installer assets. Do not leave old blue accent resources in any view. Keep semantic colors distinct from the brand accent.

| Key | Sunlit Light Mode | Obsidian & Gold Dark Mode |
|---|---|---|
| `App.Background` | `#FFFDF7` | `#121214` |
| `App.Rail` | `#FFFBEB` | `#171719` |
| `App.Card` | `#FFFFFF` | `#1C1C1F` |
| `App.CardHover` | `#FFFBEB` | `#26262A` |
| `App.Border` | `#F3E8C8` | `#3B3730` |
| `App.Text` | `#18181B` | `#F9FAFB` |
| `App.Subtle` | `#625B4D` | `#C8C5BE` |
| `App.Accent` | `#F59E0B` | `#FACC15` |
| `App.AccentHover` | `#D97706` | `#F59E0B` |
| `App.AccentPressed` | `#B45309` | `#D97706` |
| `App.AccentText` | `#18181B` | `#18181B` |
| `App.Link` | `#B45309` | `#FACC15` |
| `App.AccentSoft` | `#FEF3C7` | `#3A3016` |
| `App.PreviewBadgeFill/Text` | `#FEF3C7` / `#92400E` | `#3A3016` / `#FDE68A` |
| `App.Success` | `#047857` | `#34D399` |
| `App.Warning` | `#B45309` | `#FBBF24` |
| `App.Critical` | `#B91C1C` | `#F87171` |
| `App.Selection` | `#FEF3C7` | `#3A3016` |
| `App.Track` | `#E5E7EB` | `#3F3F46` |

Storage segment brushes must remain distinguishable in both themes: User Files `#D9485F`, Application Files `#D97706`, System Files `#A16207`, Recycle Bin `#15803D`, Other `#6B6250`; create brighter dark-theme variants that preserve readable labels. The 4-petal app emblem uses `#FACC15`, `#F59E0B`, and `#D97706` with restrained glossy highlights, not a Microsoft logo or copied reference asset.

**Contrast and accessibility gate:** target WCAG AA contrast (≥4.5:1 for normal text; ≥3:1 for large text and meaningful non-text controls). Use charcoal `#18181B` on gold/yellow action fills; do not use white text on bright yellow. Use deep amber `#B45309` for light-theme links, not the bright button-fill color. Run a script against every foreground/background pair, including disabled, hover, focus, badges, chart labels and progress indicators. Fix every failed pair before sign-off. A hue alone must not communicate a status; pair color with text/icon/state.

### 4.2 Shell (existing implementation must be adapted to responsive behavior)
- Expanded desktop default target: 1280×820. Minimum supported window width is 360 px; choose a practical minimum height and provide scrolling instead of clipping. Keep the custom 44 px title bar where space permits, `WindowChrome`, optional back arrow on sub-pages, the 4-petal logo, app title, version badge, and Minimise / Maximise / Restore / Close controls. Window resizing must remain native and functional.
- Responsive navigation and layout breakpoints are specified in §23. Do not retain the old fixed 1020×660 minimum or fixed 236 px rail: these conflict with the required compact and standard modes.
- Expanded rail target is 220 px; standard rail target is 72 px; compact mode uses bottom navigation or a collapsible drawer. Preserve all destinations, moving lower-priority destinations into a labelled More/overflow sheet in compact mode rather than removing them.
- Cards, buttons, toggles, sliders, pills and progress controls remain local styles in `Styles/Controls.xaml`. Keep Card radius 10, ActionCard radius 8 unless a more specific component spec in §23 says 12. Use 1 px warm borders and restrained shadows.
- Typography: Segoe UI Variable first, Inter only if bundled/licensed and available, then Segoe UI fallback. Use tabular numbers for all changing numeric metrics. Page title 22 Bold, card header 15 SemiBold, secondary 12–13, metric labels readable at all DPI scales.
- Motion: 150–220 ms for navigation, 200 ms for hover/press/progress transitions, with reduced-motion preference respected. Do not animate window geometry in a way that fights the native resize operation.
- Theme setting labels: **Sunlit Light Mode** (default) and **Obsidian & Gold Dark Mode**. A `System` option may remain as an additional choice if the current app supports it. Switch live without restarting where feasible.
- Surface material: use supported Windows 11 DWM system-backdrop/Mica/Acrylic integration where available, with an opaque warm-color fallback on unsupported Windows versions, remote sessions, disabled transparency, or composition failure. WPF does not use CSS `backdrop-filter`; do not fake blur with a blurry screenshot. Keep cards readable and opaque enough for contrast.
- Produce multi-size `.ico` (16–256), tray icon light/dark variants, and installer artwork in the new palette.

---

## 5. SCREENS — FULL PARITY + UPGRADES

All figures come from **real system data**. No marketing/ads, no Microsoft 365 promos, no remote content.

### 5.1 Home *(exists — extend)*
- **Tips banner card** (soft gold gradient): lightbulb badge, rotating **local** tips generated from real findings (e.g. "Clear 3.2 GB of AI-IDE cache", "5 startup apps slow your boot"), link "More tips >" → Health Check. Plus the **Coexistence info card** (§2.1).
- **PC Boost card** (done): memory %, temp size, **Boost**, **Smart Boost** switch, honest result line (working sets trimmed, available-memory before → after with signed delta, temp bytes actually deleted). Keep. Add a "Set Smart boost" link → Settings.
- **2×2 quick cards:** Health check (last check date), Process (running app count), Deep cleanup (`Local Disk (C:) used/total`), Startup (enabled count + measured/estimated boot impact).
- **Health Check page (new, from the "Health check" card):** async multi-category scan with checkboxes, sizes/counts and **Proceed**. Categories: temporary files, browser caches, Recycle Bin, AI-IDE/agent caches, high-impact startup apps, pending Windows updates, Defender status, low disk space, memory pressure. **Live dashboard:** CPU %, RAM used/total, per-disk usage and I/O, GPU % (performance counters/WMI where available), temperatures when exposed, battery health (`powercfg /batteryreport` parsing or WMI), uptime, top-5 resource-hungry apps, **app-usage trend** from the local usage tracker. Overall **Health Score 0–100** with listed deductions (each deduction states its cause and size).
- **Circle to Act card** (new): sparkle icon, "OCR, image translate, smart copy", outlined **Capture** button → §5.5.

### 5.2 Protection *(exists — extend)*
Done: status banner, Defender/Update detail, four repair cards. Add / fix:
1. **Virus & threat protection** — real **Scan** button: `Start-MpScan -ScanType QuickScan` (fallback `MpCmdRun.exe -Scan -ScanType 1`), progress + result, link `windowsdefender:`.
2. **Windows Update** — last-updated timestamp + Available/Up to date via WUA COM (`Microsoft.Update.Session`, `IsInstalled=0`), chevron opens `ms-settings:windowsupdate`. Keep the honest limitation (no installing).
3. **Default-browser guard** — baseline stored in `HKCU\Software\FarmanullahPCManager\Baselines`, compared at startup and every 15 min; a change raises a toast and a Restore-screen item. **Never forge `UserChoice` hashes**; guide the user to `ms-settings:defaultapps`.
4. **Taskbar repair** (done: Explorer restart) — add icon-cache (`iconcache_*.db`) and thumbnail-cache clearing with a confirmation dialog.
5. **Restore default apps** — `ms-settings:defaultapps` with explanation.
6. **Pop-up management** — honest, layered: (a) heuristic monitor flags unexpected top-level windows from non-whitelisted background processes launched without user interaction; per-app **Allow**; counter "Blocked N pop-up(s) in the last 30 days" (local); (b) optional **hosts-file ad-domain blocklist** toggle through the helper: back up hosts first, write only between `# BEGIN Farmanullah` … `# END Farmanullah`, fully reversible, user can view the list; (c) UI text states the limit ("a browser extension blocks in-page ads better").
7. **Network check** — adapter info, gateway/DNS ping, internet reachability, **speed test** (configurable endpoint, default a reputable public file, no telemetry), **Troubleshoot** (flush DNS, release/renew, Winsock reset — each confirmed, via helper where admin is needed).

### 5.3 Storage *(exists — extend heavily)*
- **Drive card** (done) + **multi-segment bar** (User / Application / System / Recycle Bin / Other, dot legend, drive dropdown for all fixed drives) + **Disk analysis >** → async cancellable **treemap/folder-size explorer** with drill-down and "Open in Explorer".
- **Deep cleanup** → opens the **Cleanup Engine page** (§6) — this replaces the current five-checkbox list but keeps its categories.
- **Downloaded files** — Downloads manager: sort by size/date, filter by type, **Old Downloads (> 90 days)** shortcut, Recycle-Bin action.
- **Large files** (exists): thresholds 10/50/100 MB and 1 GB → add **500 MB** chip and a category filter (Videos, Archives, Installers/ISO, Documents, Disk images, All); per-row **Open folder** (`explorer.exe /select,"path"`) and **Move to Recycle Bin**. Keep the 200-row cap.
- **Duplicate files** (detection exists): add scope dropdown (All disks / Downloads / Documents / Desktop / Custom), full-file SHA-256 confirmation before any delete, helpers "keep newest / keep oldest / keep one in chosen folder", Recycle-Bin delete, **never allow all copies of a group to be selected**.
- **Storage Sense** (done).

### 5.4 Apps *(exists — extend)*
- Hub cards: **Process management (N running)**, **Deep uninstall**, **Microsoft Store** (`ms-windows-store:`), **Startup apps**.
- **Process management** (done): protected refusals. Add collapsible "End these apps if needed" with extracted 28×28 icons, graceful `CloseMainWindow()` first then `Kill()` after a timeout, confirmation for apps with unsaved-work risk, search box, sort by RAM/CPU, "Show background processes" toggle. Protected set (cannot be ended): `System, Idle, Registry, smss, csrss, wininit, winlogon, services, lsass, svchost, dwm, explorer, fontdrvhost, MsMpEng, SecurityHealthService, audiodg`, all `Farmanullah*`, all `MSPCManager*`.
- **Startup manager** (done): add publisher (Authenticode signer), impact (Low/Med/High from measured data else heuristic, labelled which), HKLM toggles via helper, a baseline so new entries show up in Restore.
- **Deep uninstall:** Win32 (exists) **+ Store/MSIX** (§1.2). After uninstall launch **Leftover Scan** (read-only report) over `%APPDATA%`, `%LOCALAPPDATA%`, `%PROGRAMDATA%`, Program Files remnants, orphaned `HKCU/HKLM\Software\<Publisher>` keys; the user ticks leftovers; **every registry deletion is first exported to `.reg` in `backups\`**. Wait for the uninstaller to exit and refresh the list (currently missing).

### 5.5 AI Tools *(evolves the shipped Toolbox)*
1. **Settings card (collapsible):** Circle-to-Act hotkey input (default `Ctrl+Alt+Shift+Y`, clearable, conflict detection), Text Selection Toolbar toggle (default Off), **Show toolbar on the desktop** toggle (floating toolbar — exists).
2. **3×4 tools grid:** Circle to Act, Translate, OCR text & table, Screenshot folder, Captions, Notepad, Quick links, Translator, Currency converter, Weather, Image search, Calendar. Keep the existing working ones (screenshot, screen recorder via Game Bar/`psr.exe`, calculator, notepad, DNS flush, quick links).
   - **Circle to Act / OCR:** DPI-aware multi-monitor region-select overlay → `Windows.Media.Ocr` (offline) → panel with Copy, Translate, Search, **Copy table as CSV/TSV**.
   - **Translate / Translator / Currency / Weather / Image search:** user-configurable providers with open-in-browser fallbacks; **no hard-coded API keys**; keys stored with DPAPI; free public endpoints with caching; graceful offline state.
   - **Captions:** Live Captions (`ms-settings:easeofaccess-captions`/`LiveCaptions.exe` if present). **Screenshot folder:** `%USERPROFILE%\Pictures\Screenshots`. **Calendar:** `outlookcal:` fallback `ms-clock:`.
3. **Floating toolbar** (done): add position persistence per monitor, edge snapping, `WS_EX_TOOLWINDOW` (hidden from Alt-Tab), RAM % colour (green < 70, amber 70–85, red > 85), collapsible drawer (Screenshot, Notepad, Calculator, Resource Monitor, Lock).
4. **Quick launchers:** Snipping Tool (`ms-screenclip:`), Sound Recorder, Resource Monitor (`resmon.exe`), Task Manager, Device Manager, Disk Management, Lock (`LockWorkStation`).
   > Note: `calc.exe` is a stub on machines without the Calculator package (seen on the dev machine). Detect that and fall back to `ms-calculator:`; if absent say so.

### 5.6 Restore *(new)*
"These default settings were changed" — drift list from `IRestoreDriftService`, comparing stored baselines to current: **default browser**, default PDF/image handlers, taskbar/Start pins, **hosts file**, **proxy settings**, **new startup entries**. Each item expands with description and a **Restore** action: open the right Settings page, or restore **our own backup** where safe (proxy, hosts). Subtitle "Recommend restoring N items"; "Manual reset" section. A user-triggered "Accept current state as new baseline" per item.

### 5.7 Agents *(new, Preview badge)*
**Agent Management** → **Agent Security Sandbox** card with isometric two-cube light-gold graphic (vector). Real implementation via **Windows Sandbox**: detect the optional feature; generate `.wsb` in `%TEMP%\FarmanullahPCManager\` with user-chosen mapped folders (read-only default), networking on/off, clipboard on/off, vGPU off; launch `WindowsSandbox.exe <file>.wsb`. If missing, explain and offer `Enable-WindowsOptionalFeature -Online -FeatureName Containers-DisposableClientVM` via the helper after confirmation (needs reboot — say so). Also list **detected AI agents/IDEs** (from `IAiToolDiscoveryService`) with "Run in sandbox" where applicable.

### 5.8 Settings *(exists — extend)*
- **Performance:** Smart Boost + threshold (done), temp-size trigger (≥ 1 GB default), cooldown, **Application usage duration** (local foreground-time tracking, stored locally, deletable, feeds Health Check).
- **General:** Start with Windows (own Run value — done), Appearance (done), **Language** (English, **اردو Urdu with full RTL**, Hindi, Arabic; `.resx` via `ILocalizationService`; Urdu font stack `Noto Nastaliq Urdu` → `Segoe UI`), minimise-to-tray on close, tray quick-boost, notifications.
- **Auto-Clean schedule:** Off/Daily/Weekly/Monthly, time, "scan only" vs "scan + clean Safe tier", only when idle / on AC; implemented as Task Scheduler tasks in `\Farmanullah\`; the task launches `FarmanullahPCManager.exe --auto-clean`.
- **Whitelist Manager:** add/remove folders and file patterns **never scanned or deleted**; import/export JSON; the engine consults it before every operation (wins over every rule).
- **Dry-run** toggle (also `--dry-run`).
- **Updates:** manual check / notify against GitHub Releases (`github.com/farmanullah1/Farmanullah-PC-Manager`), no telemetry, offline-safe.
- **Portable mode:** `portable.flag` next to the exe or `--portable` → all data under `.\Data\`, **no registry writes, no Run value, no scheduled tasks** (controls shown disabled with a tooltip).
- **Migration helper** (§2.3). **About** block (done) plus registry/state paths now that a root key exists.
- **Data & privacy** text: "No telemetry. Nothing leaves this PC except the optional update check and a speed test you start."

### 5.9 Feedback *(new)*
Local-first form: **Problem type\*** → dependent **Detail\*** → **Description\*** (multiline) → **Upload screenshot** (.png/.jpg) → **Submit** (disabled until valid). Submit writes a reviewable bundle (form + app log + anonymous system summary) to `%LOCALAPPDATA%\FarmanullahPCManager\feedback\` and offers **Open GitHub issue** and **Email report** (`mailto:`, prefilled). No Microsoft links, no automatic upload.

### 5.10 System tray *(code exists; verification missing)*
Tooltip `RAM: XX% · Free C: YY GB`; double-click restores; menu: **Open, Quick Boost, Quick Scan, Show/Hide Floating Toolbar, Pause auto-clean, Settings, Exit**. Fixed-GUID `NotifyIcon`. **Verify it appears in the notification area** (the audit could not) and record how.

---

## 6. ADVANCED CLEANUP ENGINE — TWO PHASES (in-app, CLI and scheduler)

Engine lives in `PCManager.Services` (rules/scanners/cleaners) with pure logic in `PCManager.Core`. It is used by Health Check, Deep Cleanup, Scheduler and CLI (`FarmanullahPCManager.exe --scan`, approved-plan execution, `--dry-run`, `--auto-clean`). **v4 override:** PC Boost, Smart Boost, Health Check and scheduled scans may discover and report cleanup opportunities, but they must not silently delete scan candidates. Any file cleanup must pass the same scan → review → approval → SafetyGuard → execute → verify workflow in §§6 and 25. Smart Boost may perform non-destructive memory/measurement actions; any temporary-file deletion must require an explicit approved plan.

### 6.0 Architecture
- **Rule catalog** (`ICleanupCatalog`): each rule = `Id`, `Category` (A–I), `Name`, `Roots` (allow-list), `IncludePatterns`, `ExcludePatterns`, `MinAge`, `Tier` (Safe / Caution / OptIn), `RequiresElevation`, `RequiresProcessClosed` (e.g. a browser), `DeleteMethod` (Permanent / RecycleBin / OfficialTool), `Description`, `SafetyNote`. Rules are C# classes **and** loadable from `cleanup-rules.json` so the owner can add one without recompiling (document the format in README).
- **Hard split of read and write:** `IScanner` (read-only; has no reference to any delete API — enforce with separate assemblies/namespaces and a unit test that reflects over the scanner assembly to prove no `File.Delete`/`Directory.Delete`/`SHFileOperation`/`SHEmptyRecycleBin` use) and `ICleaner` (requires an approved plan object produced only by the parser).
- **Discovery rule for A (AI IDEs):** do not depend on a fixed path list. Enumerate children of `%APPDATA%`, `%LOCALAPPDATA%`, `%LOCALAPPDATA%\Programs`, `%USERPROFILE%` (and dot-folders) whose names match a known-app list case-insensitively with variants (`Antigravity`, `antigravity`, `Google\Antigravity`, `.antigravity`, `Freebuff`, `.freebuff`, `Omnirush`, `.omnirush`, `Cursor`, `.cursor`, `Code`, `Code - Insiders`, `VSCodium`, `Windsurf`, `Zed`, `JetBrains`, Claude/ChatGPT/Gemini desktop, `Ollama`, `LM Studio`) **plus** a generic Electron/Chromium detector (folder containing `Local State`/`GPUCache`/`Code Cache`). Inside each discovered app root, scan **only** the junk subfolders listed in §6.1-A.

### 6.1 PHASE 1 — SCAN & REPORT ONLY (deletes nothing)
Show a **numbered table**: `#`, `App / Category`, `Exact Folder Path`, `Size (MB / GB)`, `Description & Safety Impact`, plus a **tier badge** (🟢 Safe, 🟡 Caution, 🔴 Opt-in). Rows have a checkbox (Safe ticked; Caution/Opt-in unticked) and an "Open folder" link. **Total Recoverable Space** at the bottom. `Export report` → `.md` / `.csv`. Everything is measured with real enumeration; items older than a rule's `MinAge` only.

**A. AI IDEs & agents** — junk subfolders only: `Cache`, `Code Cache`, `CachedData`, `CachedExtensionVSIXs`, `GPUCache`, `DawnGraphiteCache`, `DawnWebGPUCache`, `GrShaderCache`, `ShaderCache`, `Crashpad` (reports/pending only), `logs`, `Service Worker\CacheStorage`, `Network\` temp files (**not** cookies), `tmp`, and **old update installers** (`*-updater`, `pending`, `inno_updater`, `*.exe`/`*.zip` inside `updater`/`Update` folders older than 7 days). Currently known on the dev machine: Cursor `CachedData`, VS Code `Code Cache`/`logs`.
**NEVER touch (hard deny-list, checked even if a rule matches):** `settings.json`, `keybindings.json`, `User\` (settings/snippets/History), `globalStorage`, `workspaceStorage`, `Local Storage`, `IndexedDB`, `Session Storage`, `Cookies`, `Login Data`, `Preferences`, `Local State`, any name containing `token`, `auth`, `credential`, `secret`, `apikey`, `.env`, `*.sqlite`/`*.db`/`*.vscdb` chat/project databases, `extensions\`, MCP configs, model weights (Ollama/LM Studio models), SSH keys, project folders.

**B. Windows temp & caches** — `%TEMP%` items older than 24 h (existing rule uses 48 h — make it a setting, default 24 h for Phase 1 rows, 48 h for Boost), `C:\Windows\Temp`, `C:\Windows\MEMORY.DMP`, `Minidump`, `LiveKernelReports`, WER (`%ProgramData%\Microsoft\Windows\WER\ReportArchive|ReportQueue`, `%LOCALAPPDATA%\Microsoft\Windows\WER`), shader caches (`%LOCALAPPDATA%\D3DSCache`, `NVIDIA\DXCache|GLCache`, `AMD\DxCache`), thumbnail cache `thumbcache_*.db`, Windows Update download cache (`C:\Windows\SoftwareDistribution\Download` — helper stops/restarts `wuauserv`, `bits`), Recycle Bin (shell API). *(Existing five categories fold into this.)*

**C. Developer & browser caches** — npm (`%LOCALAPPDATA%\npm-cache`, measured 1.94 GB on the dev machine), yarn, pnpm store (🟡), pip (`%LOCALAPPDATA%\pip\Cache`), NuGet (`v3-cache`; `.nuget\packages` 🟡), Gradle/Maven (🟡), Cargo registry cache (🟡), Go build cache, **Docker build cache only if Docker present** (`docker builder prune` — never images/containers/volumes), Visual Studio `ComponentModelCache`. **Browsers** (Chrome/Edge/Brave/Opera/Vivaldi/Firefox): `Cache`, `Code Cache`, `GPUCache`, `Service Worker\CacheStorage`, Firefox `cache2` **only**; extend beyond `Default` to every profile folder (`Profile *`). **NEVER** cookies, passwords, history, bookmarks, autofill, extensions, sessions. If the browser is running: skip the row and say why, or "close browser first".

**D. Large files** > 500 MB (setting) — list only, user decides.
**E. Duplicates** — Downloads/Documents/Desktop (+ custom): size → partial hash (first/last 64 KB) → **full SHA-256**; skip < 1 MB, system/hidden/reparse points; never auto-select all copies.
**F. Old Downloads** > 90 days (setting), grouped by type; default action Recycle Bin.
**G. Windows.old & Delivery Optimization** — Windows.old size/age (🔴, via official `cleanmgr /sagerun` profile or DISM, **never raw delete**, warn it removes rollback); Delivery Optimization cache (`Delete-DeliveryOptimizationCache` / its cache folder).
**H. Prefetch & font cache** — `C:\Windows\Prefetch` (🟡, rebuilt by Windows, little benefit); font cache `…\FontCache` (🔴, stop/start `FontCache` service via helper).
**I. Extras** — installer leftovers in temp, `Package Cache` orphans (🟡), `Installer\$PatchCache$` (🔴, **report only**; measured 529 MB), Teams/Slack/Discord/Spotify/Zoom cache folders only, Defender scan-history logs (🟡), `C:\Windows\Logs\CBS` old logs, `.log/.tmp/.old/.bak` in temp, empty folders and broken shortcuts (**report only**).

### 6.2 STOP & APPROVAL GATE (in-app and CLI)
After the report the engine **stops**. A command box (and matching buttons) accepts exactly:
- `proceed` — delete **all listed** items.
- `only 1, 2` — delete only #1 and #2.
- `keep 1, 2` — skip #1 and #2, delete the rest.
- Anything else (e.g. `remove 1 and 2`) → **no deletion**; inline message explaining the three valid forms.

`ICleanupCommandParser`: case-insensitive, tolerant of extra spaces and commas, **ranges** (`only 3-7`), rejects out-of-range or duplicate-conflicting numbers, returns a typed `ApprovedPlan` or a `Clarification`. Before executing, echo **"You are about to delete 7 items, 4.2 GB"**; typing `proceed` is the confirmation; checkbox mode needs a final **Confirm** click. Opt-in (🔴) rows are never included by `proceed` unless explicitly ticked.

### 6.3 PHASE 2 — EXECUTE APPROVED & VERIFY
1. **Offer a Restore Point** (default ON when any Caution/Opt-in/system item is selected): `Checkpoint-Computer -RestorePointType MODIFY_SETTINGS` via helper; handle the 24-hour limit and disabled System Protection gracefully (explain, let the user continue).
2. Delete **only approved numbered items**, safe order, **SafetyGuard before every deletion**.
3. **Skip locked / in-use files** (`IOException`, `UnauthorizedAccessException`, sharing violations) without aborting; count as `SKIPPED_LOCKED`. Optional "retry on reboot" via `MoveFileEx(MOVEFILE_DELAY_UNTIL_REBOOT)` for temp-location items only.
4. **Log every action** to `cleanup_log.txt` (append-only, rotated at 5 MB): timestamp, item #, full path, size, result `DELETED | SKIPPED_LOCKED | SKIPPED_PROTECTED | SKIPPED_ELEVATION | FAILED:<reason> | DRYRUN`. **View log** button.
5. **Final report:** cleaned vs skipped, total freed, **free space before → after per drive**, duration, skipped items with reasons, **Export report**.
6. **Verification pass:** re-measure cleaned folders and show *actual* freed space, not the estimate.

---

## 7. SAFETY ENGINE (most important component — currently absent as a runtime guard)

`ISafetyGuard` is called **before every deletion**, in the app and in the helper:
1. **Canonicalise** (`Path.GetFullPath`, resolve junctions/symlinks); **never follow reparse points** out of an allowed root; reject `..` traversal.
2. **Allow-list roots per rule**; anything outside → `SKIPPED_PROTECTED`.
3. **Hard deny-list:** drive roots, `C:\Windows` (except named subfolders), `Program Files*`, `C:\Users\<user>` itself, `Documents/Pictures/Videos/Desktop` roots, `.ssh`, `.aws`, `.gitconfig`, `.git`, credential/token/key/db patterns (§6.1-A), all `Farmanullah*` and `Microsoft.MicrosoftPCManager*` / `MSPCManager*` folders, `%LOCALAPPDATA%\Microsoft\*` except the named WER/Explorer cache targets, anything under `HKCU\Software\Microsoft\PCManager\*`.
4. **Whitelist Manager entries always win.**
5. **Dry-run** (setting + `--dry-run`): log what *would* be deleted.
6. **Delete method:** user files (large/duplicate/old downloads) → **Recycle Bin**; cache/temp junk → permanent delete, labelled as such.
7. Per-file failures are logged and skipped, never retried blindly; failed deletes never throw to the UI.

**Required unit tests** (new `PCManager.Tests`): deny-list; `..\` traversal; junction escape; locked-file skip; whitelist precedence; scanner-has-no-delete (reflection test); command parser (`proceed`, `only 1, 2`, `only 3-7`, `keep 1, 2`, ambiguous `remove 1 and 2`, out-of-range, empty); restore-point fallback; `StartupApproved` byte toggling; `ByteFormatter`; duplicate grouping; cleanup selection maths; **fixture-folder tests** proving A-category scans touch only junk subfolders and leave settings/tokens/DBs/extensions intact.

---

## 8. ELEVATED HELPER

`FarmanullahPCManager.Helper.exe` (`requireAdministrator`), launched on demand with `runas`, talks over the ACL-restricted pipe in §2. It accepts **only a closed set of typed commands**: `CleanWindowsTemp`, `CleanUpdateCache` (stop/start services), `CleanPrefetch`, `CleanFontCache`, `CreateRestorePoint`, `SetStartupHklm`, `WriteHostsBlock`/`RemoveHostsBlock`, `NetworkReset(Dns|Winsock|Renew)`, `EnableSandboxFeature`, `RunCleanmgrProfile`, `DismCleanup`. It **re-validates every path through SafetyGuard**, takes no arbitrary command or path strings from the client beyond rule IDs and approved item IDs, uses `ProcessStartInfo.ArgumentList` (no shell string concatenation), and shuts down after an idle timeout. If the user declines UAC the item is reported `SKIPPED_ELEVATION` with a clear reason, as today.

---

## 9. LOCALISATION, ACCESSIBILITY, RESILIENCE
- English default, **Urdu (RTL)**, Hindi, Arabic via `.resx`; every string, tooltip, error and notification externalised; culture-aware dates/numbers; language change prompts for restart where hot-swap is impossible.
- Full keyboard navigation, `AutomationProperties.Name` on every control, high-contrast support, status announcements for screen readers, focus visuals ≥ 3:1.
- Global exception handler + crash log; never crash on a locked file or permission error; degrade gracefully when WMI/WUA are unavailable (already the pattern — keep).
- Startup performance: the audit noted the **Task Scheduler scan is slow** — cache results, load lazily, show a progress ring.

---

## 10. INSTALLER, PORTABLE & BUILD
- **Installer:** Inno Setup `installer/FarmanullahPCManager.iss`, new fixed `AppId` GUID, `{autopf}\Farmanullah\PCManager` (per-user fallback `{localappdata}\Programs\Farmanullah\PCManager`), Start-menu shortcut, optional startup entry and scheduled task, uninstall removes **only** Farmanullah keys/folders/tasks, yellow wizard images.
- **Portable:** zip of the publish output + `portable.flag`.
- **README.md** (rewrite sections that changed): overview, screenshots (Light **and Dark**), feature list, exact build/run/test/publish commands, portable mode, safety model, **how to add a cleanup rule** (`cleanup-rules.json` format), coexistence note, troubleshooting (including the transient `MSB3026` retry with the IDE language server and `-m:1`), license.
- **Exact commands to document:**
  ```
  cd app
  dotnet restore PCManager.sln
  dotnet build PCManager.sln -nodeReuse:false -m:1
  dotnet test PCManager.sln
  dotnet run --project src/PCManager/PCManager.csproj
  dotnet publish src/PCManager/PCManager.csproj -c Release -r win-x64 --self-contained false -p:PublishSingleFile=true -o ../publish
  iscc ..\installer\FarmanullahPCManager.iss
  ```
- Keep the three audit files **current**: update `PROJECT_SPEC.md`, `BUILD_STATUS.md`, `CHANGELOG.md` at the end of every phase (same legend, same honesty: describe the code as it is).

---

## 11. EXECUTION PLAN (follow in order; no permission needed between phases)

**Phase -1 — REA parity gate (mandatory, before implementation).** Complete §22 against the exact root installer in an isolated environment. Produce `REA_REFERENCE_AUDIT.md` and fix all actionable reference parity gaps before the following phases. If the reference installer or REA workflow is unavailable, stop and report the blocker; do not claim parity.
**Phase 0 — Re-baseline (short).** Read the three audit files and the repo. Confirm the Feature Matrix still matches the code; fix any discrepancy; resolve nothing from §1.2 again. Commit.
**Phase 1 — Safety foundation:** `ISafetyGuard`, deny-list, allow-list roots, whitelist service + JSON, dry-run, `cleanup_log.txt`, `IScanner`/`ICleaner` split, `PCManager.Tests` project with the §7 tests that can already run. Registry root + `IBaselineService`.
**Phase 2 — Elevation:** helper project, pipe, typed commands, `IElevationService`; wire Windows Temp, update cache, HKLM startup toggles, restore point.
**Phase 3 — Cleanup engine:** rule catalog (A–I), AI-tool discovery, scanners, numbered report UI, parser + approval gate (GUI + CLI), executor, restore point, verification pass, final report/export. Replace the five-checkbox list with the engine page; keep the same categories as rules.
**Phase 4 — Storage & Apps completion:** treemap, downloads manager, 500 MB chip + categories, duplicate delete, Store/MSIX listing & uninstall, leftover scan with `.reg` backups, startup publisher/impact.
**Phase 5 — New screens:** AI Tools (OCR, hotkeys, providers), Restore (drift), Agents (sandbox), Feedback, Health Check dashboard + score, Protection additions (real scan, guard, popup/hosts, network + speed test), tips banner, coexistence card.
**Phase 6 — Settings & extras:** scheduler tasks, portable mode, localisation incl. Urdu RTL, usage tracker, update check, migration helper, floating-toolbar persistence, tray verification.
**Phase 7 — Verification & polish:** Dark theme pass + screenshots of every screen in both themes (`app/screenshots/`), contrast script, accessibility pass, idle-RAM measurement (< 50 MB), simultaneous-run test with Microsoft PC Manager, installer build, README, final audit-file update.

---

## 12. FINAL ACCEPTANCE CHECKLIST (report each line with evidence)

- [ ] Builds with 0 warnings / 0 errors; `dotnet test` green.
- [ ] Runs side by side with Microsoft PC Manager for 10 minutes with no shared process name, mutex, registry key, folder, hotkey, task or URI scheme; evidence recorded.
- [ ] Process Manager refuses protected, own and `MSPCManager*` processes (test + manual).
- [ ] Boost reports only measured values and never deletes files without the same explicit approved cleanup plan required by §§6 and 25.
- [ ] Phase 1 scan deletes nothing (reflection test + manual) and prints the numbered table + Total Recoverable Space.
- [ ] `proceed`, `only 1, 2`, `only 3-7`, `keep 1, 2` work; `remove 1 and 2` clarifies and deletes nothing.
- [ ] Antigravity / Freebuff / Omnirush / VS Code / Cursor scans touch **only** cache/log/crash/update-installer folders; settings, tokens, extensions, chat/project DBs untouched (fixture tests).
- [ ] Locked files skipped without aborting; every action in `cleanup_log.txt`.
- [ ] Restore point offered before deletion; failure handled gracefully.
- [ ] Before/after free space and total freed verified by re-measurement.
- [ ] Large files (> 500 MB), duplicates (SHA-256), old downloads (> 90 d), Windows.old/Delivery Optimization, Prefetch/Font cache scanned and correctly tiered.
- [ ] Startup toggles use `StartupApproved` and are reversible; HKLM toggles work through the helper.
- [ ] Whitelisted folders never scanned or cleaned.
- [ ] Scheduled auto-clean creates/removes only `\Farmanullah\*` tasks.
- [ ] Light and Dark yellow themes switch live; **Dark screenshots exist for all screens**; contrast script passes.
- [ ] English + Urdu (RTL) work.
- [ ] Tray icon visible in the notification area; quick-boost, floating toolbar (position persists), hotkeys work with no conflict with Microsoft PC Manager.
- [ ] Portable mode writes nothing to registry/startup/tasks.
- [ ] Idle RAM in tray < 50 MB; UI responsive during scans.
- [ ] Installer installs/uninstalls without touching Microsoft PC Manager.
- [ ] README and the three audit files are updated and truthful.

**V4 override: Begin with Phase -1 (REA parity gate in §22), then proceed to Phase 0.**


---

# MASTER PROMPT v3 ADDENDUM — INTELLIGENT CLEANUP, STORAGE INTELLIGENCE & PRODUCT-QUALITY UPGRADES

> **Integration rule:** This addendum extends Master Prompt v2. Keep every compatible requirement in Sections 0–12. Where this addendum gives a more specific safety rule, discovery rule, UX requirement, or acceptance test, the more restrictive rule wins. Do not remove existing working functionality. Do not claim a feature is complete until it is implemented, tested, and evidenced in `BUILD_STATUS.md`.

## 13. PRODUCT DIRECTION — FROM JUNK CLEANER TO PC HEALTH MANAGER

Evolve Farmanullah PC Manager into a trustworthy, local-first Windows maintenance application with four connected capabilities:

1. **Understand the PC:** measure storage, resource usage, installed development tools, caches, temporary files, startup activity, and cleanup history.
2. **Explain findings:** show the exact path, owner application, file type, size, age, last-modified date, confidence, safety tier, and reason the item is considered disposable.
3. **Clean deliberately:** create a reviewable cleanup plan, obtain explicit approval, execute only approved actions, and verify the result.
4. **Learn safely from usage:** remember user choices, exclusions, scan preferences, and previous cleanup outcomes locally. Never silently broaden deletion permissions because a user approved a previous cleanup.

The application must not promise that cleaning a cache will make a computer faster. Use measured language:
- "Potential storage recovery" before cleanup.
- "Space released" only after verifying the result.
- "Performance observation" only when a before/after measurement exists.
- "May be rebuilt by the application" where cache removal can cause a slower first launch or re-download.
- "No measurable performance change detected" when that is the honest result.

No telemetry, advertising, forced cloud account, remote execution, or background upload. All discovery, analysis, reports, preferences, and cleanup history remain local unless the user explicitly exports or shares them.

## 14. EXPANDED CLEANUP DISCOVERY CATALOG

### 14.1 Application identity and discovery confidence

Create a central `ApplicationIdentity` model for every detected application:
- Stable internal ID and display name.
- Vendor/publisher and executable names, where verifiable.
- Known install locations and known data roots.
- Detection source: registry, uninstall entry, process, shortcut, package manifest, known folder, or user-added path.
- Version, install date, last observed time, and currently-running state when available.
- Detection confidence: `Verified`, `Probable`, or `Unverified`.
- Cleanup rule pack/version and the reason it matched.

Do not infer that an arbitrary folder belongs to Antigravity, Freebuff, or Omnirush merely because its name looks similar. Use multiple signals where possible (known path, executable metadata, publisher, manifest, or user-confirmed folder). If identity is uncertain, show it as unverified and do not offer automatic deletion. Allow the owner to confirm a folder as an application root and save that decision locally.

**Special handling for Google Antigravity, Freebuff and Omnirush:**
- Provide explicit application entries and dedicated rule packs for these names.
- Search known per-user application-data roots and user-confirmed custom locations.
- Support case variants, dot-folders, nested vendor folders, and versioned directories.
- Do not invent paths or assume that all three products use Electron, Chromium, VS Code, or the same folder layout.
- If no known disposable subfolder is found, report "No supported cleanup target found" rather than scanning or deleting the whole application directory.
- Record the actual matched path and detection evidence in the report.
- Add a "Help identify this app folder" flow: user selects a folder, the app inspects metadata and safe known cache-folder names, previews findings, and asks the user to confirm the application identity before saving a rule.

### 14.2 Additional AI, coding and developer tools

Expand the detection catalog to include, where actually installed:
- Google Antigravity, Freebuff, Omnirush.
- Visual Studio, Visual Studio Code, VS Code Insiders, VSCodium, Cursor, Windsurf, Zed, JetBrains IDEs, Android Studio, IntelliJ IDEA, PyCharm, WebStorm, Rider, Eclipse, NetBeans.
- Git clients and tools, GitHub Desktop, Git LFS cache (report/opt-in only), SourceTree.
- Node.js, npm, npx, Yarn Classic/Berry, pnpm, Bun.
- Python, pip, pipx, Poetry, uv, Conda and virtual-environment caches.
- .NET SDK, NuGet HTTP cache, NuGet temp files, MSBuild temporary outputs (never user project `bin`/`obj` by default).
- Java, Gradle, Maven, Kotlin and Android Gradle caches.
- Rust/Cargo, Go build cache, Ruby/Bundler, PHP/Composer, Dart/Flutter.
- Docker, Podman, WSL distributions, Kubernetes tools and local container runtimes.
- Local AI runtimes and model managers such as Ollama and LM Studio.
- API/database tools such as Postman, database clients and local development servers.
- Game development tools and engines only when installed and their cleanup targets are explicitly documented.

For each integration, document:
1. How the app detects the product.
2. The exact cache/temp/log subfolders it may inspect.
3. The files and folders it must never touch.
4. Whether the application must be closed.
5. Whether an official cleanup command exists.
6. Whether the cache is rebuildable, downloadable, expensive to recreate, or potentially user-created.
7. The cleanup tier and deletion method.
8. How the scanner proves it is operating inside the intended application root.

### 14.3 Package-manager and build-cache intelligence

Add a dedicated **Developer Cache** category with separate rows for each detected package manager/runtime. Measure each cache before suggesting an operation.

- npm: use `npm cache verify` as a diagnostic where available. Do not run `npm cache clean --force` automatically. Explain that npm cache is generally reusable/downloadable and may need to be fetched again.
- Yarn: distinguish global cache, project-local cache, and Plug'n'Play artifacts. Never remove project dependency state automatically.
- pnpm: show store size and use supported pnpm commands only after detecting the installed version. Explain that packages may be shared across projects.
- Bun: distinguish download/install cache from project files.
- pip: inspect pip cache; use the installed pip command's supported cache interface when available.
- uv, Poetry, pipx and Conda: show separate caches and environments. Environments, package installations and named Conda environments are not disposable cache.
- NuGet: distinguish HTTP cache, temporary scratch files and global packages. Global packages are shared across solutions; mark cleanup Caution and explain restore cost.
- Gradle: distinguish wrapper distributions, dependency caches and build caches. Never delete a running daemon's active files; require confirmation and show that builds may need to download dependencies again.
- Maven: separate repository artifacts from temporary files. Repository deletion is Caution/Opt-in, never a default safe action.
- Cargo: distinguish registry download cache, source cache, git checkouts and build outputs. Never remove user project `target` folders by default.
- Go: use `go clean -cache` only as a clearly described Caution action; do not remove module downloads by default.
- Docker/Podman: query actual runtime state. Offer build-cache pruning through the official CLI only. Never prune images, stopped/running containers, volumes, networks, or build contexts as part of routine cleanup. Show the exact command and parsed impact before approval.
- Visual Studio: distinguish component/model caches from installer package caches. Never delete Visual Studio Installer, shared components, SDKs, workloads or repair sources.
- Android Studio/Gradle: never remove SDK platforms, build-tools, emulator images, AVDs, keystores, signing files or project files.

If a package manager is unavailable, do not invoke it. If its version or command syntax cannot be verified locally, disable that action and explain why. Never use a shell command assembled from untrusted folder names.

### 14.4 Expanded application and browser caches

Add supported, narrowly scoped rules for:
- Chrome, Edge, Brave, Firefox, Opera, Vivaldi and other explicitly identified Chromium/Firefox browsers.
- Every detected browser profile, not only `Default`.
- Teams, Slack, Discord, Zoom, Spotify and other explicitly identified desktop apps.
- Microsoft Store app caches only where a documented, safe target exists.

For browsers, allow only documented cache targets such as HTTP cache, Code Cache, GPUCache, shader cache, and supported Service Worker CacheStorage paths. Browser must be closed before a target is cleaned unless a documented API safely handles the operation. Never touch cookies, passwords, login state, browsing history, bookmarks, autofill, extensions, open tabs, session restore data, or profile databases.

A generic Chromium/Electron folder-name match is discovery evidence only. It must not become permission to clean that folder. Require verified app identity or user confirmation before applying an app-specific rule.

### 14.5 More Windows and user-level leftovers

Add scan-only or appropriately tiered detection for:
- Old crash reports, application error reports, WER archives and dumps.
- Old installer/update download remnants with verified ownership.
- Old temporary extraction folders.
- Old log rotations and stale diagnostic bundles.
- Broken shortcuts, empty folders and orphan candidates.
- Old Windows error dump files and minidumps.
- Thumbnail and DirectX/GPU shader caches.
- Delivery Optimization cache using supported Windows interfaces.
- Windows Update download cache using a service-aware helper workflow.
- Recycle Bin contents by drive.
- Old files in user-selected temporary folders.
- Leftover folders after a confirmed application uninstall.

Do not call a folder "orphaned" only because its application is not currently running. Check install records, publisher, executable references, package ownership, shortcuts, services, scheduled tasks and user confirmation. Report uncertainty.

### 14.6 Cleanup rule metadata

Extend each rule with:
- `ApplicationId`, `RulePackVersion`, `DetectionConfidence`.
- `PathKind` (KnownFolder, RegistryDerived, UserConfirmed, PackageManagerReported).
- `LastModifiedCutoff`, `MinimumFileAge`, `MaximumFileAge` if relevant.
- `EstimatedRebuildCost` and `RebuildImpact`.
- `RequiresApplicationClosed`, `RequiresNetwork`, `RequiresElevation`.
- `CanUseOfficialCleanupCommand`, `CommandAvailabilityCheck`.
- `FileCount`, `FolderCount`, `MeasuredBytes`, `MeasurementTimestamp`.
- `SkipReasons`, `ExclusionPatterns`, `AllowedExtensions`.
- `RuleExplanation`, `RiskExplanation`, `RebuildExplanation`.
- `LastSuccessfulCleanup`, `LastResult`.

Never load executable cleanup code from `cleanup-rules.json`. The file may define declarative patterns and metadata only. Validate schema, paths, lengths, regex complexity and rule IDs. Only code-reviewed built-in handlers or a closed set of typed official-tool actions may perform cleanup.

## 15. NEW CLEANUP EXPERIENCE AND SMART WORKFLOWS

### 15.1 Cleanup Center

Create a dedicated Cleanup Center with these sections:
- Overview: measured junk candidates, potential recovery, last scan, last cleanup, and current scan status.
- AI & IDE Cleanup.
- Developer Cache.
- Windows Cleanup.
- Browser & App Cache.
- Logs & Crash Reports.
- Old Downloads.
- Large Files.
- Duplicate Files.
- Uninstall Leftovers.
- Custom Locations.
- Cleanup History.

Each category shows item count, measured size, risk tier, scan date, and a short explanation. Clicking a category opens a detailed list; no category should be a decorative tile with no working action.

### 15.2 Cleanup profiles

Provide built-in profiles:
- **Quick Clean:** Safe-tier temporary files and clearly disposable cache only.
- **Developer Clean:** developer/IDE/package-manager cache, with Caution items excluded until selected.
- **AI Workspace Clean:** supported AI IDE/agent caches and logs only; preserve prompts, chat history, workspace state, models and credentials.
- **Browser Clean:** cache only, never private browsing data.
- **Windows Clean:** safe Windows temporary files and supported diagnostic caches.
- **Deep Review:** scan all supported categories, but do not automatically approve any deletion.
- **Custom:** user-selected categories and paths.

Profiles are presets for scanning and selection, not permanent deletion permissions. A profile must never bypass the approval gate, SafetyGuard, whitelist, running-app checks or risk-tier rules. Show exactly which categories the profile includes before scanning.

### 15.3 Smart recommendations

Add a recommendation engine based only on measured local data:
- "Large cache found" with exact size and location.
- "This app is using significant cache storage" with last scan date.
- "Browser cache could be rebuilt after cleaning."
- "This folder has not changed in N days" (not proof it is unnecessary).
- "Low disk space" with drive-specific threshold.
- "Large downloads older than your selected age."
- "Potential duplicate group" with verification status.
- "Cleanup skipped because the application is running."
- "No safe cleanup targets found."

Recommendations must include **why**, **what will happen**, **risk**, and **how to undo or recover where applicable**. Never recommend a deletion solely because a folder is large or old.

### 15.4 Cleanup review table

For each candidate show:
- Selection checkbox.
- Item number and category.
- Application/vendor.
- Exact full path (copyable).
- File/folder count.
- Measured size and measurement time.
- Oldest/newest modified timestamp.
- Detection confidence.
- Risk tier.
- Application running/closed state.
- Rebuild impact.
- Deletion method.
- Reason found and exact rule that matched.
- Open folder, inspect files, exclude path, and rule details actions.

Add filters for Safe/Caution/Opt-in, application, category, size, age, and scan status. Sorting and filtering must not change item identity or approval IDs. If the scan result changes after review, invalidate the old approval and require a fresh review.

### 15.5 Before-and-after cleanup report

Show:
- Selected candidates and total selected bytes.
- Estimated recoverable space, explicitly labelled as estimate.
- Actual deleted bytes and actual free-space change, separately.
- Files deleted, skipped, failed and quarantined.
- Per-drive free space before/after.
- Duration and cleanup profile.
- Items skipped because they were locked, protected, whitelisted, changed since scan, or required elevation.
- Cache rebuild warning and official command used, if any.

Do not add file sizes and drive free-space changes as if they were guaranteed to match. Filesystem compression, hard links, sparse files, open handles, delayed deletion and concurrent disk activity can cause differences. Explain material differences.

### 15.6 Undo, quarantine and recovery

For user documents such as old downloads and duplicates, use Recycle Bin by default. Provide restore instructions and a link/button to open Recycle Bin.

For selected non-system cleanup targets, optionally support a **Quarantine** workflow:
- Only use for file types and locations where moving the item is safe.
- Store a manifest containing original path, quarantine path, timestamp, SHA-256 where practical, size and reason.
- Keep quarantine inside the app's own data directory with access restricted to the current user.
- Never quarantine active databases, application state, system files, credentials or locked files.
- Restore must verify that the original destination is not occupied; never overwrite silently.
- Retention and maximum-size limits must be configurable.
- Quarantine is not a substitute for a backup and must not be advertised as guaranteed rollback.

Cache/temp files may be permanently removed only when the rule explicitly defines that method and the review screen clearly labels it. Never empty Recycle Bin or delete user files silently.

## 16. STORAGE INTELLIGENCE AND PERFORMANCE DIAGNOSTICS

### 16.1 Storage overview

Add:
- Per-drive capacity, used, free and filesystem.
- Storage category breakdown with measured totals and an "Unclassified" category for space that cannot be attributed.
- Largest folders and files, with cancellable drill-down.
- Top storage-consuming applications, only where ownership can be reasonably attributed.
- Growth tracking based on local snapshots.
- Scan duration, last successful scan, and access-denied/unreadable totals.
- A warning when a scan is incomplete; never present partial totals as complete.

Use a treemap or sunburst only if the underlying folder measurements are complete enough to make it meaningful. Every chart must have a text/table alternative and exact values available on hover or selection.

### 16.2 Storage growth and trends

Maintain optional local snapshots:
- Daily or weekly storage totals per drive.
- Selected category sizes.
- Selected app-cache sizes.
- Cleanup history and actual bytes released.

Allow the user to pause, clear, export or disable history. Store minimal metadata; do not index file contents. Provide retention options such as 7, 30, 90 days and unlimited, with a clear storage cost.

### 16.3 Performance diagnosis

Add a Performance page that measures:
- CPU, memory, disk activity, GPU when available, uptime and battery information when exposed.
- Top processes by CPU, memory and disk I/O.
- Startup entry count and measured/estimated impact.
- Disk free-space pressure.
- Background activity during a user-triggered observation window.

Do not use arbitrary "optimization scores" or claim that a process is bad because it uses memory. Explain that Windows uses available RAM for caching. Show the source, sampling interval, permissions and limitations of every metric.

Provide a **Before/After Observation** workflow:
1. Capture a short baseline sample.
2. Run only the selected maintenance operation.
3. Wait for the user-selected settling period.
4. Capture a second sample under comparable conditions.
5. Show differences and state that other activity may affect the comparison.

Do not automatically terminate processes, disable services, change power plans, edit registry performance values, or alter virtual memory as part of a cleanup profile.

### 16.4 Safe maintenance actions

Add optional, individually confirmed actions:
- Open Storage Sense settings.
- Open Windows Disk Cleanup / Storage settings.
- Run supported Defender scan.
- Open Task Manager, Resource Monitor and Startup Apps.
- Review large startup impact.
- Clear DNS resolver cache only after explaining what it does.
- Check drive health using supported read-only Windows APIs/commands.
- Run Windows component cleanup only through supported DISM commands and a separate explicit approval.

Never run registry cleaners, RAM cleaners, driver updaters, "internet boosters", service-disabling scripts, or undocumented Windows tweaks. Do not advertise them as performance features.

## 17. USER EXPERIENCE, VISUAL DESIGN AND ACCESSIBILITY UPGRADE

### 17.1 Design direction

Retain the warm honey/yellow identity and existing canonical palette in Section 4. Do not replace the brand with a generic blue Windows clone.

Polish the interface into a cohesive premium Windows desktop application:
- Fluent-inspired surfaces, clear hierarchy and consistent spacing.
- Calm warm neutral background, white/light cards, deep charcoal dark surfaces, honey accent used for actions and active states.
- Consistent icon family and stroke weight.
- Clear typography, readable secondary text and numeric alignment.
- Consistent corner radii, card padding, separators, tooltips and focus states.
- Restrained gradients; use them only for hero/summary surfaces.
- Avoid excessive glass effects, glowing borders, oversized empty cards, random accent colors and decorative charts with no data.
- Use real application icons only when safely extracted; otherwise use consistent local vector icons.

### 17.2 Home dashboard refinement

Prioritise the information users need:
1. PC status and drive-space summary.
2. Primary Quick Scan / Cleanup action.
3. Measured storage recovery opportunity.
4. Health/performance observations.
5. Recent cleanup activity and important warnings.

Show a compact "Last scanned" timestamp and clear scan state. Do not show fake percentage gauges, arbitrary scores or placeholder graphs.

### 17.3 Interaction details

- Every button must have a working action or be visibly disabled with an explanation.
- Every scan supports cancellation; cancellation stops new work and safely completes/records the current file operation.
- Long-running operations show progress, current category, current path only where privacy-safe, elapsed time and cancel action.
- Avoid blocking the UI thread.
- Preserve scroll position and filters when returning from item details.
- Confirm destructive actions with a clear summary, not repeated generic dialogs.
- Provide empty states that explain how to get a real result.
- Provide actionable error states with retry, open folder, view log or learn-more actions.
- Use toast notifications sparingly; important results remain in the app.
- Add tooltips and keyboard shortcuts with conflict detection.
- Respect reduced motion, high contrast, Windows scaling and multi-monitor DPI.
- Support keyboard-only use, screen readers and visible focus.
- Localise all new strings through the existing localisation architecture, including Urdu RTL layout.

### 17.4 Visual states that must be designed

Produce and verify Light Yellow and Dark Yellow designs for:
- Home and Health Check.
- Cleanup Center and detailed scan results.
- Approval gate and final report.
- AI/Developer cache detail.
- Storage explorer and large files.
- Duplicate review.
- Apps and leftover scan.
- Protection and Restore.
- Agents/Sandbox.
- Settings, whitelist and schedules.
- Cleanup history/log viewer.
- Empty, loading, scanning, cancelling, success, partial success, warning, permission denied, offline and fatal-error states.

Capture actual application screenshots; do not create mock screenshots and label them as implementation evidence.

## 18. RELIABILITY, SECURITY AND PRIVACY HARDENING

### 18.1 Scanner integrity

- Scanner code must remain read-only and must not contain deletion or move APIs.
- Scans must use cancellation tokens, bounded concurrency and memory-efficient enumeration.
- Do not load an entire directory tree or every file path into memory for very large drives.
- Handle access denied, path too long, broken symlink, disconnected drive, cloud placeholder, reparse point, locked file, invalid Unicode and file disappearing mid-scan.
- Never follow symlinks/junctions outside an allowed root.
- Revalidate file identity, canonical path, size and last-modified metadata immediately before action. If changed since approval, skip and require a new scan.
- Protect against time-of-check/time-of-use path replacement as far as Windows APIs allow; use handle-based validation where practical.
- Never traverse network shares, removable drives or cloud-synced folders unless the user explicitly selects them.
- Never hydrate online-only cloud files to measure or clean them.

### 18.2 Rule quality and trust

Every built-in cleanup rule must have:
- A documented owner and purpose.
- A reviewed path allow-list.
- A deny-list and fixture tests.
- A documented age threshold.
- A risk classification and rebuild impact.
- A clear deletion method.
- A test for active/running application behavior.
- A test proving unrelated sibling folders remain untouched.

Rules must fail closed. An unknown folder, unsupported version, ambiguous match or failed identity check means scan-only or skip, never broader deletion.

### 18.3 Command and process safety

- Do not use `cmd.exe /c` or concatenate user-controlled strings into PowerShell.
- Prefer direct executable invocation with `ProcessStartInfo.ArgumentList`.
- Use a fixed executable allow-list and typed argument models.
- Validate executable path, signer where relevant, version and availability.
- Capture stdout/stderr, exit code, timeout and cancellation.
- Never run commands downloaded from the internet.
- Never accept a cleanup command from a rule JSON file.
- Do not elevate the whole main application.
- Helper IPC must validate the caller, message size, command type, approved plan ID and user SID.
- Reject replayed, expired or modified approval plans.

### 18.4 Privacy controls

Add a Privacy & Data page showing:
- Data stored locally and exact paths.
- Log and report retention.
- Usage tracking state.
- Scan-history state.
- Exported report location.
- Any optional network request and its purpose.
- Clear history, clear local reports and reset settings actions.

Do not log file contents, document names unnecessarily, command-line secrets, environment-variable values, tokens, passwords or API keys. Redact sensitive path segments in exported diagnostics by default, with an explicit option to include full paths for the user's own troubleshooting.

## 19. IMPLEMENTATION AND DELIVERY RULES

### 19.1 Phased implementation additions

Extend the existing execution plan without skipping the original phases:

**Phase 3A — Rule-pack foundation**
- Application identity model and confidence.
- Declarative, validated cleanup rule packs.
- Dedicated Antigravity, Freebuff and Omnirush rule packs.
- Verified app discovery and user-confirmed custom roots.
- Fixture tests for every supported rule pack.

**Phase 3B — Developer ecosystem**
- Package-manager cache integrations.
- IDE and browser cache coverage.
- Official-tool availability checks.
- Running-process detection and close-app guidance.
- Rebuild-impact explanations.

**Phase 3C — Cleanup Center**
- Profiles and category navigation.
- Review table and detailed item inspection.
- Smart recommendations.
- Typed approval plan and invalidation on changed scan results.
- Quarantine/Recycle Bin support where safe.
- Final report and history.

**Phase 4A — Storage intelligence**
- Storage breakdown and drill-down.
- Growth snapshots and retention.
- Large-file and duplicate workflows.
- Uninstall leftover review.

**Phase 5A — Performance diagnostics**
- Measured resource sampling.
- Before/after observation.
- Honest health indicators and actionable guidance.

**Phase 7A — UX and reliability**
- Complete Light/Dark visual verification.
- Accessibility and DPI testing.
- Large-directory and slow-disk testing.
- Cancellation, crash recovery and partial-failure testing.
- Privacy audit and exported-report redaction tests.

### 19.2 No fake completion

For every feature, record:
- Implementation status: `[DONE]`, `[PARTIAL]`, `[MISSING]`.
- Files/classes changed.
- Build/test evidence.
- Manual verification steps.
- Known limitations.
- Supported Windows versions and permission requirements.

A visible button, menu item, static chart, hard-coded number or placeholder message does not count as implementation. A feature is `[DONE]` only when its actual behavior is connected to real system data and passes tests.

### 19.3 Required test expansion

Add tests for:
- Unknown and ambiguous app identity.
- Antigravity, Freebuff and Omnirush fixture roots.
- Electron/Chromium false-positive detection.
- Multiple browser profiles.
- Package-manager unavailable/version mismatch.
- Project folder, `bin`, `obj`, `node_modules`, virtual environment and model-weight protection.
- Docker images/containers/volumes never selected by build-cache cleanup.
- Cloud placeholders and disconnected drives.
- Reparse point and junction escape.
- Path replacement between scan and execution.
- File changed after approval.
- Approval plan expiry/replay/tampering.
- Cancellation during enumeration and execution.
- Partial scan and partial cleanup reporting.
- Quarantine restore conflict and manifest integrity.
- Report redaction.
- Large directory memory/concurrency limits.
- Light/Dark theme resource completeness and RTL layout.
- Keyboard navigation and accessible names.

## 20. EXPANDED ACCEPTANCE CHECKLIST

Add these acceptance checks to Section 12:

- [ ] Cleanup Center contains working categories and real measured results.
- [ ] Antigravity, Freebuff and Omnirush have explicit rule packs; no guessed paths are silently cleaned.
- [ ] Application identity shows detection evidence and confidence.
- [ ] Unverified application folders are scan-only until confirmed.
- [ ] IDE, AI-agent, browser and developer-tool rules are independently testable.
- [ ] npm/Yarn/pnpm/Bun/pip/uv/Poetry/Conda/NuGet/Gradle/Maven/Cargo/Go cache handling uses supported local tooling and accurate warnings.
- [ ] Docker cleanup only targets build cache and never images, containers or volumes.
- [ ] Every browser profile is discovered; cookies, passwords, history, sessions and extensions remain untouched.
- [ ] Cleanup profiles never bypass review, whitelist, SafetyGuard or approval.
- [ ] Review table shows exact path, measured size, file count, tier, confidence and rebuild impact.
- [ ] Changed files and changed scan results invalidate previous approvals.
- [ ] Quarantine/Recycle Bin restoration is tested where supported.
- [ ] Storage breakdown distinguishes measured, estimated and unclassified space.
- [ ] Storage history is local, optional, retention-controlled and deletable.
- [ ] Performance observations use measured before/after samples and do not promise unverified gains.
- [ ] No registry cleaner, RAM cleaner, driver updater or undocumented tweak is shipped as an optimizer.
- [ ] All visible controls work or explain why they are disabled.
- [ ] Scan cancellation, locked files, permission failures and disconnected drives do not crash the app.
- [ ] Exported reports redact sensitive details by default.
- [ ] No scan reads file contents unless a separately explained feature explicitly requires it.
- [ ] All new screens and states are verified in Light Yellow and Dark Yellow.
- [ ] Large-folder scans remain responsive and memory-bounded.
- [ ] `PROJECT_SPEC.md`, `BUILD_STATUS.md`, `CHANGELOG.md` and README describe the real shipped behavior.

## 21. FINAL INSTRUCTION TO THE CODING AGENT

Start with Phase -1: run REA against the exact root `Microsoft PC Manager Installer.exe` as specified in §22, in an isolated environment. Only after the evidence-backed parity matrix is complete and actionable gaps are fixed should you read/re-baseline the existing repository and audit documents, then continue through the v4 execution order in §27.

Do not regenerate the project, replace working architecture, or create a visually impressive but nonfunctional mockup. Preserve the existing solution and implement in small, testable phases.

Prioritise in this order:
1. Safety and data preservation.
2. Correct discovery and measurement.
3. Review and approval workflow.
4. Reliable cleanup and verification.
5. Storage/performance insights.
6. Visual polish and convenience features.

When in doubt, do not delete. Report the item, explain the uncertainty, and let the user decide after a fresh review.

**The finished product must be a dependable Windows maintenance tool—not an aggressive "one-click optimizer". It must earn the user's trust through transparent measurements, narrow cleanup rules, reversible actions where possible, and honest reporting.**

---

# 22. REQUIRED REVERSE-ENGINEERING GATE — RUN REA BEFORE IMPLEMENTATION

This gate is **Phase -1** and precedes all UI work, cleanup implementation, refactoring or feature additions. The project root is expected to contain `Microsoft PC Manager Installer.exe`.

## 22.1 Locate and validate the reference installer
1. Find the exact reference file in the repository root (case-insensitive filename matching is acceptable only to handle Windows casing). Do not substitute an unrelated installer or a web download.
2. Record the exact path, file size, SHA-256, PE architecture, file/product version, Authenticode signature status, publisher and installer/package type when these can be determined.
3. Do not install or execute it on the owner's everyday Windows environment. Perform static inspection first. If runtime observation is required, use an isolated Windows Sandbox or disposable VM snapshot with no personal accounts, project source, SSH keys, credentials, private documents or mapped writable host folders. Disable networking unless a specific observed feature requires it; record any network dependency.
4. Do not bypass licensing, authentication, anti-tamper controls or other access restrictions. Inspect observable behavior and documented interfaces; do not copy Microsoft's source code, proprietary assets, icons, text wholesale or branding. Implement independent equivalents under the Farmanullah brand.
5. If the file is absent, corrupt, blocked, unverifiable or REA is unavailable, stop this gate and report exactly what is missing. Do not claim parity, do not silently skip the audit, and do not proceed to claim the product is complete. Continue only after the owner supplies the missing reference/tool or explicitly authorizes a documented alternative audit.

## 22.2 Run Reverse Engineer Anything (REA) again
Use the installed REA workflow/tool in the repository environment to inspect the installer and the installed product in the isolated test environment. Capture:
- Full screen/page inventory and navigation structure.
- Every visible feature, action, menu, context menu, settings page, dialog, toggle, tooltip and notification.
- Interaction sequence, preconditions, permissions, progress behavior, success/failure states and recovery paths.
- Tray icon, context menu, floating/show-on-desktop toolbar, hotkeys, startup behavior and close/minimize behavior.
- Boost/Smart Boost behavior and the exact operations it performs.
- Protection, Storage, Apps, Toolbox/AI Tools, cleanup, browser/system cache handling, process/startup management, settings, feedback and restore behavior where present in the supplied reference version.
- Real output values, units, update cadence, labels, and whether a value is live, sampled, cached, estimated or unavailable.
- Window dimensions, scaling/DPI behavior, keyboard navigation and relevant accessibility behavior.
- Error messages and behavior when permissions are denied, a file is locked, a service is stopped or a feature is unavailable.

Do not infer an implementation from a screenshot alone. Exercise each feature in the reference product and record the observed steps and result. Distinguish **observed**, **inferred**, and **not testable** findings.

## 22.3 Produce a parity matrix and fix gaps first
Create `REA_REFERENCE_AUDIT.md` containing the reference version/hash, environment, date, screenshots, test steps and a row for every feature. Required columns:
`Feature | Reference behavior observed | Existing Farmanullah behavior | Evidence | Status [MATCH / PARTIAL / MISSING / NOT TESTABLE] | Required fix | Verification result`.

Compare the existing repository build against the reference feature-by-feature. Fix every `PARTIAL` or `MISSING` parity item that is in the reference product and can be safely/legally implemented **before** starting the new visual redesign or additional cleanup features. Do not replace working Farmanullah behavior merely to imitate an incidental implementation detail. Where the reference depends on proprietary/cloud/backend services that cannot be reproduced, implement the safe local equivalent where reasonable and mark the limitation clearly.

A parity claim means user-visible feature and behavior parity for the tested reference version, not binary, source-code, internal architecture or asset identity. Do not use the word “identical” for anything not directly tested. Add the REA audit to the repository and update `BUILD_STATUS.md` with evidence. Only after all actionable gaps are fixed and retested may the agent proceed to Phase 0 and the remaining v4 work.

---

# 23. FINAL RESPONSIVE DESIGN SPECIFICATION — SOLAR YELLOW / AMBER

This section is the visual source of truth and supersedes conflicting fixed-width, palette, spacing and layout assumptions earlier in this file. Preserve the existing feature architecture, but implement this design with real data and working interactions.

## 23.1 Branding and window chrome
- Product name: **Farmanullah PC Manager**.
- Top-left brand lockup: custom glossy-but-restrained four-petal geometric emblem using `#FACC15`, `#F59E0B` and `#D97706`, followed by the product name. Use an original vector path; do not imitate Microsoft's logo or reuse Microsoft's artwork.
- Top-right controls: Minimize, Maximize/Restore and Close. Provide keyboard/system-native behavior and clear automation names. Hover is warm amber; Close hover uses `#EF4444`. The title bar must remain draggable and support double-click maximize/restore where expected.
- Main backdrop: Windows 11 Fluent warm Mica/Acrylic appearance, targeting warm near-white `#FFFDF7` at approximately 92% opacity when the OS backdrop API supports it. Cards are warm white in light mode, with `#F3E8C8` 1 px borders and subtle ambient shadows. Use the DWM/native backdrop capability supported by the target Windows build; use a clean solid warm fallback when unsupported. Never use an unsupported CSS-only blur assumption in WPF.

## 23.2 Responsive breakpoints and behavior
The window must resize fluidly without clipped controls, unreadable labels or horizontal scrolling. Use `ActualWidth`/available layout space and reusable adaptive templates, not only fixed design-time sizes.

| Mode | Width | Navigation | Main content behavior |
|---|---:|---|---|
| Compact / Mini | 360–430 px | Bottom navigation or collapsible icon drawer | One-column content by default; tight 2-column tiles only when each tile retains its minimum readable width; condensed PC Boost status row |
| Transition | 431–479 px | Collapsible/compact rail or bottom navigation | One-column cards; do not leave an unstyled gap between breakpoints |
| Standard Panel | 480–640 px | Approximately 72 px vertical icon + micro-label rail | Hero cards and utility grid; use 2×2 grid only when each card has sufficient width, otherwise stack to one column |
| Mid-size transition | 641–959 px | 72 px compact rail, optionally expanding only when layout width allows | Responsive 1–2 column cards; no fixed canvas width |
| Expanded Desktop | 960 px and above | Approximately 220 px full sidebar | 2-column or 12-column Bento dashboard with room for telemetry, utility grid, tips and capture tools |

Height is also adaptive: on short windows, scroll the content region while keeping essential navigation/actions reachable. Do not shrink text below accessible sizes to force a layout.

**Compact / Mini (360–430 px):** sidebar becomes a bottom navigation bar or collapsible icon drawer. Show primary destinations and a clearly labelled More/overflow surface for Protection, Storage, Apps, AI Tools, Restore, Agents, Settings and Feedback as needed; no destination may become unreachable. Quick cards become one column or compact 2-column tiles only when readable. PC Boost becomes a single-row/compact status card with a visible Boost action. Avoid placing all nine navigation destinations in an unreadable bottom bar.

**Standard (480–640 px):** use a 72 px rail with icon plus micro-label; keep the page title and content visible. The Tips Banner, PC Boost and Circle to Act are hero cards. Show the 2×2 utility grid only if card widths remain comfortable; otherwise automatically use a single column. Never force an overflow layout to satisfy a screenshot.

**Expanded (960 px+):** use a 220 px sidebar with horizontal icon + label navigation, 3 px left-edge honey/gold active indicator, active warm-cream treatment and a compact system-status summary at the bottom. Use a responsive Bento canvas: the PC Boost telemetry card may occupy the left column; quick utility cards, tips carousel and Circle to Act/Capture can occupy the right or adjacent grid spans. Layout must reflow at intermediate widths.

## 23.3 Navigation structure
Top group, in order: Home, Protection, Storage, Apps, AI Tools, Restore, Agents. Bottom group: Settings and Feedback, separated by a subtle `#F3E8C8` divider in light mode and a visible dark-theme equivalent. Home active state: solid amber/gold icon, `#FEF3C7` background, bold `#B45309` label. In dark mode use an appropriately contrasted gold-on-dark state, not the light-theme cream fill unchanged.

## 23.4 Home dashboard — exact visual hierarchy, real values only

### A. Smart Tips carousel banner
- A soft gradient surface from `#FFFBEB` to `#FEF3C7` in light mode; use a restrained dark equivalent in Obsidian mode.
- Lightbulb badge, headline, concise helper copy and an `App.Link` “Discover more tips” action.
- Include the reference example tip: **“Switch between open Windows”** with helper copy: “Press Windows logo key + Tab to show and switch between open windows, apps, or virtual desktops.” This can be a real built-in tip; do not fabricate system findings.
- Add subtle pagination dots, Previous/Next controls visible on hover/focus, and Dismiss. Persist dismissal and the current tip locally. Keyboard and screen-reader users must be able to operate the carousel. Respect reduced-motion settings.
- Any dynamic tip about storage or startup must be derived from an actual scan/measurement, not a hard-coded number.

### B. PC Boost hero
- Header: rocket icon + “PC boost” on the left; “Set Smart boost” pill and speedometer icon on the right.
- Status line such as “0 KB of temporary files were released” must be computed from the most recent verified action. Before any cleanup, show “No cleanup performed yet” or the real prior result and its timestamp. Never ship `0 KB` as a fake default result.
- Replace thin decorative bars with readable horizontal progress bars or dual radial micro-gauges. Show actual sampled memory percentage and an actual measured temp-cleanup result. The sample “46% Memory usage” and “0 KB Temporary files” are examples of presentation only; never hard-code them.
- Primary full-width Boost button: `#F59E0B` fill, `#18181B` semibold text, 10 px radius, restrained inner highlight, loading and success states. Disable duplicate clicks while an operation is in progress.
- Boost must be transparent about each operation. It may sample resources and run explicitly selected non-destructive optimizations. It must not secretly clean files: every file cleanup uses the full review/approval workflow in §25. Show measured before/after values and explain when a metric is unavailable.

### C. 2×2 system utility cards
Cards use approximately 12 px radius, 1 px border, restrained shadow, slight `translateY(-2px)` hover lift and warm border emphasis. Include a subtle chevron. Use responsive column count based on available width.
1. **Health check:** pulse icon, “Last check”, actual local date/time, and status derived from the latest completed health scan. The sample date `11/18/2026` is not a default or hard-coded value.
2. **Process:** app-window/grid icon, actual running app/process count and a clear label such as “Running processes” or “Apps in progress”, avoiding ambiguity. The sample “29 Apps” is not hard-coded.
3. **Deep cleanup:** broom icon, actual selected drive label and measured used/total capacity. Add a 4 px capacity bar; warn using amber/coral based on configurable free-space thresholds. The sample `174.3 GB / 197.9 GB` and 88% are examples only.
4. **Startup:** power icon, concise copy “Manage startup items in system settings” or a measured count/impact summary, and open the real Startup Manager screen.

### D. Circle to Act card
- Full-width card, warm gold/amber gradient square icon, bold “Circle to Act”, supporting text “OCR, Image translate, Smart copy to PPT”, keyboard-shortcut badge and right-aligned secondary Capture button.
- Capture button: white/neutral surface, `#E5E7EB` border, warm cream hover. Shortcut badge reflects the actual configured hotkey, not a hard-coded label.
- Feature must use the existing DPI-aware multi-monitor selection overlay and real OCR pipeline. If OCR, translation or PPT export is unavailable, disable only that action and explain why; do not show fake success.

## 23.5 Typography and motion
- Segoe UI Variable is primary. Inter may be used only if the font is properly packaged/licensed and reliably available; otherwise fall back to Segoe UI.
- Use tabular numerals for storage, RAM, CPU, network rates, file sizes, durations and all live-changing metrics.
- Use 200 ms cubic-bezier-like easing for hover, press, progress and card transitions where WPF supports it; use a similar native easing curve if not.
- Respect Windows reduced-motion settings. No animation may delay input, obscure a safety warning or hide the operation's current state.
- Use warm accents sparingly. Avoid bright yellow paragraphs, low-contrast white-on-yellow, excessive glass, neon glow or decorative charts without data.

## 23.6 Design defect corrections that are mandatory
- Do not make “360 px mini widget” the same as a normal full desktop window with every nav item visible. Use bottom nav/More and responsive content.
- Do not force a 2×2 grid at widths where text wraps excessively; allow one column.
- Do not hard-code sample dates, memory percentages, app counts, drive capacities, free space or cleanup totals.
- Do not use CSS `backdrop-filter` language as a literal WPF implementation requirement; use supported DWM/native backdrop behavior with fallback.
- Do not use amber for small text on white unless contrast passes; `#B45309` is the light-theme text/link color and `#18181B` is action-button text.
- Window chrome controls must not overlap the title, hotkeys, or accessibility hit areas at compact widths.
- Every card, carousel arrow, chevron, toggle and CTA must perform the indicated action and have keyboard focus/automation naming.

---

# 24. FLOATING “SHOW TOOLBAR ON THE DESKTOP” — FULL FEATURE SPECIFICATION

This feature is required and must be parity-tested against the reference installer and implemented as a real desktop overlay, not merely a button that opens the main window.

## 24.1 Toolbar behavior
- Settings toggle: **Show toolbar on the desktop**. Persist the user's choice. Default Off unless REA establishes a different reference default and the owner has already enabled it.
- Display a compact floating toolbar when enabled. It must be movable, always-on-top where selected, edge-snapping, collapsible/expandable, and position-persistent per monitor and DPI scale.
- Use an appropriate tool-window extended style so it does not clutter Alt+Tab, but ensure it remains accessible through the tray and Settings. Do not steal focus when updating telemetry.
- Support multi-monitor setups, monitor disconnect/reconnect, DPI changes, taskbar placement, display scaling, sleep/resume and screen-edge placement. If a saved monitor no longer exists, move the toolbar to the primary display safely.
- Provide a compact mode with only key metrics and an expanded drawer for tools. Offer drag handle, pin/always-on-top toggle, opacity/visibility options within readable contrast, auto-hide, reset position and close/hide controls.

## 24.2 Live network speed and system telemetry
- Show separate **Download** and **Upload** throughput using actual network-interface byte-counter deltas over a sampling interval. Display `KB/s` or `MB/s`, update smoothly, and clearly show `0` only when sampled counters genuinely indicate no traffic.
- Allow adapter selection: automatic active adapter, or a named adapter. Handle VPNs, virtual adapters, disconnected Wi-Fi/Ethernet, multiple active interfaces and counter resets. Avoid double-counting bridged/virtual traffic; expose “All active adapters” only when aggregation is reliable.
- Provide optional compact CPU %, RAM %, and disk activity/usage indicators from the real telemetry services. Include a tooltip or details panel identifying the adapter, sample interval and last update time.
- Distinguish live throughput from an Internet speed test. Do not label network-interface throughput as “Internet speed” or Mbps broadband capacity. An Internet speed test remains a separate, explicitly user-triggered operation with a named endpoint and disclosure.
- No telemetry is uploaded. No packet contents, browsing details or destination history is collected.

## 24.3 Toolbar tool drawer
Provide configurable launch tiles (only show tools actually implemented and available):
- Quick Boost (non-destructive by default; cleanup candidates go through §25 approval).
- Quick Scan (read-only scan and report).
- Screenshot / Snipping Tool.
- Screen recorder where available.
- Notepad and Calculator with availability checks/fallbacks.
- Task Manager and Resource Monitor.
- Network status / adapter details / user-triggered network diagnostics.
- Cleanup Center, open main window, Settings, Pause scheduled scans, Lock Workstation.
- Optional clipboard/text utility only with explicit user action and no clipboard monitoring by default.

Allow reorder, pin/unpin and hide/show. Tool actions must have tooltips and keyboard accessibility. Do not show dead controls. If a Windows component is unavailable, show a clear disabled state and why.

## 24.4 Performance and stability
- Poll telemetry asynchronously at a modest configurable cadence; avoid busy loops and excessive wakeups. Pause or lower sampling when hidden, minimized, on battery or under resource pressure, according to settings.
- Reuse shared telemetry services rather than creating a second process sampler for the toolbar.
- Toolbar must not cause meaningful CPU usage or UI stutter. Record measured idle and active resource consumption in the build status.

---

# 25. STRICT SCAN-AND-REPORT-FIRST CLEANUP WORKFLOW

This section clarifies the cleanup interaction and takes precedence over any older flow that could cause PC Boost, Smart Boost, a scheduled task or a scan to delete files without a fresh explicit approval.

## 25.1 Phase 1 — read-only scan; absolutely no deletion
When the user selects Deep Cleanup, Cleanup Center, AI IDE Cleanup, Developer Clean, Quick Scan or a scheduled scan, Phase 1 must only discover, enumerate and measure candidate files/folders. It must not call any delete, move, recycle-bin, uninstall, repair, service-stop, registry-write or cleanup command.

Required scan coverage:
1. **AI IDEs and agents:** Google Antigravity, Freebuff, Omnirush, VS Code, VS Code Insiders, Cursor and other verified supported tools. Inspect `%APPDATA%`, `%LOCALAPPDATA%`, `%LOCALAPPDATA%\Programs`, user home directories and known dot-folders such as `.antigravity`, `.freebuff`, `.omnirush` only after identity/path validation. Inspect only documented disposable targets: `Cache`, `CachedData`, `Code Cache`, `GPUCache`, `logs`, report-only Crashpad subfolders and verified old update installers. Use the extended catalog in Sections 6 and 14 for additional narrowly scoped candidates. Never inspect/delete arbitrary files simply because they are nested under an app root.
2. **Windows temp/system caches:** user `%TEMP%`, `C:\Windows\Temp`, supported crash dumps/minidumps, LiveKernelReports, WER report archives/queues, DirectX/GPU shader caches, thumbnail caches, Windows Update download cache and Recycle Bin metadata/contents. System/elevated targets are reported with the required-permission status; scanning must not stop or restart services.
3. **Developer caches:** npm, pip, NuGet HTTP cache, Yarn, pnpm, Bun, uv/Poetry/Conda and the other supported package managers in §14. Measure the precise cache targets. Docker is included only when installed and responding; inspect build-cache size with read-only `docker builder du` or a verified equivalent. Do not run `docker builder prune` during scan.
4. **Browser caches:** supported Chrome, Edge, Brave and other verified browser profiles. Inspect only `Cache`, `Code Cache`, `GPUCache` and other explicitly supported cache paths. Never cookies, saved passwords, login state, history, bookmarks, autofill, extensions, sessions or profile databases. If a browser is running, scanning may report the candidate size where safe, but execution must skip or require the browser to close; never terminate it automatically.
5. **Other approved categories:** use Sections 6, 14 and 15 for logs, crash leftovers, old downloads, large files, duplicates, uninstall leftovers and custom locations. Large files, duplicate files and uncertain leftovers are **review-only candidates**, not automatically classified as junk.

The scanner must use read-only APIs and metadata enumeration. It must not open/read file contents except for a separately approved duplicate-hash scan, which is a distinct user-started analysis and must not run as part of routine junk scanning. Never hydrate cloud placeholders or traverse network/removable locations unless explicitly selected by the user.

## 25.2 Numbered report — required columns
After scanning, show a numbered Markdown-style report in the UI and a real Markdown export option. The primary table must contain these columns:

`# | App / Category | Exact Folder Path | Size (MB / GB) | Description & Safety Impact`

Each row additionally displays a clearly visible tier indicator (`Safe`, `Caution`, `Opt-in`), detection confidence, current app-running state and any permission limitation. Keep the specified five table columns; put the additional metadata in a compact subline/expandable details rather than making the table unusably wide. Provide an Open Folder action and copy-path action where safe.

- Numbering must be stable for the lifetime of that scan report. Sorting/filtering must not silently renumber an approved item; use immutable `ItemId` internally and preserve the displayed number in the scan manifest.
- Sizes are measured by enumerating actual file metadata, with deduplication of hard links where feasible and transparent handling of access-denied entries. Show whether a total is complete or partial.
- Display **Total Potential Recoverable Space** at the bottom, explicitly labelled as an estimate. It must not imply all rows are safe or guaranteed to free exactly that amount.
- Export `.md` and `.csv` reports. Redact sensitive user path segments by default on exports, with an explicit opt-in to include full paths.
- No placeholder measurements, sample totals or hard-coded paths may appear as scan findings.

## 25.3 Mandatory stop after report
Immediately after displaying the report, stop. Do not start any deletion automatically, even for Safe-tier findings. Present the command prompt and wait for the user's explicit command:

- `proceed` — approve all listed rows that are eligible under their tier and safety rules. Explicit Opt-in rows remain excluded unless the user individually selects them and completes the additional warning/confirmation.
- `only 1, 2` — approve only rows 1 and 2; every other row remains untouched.
- `keep 1, 2` — exclude rows 1 and 2 and approve the remaining eligible rows.
- `only 3-7` and `keep 3-7` — supported range variants.
- Any ambiguous input such as `remove 1 and 2` must produce a clarification and **must not delete anything**.

Before execution, display the exact row names, paths, tier warnings, total selected estimate and delete method, then require a final approval action. A text command is not permission to bypass the final safety summary. In the GUI, provide the command box and equivalent selection checkboxes; typed command and checkbox selection must resolve to the same typed plan.

`proceed` does not mean “ignore SafetyGuard.” It means approve every eligible row in the current report, excluding Opt-in items unless separately chosen. Caution rows must show their warnings in the pre-execution summary. Any row requiring unavailable elevation, a closed application, an official tool, or an additional destructive warning must remain skipped until its specific precondition/approval is met.

## 25.4 Freshness and immutable approval
- Bind approval to a specific scan ID, manifest, rule-pack version and exact item IDs.
- Before executing each item, revalidate the canonical root, path identity, reparse-point status, file/folder existence, file metadata, whitelist, running-app state and SafetyGuard result.
- If the path, size, timestamp, rule, app identity or other safety-relevant metadata changed since scanning, mark the row `STALE_RESCAN_REQUIRED`; do not delete it.
- Expire approval plans after a short configurable period and invalidate them after app restart, rule update or relevant environment change unless a secure persisted approval record is intentionally implemented.
- Prevent replay, modification, arbitrary paths and hand-edited manifest escalation. The cleaner accepts only a typed, validated `ApprovedPlan`, never free-form user path strings.

## 25.5 Phase 2 — execute approved candidates and verify
Only after Phase 1 and explicit approval:
1. Capture free space before cleanup for every affected drive and record the measurement timestamp.
2. Offer a restore point when supported and appropriate; explain unavailable System Protection/restore-point limits and never imply a restore point is a backup of user files.
3. Process only approved numbered candidates. Re-check SafetyGuard before each destructive operation.
4. Skip individual locked/in-use files (`IOException`, access denied, sharing violation, process lock), protected paths, whitelisted content, stale rows and unavailable-elevation items. Continue with unrelated approved items; never close user applications automatically.
5. Use the configured operation per rule: Recycle Bin for user files, permanent deletion only for approved cache/temp entries, and verified official cleanup handlers for protected system components. Never directly delete Windows.old, Installer cache, package manager environments, model weights, project folders or unknown data.
6. Log each item with timestamp, scan ID, item number, path (protected in exports), measured bytes, result and reason: `DELETED`, `SKIPPED_LOCKED`, `SKIPPED_PROTECTED`, `SKIPPED_WHITELISTED`, `SKIPPED_ELEVATION`, `STALE_RESCAN_REQUIRED`, `FAILED:<reason>`, or `DRYRUN`.
7. Re-measure candidate folders and affected-drive free space after cleanup. Report actual deleted bytes separately from actual drive free-space change; explain concurrent activity, compression, hard links, sparse files and delayed deletion when the values differ.
8. Present final report: cleaned rows, skipped rows and reasons, failures, actual bytes deleted, actual free space before/after per drive, duration and export actions.

## 25.6 CLI and scheduler parity
- `--scan` is read-only and prints the numbered table, total estimate and stop message; it must never delete.
- `--dry-run` is read-only and records only the actions that would be considered.
- Replace any unsafe legacy `--clean --ids 1,2` shortcut with an approved-plan flow tied to a valid scan manifest and explicit confirmation. Arbitrary paths or IDs without a matching scan are rejected.
- `--auto-clean` defaults to scan-only and creates a local pending report/notification. A separate user-enabled policy may clean only a narrowly defined Safe profile after the user has explicitly opted into that schedule, but never Caution/Opt-in/system targets. The setting must clearly state the scope, exclusions, schedule, and pause control. First run is scan-only.
- A scheduled report must not show a success toast implying files were removed. It says “Scan complete — review N candidates”.

---

# 26. ADDITIONAL FEATURES BEYOND MICROSOFT PC MANAGER

Implement these as real, integrated features after REA parity and the safety foundation are complete. Do not add decorative menu items or mock screens.

1. **Cleanup rule inspector:** show which exact rule matched, rule version, owner, approved roots, excluded paths, confidence and the reason for its risk tier. Let advanced users disable a rule or add a user-confirmed path without editing code. User-defined rules remain declarative; never execute custom scripts.
2. **Storage change radar:** compare current scan with prior local snapshots and show what grew, which application/category caused the growth where attribution is reliable, and how much changed. Distinguish measured growth from attribution guesses.
3. **Per-application cache ledger:** timeline of cache size by detected application, last scan, last cleanup, rebuild warning and trend. Allow removal of an app from tracking without uninstalling it.
4. **Cleanup impact preview:** before approval, show likely rebuild cost (low/moderate/high/unknown), expected app behavior after cache removal, whether a restart or re-download may be required, and which apps should be closed.
5. **Storage budget and alerts:** user-configurable low-space thresholds per drive; warn before a drive reaches its configured limit. No automatic cleanup just because a threshold is crossed.
6. **Cleanup comparison:** compare scan A and scan B, newly found items, items that reappeared, and actual space recovered since last run.
7. **Safe project-aware exclusions:** optional user-selected project roots and developer workspaces automatically added to whitelist candidates. Never infer project folders as disposable from `node_modules`, `bin`, `obj`, `.venv`, `target` or build-folder names alone; project build cleanup requires a dedicated project-aware preview and explicit user choice.
8. **App-uninstall residue review:** after confirmed uninstall, detect likely leftovers with publisher/installation evidence, then present a separate review. Export registry keys before any approved registry cleanup. Unknown or shared directories remain report-only.
9. **Cleanup schedule preview:** show next scheduled scan, exact categories and whether the schedule is scan-only or explicitly Safe-tier auto-clean. Add Pause Until, Skip Next Run and Run Scan Now.
10. **Portable privacy dashboard:** display local data directories, scan history size, log retention, report exports, telemetry status (always off), network calls initiated by the user and reset controls.
11. **Storage map bookmarks:** let the user pin frequently reviewed folders and compare their measured sizes over time. Pinned folders are never considered cleanup permission.
12. **Cleanup health diagnostics:** self-test rule packs, permissions, helper availability, path validation, scheduler integrity and log writability. It must not self-delete or modify user data during a diagnostic.
13. **Network-aware developer maintenance:** identify whether a cache is likely to require large re-downloads; show the expected download/rebuild impact when estimable. Do not run a speed test or connect to a third party without the user's explicit action.
14. **Per-rule “why keep it?” guidance:** explain settings, credentials, project state, model weights, package environments and system rollback content that should be preserved.
15. **One-click scan, never one-click blind deletion:** provide a prominent Quick Scan button that produces a report. The app may make review convenient, but may not hide the approval step.

---

# 27. V4 EXECUTION ORDER AND FINAL ACCEPTANCE ADDITIONS

## 27.1 Mandatory implementation order
1. **Phase -1 — REA audit gate (§22):** inspect the exact installer in an isolated environment, create the full parity matrix, fix actionable reference-feature gaps and record evidence. Do not begin the new visual redesign or added cleaner features before this is complete.
2. **Phase 0 — repository re-baseline:** read all audit files, verify the actual code and reconcile Feature Matrix.
3. **Phase 1–3 — safety foundation and read-only cleanup report:** implement the scanner/cleaner split, safety guard, whitelist, stable scan manifest, numbered report and command parser before adding more cleanup rules.
4. **Phase 3A–3C — cleanup intelligence:** verified AI application discovery, rule packs, developer cache integrations, Cleanup Center, profiles, approval, execution and verification.
5. **Phase 4 onward — storage, performance, new screens and supporting tools** as already specified in the original execution plan.
6. **Responsive design (§23):** apply the palette/token changes and breakpoint layouts after REA parity gaps are closed. Do not sacrifice feature behavior to reproduce a screenshot.
7. **Desktop toolbar (§24):** finish desktop show/hide, multi-monitor persistence, network throughput and tool drawer.
8. **Final verification:** run all acceptance tests in this file, create actual Light/Dark and compact/standard/expanded screenshots, update all audit documents and installer.

## 27.2 New acceptance checklist
- [ ] REA was run again against the exact root `Microsoft PC Manager Installer.exe`; hash, version, test environment and output are recorded in `REA_REFERENCE_AUDIT.md`.
- [ ] Every observable reference feature has an evidence-backed parity row; all actionable `PARTIAL`/`MISSING` results were fixed and retested before new design/cleanup work.
- [ ] If REA or the installer was unavailable, the build status truthfully says blocked/partial and does not claim parity.
- [ ] No proprietary source, branding or Microsoft assets were copied; only independent behavior-level parity was implemented.
- [ ] The design uses the v4 Solar Yellow/Amber token values; old blue accents and old `#C98A00` assumptions are removed from views/resources.
- [ ] The 4-petal logo, warm Mica/fallback, native window controls and theme switch work.
- [ ] Compact 360–430 px, transition 431–479 px, standard 480–640 px, mid-size 641–959 px and expanded 960 px+ layouts render without clipping or horizontal scrolling.
- [ ] Compact navigation keeps every destination reachable through More/overflow.
- [ ] The utility grid becomes one column whenever a 2×2 layout would be too narrow.
- [ ] Dashboard metrics/date/storage/cleanup values come from live measurements; all reference numbers are treated as examples only.
- [ ] PC Boost and Smart Boost do not silently delete files or bypass the cleanup approval system.
- [ ] “Show toolbar on the desktop” works, persists its state and position per monitor, and supports DPI/display changes.
- [ ] Toolbar download/upload rates are computed from actual interface counter deltas and are not mislabelled as an Internet speed test.
- [ ] Toolbar utilities open working destinations and unavailable tools show a reason instead of pretending to work.
- [ ] Every cleanup scan is read-only and contains no delete, move, recycle-bin, uninstall or service-control operation.
- [ ] Scan report contains the required five columns, stable item numbers, exact path, measured size, description/safety impact and total potential recovery estimate.
- [ ] After the report, cleanup stops and waits for explicit user input.
- [ ] `proceed`, `only 1, 2`, `keep 1, 2`, range syntax and ambiguous `remove 1 and 2` behavior pass tests; ambiguous input deletes nothing.
- [ ] Opt-in targets cannot be included by `proceed` without explicit individual selection and extra confirmation.
- [ ] Stale/changed scan results, changed files, expired approvals and edited manifests are rejected.
- [ ] Locked/in-use files are skipped individually and do not abort unrelated approved cleanup.
- [ ] Final report distinguishes actual deleted bytes from the actual free-space delta per drive.
- [ ] Scheduled scans are scan-only by default; any Safe-tier scheduled cleanup requires a separately enabled, narrowly scoped policy.
- [ ] Design screenshots and accessibility checks cover Light/Dark and all responsive width modes.
- [ ] `REA_REFERENCE_AUDIT.md`, `PROJECT_SPEC.md`, `BUILD_STATUS.md`, `CHANGELOG.md` and README are current and truthful.

**Final direction:** parity first, then safety, then measured discovery, then explicit approval, then verified execution, and finally responsive visual polish. If the code cannot prove that an item is safe, it must report and skip it rather than delete it.
