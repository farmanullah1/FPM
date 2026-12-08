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

- **DPI 100 / 150 / 200 % was not run.** The host is fixed at 120 DPI (125 %); changing global
  display scaling is a system-wide owner action. Only the 125 % matrix above is evidenced.
- **No screen-reader session and no keyboard-only traversal in this V8-21 pass.** The 441
  unnamed focusable elements recorded here were the input to V8-21b; that card now records
  **0 unnamed focusable** controls on Home, Settings and Deep cleanup and a guarded 100-step Tab
  run on each surface. A real Narrator speech session is still not claimed.
- **U8/U9 motion and scrolling evidence is still open.** Static pages/windows were captured; live
  reduced-motion transitions, cleanup-row dissolve, toast timing, nested-wheel behaviour, scroll
  retention and the back-to-top control were not re-run in this card.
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
  run), Urdu RTL mirroring/clipping (deferred), DPI values other than the host's 125 %, and live
  V8-21 motion/scroll evidence. No production cleanup, uninstall or debloat action was performed;
  `--cleanup-smoke` scanned and showed its normal review list without confirming deletion.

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
