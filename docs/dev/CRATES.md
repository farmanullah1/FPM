# Planned crates (from plan §5.1; confirm in V10-R0-01)
| Crate | Job | Network | unsafe |
|---|---|---|---|
| fpm-win | THE ONLY crate allowed unsafe (Win32, COM, registry, pipes, DWM). Audited. | no | yes (only here) |
| fpm-core | models, errors, paths, redaction, AuthorInfo (added in V10-R1-01) | no | no |
| fpm-rules | rule engine, strict rule-file loader, overrides, starter rules, golden replay (added in V10-R1-02) | no | no |
| fpm-settings | versioned settings + migrations, unknown-field preservation, alpha isolation (V10-R1-03); appearance fields: accent, density, font scale, window defaults and last bounds (V10-R1-09) | no | no |
| fpm-i18n | locale catalogs, English fallback, placeholders, RTL flag, key-parity report (V10-R1-04); draft side files with `review: "draft"`, review state, coverage report, plural forms, shell string map and wave-1 Hindi/Sindhi catalogs (V10-R1-10) | no | no |
| fpm-features | feature registry loader/validator (embeds `data/features/registry.json`), legacy C# settings bridge, presets, dependency rules, surface leak detector (§22; added in V10-R1-08) | no | no |
| fpm-golden | shared golden-vector test helpers (L36) | no | no |
| fpm-alpha | alpha side-by-side identity and one-way v1 data import (V10-R0-09; added in R0) | no | no |
| fpm-diag | local redacted crash reports, panic hook, heartbeat watchdog (added in V10-R1-05) | no | no |
| fpm-cleanup | SafetyGuard hard deny tables (`data/cleanup/safety.json`), lexical Windows path hardening and reparse-point veto (V10-R2-01); rule catalog (`data/cleanup/rules.json` + schema), read-only scanner with `fpm-win` recycle-bin/process probes, review profiles/modes/groups/health/text and elevated targets (V10-R2-02); approved plan typestate, approval parser, executor with safety re-check, logging, dry run and drive report (V10-R2-03); quarantine, append-only history, Undo Center state/timeline, restore-point models and quarantine-aware executor (V10-R2-04); Deep cleanup window step/text logic (V10-R2-05) | no | no |
| fpm-cleaner-ai | scoring/orphan engine (rules + weights, no network) | no | no |
| fpm-system | Process page logic (list split, search/sort, footprint, row/page texts, protected-process refusal, CPU sampler, close/end flow) with `fpm-win` process wrappers (V10-R3-01); Startup page logic (filters, baseline, source/row texts, folder and approved-state rules) with read-only `fpm-win` registry helpers, plus Boot time analyzer and card texts with a fixed-argument `wevtutil` reader (V10-R3-02); Memory Care logic (snapshot/pressure texts, rows, selection, relief plan/report), Boost logic (phase/visual/consent/coordinator) and safe temp cleaner with `fpm-win` memory wrappers (V10-R3-03); Storage map/treemap state, Growth watch models/forecasts/service, drive health texts and fallback reader, Files classifiers/ordering/scans (SHA-256 duplicates) with `fpm-win` fixed-drive/disk-space wrappers (V10-R3-04); health check/score logic (stage order, outcome words, ring layout, report/cards/verdict/Markdown, deterministic score factors, stage detail texts) with shell readers for PC/space/apps/usage/startup/quarantine/history (V10-R3-05); later protection, restore; Apps hub, Deep uninstall, App updates, Appx parsing, app leftovers backup, app usage tracker and typed uninstall/winget arg builders (V10-R3-10); Settings section catalog, Home tips, Feedback composer, Privacy & data report (V10-R3-11); Toolbox catalog/shortcut/layout, text cleaner and units, color values, notification history and Capture & Act helpers (V10-R3-12) | no | no |
| fpm-sensors | battery and temperature pure logic, texts, views and golden replay (V10-R3-09) with `fpm-win` power wrapper and fixed-script WMI / `nvidia-smi` shell probes (typed Unavailable reasons) | no | no |
| fpm-audio | Audio Guard pure core: models, ownership journal, versioned list, connection debouncer, guardian name matcher, controller with lifecycle/mute/cap/restore/meeting-guard/coexistence/crash recovery (V10-R4-01), plus Bluetooth battery reader, quiet hours, power/session snapshot, fact source and rule coordinator with golden replay (V10-R4-02); Windows trait adapters over `fpm-win` WASAPI/COM and power/battery wrappers | no | no |
| fpm-debloat-win | typed registry/app actions, journal, undo | no | no |
| fpm-adb | ADB protocol client, package engine, snapshot/restore | no | no |
| fpm-organizer | file organizing, favorites, modes, timeline | no | no |
| fpm-tools | Toolbox tools (hash, convert, text, image, OCR bridge) | no | no |
| fpm-update | FPM + engine update client/verifier (§9) | yes | no |
| fpm-ui | theme tokens (loaded from `data/design/tokens.json`), contrast gate, motion kit (V10-R1-06); accent presets + accent contrast gate, `.fpmtheme` schema loader/validator, density/window rules (V10-R1-09) | no | no |
| fpm-nav | page keys (C# parity), rail items, palette catalog/filter, history, help topics, shortcut routes (V10-R1-07) | no | no |
| fpm-app-shell | Tauri 2.13.1 app shell: window, title bar, tokens, motion, navigation rail, palette, help, shortcuts, registry-backed feature visibility, first-run chooser, Settings → Features with dependency confirmation (V10-R1-06, -07, -08); Appearance page: accent gate, density, font scale, theme mode, window defaults and remember-last bounds (V10-R1-09); Storage cleanup page: scan, approval command, review sheet and dry run (V10-R2-02, -03); Disk analysis card (Map, Treemap, Growth, Drive health tabs; `disk*.rs`, `disk.js`, `growth.js`) and Files card (Downloads, Large files, Duplicates; `files.rs`, `files.js`) (V10-R3-04); Home health score and health check cards with synchronous run, export and Storage cleanup handoff (`health*.rs`, `health.js`) (V10-R3-05) | no | no |
| fpm-app | the main binary (shell, pages, tray, toolbar) | no | no |
| fpm-helper | elevated typed-command helper (bin) | no | no |
| fpm-dochost | isolated document renderer/editor process (bin) | no | no |
| fpm-nmhost | native messaging host (bin; exists) | no | no |
| fpm-dl | download sidecar (bin; = existing sidecar) | yes | no |

Existing FPM crates: ipc, framing, pipe, store, motw, atomic. Vendored: engine, labserver (may use network; see UPSTREAM.md).
