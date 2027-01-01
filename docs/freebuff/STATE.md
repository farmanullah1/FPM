# FPM v11 state

Branch: `rust-ui` (from `rust-port`, local commits only, no push)
Current batch: B1 Shell (B0 Setup done, commit 20404ce on `rust-ui`)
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

## B0 light gate

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p fpm-ui -p fpm-settings -p fpm-features -p fpm-app-shell --all-targets --locked -- -D warnings`: 0 warnings / 0 errors.
- `cargo test -p fpm-ui -p fpm-settings -p fpm-features -p fpm-app-shell --locked`: PASS (fpm-app-shell 54/54).
- `python tools/xaml-theme-to-tokens.py --repo . --check`: 0 colour value(s) differ.
- `python tools/tests/test_tools.py`: 3/3 OK.
- `node --check ui/core.js` and `ui/icons3d.js`: pass.
- `python tools/ignore-check.py`: 0 problems; `repo-audit.py`: 0 errors / 306 warnings.
- `registry-check.py`: could not run (`jsonschema` is not installed).
- Not checked: the new UI was not opened or viewed in Tauri or a browser.

## Next

B1 Shell: kit, 7-item rail, top bar, per-page modules, Settings layout.

## Blockers

- None for coding. Remaining batches B1-B7 follow the v11 plan.
