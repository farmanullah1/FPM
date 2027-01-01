# FPM v11 state

Branch: `rust-ui` (from `rust-port`, local commits only, no push)
Current batch: B0 Setup
Plan: `FPM_Master_Plan_v11.md` (same text as `New Prompts/FPM_Master_Plan_v11.md`)

## B0 Setup

- [x] Branch `rust-ui` created from `rust-port`.
- [x] `STATE.md` created.
- [x] Applied `drop-in/`: new `data/design/tokens.json`; `kit.css`, `icons3d.js`, and `icons/` copied to the shell UI; linked in `index.html`.
- [x] Updated token defaults and tests for `#F59E0B` / `#FACC15` in `fpm-ui`, `fpm-settings` and shell JS.
- [x] Added `rail`, `accent_soft`, `accent_text`, `link`, `track` tokens to Rust token parsing/defaults and `core.js`.
- [x] Added `available` to feature registry schema, Rust model, state normalization and shell feature output; hidden unbuilt features from chooser, search and Settings.
- [x] Copied v11 tools: `xaml-theme-to-tokens.py`, `xaml-icons-to-svg.py`, `ui-parity.py` and `tools/tests/test_tools.py`. `python tools/xaml-theme-to-tokens.py --repo . --check` reports **0 colour value(s) differ**.
- [ ] Owner run: open the app and check the new look (not run here; UI not viewed).

## Next

B1 Shell: kit, 7-item rail, top bar, per-page modules, Settings layout.

## Blockers

- None for coding. Remaining batches B1-B7 follow the v11 plan.
