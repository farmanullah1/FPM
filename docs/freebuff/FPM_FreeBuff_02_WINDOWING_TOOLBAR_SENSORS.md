# 02 — WINDOWING, FLOATING TOOLBAR, SENSORS, TOOLBOX
Cards W1–W5, T1–T4. Builds on v7 §15 (toolbar) and §12 (helper).

## W1 — `FpmWindow` base chrome (main window, pop-ups, tool windows)
- One base class `FpmWindow` (custom `WindowChrome`, warm Mica/fallback, rounded corners, 40 px title bar). Options: `CanMinimize`, `CanMaximize`, `CanClose`, `Topmost`, `ShowInTaskbar`, `FollowDesktops`.
- Every FPM pop-up (scan progress, report viewer, confirmations that are windows, Memory Relief, speed test, OCR result, Android/Debloat apply dialogs, About, Sandbox) derives from it and shows **Minimize / Maximize / Close** (maximize disabled only for fixed-size dialogs, with tooltip).
- Windows 11 Snap Layouts preserved (`WM_NCHITTEST` → `HTMAXBUTTON`); caption buttons 46×36; double-click title toggles maximize; keyboard `Alt+Space` system menu works; Esc closes dismissible pop-ups.
- Modal confirmations that guard destructive actions stay modal; **minimizing** a long task window keeps the task running and shows progress in the taskbar (`TaskbarItemInfo` progress) and tray tooltip.
- Remember size/position per window type, per monitor/DPI; clamp to visible area on restore.
- Acceptance: all windows pass the "min/max/close works" manual test + automation names.

## W2 — Follow the user across virtual desktops ("stick to the screen")
Goal: the main window, pop-ups and the toolbar are reachable on whichever virtual desktop the user is on.
**Use documented API first:** COM `IVirtualDesktopManager` (`CLSID_VirtualDesktopManager`): `IsWindowOnCurrentVirtualDesktop`, `GetWindowDesktopId`, `MoveWindowToDesktop` (works only for windows **owned by FPM**).
Algorithm (`VirtualDesktopFollower`, only for windows with `FollowDesktops=true`):
1. Poll cheaply (500 ms, only while at least one such window is visible; stop when hidden/minimized/Low Resource Mode) and/or on `SystemEvents`/shell notifications.
2. If our window is **not** on the current desktop: obtain the current desktop ID from the foreground window (`GetWindowDesktopId` of `GetForegroundWindow()` when it isn't ours), fallback to the `CurrentVirtualDesktop` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops` (read-only), then `MoveWindowToDesktop(hwnd, id)`.
3. No flicker: move without activating (`SWP_NOACTIVATE`), keep z-order, keep the toolbar topmost.
Settings: **"Show FPM on all desktops"** (default On for toolbar, Off for main window; pop-ups follow their owner). Document the limitation honestly (no documented "pin to all desktops" API). Do **not** use undocumented `IVirtualDesktopPinnedApps` unless guarded by Windows-build checks, try/catch fallback and an off-by-default "experimental" switch.
Test on Windows 10 and 11, 3 desktops, multi-monitor.

## W3 — Toolbar survives closing the app
Behavior:
- **Closing the main window (×) never exits FPM** while the toolbar is enabled: the main window hides to tray; the toolbar stays on screen. (Setting "Close button minimizes to tray" defaults On.)
- Tray menu → **Exit**: if the toolbar is enabled show a small dialog: **"Exit FPM" / "Exit but keep toolbar" / "Cancel"** (remember choice option). "Exit but keep toolbar" starts `FPM.exe --toolbar-only` (hidden lightweight mode: no main window, no splash, no heavy services; only sampler + toolbar + tray) then ends the full process. The **toolbar-only** process keeps a tray icon with *Open FPM*, *Hide toolbar*, *Exit*.
- The toolbar disappears **only** when the user clicks its **×** (this also turns the setting Off) or chooses *Exit* in toolbar-only mode.
- Opening FPM again (shortcut/tray) while toolbar-only runs: the toolbar-only instance hands off over the named pipe (`FPM.Instance.<SID>`), starts the full UI, and exits toolbar-only mode so there is **one** instance and **one** toolbar (no duplicates; mutex rules from v7 §5).
- Persist toolbar visibility, position, dock side, tile layout. Start-with-Windows launches `--toolbar-only` if the toolbar was left on (setting "Restore toolbar at sign-in").
- Memory/CPU budget of toolbar-only mode recorded in `BUILD_STATUS.md`.

## W4 — Toolbar edge docking
- Drag anywhere on its handle. When released within 24 px of a screen edge (work-area aware, any monitor, DPI-aware) it **snaps and sticks** to that edge (left/right/top/bottom), with a 120 ms ease.
- Docked state: slim bar/tab (24–32 px) showing the key metric; **expands on hover/click** (150 ms) to the full tile drawer, auto-collapses 1.5 s after the pointer leaves (setting). Pin to keep expanded.
- Dragging away from the edge undocks. Respect the taskbar (use `SystemParameters.WorkArea` / monitor work area), multi-monitor edges (inner edges between monitors don't dock unless the user enables it), monitor hot-plug (re-dock to nearest edge or primary), resolution/DPI change, fullscreen apps (auto-hide under fullscreen via `SHQueryUserNotificationState`, restore after).
- Opacity slider, always-on-top toggle, reset position, hide.
- Persist per monitor+DPI. Never steals focus.

## W5 — Boost inside the toolbar
Clicking **Boost** in the toolbar runs the *same* `BoostAnimationHost` (01-U7) at compact scale, same state machine, same confirmation rule for temp files, and result chip. The result also updates Home. Works while the main window is hidden or in toolbar-only mode (the Boost service must be loadable in toolbar-only mode lazily).

## T1 — Sensor service + battery
`ISensorService` returns typed readings: `SensorReading { Id, Name, Value?, Unit, Source, Timestamp, Status = Ok|Unavailable|NeedsPermission|Error, Reason }`. **Never fabricate values**; `Unavailable` shows "Unavailable" + why.
**Battery** (no admin): `GetSystemPowerStatus` (percent, AC line, flags, `BatteryLifeTime` seconds — `0xFFFFFFFF` = unknown). If the OS time is unknown, estimate from discharge rate (battery IOCTL `IOCTL_BATTERY_QUERY_STATUS` rate / remaining capacity via SetupAPI battery device) and label it "estimated"; show "Calculating…" for the first samples. Charging → "time to full" if available. Also design vs full-charge capacity ("battery health %") from `root\WMI` `BatteryStaticData`/`BatteryFullChargedCapacity` when present. Desktop PCs (no battery) → tile hidden by default, "No battery detected" in Settings.
Cadence: 5 s when visible, 30 s otherwise; sampler is shared (one timer); paused when hidden/Low Resource Mode.

## T2 — Temperatures: CPU, GPU, laptop
Honest reality: Windows has no universal unprivileged temperature API.
Sources in priority order (each returns `Source`):
1. **LibreHardwareMonitorLib** (NuGet; **MPL-2.0** — check license compatibility and attribute) read **inside the elevated helper only**, behind an **opt-in** ("Enable hardware sensors — needs administrator"), read-only, no writes to hardware. At build time verify which driver it uses and that Defender/AV don't flag it; document in README. Provide CPU package temp, per-core max, GPU core temp (NVIDIA/AMD/Intel), motherboard/chassis/drive temps where exposed.
2. GPU without admin: NVIDIA `nvml.dll` (`nvmlDeviceGetTemperature`) if installed; AMD ADLX if present.
3. Windows thermal zones: performance counter `Thermal Zone Information\Temperature` (Kelvin) / WMI `root\WMI MSAcpi_ThermalZoneTemperature` (tenths of Kelvin) → label **"Laptop / system thermal zone"** (not "CPU") and say it is an ACPI zone reading.
4. Otherwise `Unavailable — hardware does not expose temperature to Windows` with a "Enable hardware sensors" button.
Thresholds (configurable): ok < 70 °C, warm 70–85, hot > 85 (text + icon + color). Show °C/°F setting. Helper command `ReadSensors` (typed, read-only, returns JSON); helper stays alive for the session after one UAC (optional: one-time scheduled task `\FPM\Helper` with highest privileges created only on explicit user consent). Sample 2–5 s only while a tile or the Memory/Health page shows temps.
Tests: parser tests for each source with recorded fixtures; failure-mode tests (no admin, no sensor, helper missing).

## T3 — Toolbox customization (add / remove tiles)
- In **AI Tools / Toolbox** add a **"Widgets & tools"** editor: list of available tiles with toggles + drag-to-reorder: `Laptop temperature, CPU temperature, GPU temperature, Battery %, Battery time remaining, RAM %, CPU %, Disk activity, Download speed, Upload speed, One-Click Cleanup, Boost, Quick Scan, Screenshot, Notepad, Calculator, Task Manager, Resource Monitor, Lock, …` (only implemented ones).
- Same configuration drives the **floating toolbar** (compact strip shows chosen metrics; drawer shows chosen tools) and optionally a **Home "Live status" card**. Persist in settings (`toolbox.layout.json`); Reset to default; Export/Import.
- Tiles show icon (`Icon3D`), live value with tabular numerals, threshold color + text, tooltip with source & last update. Unavailable tiles are disabled with reason (not silently removed). Adding a sensor tile triggers its sampling; removing stops it.
- Acceptance: add/remove changes the toolbar immediately without restart; layout survives restart and toolbar-only mode.

## T4 — Memory section icon + polish
Add `Icon3D.Memory` to the Memory page header, Home memory chip, nav-search results, tray menu, toolbar RAM tile; page gets the new spacing/animation (gauge count-up, process list stagger). No functional change to §13 rules (no RAM-cleaner tricks).
