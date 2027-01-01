# FPM v11 state

Branch: `rust-ui` (from `rust-port`, local commits only, no push)
<<<<<<< HEAD
Current batch: B1 Shell (code done; visual check pending; B0 Setup done on `rust-ui`)
=======
Current batch: B0 Setup
>>>>>>> 20404ce11b2254c3c12b4b578bcbf8b93344169f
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

<<<<<<< HEAD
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

=======
>>>>>>> 20404ce11b2254c3c12b4b578bcbf8b93344169f
## B1 Shell (in progress)

- [x] 7-item grouped rail with two-line items and section sub-nav; all old pages stay reachable.
- [x] Top bar: logo file, back/forward, Search pill (Ctrl+K palette), notifications, window buttons.
- [ ] Kit used everywhere: cards/toggles are in `kit.css`; page markup still lives in `index.html`.
- [x] Settings layout: section jump nav built from the 11 Rust section groups, shown above filtered cards.
- [x] Per-page modules started: `ui/pages/feedback.js` and `ui/pages/organizer.js` build their card DOM with textContent only; markup removed from `index.html`.
- [x] Moved all remaining cards (35 cards) from `index.html` to `ui/pages/card-*.js` with the `FpmPages` textContent builder; `index.html` is now 233 lines.
- [ ] Verify every old page opens and the shell looks right in a browser or Tauri.
- [x] B2 Home slice: bento layout matches `home-light.png` (tips, PC boost with sensors, quick tiles, One-Click Cleanup, Quick capture); checked HEAD preview at 1100x720 light and dark with a mock Tauri bridge.
- [x] B2 Memory/Process polish: full-width non-Home cards, Memory tab hides Process header, row checkboxes stay square, pressure pill.
- [ ] B2 Health check window cancel/result parity; real Tauri visual check.
- Not checked: the grouped rail, sub-nav and search pill were not viewed in a browser or Tauri.

## Next

Finish B1: move page markup to per-page modules and finish Settings layout.

## Blockers

- None for coding. Remaining batches B1-B7 follow the v11 plan.
