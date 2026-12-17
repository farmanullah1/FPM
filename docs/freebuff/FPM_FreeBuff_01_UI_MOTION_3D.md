# 01 — UI, 3D ICONS, MOTION, SPACING, SCROLLING, CLEANUP
Cards U1–U12. Builds on v7 §8 (tokens, breakpoints). Keep palette identity (solar gold/amber); this file improves *how it's applied*.

## U1 — Spacing & color token upgrade
**Spacing (4-px grid), file `Styles/Spacing.xaml`:**
`Space.1=4, .2=8, .3=12, .4=16, .5=20, .6=24, .8=32, .10=40` (double + `Thickness` variants).
| Element | Rule |
|---|---|
| Page margin | 16 compact / 24 standard / 32 expanded |
| Card padding | 16 (20 expanded) |
| Gap between cards | 12 (16 expanded); between sections 24 |
| Button | height 36 (32 compact), padding 16×8, min hit target 40×40, icon–text gap 8 |
| Row (lists) | height 48 (56 with 2 lines), padding 12×8; separators 1 px |
| Icon box | 20 nav / 24 buttons / 32–40 card / 64–96 hero |
| Title bar | 40–44; caption buttons 46×36 |
Create base styles (`Card`, `HeroCard`, `ListRow`, `PrimaryButton`, `SecondaryButton`, `IconButton`, `Chip`, `SectionHeader`) that use only tokens. **Lint script** `tools/lint-xaml.ps1`: fails if any XAML contains a literal `Margin`/`Padding`/`CornerRadius`/hex color not from tokens (allow-list the token files). Run it in CI.

**Color improvements (keep §8.1 values, add structure):**
- Elevation surfaces: `Surface.0` (backdrop) → `Surface.1` (card) → `Surface.2` (raised/hover) → `Surface.3` (dialogs); dark mode uses lighter surfaces for higher elevation, light mode uses shadow.
- State layers: hover +6 % tint, pressed +10 %, selected `AccentSoft`, focus ring 2 px `Accent` with 2 px offset (≥3:1).
- Amber ramp tokens `Amber.50…900` (`#FFFBEB #FEF3C7 #FDE68A #FCD34D #FBBF24 #F59E0B #D97706 #B45309 #92400E #78350F`) used by icons, gradients, charts.
- `Gradient.GoldHero` (Amber.300→Amber.500, 135°) only for hero surfaces; everything else flat.
- Semantic fills **and** text variants (v7 §8.2-D3). Chart palette of 6 distinguishable colors + pattern/labels (not color alone).
- Re-run the contrast script (both themes) and fix failures.

## U2 — `Icon3D` system (proper 3D look, minimal UI)
**Goal:** every feature/element gets a consistent 3D-style icon that is theme-aware, crisp at any DPI, cheap to render.
**Approach (no raster, no downloads):** each icon = layered vector `DrawingImage`:
1. *Soft shadow* (blurred-look via 2–3 low-opacity offset copies, no `DropShadowEffect`),
2. *Extrusion/depth* (3–4 copies offset 1 px down-right, darker ramp step each),
3. *Face* (linear gradient Amber.300→Amber.600 light; Amber.400→Amber.700 dark; neutral graphite ramp for secondary glyph parts),
4. *Specular highlight* (white→transparent crescent top-left, 35 % opacity),
5. *Rim light* (1 px lighter stroke on the top-left edge).
**Generator:** `tools/IconGen` (C# console, not shipped): reads `tools/icons/*.svg` (open geometry from **Microsoft Fluent UI System Icons**, MIT — attribute in `THIRD_PARTY_NOTICES.md`; or hand-drawn originals), outputs `Assets/Icons3D.xaml` (frozen `DrawingImage` resources, keys `Icon3D.<Name>`). Provide 3 detail levels per icon: `Small` (16–24: no extrusion, flat gradient), `Medium` (32–48), `Large` (64–96: full layers).
**Control:** `Icon3D` (`Key`, `Size`, `Tint` = Gold|Neutral|Success|Warning|Critical, `Animated`=bool). Picks the detail level by size. Hover micro-tilt (±3° RenderTransform, 160 ms) only when `Animated` and motion allowed. Automation name from key.
**Rules:** one light source (upper-left); same depth for all; no emoji; no external packs; icons never replace labels. Test at 100/125/150/200 % DPI in Light and Dark.

**Icon inventory (create ALL, key = `Icon3D.<name>`):**
- Brand: `Logo`, `LogoMono`.
- Nav: `Home, Protection, Storage, Apps, Debloat, AiTools, Restore, Agents, Settings, Feedback, More`.
- Home: `Boost (rocket), Tips (bulb), HealthCheck, Process, DeepCleanup (broom), Startup (power), CircleToAct, OneClickCleanup, SmartBoost`.
- **Memory:** `Memory (RAM chip)`, `MemoryRelief`, `MemorySnapshot`.
- Protection: `Shield, VirusScan, WindowsUpdate, Browser, Taskbar, DefaultApps, Popup, Network, SpeedTest`.
- Storage: `Drive, DiskAnalysis, Downloads, LargeFiles, Duplicates, StorageSense, RecycleBin, DriveHealth, Treemap`.
- Cleanup: `Scan, Report, Quarantine, Whitelist, Schedule, History, RulePack, Cache, Logs, Temp, Browser Cache, DevCache, AiIde`.
- Apps: `ProcessList, DeepUninstall, Store, StartupApps`.
- Debloat: `WindowsDebloat, AndroidDebloat, Privacy, Telemetry, Ai, StartMenu, TaskbarTweaks, FileExplorer, Multitasking, OptionalFeatures, Phone, Usb, Adb, Backup, Restore, Undo, Preset`.
- Toolbox/AI: `Ocr, Translate, Screenshot, Captions, Notepad, Calculator, Weather, Currency, ImageSearch, Calendar, QuickLinks, Lock, ResourceMonitor`.
- Sensors: `Temperature, CpuTemp, GpuTemp, LaptopTemp, Battery, BatteryCharging, BatteryTime, NetworkDown, NetworkUp, Cpu, Gpu`.
- Window/toolbar: `Toolbar, Pin, Dock, Minimize, Maximize, Restore, Close`.
- States: `Success, Warning, Error, Info, Empty, Offline, Locked`.
Show the inventory in a dev-only gallery page (`--icon-gallery`) for visual review.

## U3 — Apply icons everywhere
Every nav item, hub card, utility card, button with an action, table header, empty state, toast, dialog, tool tile and sensor tile uses `Icon3D` (or a flat line icon for ≤16 px table cells). No element with an action may be icon-less. Remove old icons/assets. Add `Icon3D.Memory` to the Memory page header, Home memory chip, tray menu item and toolbar tile.

## U4 — Motion kit (`Motion/` namespace; everything else uses it)
Primitives (RenderTransform/Opacity only; frozen; reusable `Storyboard`s):
`FadeIn/Out`, `SlideIn(dir)`, `ScaleIn`, `Spring(scale)`, `Stagger(list, 30 ms, max 12 items)`, `CountUp(number)`, `ProgressTween`, `Shake` (errors), `Pulse` (once), `ShimmerWhileLoading`, `Ripple` (button press), `Hover lift` (−2 px, border glow), `Tilt3D`.
Durations: micro 120 ms · standard 200 ms · page 180–260 ms · hero (splash/boost) ≤ 2.2 s. Easing: cubic-out for enter, cubic-in for exit, spring only for toggles/logo.
**Guards:** one `IMotionPolicy` (Windows reduced-motion + app setting + battery saver + RDP + Low Resource Mode + window hidden) → returns Full / Reduced (fades only) / None. All primitives consult it. Never animate window geometry or layout (no Width/Height/Margin animations). Frame-time test: no frame > 16 ms on the owner's laptop during page transitions.

## U5 — Splash screen
- Borderless, centered, ~480×300, warm Mica/solid fallback, shown by `App.OnStartup` **before** the main window and heavy services load; main window loads in parallel.
- Animation (≈1.2 s): logo's four petals fly in with spring and assemble → soft light sweep across the emblem → "FPM" fades up → thin gold progress line fills as real startup stages complete (settings, services, theme, shell).
- Minimum visible 600 ms, maximum 3 s; exits with fade+scale into the main window. Never blocks input longer than needed; click/Esc skips.
- Reduced motion → static logo + fade. Shows version and a status line from real startup stages ("Loading settings…"). On first run only, shows "Welcome".
- `--no-splash` flag and Settings toggle.

## U6 — Page transitions & nav indicator
- Page change: content fades/slides 16 px (200 ms) in the nav direction (shared-axis); outgoing 120 ms. Sub-page (e.g. Process management) slides in from the right; Back reverses.
- Nav indicator pill **slides** between items (matched geometry), icon scales 1→1.08 and tints when active. Bottom nav (compact) uses the same.
- Preserve scroll position per page.

## U7 — BOOST ANIMATION (shared `BoostAnimationHost`, used by Home AND the floating toolbar)
Timeline (≈2.0 s, interruptible, driven by the **real** Boost state machine: Idle → Measuring → Working → Result):
1. **Press:** button ripples, morphs into a circular progress ring (200 ms).
2. **Launch:** 3D `Icon3D.Boost` rocket rises with a pre-rendered flame/trail (limited particles, composition-cheap); memory ring sweeps.
3. **Count:** memory % gauge counts from *before* to *after*; "available memory" and "temporary files" numbers use `CountUp`. Values come from real measurements only.
4. **Result:** ring turns into a checkmark with a soft gold sparkle (single pulse), result chip slides up: "X MB available memory change · Y MB temp files released" (or "No measurable change").
5. **Settle:** returns to Idle after 2 s; button shows "Boost" again.
Errors/cancel: shake + message, no checkmark. Duplicate clicks disabled. Reduced motion → ring + checkmark fade only. The toolbar variant is the same component at 0.6× scale (see 02-W5). Temp-file release still requires the inline confirmation from v7 §3 (animation starts after confirm).

## U8 — Other animations (apply across the app)
- **Scan:** radar-sweep ring around the broom 3D icon while scanning; live counter ticks; category chips light up as each finishes; no fake percent when unknown.
- **Cleanup execute:** approved rows "dissolve" (fade+collapse 160 ms) as they are deleted (cap 30 animated rows; the rest collapse at once); final report counters `CountUp`.
- **Cards/lists:** staggered entry on first show; hover lift; selection highlight slide.
- **Toggles:** spring thumb; **sliders/progress:** eased fill; **toasts:** slide+fade, auto-dismiss 4 s, pause on hover.
- **Dialogs/pop-ups:** scale 0.96→1 + fade (140 ms); backdrop dim 40 %.
- **Empty/loading:** shimmer only during real loading; empty states show a static 3D icon (gentle 4 px float only if motion Full and window focused).
- **Sensors:** value changes cross-fade (no jitter, tabular numerals); temperature tile color eases through thresholds.
- **Debloat/Android:** apply → per-item progress tick; undo → reverse slide.

## U9 — Scrolling & navigation
- `SmoothScroll` attached behavior: inertial wheel/touchpad scrolling (150 ms ease), keyboard (PgUp/PgDn/Home/End/arrows), middle-click autoscroll optional; works in nested lists (no scroll-trapping: pass wheel to parent at ends).
- Thin overlay scrollbar (8 px, expands on hover, auto-hide 1 s), themed; never overlaps content (reserve gutter).
- Sticky section headers on long pages; **Back-to-top** button after 600 px; scroll-position memory per page; virtualized lists everywhere.
- **Navigation:** history stack with Back (Alt+←, mouse back, title-bar arrow) / Forward (Alt+→); breadcrumb for sub-pages; `Ctrl+K` command palette (v7 §16); `Ctrl+1…9` jump to nav items; `F5` refresh current page; focus restored on return; deep links via command palette. Consistent focus order and focus rings.
- Wheel over combo boxes/sliders must not hijack page scroll.

## U10 — Padding/margin/gap pass
Go page by page (Home, Protection, Storage, Apps, Debloat, AI Tools, Restore, Agents, Settings, Feedback, Memory, Cleanup Center, Activity, Privacy, Diagnostics, dialogs, toolbar): replace every literal spacing with tokens; align title/search/filters/actions to the page grid; equalize card heights in rows; ensure no text clipping at 125/150/200 % DPI and at 360 px width; fix wrapped/ellipsized labels with tooltips. Output: `docs/dev/UI_SPACING_AUDIT.md` (before/after list). `lint-xaml.ps1` must pass.

## U11 — Existing-feature improvement sweep (do each; keep real data)
| Feature | Improvements |
|---|---|
| Home / Boost | animations (U7), live sparkline, clear last-result line, Smart Boost status chip |
| Health check | explained score, trend sparkline, "fix" buttons that open the right page |
| Process mgmt | search/sort/virtualization, sticky header, per-row 3D icon/app icon, undo-less safe End flow |
| Startup | impact bar, filter (enabled/disabled/new), toggle feedback + undo toast |
| Storage | smoother treemap, drive switcher, partial-scan banner, quick actions |
| Large files / duplicates | multi-select with sum, preview/open-folder, "keep newest" helpers |
| Cleanup Center | consolidated review table polish, filters, tier badges, collapsible categories, keyboard selection (Space/Shift/Ctrl+A), results export |
| Protection | scan progress, clearer status banner, per-card result history |
| Network | live graph, adapter picker |
| Settings | search box, grouped sections, "reset section", import/export settings |
| Tray/toolbar | richer tooltip, quick actions |
| Errors | friendly messages, "copy details", open log |
Add small QoL: remember window size/position, remember last page, drag-drop folders into Whitelist/Custom locations, undo toasts, tooltips with shortcuts.

## U12 — App cleanup
Remove dead code/unused usings/resources/icons/packages (`dotnet format`, analyzers, `dotnet list package --unused` if available); merge duplicate styles/converters; consistent naming; move shared UI into `Controls/`; fix all warnings; one resource dictionary per concern; delete obsolete screens; update `PROJECT_SPEC.md`/`BUILD_STATUS.md`. Keep behavior identical (tests green before/after).
