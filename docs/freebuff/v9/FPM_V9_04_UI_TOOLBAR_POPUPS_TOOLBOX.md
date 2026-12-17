# FPM v9 — Ui Toolbar Popups Toolbox

> Agent file `FPM_V9_04_UI_TOOLBAR_POPUPS_TOOLBOX.md` (git-ignored). Slice of `FPM_Master_Plan_v9.md`, which holds the full text. Start at `FPM_V9_00_START_HERE.md`. Laws, decisions and card order live there. Section numbers (§) refer to the full plan.

### Phase 5 — About page + author branding

**Design**
- Settings → **About** page (and palette route "About FPM"), two cards:
  1. **About FPM:** version, build date, commit, licence (GPL-3.0-or-later), "Not affiliated with Microsoft", links: Source (`github.com/farmanullah1/FPM`), Report an issue, Third-party notices, Privacy ("FPM sends no telemetry"), Check for updates (opens release page; no in-app network).
  2. **About the author:** logo, **Farmanullah A.**, "Software Engineer · .NET, React.js & Docker", short bio (owner supplies the text, Q-B-like; until supplied, the agent writes a neutral two-line placeholder-free sentence from the profile README facts: Karachi, builds Windows and web apps), buttons: Portfolio `farmanullah1.github.io/My-Portfolio`, LinkedIn `linkedin.com/in/farmanullah-ansari`, GitHub `github.com/farmanullah1`. Email only if Q-B is yes. Links open in the default browser, never in-app.
- **Logo:** the owner's image (`FARMANULLAH A. — SOFTWARE ENGINEER`, circuit-style "FA" on white). Store the original at `app/PCManager/Assets/Brand/author-logo.png` and ASSET_PROVENANCE row "Original, owner-made, © owner". The background is white, so in Dark theme show it on a rounded light badge; provide a 2× version; also use it in the README footer (not as the FPM app logo).
- `AuthorInfo.cs` (Core) is the single source for name, title, URLs; the XAML binds to it. Strings go through resx (i18n lint stays 0).
- Splash screen and installer are **not** changed to author branding; FPM keeps its own emblem.
- Keyboard + automation names on every link; focus order logical.

**Tests:** AuthorInfo URLs well-formed `https`; About page has no empty field; logo present at both DPIs.

**Done when:** page renders in Light/Dark at 360/460/640/1280 with real screenshots in PROGRESS_LOG.

---
### Phase 6 — Debloat UX (Windows + Android)

**Before → Now:** both debloat features exist (Win11Debloat port, UAD port), off by default, hidden until Settings → Features; live apply and Android device actions have **never been run**.

**UX changes**
1. **Three-step flow:** *Choose* → *Review* → *Apply*, with a persistent stepper. Nothing applies before the Review step.
2. **Presets:** Minimal · Recommended · Privacy · Gaming · Custom, each showing a count and a "What changes" diff. Default selection: none.
3. **Each tweak card:** plain title, one-line effect, risk dot (Safe / Caution / Advanced), "Reversible: yes/no/partly", current state read from the system ("Currently: Enabled"), and a "Why?" drawer.
4. **Search + filter** (category, risk, changed-by-FPM), keyboard-navigable list, no horizontal scroll at 360.
5. **Safety bar:** restore point + export "undo script" **as data FPM understands** (not a downloaded script), automatic before Apply; result table per tweak (Applied / Skipped / Failed + reason); one-click "Undo this run".
6. **Android:** device card (model, Android version, authorised state), package list with UAD-derived categories and the *Recommended / Advanced / Expert / Unsafe* ladder; Unsafe is hidden, protected packages unselectable; uninstall = `pm uninstall -k --user 0` only (never factory-reset style actions); "Disable" offered before "Uninstall"; a backup list of removed packages for re-install.
7. **Empty states:** "No ADB found — FPM does not bundle platform-tools. Install them yourself and pick the folder." (existing law).
8. **First enable:** a one-time explanation sheet (what it does, how to undo, "I understand" checkbox).

**Rule engine hook:** the "Recommended" preset and the risk dots come from rule JSON, so you can adjust without code.

**Tests:** preset resolution; risk filters; apply-plan builder refuses unknown tweak ids; undo plan round trip against a fake registry; Android package ladder; protected packages refused. **Live apply stays an owner-run test (§10).**

**Done when:** screenshots for all three steps at 4 widths × 2 themes; no tweak applies without passing Review.

---

### Phase 7 — App-wide: central rule engine, scrolling, polish

#### 7a. Central rule engine (the "rule-based system wherever needed")
- **Model:** `Fact` (named, typed, time-stamped value: `ram.used.pct`, `disk.c.free.gb`, `startup.count`, `proc.<id>.mem.delta10m`, `battery.pct`, `audio.device.connected`…) → `Rule` (id, scope, condition tree, severity, cooldown, enabled, thresholds, `Explain` template) → `Outcome` (`Insight` | `SuggestedAction` | `AutoAction` for opt-in automations only).
- **Evaluators:** pure functions over a fact snapshot; no I/O inside rules; deterministic; unit-testable with synthetic facts.
- **Data:** `Assets/rules/*.json` (shipped, read-only) + `%LOCALAPPDATA%\FPM\rules\overrides.json` (user thresholds/enable). A schema file validates both at start; a bad override is ignored with a visible warning.
- **Consumers:** Home tips, Health check, Process insights, Storage, Startup, Memory/Boost, Cleaner scoring, Debloat presets, Audio Guard, Toolbar threshold pulses.
- **UI:** Settings → **Rules** page: list by scope, toggle, edit threshold, "Why did this fire?" (shows the facts and the condition), "Test now", reset to default. No rule can raise a SafetyGuard limit (L17).
- **Honest labelling:** insights say "Rule: …". Do not call it AI unless a model is actually used.

#### 7b. Scrolling audit (every page)
Checklist, per `ScrollViewer`/list: mouse wheel works with the pointer over any child (use a shared `ScrollHelper` attached behaviour to forward wheel to the nearest scroller); at the end of an inner list wheel passes to the outer scroller; touchpad/precision and touch panning (`PanningMode`); keyboard scroll; no horizontal scroll at 360; consistent slim scrollbar style (token), auto-hide, hit-target ≥ 12 DIP on hover; virtualisation for lists > 100; scroll position preserved on back-navigation; scroll-into-view on keyboard focus; correct at 125/150/200 % DPI (owner-blocked verification, V8-21b). Output: `docs/readiness/SCROLL_AUDIT.md` table of every scrollable region with pass/fail.

#### 7c. Fix-ups of v8.2 and previously "done" items
Re-verify rather than trust: Snap Layouts (Phase 8), rocket Boost animation timing with reduced motion, theme switching without flash, splash on slow disks, Pop-out windows remembering size per monitor, toolbar surviving app close, virtual-desktop following, tray icon DPI, Settings → Features gating. Each item gets a one-line PASS/FAIL in PROGRESS_LOG with evidence; FAIL becomes a card.

#### 7d. More improvements worth shipping (pick by value; each is its own small card)
1. **Command palette** (Ctrl+K) across every feature and setting, incl. all Toolbox tools (also satisfies L11).
2. **Undo center:** one page listing every FPM action (cleaner, debloat, startup, audio, eco mode) with Undo where reversible.
3. **Scheduled safe checks:** weekly *scan-only* reminder (never auto-delete); opt-in.
4. **Disk map** (treemap) for Tier R.
5. **Battery health** page (design capacity vs full-charge capacity from `powercfg /batteryreport` parsed locally, laptop only).
6. **Startup impact** estimate from the Windows boot trace when available; otherwise "Unavailable".
7. **Export/import settings** (JSON, no personal data, schema-checked).
8. **Diagnostics bundle** with redaction (paths, device IDs, usernames) — mirrors your Rust app.
9. **Accessibility:** Narrator names for every new control; high-contrast theme check; text scaling 150 %.
10. **Localisation-ready:** every new string in resx; i18n lint must stay at 0 missing.
11. **Performance budget:** idle CPU < 1 %, idle RAM < 150 MB with Audio Guard off, < 170 MB on; measured and logged.

---

### Phase 8 — Toolbar and window controls

#### 8a. Maximize hover flyout (your requirement: "hover Maximize → multiple size options")
- **Verify first:** on Windows 11, hover the custom maximize button for ≥ 600 ms. Native Snap Layouts only appears if `WM_NCHITTEST` returns `HTMAXBUTTON` for the button rect **and** the button is hit-test-transparent to WPF. The log only proves the message, not the flyout. Capture a screenshot or screen recording; record the result.
- **Default behaviour (decision):** an **FPM size flyout** on hover (300 ms intent delay, 150 ms close grace, no flicker when moving from button to flyout):
  | Preset | Size |
  |---|---|
  | Mini | 360 × 520 |
  | Standard (default) | 460 × 680 |
  | Wide | 640 × 720 |
  | Desktop | 1280 × 800 |
  | Maximize / Restore | system |
  | Snap layouts… | sends `Win+Z` so Windows 11 opens its own picker |
- **Setting:** Settings → General → "Maximize hover shows: FPM sizes | Windows Snap Layouts". On Windows 10, always FPM sizes.
- Presets clamp to the monitor work area and DPI, keep the window on the same monitor, animate resize 160 ms (instant under reduced motion), and remember the last preset per page type.
- Flyout is keyboard reachable (focus the maximize button, Down arrow opens), has automation names, and works in Light/Dark.

#### 8b. Show toolbar improvements
- **Motion:** drag-lift (shadow grows, slight scale 1.02), magnetic snap to edges with a short overshoot, tuck/auto-hide to a 6 DIP sliver that peeks on hover, expand/collapse with width tween, value cross-fade on change, threshold pulse (RAM/CPU/temp over the rule threshold), hover sparkline popover, press ripple. All off under reduced motion and when the toolbar is on battery-saver power mode (setting).
- **Behaviour:** snap to any edge/corner per monitor; remember position per monitor and per virtual desktop; restore on resolution change; stays on top without covering full-screen video/games (detect and hide); click-through "ghost" mode on a hotkey; quick toggle for items (CPU, RAM, disk, net, temp, battery, **Audio Guard state**); right-click menu: layout (horizontal/vertical/compact), opacity, lock position, hide for 1 h, close toolbar.
- **Survival:** toolbar keeps running after the main window closes; never closes an owner-started `FPM.exe --toolbar-only` (law).
- **Tests:** snap geometry maths (pure), per-monitor persistence, reduced motion, hide-in-fullscreen detection via interface fake.

**Done when:** screen recordings (or frame captures) of drag, snap, tuck, peek, pulse, plus the maximize flyout, stored in PROGRESS_LOG; Snap Layouts result stated honestly.

---

### Phase 9 — Animations and hover effects everywhere

**Rule:** one motion kit, tokens only; nothing hand-coded per page.
- **Tokens:** durations `fast 90 ms · base 160 ms · slow 280 ms · hero 600 ms`; easings `standard`, `decelerate`, `spring-lite`; reduced-motion switch collapses everything to ≤ 1 frame (opacity only).
- **Interaction states (all buttons, rows, cards, nav items, toggles, chips, list rows):** hover (background tint + 1 DIP lift + glow in amber), pressed (scale .98), focus (amber ring, 2 DIP, high-contrast safe), disabled; Icon3D hover tilt/glint; tooltips with 400 ms delay.
- **Transitions:** page forward/back slide + fade with direction awareness; list item enter stagger (cap 8 items); expanders animate height; progress → completion check; number tickers for sizes/percentages; skeleton shimmer for loading (never fake data).
- **Feature moments:** Boost rocket, scan sweep, cleanup "particles to bin" (cheap), success pulse, Audio Guard status chip morph.
- **Performance:** GPU-friendly (`RenderTransform`, `Opacity`), no layout-animating properties in lists, 60 fps on a mid laptop, drop to 30 fps/disabled when battery saver is on, paused when the window is minimised.
- **Audit tool:** `tools/motion-audit.ps1` greps XAML for hard-coded `Duration`/`Easing` values outside the kit and fails on any (ratchet like lint-xaml).

**Done when:** audit passes; a hover-state gallery page (dev-only, `--dev`) shows every control in every state; reduced-motion run recorded.

---

### Phase 10 — Toolbox v2

**Before → Now:** a grid of tools. **Now:** a searchable, categorised, favourites-aware hub.
- **Layout:** search box (palette-integrated), category chips (System · Network · Files · Dev · Text · Power · Capture), Favourites and Recent rows at the top, grid/list toggle, drag to reorder favourites, **tool drawer** (opens a tool in place, back arrow, Pop-out).
- **Existing tools** keep their palette routes (L11). Any Microsoft-flavoured label is renamed (C7).
- **New offline tools (no network except where stated):**
  | Category | Tool |
  |---|---|
  | Network | Adapter info, ping/trace (uses ICMP only on user click; labelled), DNS flush (typed action), listening-ports viewer (read-only, with owning process) |
  | System | Environment variables viewer (read-only; edits are typed + approved), PATH checker (finds missing/duplicate entries), power-plan switcher (`powercfg` typed), battery report, disk SMART summary if exposed |
  | Files | Large-file finder, duplicate finder (hash compare, review-only), empty-folder finder, file hasher |
  | Dev | JSON format/validate, Base64, URL encode/decode, GUID generator, regex tester, timestamp converter, colour picker |
  | Text | Clipboard history (opt-in, off by default, never persisted unless enabled), case/trim/sort helpers |
  | Capture | Capture & Act (renamed), colour picker |
  | Audio | Audio Guard shortcut, per-app volume mixer view (read-only unless Audio Guard on) |
- Every tool: purpose line, "Runs locally", keyboard shortcut, empty/Unavailable state, tested pure logic.
- **Cards:** one per category so no card exceeds 400 lines per file.

**Done when:** every tool reachable from palette and Toolbox; search finds by synonym; screenshots at 4 widths × 2 themes.

---

## 17. More features and rule-based systems app-wide

1. **Health score** on Home: explainable breakdown (storage, memory, startup, updates, security basics) with the rule that cost each point; trend over time (local).
2. **Startup advisor:** rule-based "safe to disable / keep" with evidence (publisher, impact, last used), reversible.
3. **Smart Boost suggestions:** rule "game or heavy app in foreground → suggest Boost"; always asks, never acts alone unless the owner enabled the automation.
4. **Gaming/Focus mode (opt-in):** pauses FPM's scans and animations, suggests closing heavy background apps (approval per app), restores on exit.
5. **Security overview (read-only):** Defender, firewall, UAC, BitLocker status via supported APIs; "Unavailable — reason" when not readable.
6. **Driver and Windows Update status (read-only):** counts and dates; opens Windows' own pages for action.
7. **Privacy dashboard:** read-only view of telemetry-related settings, links to the Debloat privacy preset.
8. **Weekly report page:** local summary (space freed, top growth, battery notes), no email, no upload.
9. **Battery coach rules** (laptops): high-drain apps, charge-limit hint, saver suggestions.
10. **Explain-this everywhere:** every insight, tip and cleaner row has the same evidence drawer fed by the rule engine.
11. **Notifications digest:** at most one grouped toast per hour; per-feature mute; respects Windows Focus.
12. **Per-app network speed** only if available without heavy ETW; otherwise the toolbar keeps the total speed and says "Per-app unavailable".

## 18. UI/UX and animation additions (extends Phases 7–9)

- **First-run tour** (skippable, replayable from About), **empty states** with FPM's own illustrations, **skeleton loaders**, a single **toast system**, a **keyboard-shortcuts sheet** (`?`), **density** setting (comfortable/compact), **accent presets** (amber default + 3 alternates, all contrast-checked), **per-page transitions** that follow navigation direction, **number tickers**, **progress → success morph**, **hover lift + amber glow** on every card, Icon3D hover tilt, **pressed-scale** feedback, focus rings that pass high-contrast.
- Constraints repeat on purpose: tokens only, reduced motion respected, 60 fps budget, motion paused when minimised and on battery-saver, Light and Dark, 360/460/640/1280.
- A dev-only **component gallery** (`--dev`) shows every control in every state; screenshots from it feed the README.

## 24. "Show Toolbar" v2 (extends Phase 8b; items below are additional)

| # | Improvement | Detail |
|---|---|---|
| TB1 | **Layouts** | Pill, bar, vertical rail, compact orb; resizes smoothly; remembers per monitor and per layout. |
| TB2 | **Widgets (add/remove/reorder by drag)** | CPU, RAM, disk, network up/down, GPU, CPU/GPU temp where exposed (else "Unavailable"), battery %, time left, Audio Guard state, clock, free space per drive, **quick actions** (Boost, Clean, Mute, Focus). |
| TB3 | **Expand-on-hover mini panel** | Hover a widget → small panel with 60-second sparkline, top 3 processes for CPU/RAM, and a single suggested action from the rule engine ("Chrome uses 2.1 GB — End group?" goes through approval). |
| TB4 | **Click behaviours** | Click opens the page; Ctrl+click pops out; middle-click pins the widget; right-click menu. |
| TB5 | **Smart visibility** | Auto-hide in full-screen apps/games and during presentations; show on screen-edge hover; fade to a set opacity when idle; honors Focus assist. |
| TB6 | **Edge docking improvements** | Snap with magnet zone, work-area aware (taskbar position, multiple monitors, mixed DPI), restores after display/dock changes and sleep/resume, never lands off-screen. |
| TB7 | **Virtual-desktop modes** | "Follow me" (default) or "Pin to this desktop". |
| TB8 | **Threshold alerts** | Rule-driven color shift and pulse (never flashing faster than 3 Hz), optional toast with a cooldown; per-widget thresholds edited in the Rules page. |
| TB9 | **Quick-action drawer** | Pull-out drawer from the toolbar with Boost, Quick clean (scan-only, then approve), Mute/Unmute, Toolbox favorites, Modes switcher. |
| TB10 | **Themes and size** | Light/Dark/System, accent presets, 3 sizes, corner radius token; glass look only when contrast checks pass. |
| TB11 | **Resource discipline** | The toolbar's own cost shown in its menu ("this toolbar uses 0.3 % CPU, 42 MB"); one shared sampler with the main app; polling slows when hidden or on battery. |
| TB12 | **Robustness** | Single instance, crash-safe restart, survives explorer.exe restart (taskbar-created message), never closes an owner-started `--toolbar-only`. |
| TB13 | **Accessibility** | Keyboard focus, UIA names, screen-reader live region for alerts, hotkey to focus the toolbar. |

Tests: geometry (pure), multi-monitor and DPI cases via fakes, widget layout serialization, explorer-restart handling, no-timer-when-hidden check.

## 25. Popups v2 (Health check, Deep cleanup, flyouts, dialogs, toasts)

**Principle:** every popup is one of five kinds, all built from one shared base so they look and behave alike.

| Kind | Used for | Rules |
|---|---|---|
| **Window popup** (`FpmWindow`) | Health check, Deep cleanup, Pop-outs | Own title bar, remembers size/position per monitor, opens on the same monitor as the app, snaps to a side of the main window if room, Esc closes only if nothing is running. |
| **Flyout** | Maximize sizes, widget mini panels, menus | Anchored to its trigger, 300 ms intent delay, 150 ms close grace, keyboard open/close, never clipped by the screen edge (flips). |
| **Dialog** | Confirmations, approvals | Modal to its window, focus trapped, default button is the **safe** one, destructive actions show exact counts and bytes; **typed confirmation** for Tier 3/4, debloat apply and history-affecting actions. |
| **Sheet** | Evidence drawer, "Why?", first-enable disclosures | Slides from the side or bottom, scrollable, keyboard dismiss. |
| **Toast** | Results, alerts | Non-modal queue (max 3 visible), grouped by feature, action buttons (Undo, View), respects Focus assist and reduced motion. |

**Improvements**
1. **Progress popups** with real numbers: stage list (Scanning · Scoring · Checking · Done), elapsed time, current item, **Cancel that is instant and safe**, "Run in background" that continues into a toast.
2. **Result popups** end on a summary: bytes freed, items, skipped with reason, **Undo** and **Open report** buttons. No celebration without data.
3. **Health check window:** staged checks with live rows, each row expandable ("Why?"), one "Fix selected" that goes to the approval dialog; a score ring with a breakdown; "Re-check" and "Copy report".
4. **Deep cleanup window:** the scope control, evidence drawer and sticky summary bar from Phase 3; a **side-by-side before/after** of drive space.
5. **Motion:** enter/exit transitions from the motion kit (scale .96→1 + fade, 160 ms; instant under reduced motion), backdrop dim only for modal dialogs, shadow tokens, no blur on low-end GPUs (setting).
6. **Placement and stacking:** a `PopupManager` keeps one popup of each kind per owner, brings an existing one to front instead of opening a second, closes children with the parent, avoids covering the toolbar, and restores minimized popups with the main window.
7. **Keyboard and a11y:** Tab order, Esc, Enter default, accelerator keys, UIA names, announced progress, focus returns to the trigger on close.
8. **Safety wording rules:** buttons say what they do ("Move 42 items to quarantine", not "OK"); no dark patterns; "Cancel" never hidden; each destructive dialog states how to undo.
9. **Popup gallery (`--dev`)** shows every popup kind in Light/Dark and at 360/460/640/1280 for screenshots and the audit.

Tests: PopupManager single-instance and parent-close logic (pure), dialog default-button rule, toast queue limits and cooldown, remembered placement per monitor with a fake screen provider.

## 26. More things for the overall app

1. **Quick Look search ("Find anything")**: one box for features, settings, Toolbox tools, running processes, startup items and files-by-name in chosen folders (local index of names only, off by default).
2. **Scheduled tasks inside FPM** (not Windows Task Scheduler by default): "scan-only every Monday 09:00" with a toast; stored locally; visible and cancellable.
3. **Safe Mode for FPM:** a Settings switch that disables every automation and every write action, leaving read-only dashboards, for troubleshooting.
4. **Restore center:** snapshots (quarantine batches, organizer journal, debloat runs, audio journal) in one list with Undo and expiry dates.
5. **Health trend charts** (local only): free space, memory pressure, startup count over weeks, with rule annotations.
6. **Update-awareness without telemetry:** an optional manual "Check releases" link that opens the GitHub Releases page; no background network.
7. **Crash and diagnostics page:** last errors, "Create redacted bundle", "Copy version info"; no auto-upload.
8. **Language and region:** resx-ready, right-to-left layout test, date/number formats from system.
9. **Accessibility pack:** high-contrast theme check, text scale 100–200 %, focus visuals, Narrator names verified.
10. **Performance guard:** FPM measures its own CPU/RAM and warns itself ("rule: FPM above 1 % idle CPU for 5 min — disable animations").
11. **Portable mode:** if a `portable.flag` sits beside the exe, data lives beside it (for the portable zip), never in `%LOCALAPPDATA%`.
12. **Quality gates added to CI:** `repo-audit`, `ignore-check`, motion audit, scroll audit report, i18n lint, SBOM diff.
