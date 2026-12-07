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
- **No screen-reader session and no keyboard-only traversal.** The 441 unnamed focusable elements
  are mostly collection/scroll containers and icon buttons: 174 `List`, 168 `Button`, 86 `Pane`
  and 8 `Edit` elements. Named focusable controls and empty bounds were checked structurally, but
  this matrix does not replace the V8-21b accessibility pass.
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

## Reproduce

```powershell
# from the repo root; artifacts/v8-21 is git-ignored
powershell -NoProfile -ExecutionPolicy Bypass -File artifacts/v8-21/qa-matrix.ps1 `
  -Themes light,dark -Widths 360,460,640,1280
powershell -NoProfile -ExecutionPolicy Bypass -File artifacts/v8-21/contact-sheets.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File artifacts/v8-21/evidence-summary.ps1
```

The harness starts the dev executable, records the page/window, writes PNG/CSV/UIA output and
closes only the instance it started with `--dev --exit`.
