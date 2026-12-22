# Skill: fpm-theme-studio — personalisation without breaking readability

- **Tokens, not colours:** the UI reads only theme tokens (`data/design/theme.schema.json`): accent, surface, text, border, danger/warn/ok, radius, spacing, density, font scale, motion, icon pack, window defaults.
- **Defaults:** solar-gold/amber accent, dark and light, system follow, high-contrast mode.
- **Contrast gate:** every accent/surface pair is checked at save time (WCAG AA 4.5:1 for text, 3:1 for large text and icons); a failing pair shows "Hard to read" and cannot be saved as default.
- **Options:** accent presets and a custom picker; density (compact/comfortable/roomy); font scale 80-150 %; default window size/position and "remember last"; icon packs (3D, flat, outline); corner radius; animations (full / reduced / off, honours the OS setting); home layout (show/hide/reorder cards).
- **User SVG icons:** sanitise on import — no `<script>`, `<foreignObject>`, event attributes, external references, `data:` URLs with script, or CSS `@import`; limit 64 KB and 256 nodes; render in a sandboxed rasteriser. Unsafe file → "This icon can't be used" with the reason.
- **`.fpmtheme` files:** JSON, schema-validated, no code, import shows a preview before applying, export includes no personal data.
- **Live apply:** no restart; "Reset to default" always visible.
- **Responsive:** layouts work from 360 px wide to 4K and at 150-200 % OS scaling.
- Evidence: schema tests, contrast tests, SVG sanitiser fuzz target, screenshots Light/Dark × 360/640/1280.
