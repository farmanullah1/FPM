# Skill: fpm-rust-ui-toolkit — choosing and using the Rust UI layer

**Decision:** by spike (plan §6), not memory. Record versions, licences and doc URLs with the date. The owner decides (Q-V10-01).
**Scorecard (weights):** UIA exposure so `tools/audit-*-uia.ps1` still works [5] · Urdu shaping + RTL [4] · custom title bar with Snap Layouts **and** flyout mode, DWM corners, per-monitor DPI [4] · 60 fps on a 40 Hz display, 10,000-row scroll with no frame > 33 ms [4] · animation kit + reduced motion [3] · text editing/IME for Documents [3] · token pipeline Light/Dark/high-contrast + SVG icons [3] · reuse of MDM's UI code [3] · size/build time [1].
**Architecture rules (any toolkit):**
- State → `view(state)`; messages → `update(state, msg)`. No logic in views. Views take only data from the crate APIs.
- **Tokens:** `data/design/tokens.json` (colors Light/Dark, spacing, radii, type, motion) → generated Rust constants; **no literal color/spacing in view code** (lint like `lint-xaml`). Contrast pairs checked by a Rust `contrast-check`.
- **Motion kit:** durations fast 120 / base 200 / slow 320 ms; standard/decelerate/accelerate curves; spring for toggles; ≤ 3 concurrent animations; honours reduced motion and the Windows animation setting; hover = 1–2 px lift + soft shadow; focus ring ≥ 3:1.
- **Scroll:** wheel + keyboard + touch inertia, thin overlay scrollbar, sticky headers, scroll memory, virtualised lists.
- **Window chrome:** custom title bar; maximize button mode switch (flyout → `HTCLIENT`; native Snap Layouts → `HTMAXBUTTON` + `WM_NCLBUTTONUP`); DWM rounded corners; per-monitor DPI; min/max/close automation names; remembered geometry per monitor.
- **Accessibility:** every interactive control has an accessible name and role (AccessKit or toolkit equivalent); tab order logical; focus trap in dialogs; Esc closes; no color-only meaning; high contrast works.
- **Localization:** all strings via `fpm-i18n`; RTL mirrors layout; Urdu font fallback tested; no literal strings (lint).
- **Icons:** SVG sources in `tools/icons/*.svg` rendered with a Rust SVG stack; `IconGen --check` equivalent in CI.
- **Breakpoints:** 360 / 460 (default 460×680) / 640 / 1280; compact bottom bar < 440; 64 px rail.
- **Audit:** each page runs the UIA audits (Light/Dark × 4 widths, reduced motion, keyboard) before its card closes.
**Never:** copy Microsoft art/icons/text; hard-code colors; block the UI thread; ship a page without automation names.
