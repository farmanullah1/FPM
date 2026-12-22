# Skill: fpm-feature-registry — every feature can be turned off and on

- **One source of truth:** `data/features/registry.json` (validated by `registry.schema.json`). Each feature: `id`, `title`, `plain_description`, `group`, `default_on`, `requires`, `core` (cannot be disabled), `risk`, `needs_admin`, `needs_network`.
- **A disabled feature has zero surface:** no navigation item, search/palette entry, tray/toolbar entry, setting page, scheduled job, background thread, network call or CLI command (the CLI answers "This feature is turned off"). A test walks every surface and fails if a disabled feature leaks.
- **Core list** (cannot be disabled): Settings, Features page, About, Language, Safety/Undo log, the first-run chooser itself.
- **Dependencies:** disabling A also disables features that `requires` A, after a plain confirmation that lists them. Enabling B offers to enable its requirements.
- **First run:** the chooser lists all features with a one-line plain description and a switch, grouped (Clean, Speed, Protect, Tools, Advanced). "Recommended" preselects safe features; debloat, Downloads, Documents and AI stay off until chosen. The result is stored in `settings.json`; the owner can change it any time in Settings → Features.
- **Re-enable:** instant, no restart; data of a disabled feature is **kept** (never deleted by disabling).
- **Disable ≠ uninstall:** optional "Remove its data" is a separate typed action with a preview.
- Evidence: registry schema test, surface-leak test per feature, dependency tests, first-run UIA audit.
