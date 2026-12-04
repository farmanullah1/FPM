# Virtual desktop acceptance run (V8-13d)

This run proves the desktop-follow behaviour of the real FPM app. Unit tests and COM activation
are not evidence for this run.

## Environment

- Windows 11 with two physical monitors.
- Create exactly three virtual desktops before starting FPM.
- Keep Task View open in a separate desktop during setup so the desktop switch itself is visible.
- Use a dev instance for captures: `FPM.exe --dev --no-splash`.
- Owner verifies the settings UI before each phase.

Do not close an owner-started toolbar-only process. If one is running, reuse it and record it in
the acceptance ledger as still open.

## Settings matrix

Open Settings → Virtual desktops.

| Phase | Main window follows me | Toolbar follows me |
|---|---|---|
| A | Off | Off |
| B | On | On |
| C | On | Off |
| D | Off | On |

"Off" means the window stays on the desktop where it was opened or moved manually.
"On" means FPM moves only its own main, toolbar or feature window to the desktop containing the
foreground FPM window every 500 ms. It does not claim or implement pinning to every desktop.

## Required surfaces

Run these controls on every phase:

1. Main window.
2. Floating toolbar.
3. Health check feature window.
4. Deep cleanup feature window.
5. Process pop-out or Startup pop-out.

## Procedure

For each phase:

1. Set both toggles exactly as the matrix says and close Settings.
2. Put FPM on Desktop 1.
3. Open the toolbar and one feature window.
4. Switch to Desktop 2 by using only Win+Tab or Win+Ctrl+Left/Right.
5. Wait at least two seconds, not just until the animation ends.
6. Switch to Desktop 3.
7. Wait at least two seconds.
8. Move between Monitor 1 and Monitor 2 on the same desktop; no desktop switch should be claimed.
9. Repeat the desktop switches on Monitor 2.
10. Close the feature window, reopen it on Desktop 2, and switch to Desktop 3.

## Pass checks

Record PASS only if the observed result matches both the setting and the window type:

- Phase A: main window, toolbar and feature windows stay where opened.
- Phase B: main window, toolbar and feature windows follow the active FPM desktop.
- Phase C: main window and feature windows follow; the toolbar stays on its original desktop.
- Phase D: toolbar follows; the main window and feature windows stay on their original desktop.
- A feature window never steals focus or activation when it follows.
- Minimized or hidden main/toolbar windows do not move.
- Feature windows do not pin to or appear on a desktop without the setting being enabled.
- The 500 ms follow loop does not cause flicker or repeated moves.
- Geometry is restored per monitor/DPI after a move or close/reopen.
- Escape and the close/minimize/maximize controls still work on both monitors.

## Failure fields

Append one row to `docs/readiness/ACCEPTANCE_RUNS.md` for each failure:

| Field | Value |
|---|---|
| Phase | A/B/C/D |
| Desktop | 1/2/3 |
| Monitor | 1/2 |
| Surface | Main/Toolbar/Health/DeepCleanup/Process/Startup |
| Expected | exact pass-check result |
| Observed | exact visible result |
| Log evidence | app log line or none |
| Fix card | existing card or new card ID |

No failure is converted to PASS without repeating the affected procedure.

## Evidence to collect

- Screenshot or screen recording of Desktop 1 and Desktop 2 for one main-window and one feature-window
  follow pass.
- Screenshot of a docked toolbar and one feature window on Monitor 1 and Monitor 2.
- Settings JSON showing `ToolbarFollowDesktops` and `MainWindowFollowDesktops` at the tested values.
- Relevant `%LOCALAPPDATA%\FPM\logs\app-YYYYMMDD.log` lines.
- Exact Windows 11 build and display scaling for both monitors.
- The dev or normal process PIDs and whether an owner-started toolbar-only process stayed open.

Do not place screenshots or settings snapshots containing personal paths or device data in Git.
