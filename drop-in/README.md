# Applying the look drop-in (batch B0)
1. `data/design/tokens.json` replaces the repo file. Update the tests and constants that expect `#F5A300`.
2. Copy `ui-kit/kit.css`, `ui-kit/icons3d.js` and `ui-kit/icons/` into `rust/crates/app-shell/ui/`.
3. In `index.html` add `<link rel="stylesheet" href="kit.css">` last in `<head>`, and `<script src="icons3d.js"></script>` after `icons.js`.
Tested only in headless Chromium with a mock backend, not inside the built Tauri app.
Icons do not swap when the theme changes until the rail is redrawn.
