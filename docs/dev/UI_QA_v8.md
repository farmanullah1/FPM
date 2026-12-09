# UI QA matrix — v8.2 V8-21

Date: 2026-12-07 · Code under test: `5a0441d` · Dev instance (`--dev --no-splash --theme light|dark`)
· Windows 11 Home · .NET 8 · display **120 DPI (125 %)**.

The matrix is the evidence for V8-21: every in-app page and every feature window, in Light and
Dark, at the four responsive widths used by the shell. Captures are real `PrintWindow` images,
and the automation tree was dumped with UI Automation at 1280 and 360 DIP. The harness and
images live under git-ignored `artifacts/v8-21/`.

## Coverage

- **16 pages × 4 widths × 2 themes = 128 captures**:
  Home, Process, Protection, Troubleshoot, Storage, Apps, Deep uninstall, Startup, Files,
  App updates, Restore, Agents, Toolbox, Debloat, Settings, Feedback.
- **11 feature windows × 2 themes = 22 captures**:
  Health check, Deep cleanup, Health score, Growth watch, Process, Startup, Troubleshoot,
  Disk analysis, Files, Deep uninstall, App updates.
- **Total 150 captures**, all written at the 125 % physical scale: 450×800 (360 DIP),
  575×850 (460), 800×1000 (640) and 1600×1000 (1280).
- **86 UIA dumps** (16 pages × 2 widths × 2 themes, plus 22 windows), covering
  **27,781 elements**: 26,830 named, 4,725 keyboard-focusable, **441 focusable elements with
  no automation name**, and **0 visible named elements with empty bounds**.
- Contact sheets: `artifacts/v8-21/sheets/page-*.png` and `windows-light.png` /
  `windows-dark.png`. Raw images: `artifacts/v8-21/pages/` and `windows/`.

Windows Debloat was temporarily enabled so the Debloat page and its windows could be captured;
the dev settings were restored from `settings.json.v821-backup` afterwards. No production
cleanup, uninstall, update or debloat action was run.

## Visual pass

The 360 DIP pass exposed real layout defects; they were fixed in `5a0441d` and the affected
pages were recaptured after the fix:

| Surface | Defect at 360 DIP / 1280 | Fix |
|---|---|---|
| Storage | `Â·` and `â€º` mojibake in drive status and chevron buttons | Correct U+00B7 / U+203A glyphs |
| Deep uninstall | Header summary overlapped the title; 10 px name column made the 71-row list blank | Auto/star header columns; rows reflow to name above size + actions; wrapping action buttons |
| Agents | Sandbox card collapsed to only its 1/2 illustration | Two-row sandbox card; actions wrap below the copy |
| Storage, Apps, Toolbox, Debloat, Settings | Long subtitles clipped because a horizontal stack measured them unconstrained | Icon column + constrained text column; `TextWrapping="Wrap"` |
| Settings → General | Section titles ran under the toggle labels | Icon column + wrapping title |
| Toolbox | 3 tool columns at 360 DIP clipped cards | 2 columns below 520 px content width |
| Files | Sticky selection bar pushed “Move to Recycle Bin” past the right edge | Trimming summary and wrapping primary-button label |
| App updates, Deep uninstall | Long app names rendered under the version/size/actions | Character-ellipsis on the flexible column |
| Debloat | “Preset and restore point” clipped by the restore-point toggle | Wrapped title |

Light and Dark were checked for the same pages; no light-only or dark-only clipping remained.
The final contact sheet pass also checked the unchanged pages at all four widths. Long names that
are deliberately ellipsized at 360 (for example Startup entries and 1280-wide list columns) keep
their full value in the row tooltip where the row supplies one.

## Contrast

`tools/contrast-check.ps1` passed every documented pair in both themes:

- Light body text: **17.72:1** on Surface.1; Dark body text: **16.27:1**.
- Lowest text pair: **4.51:1** — `App.AccentLabel` on `App.AccentSoft` in Light.
- Lowest non-text pair: **4.29:1** — `App.AccentBar` on `App.Track` in Light (3:1 threshold).
- All six chart series pass their 3:1 target; success/critical fills pass against the track.

## Gates on the final tree

- Build: **0 warnings / 0 errors** (`dotnet build app/PCManager.sln -nodeReuse:false -m:1
  --no-restore -p:NoWarn=NU1900`).
- Tests: **780 passed, 0 failed**.
- XAML lint: **265 literals across 10 files**, none above the ratchet.
- Contrast: **OK in both themes**.
- IconGen: **113 icons, 213 geometries, up to date**.

## Open items (not claimed as passes)

- **DPI 100 % and 125 % are evidenced; 150 / 200 % are blocked.** The 100 % run used Windows
  DPI virtualization (`__COMPAT_LAYER=DPIUNAWARE`, `GetDpiForWindow=96`) and captured all 15 pages
  at 460 and 1280 DIP (`artifacts/v8-21b/dpi-100/`). The host is fixed at 120 DPI (125 %);
  changing global display scaling to 150 / 200 % is a system-wide owner action. `WM_DPICHANGED`
  was tried and did not change `GetDpiForWindow` (requested 144, actual 120), so it is not used as
  evidence. Exact owner action: set **Settings → System → Display → Scale** to **150 %**, then
  **200 %**, and run `artifacts/v8-21b/dpi-test.ps1 -Dpi 144` / `-Dpi 192`.
- **No screen-reader session and no keyboard-only traversal in this V8-21 pass.** The 441
  unnamed focusable elements recorded here were the input to V8-21b; that card now records
  **0 unnamed focusable** controls on Home, Settings and Deep cleanup and a guarded 100-step Tab
  run on each surface. A real Narrator speech session is still not claimed.
- **U8/U9 live checks:** reduced motion was toggled in Settings and a feature window opened with
  it on (`artifacts/v8-21b/motion/`); scroll retention and back-to-top were driven through UIA
  (`artifacts/v8-21b/scroll/scroll-smoke.csv`: 100 % → back-to-top → 0 %, 55 % retained after a
  page round-trip). Cleanup-row dissolve smoothness, toast timing and nested-wheel behaviour are
  still not visually proven; a still capture cannot show motion.
- **U11 dense-row and startup-filter captures** are present as page captures, but no interactive
  filter change or live process/startup mutation was performed.
- No real tray click, shell balloon capture or owner-started toolbar-only window was involved;
  those remain recorded in V8-19/V8-20.
- The 360 DIP screenshots are viewport captures; content below the fold (for example the Agents
  action row, Settings cards and Startup rows) is reachable by scrolling, not clipped inside its
  card.

## V8-21b accessibility and neutral localization (2026-12-08)

This pass replaced the 441 unnamed focusable controls with explicit or last-resort names and moved
all static XAML user-facing values into the neutral resource file. It did **not** run a Narrator
speech session, and the Urdu/RTL review was deliberately deferred by the owner for this pass.

### Localization and accessible names

| Item | Evidence | Result |
|---|---|---|
| Neutral resources | `app/src/PCManager/Properties/Strings.resx` | **1,046** entries; **1,038** are referenced by XAML. Urdu override file keeps **8** navigation entries and falls back to neutral for the rest. |
| XAML gate | `tools/lint-i18n.ps1` | **77** files, **1,038** keys resolve, **0** hard-coded user-facing literals. |
| Completeness tests | `LocalizationCompletenessTests` (3 cases) | Every referenced key exists and is non-empty, every `Ui_*` key is referenced, duplicate resource names fail, and every Urdu override has a neutral fallback. |
| Runtime switch | `AppLocalization` + `LocalizedText` indexer | Text/content/tooltip/title values are bindings to a singleton that raises `PropertyChanged` for the whole indexer; opening pages do not need a restart. |
| Accessible names | `{loc:Name Key}` + `AccessibilityNameBehavior` | Explicit names are strings; template/virtualized controls get a name from content, tooltip, tag or a final `Button`/`List`/`Content area` fallback. |
| Culture | `LocalizationTests` | Urdu selects RTL and `ur-PK`; English stays LTR; tests cover the culture-aware switch and do not claim translated Urdu copy. |

WPF rejects `DynamicResource`/`Binding` expressions for `AutomationProperties.Name` (string property)
and rejects resource expressions inside some `FrameworkTemplate` property writes. The final XAML uses
`{loc:Name}` for automation strings and `{Binding Path=[Ui_*], Source={x:Static loc:LocalizedText.Current}}`
for text/content/tooltip/title values; this is what removed the runtime `XamlParseException`
reproduced during the pass.

### Runtime evidence

| Surface | UIA snapshot | Keyboard-only run |
|---|---|---|
| Home | **152** elements, **38** keyboard-focusable, **0** unnamed focusable | 100 Tab presses, **0** left the FPM window, **25** distinct control names reached |
| Settings | **199** elements, **69** focusable, **0** unnamed | 100 Tab presses, **0** left the window, **46** distinct names reached |
| Deep cleanup | **275** elements, **80** focusable, **0** unnamed | 100 Tab presses, **0** left the window, **37** distinct names reached |

The harness (`tools/a11y-smoke.ps1`) now checks the foreground process before and after every Tab,
stops immediately if focus leaves the FPM window, and fails the run rather than recording foreign
UI. The earlier unguarded run escaped into another application; that result was discarded. Focus
reached Search, Help, pin, window controls, settings sections, cleanup modes, Scan/Cleanup/Advanced,
the cleanup categories and the cleanup action bar. Raw logs: `artifacts/v8-21b/a11y-*.txt` and
`artifacts/v8-21b/keyboard-*.csv`.

### High contrast

`--dev --high-contrast` selects `Styles/Themes/HighContrast.xaml` without changing the owner's
Windows setting: black surfaces, white text, yellow accent and cyan focus, chosen to exceed
4.5:1 text and 3:1 non-text. Real screen captures (the `PrintWindow` path mirrors RTL windows, so
screen capture is used here):

- `artifacts/v8-21b/high-contrast/pages/home-light-{460,1280}.png`
- `artifacts/v8-21b/high-contrast/pages/settings-light-{460,1280}.png`
- `artifacts/v8-21b/high-contrast/deep-cleanup-light.png`

All five were inspected. Cards, rails, borders, toggles, text and the cleanup selection bar remain
legible; no clipped label was seen at the captured sizes. This is a visual palette check, not a
Windows High Contrast theme-mode certification.

### Defects fixed during the pass

1. Settings' expander used `TemplateBinding` for `AutomationProperties.Name`; WPF throws at page
   prewarm. The header now has a localized string name.
2. Localized `AutomationProperties.Name` values first used `DynamicResource`, then a custom
   `Binding`, both rejected by the string property; the final `NameExtension` returns a string and
   refreshes registered names when the language changes.
3. Text values inside templates used `DynamicResource`, which WPF rejected when the template
   loaded; they now use one-way `LocalizedText` bindings.
4. Five virtualized cleanup lists and the Home health-factor list had no name; they now carry
   explicit localized names. The Home tip dismiss button and its list container were also named.

### Gates and limits

- Debug and Release build: **0 warnings / 0 errors**.
- Tests: **788 passed, 0 failed** (includes the three localization-completeness cases and the
  automation-name cases).
- `lint-xaml`: **265** spacing/colour literals across **10** files, unchanged (ratchet not moved).
- `lint-i18n`: **0** hard-coded user-facing literals; **1,038** keys resolve.
- `contrast-check`: **OK** for every documented pair in Light and Dark; IconGen **113 icons / 213
  geometries** up to date.
- **Not checked:** a real Narrator/NVDA speech session (only UIA names/help text and a guarded Tab
  run); DPI 150 / 200 % (owner display-scaling action); cleanup-row dissolve smoothness, toast
  timing and nested-wheel behaviour (still captures cannot prove motion). Urdu RTL pages, 100 %
  DPI, reduced motion and scroll retention/back-to-top are now evidenced in the addendum below.
  No production cleanup, uninstall or debloat action was performed; `--cleanup-smoke` scanned and
  showed its normal review list without confirming deletion.

## Reproduce

```powershell
# from the repo root; artifacts/ is git-ignored
powershell -NoProfile -ExecutionPolicy Bypass -File artifacts/v8-21/qa-matrix.ps1 `
  -Themes light,dark -Widths 360,460,640,1280
powershell -NoProfile -ExecutionPolicy Bypass -File artifacts/v8-21/contact-sheets.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File artifacts/v8-21/evidence-summary.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools/a11y-smoke.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools/lint-i18n.ps1
```

The harness starts the dev executable, records the page/window, writes PNG/CSV/UIA output and
closes only the instance it started with `--dev --exit`.

## V8-21b completion addendum (2026-12-09)

This pass finished the deferred Urdu/RTL review, the 100 % DPI run, the live reduced-motion run
and the live scroll checks. It did **not** claim a Narrator/NVDA speech session, 150 / 200 % DPI
or subjective visual taste; those are recorded as blocked below.

### Urdu / RTL

- All 15 visible pages were captured in Urdu at **460 and 1280 DIP**, Light theme, with the RTL
  `PrintWindow` mirror corrected: `artifacts/v8-21b/rtl-final3/pages/*-light-{460,1280}.png`.
  Debloat is feature-gated off and was skipped, not hidden as a pass.
- All 11 feature windows: `artifacts/v8-21b/rtl-windows-clean/windows/*-light.png`.
- Flyouts: command palette, help sheet and the nine-step tour at both widths, plus the raw
  (unflipped) floating toolbar: `artifacts/v8-21b/rtl-flyouts/`.
- Final Settings and Protection captures: `artifacts/v8-21b/rtl-final5/settings-light-{460,1280}.png`
  and `artifacts/v8-21b/rtl-final4/pages/protection-light-460.png`. Storage at 460/1280 is in
  `rtl-final3/pages/storage-light-{460,1280}.png`; its compact-width header fix is proven by
  `artifacts/v8-21b/dpi-100-fix/pages/storage-light-460.png`.

Defects found by the captures and fixed:

1. **Tour spotlight was mirrored twice.** The shell gives logical (mirrored) bounds; the overlay
   Canvas uses physical left. The spotlight and card were shifted into the nav rail at 460. The
   overlay now mirrors the rectangle once, and Left/Right arrows follow reading direction.
2. **Protection subtitle clipped at 460.** The header used a horizontal `StackPanel`, so the
   caption measured unbounded and ran under the page edge. It is now an icon/star Grid and wraps.
3. **Compact Storage header clipped.** The drive selector and title shared a row with no star
   column. The title now has its own star column and wraps at compact width.
4. **Duplicate “Start with Windows” label.** The toggle repeated the card title. The toggle now
   carries only an accessible name.
5. **Rail labels.** The rail is the plan’s **68 DIP** with **9.5 px** labels and a 66 DIP label
   width; “Protection” fits on one line and “Troubleshoot” wraps without losing characters.
6. **Storage Rescan and quarantine list had no accessible name.** Both now have localized names.

### DPI

- **100 %:** all 15 pages at 460 and 1280 DIP, `GetDpiForWindow=96`, via Windows DPI
  virtualization: `artifacts/v8-21b/dpi-100/` (30 captures). The compact Storage title fix was
  rechecked in `artifacts/v8-21b/dpi-100-fix/`.
- **125 %:** the existing full matrix and the RTL captures above.
- **150 / 200 %: BLOCKED.** The host is 120 DPI. `WM_DPICHANGED` was tried and left
  `GetDpiForWindow` at 120 (requested 144), so it is not evidence. Exact owner action: set
  **Settings → System → Display → Scale** to **150 %**, run
  `artifacts/v8-21b/dpi-test.ps1 -Dpi 144`, then set **200 %** and run `-Dpi 192`. A monitor or
  display-scaling change is a system-wide owner action; the agent must not change it silently.

### Reduced motion and scrolling

- **Reduced motion live:** `artifacts/v8-21b/motion-smoke.ps1` toggled the real **Reduce motion**
  setting On, opened the Health check window and returned Home; captures are in
  `artifacts/v8-21b/motion/` and the CSV records `reduce-motion,On`. The setting was restored to
  Off in `%LOCALAPPDATA%\FPM-dev\settings.json`. This proves the live setting path; a still cannot
  prove the absence of every animation frame.
- **Scroll:** `artifacts/v8-21b/scroll/scroll-smoke.csv` records Settings at **100 %**, the
  **Scroll back to top** button invoked to **0 %**, and **55 %** retained after a Settings →
  Storage → Settings round-trip. The probe also found and fixed two real defects: the first page
  never attached the back-to-top handler, and the page lookup picked a nested control viewer
  instead of the page viewer.
- **Still not visually proven:** cleanup-row dissolve smoothness, toast timing and nested-wheel
  behaviour. These need a human watching motion; they are not claimed.

### Accessibility and gates

- Guarded `tools/a11y-smoke.ps1`: Home **154 elements / 39 focusable / 0 unnamed**, Settings
  **200 / 70 / 0**, Deep cleanup **275 / 78 / 0**; keyboard stayed inside on all three. The smoke
  now selects Home explicitly instead of accepting the restored last page.
- The same run found a real **Tab escape** after the last Settings control. `MainWindow` now sets
  `KeyboardNavigation.TabNavigation="Cycle"`; the rerun stayed inside.
- Debug and Release build **0 warnings / 0 errors**; **788 tests passed**; XAML lint **265 / 10**;
  i18n **77 files / 1,038 keys / 0 literals**; contrast **OK both themes**; IconGen **113 / 213**.

### Blocked on a human (not verified)

1. **Narrator/NVDA speech session.** Exact action: turn on Narrator or NVDA, open Home, Settings
   and Deep cleanup, and confirm each control is announced with its name, role and state. UIA
   names and the guarded Tab run are not a speech session.
2. **DPI 150 / 200 %.** Exact action: change Windows display scale to 150 % and 200 % and run the
   two `dpi-test.ps1` commands above.
3. **Subjective visual taste.** Exact action: the owner reviews the RTL page/window/flyout
   captures and says whether the mirrored composition is acceptable. The captures prove no
   clipping or lost characters; they do not prove taste.

## V8-21c1 notification centre + undo toasts (2026-12-09)

### What changed

- `Core/Models/NotificationCenterModels.cs` defines `NotificationEntry` with kind, title, message,
  UTC time, read state, `KindLabel`, `TimeText` and a full `AutomationName`.
- `NotificationCenterService` keeps the newest **50** entries in `AppSettings.NotificationHistory`,
  with unread count, mark-all-read and clear. The list and read flags are saved through the
  existing settings store, so badges and rows survive a restart. `TrayNotificationService`
  records every notification that passes the existing type/quiet-hours policy, before it tries
  the tray balloon.
- `NotificationCenterViewModel` exposes the titled flyout, unread badge, empty state and commands.
  Opening the centre marks all entries read.
- `UndoToastViewModel` shows one message with **Undo** and close for **6 seconds**. Startup toggles
  call it from the existing `RecordUndo` path, so the toast uses the same undo command as the
  inline row action. A new action replaces the previous toast. Escape or a click outside the
  toast closes it without applying Undo.
- New neutral keys: **Mark all read**, **Clear notifications**, **No notifications yet**,
  **Close notifications**, **Notification history**.

### Runtime evidence

| Surface | Evidence | Result |
|---|---|---|
| Centre, real health check | `artifacts/v8-21c1/notification-smoke.ps1`, `notification-badge-light.png`, `notification-center-light.png`, `notification-smoke.csv` | A real read-only health check logged `Notification 'Health check results' shown.`; the bell showed an unread **1** badge before opening, then a **1-row** centre with the UIA name `Health check results: Health check complete. Check complete: Checked 7 of 7 stages.` |
| Undo toast, real Startup toggle | `artifacts/v8-21c1/undo-smoke.ps1`, `undo-toast-light.png` | OneDrive Off → On produced `OneDrive will start with Windows.` in the bottom toast with **Undo** and close. The temporary toggle was restored to **Off** (registry checked); the startup journal entry was marked undone. |
| Undo clicked live | `live-undo-persistence.ps1`, `toast-before-undo-light.png`, `toast-undone-light.png` | A real OneDrive Off → On toggle exposed the toast; the live **Undo** click set the UI and StartupApproved state back to off, and the latest journal record became `Undone=True`. |
| Auto-dismiss | Same probe, `toast-auto-dismissed-light.png` | The log records `Undo toast auto-dismissed ... (elapsed 6000 ms)`; the probe saw the toast disappear after **6,529 ms** from first detection, with OneDrive still On (Undo not applied). It was then restored through the inline Undo. |
| Escape | Same probe, `toast-escape-closed-light.png` | A real **Esc** key closed the toast; OneDrive stayed On, proving Undo was not applied. The inline Undo then restored it. |
| Outside click | Same probe, `toast-outside-closed-light.png` | A real mouse click on the title bar outside the toast closed it; OneDrive stayed On. The inline Undo then restored it. |
| Restart: unread | Same probe, `notification-unread-before-restart-light.png` | After a real health check, the unread badge showed **1**; after a full restart it was still visible. |
| Restart: read | Same probe, `notification-read-before-restart-light.png` | Opening the centre marked the row read; after a restart there was **no badge** and the row was still present (`rowCount=1`). |
| Restart: clear | Same probe, `notification-clear-after-restart-light.png` | **Clear notifications** emptied the flyout; after a restart it was still empty (`rowCount=0`) with no badge. |
| Unit coverage | `NotificationCenterTests`, `UndoToastTests` | **9** cases: newest-first/unread, mark-all-read, clear, read-on-open, persisted unread/read, persisted clear, 6-second lifetime, undo callback/close, and close-drops-callback (3 added in this proof). |

### Gates and limits

- Debug and Release build **0 warnings / 0 errors**; **797 tests passed**.
- XAML lint **263 literals / 10 files** (ratchet reduced, not raised); i18n **77 files / 1,043
  keys / 0 literals**; contrast **OK both themes**; IconGen **113 icons / 213 geometries**.
- Guarded a11y: Home **155 elements / 40 focusable / 0 unnamed**, Settings **201 / 71 / 0**,
  Deep cleanup **275 / 78 / 0**; keyboard stayed inside all three.
- Final machine state after the probes: OneDrive is **Off** (`StartupApproved` byte `03`), its
  original Run value is present, every OneDrive journal entry is marked `Undone=True`,
  notification history is empty, and no `FPM.exe` remains.
- **Not checked:** the notification **centre's** Escape/outside-click close was not exercised
  (the toast close was); the new flyout/toast were not reviewed in Urdu RTL; a screen reader was
  not run to hear a new-notification announcement. These stay open; the card does not claim them.
