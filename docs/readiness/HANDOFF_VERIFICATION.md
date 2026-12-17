# Handoff verification (2026-12-17, V9-97 / D-087)

Windows reinstall handoff check for `github.com/farmanullah1/FPM` (`main`).

## 1. New Prompts Markdown instructions

- All **82** Markdown files under `New Prompts/` are tracked in git.
- All **52** files under `docs/freebuff/` are tracked in git.
- `ORDER.md`, `AGENT_STATE.md`, `BUILD_STATUS.md`, `PROJECT_SPEC.md`, `FPM_Master_Plan_v9.md`, `FPM_Master_Plan_v8.2.md`, `Prompts/*.md` and `New Prompts/**/*.md` are tracked for resume after reinstall.
- Support-package files are present in their repo locations: `AGENTS.md`, `CONTRIBUTING.md`, `SECURITY.md`, `PRIVACY.md`, `CODE_OF_CONDUCT.md`, `THIRD_PARTY_NOTICES.md`, `.github/**`, `.gitleaks.toml`, `docs/GITHUB_SETTINGS.md`, `docs/dev/**`, `docs/legal/**`, `docs/readiness/**`, `rust/**`, `tools/repo-audit.py`, `tools/repo-audit.allow.json`, `tools/ignore-check.py`, `tools/tests/test_audit_tools.py`, `app/src/Core/AuthorInfo.cs`, and both author-logo files.
- Newer repo updates were kept where they improve the package copy: issue forms, PR template filename, `docs/GITHUB_SETTINGS.md` release dry-run section, and root docs after V9 work.
- Working tree has **0** untracked non-ignored files.
- Ignored Markdown files are intentional: `REA_REFERENCE_AUDIT.md`, `reference/**`, build output copies, `capture/`, `farmanullah-readme/`, and `investigation.cany/`.

## 2. Ignore and attribute files

- `.gitignore` header now states the tracked handoff set and the files that stay local. Added `*.7z`. Kept ignored: `reference/`, `Screenshots/`, `REA_REFERENCE_AUDIT.md`, `artifacts/`, `installer-output/`, installers and zips, prompt non-Markdown support files, `New Prompts/` zips, `.cloud-attachments/`, `.freebuff/`, logs, build output, the Microsoft installer blob, and personal local data.
- `.gitattributes` now labels the v9 rules as final; line-ending and binary rules match the package proposal.
- `python tools/ignore-check.py`: **0 problems**.
- `python tools/repo-audit.py`: **0 errors** (1292 files, 263 wording-review warnings).

## 3. Build and gates (fresh run)

| Check | Result |
|---|---|
| `dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore` | **0 warnings, 0 errors** |
| `dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false` | **1123 / 1123 passed** |
| `tools/lint-xaml.ps1 -Strict` | **0 literal spacing/colour values** |
| `tools/contrast-check.ps1` | **OK** — every documented pair meets its ratio in both themes |
| `tools/lint-i18n.ps1` | **OK** — 82 XAML files, 1177 keys resolve, 0 hard-coded literals |
| `dotnet run --project tools/IconGen -- --check` | **113 icons, 213 geometries, up to date** |
| `python tools/repo-audit.py` | **0 errors** |
| `python tools/ignore-check.py` | **0 problems** |
| `python -m unittest tools/tests/test_audit_tools.py` | **OK (4 / 4)** |

## 4. Live UI checks (fresh run)

| Check | Result |
|---|---|
| `tools/smoke.ps1` | **3 / 3 cycles passed** (Light 360, Dark 640, Light 1280) |
| `tools/a11y-smoke.ps1` | **Passed** — 0 unnamed focusable on sampled surfaces |
| `tools/audit-features-uia.ps1` (`artifacts/v9-90-uia-audit.csv`) | **32 / 32 rows PASS** — 16 pages × Light/Dark × 4/4 widths, 0 unnamed focusable |
| `tools/audit-reduced-motion-uia.ps1` (`artifacts/v9-97-reduced-motion-uia.csv`) | **32 / 32 rows PASS** — all pages, Light/Dark, 0 unnamed, responsive |
| `tools/audit-dialogs-uia.ps1` (`artifacts/v9-97-dialogs-uia.csv`) | **92 / 92 rows** — 0 unnamed, 0 out-of-bounds, responsive |
| `tools/audit-popups-uia.ps1` (`artifacts/v9-97-popups-uia.csv`) | **18 / 18 rows** — 0 unnamed, in bounds, Esc closes, empty state passes |

The feature and reduced-motion audits now wait 800 ms after selecting a page so the page transition has finished before counting controls. Before that change, a transient unnamed element appeared on Settings/Feedback during the switch.

## 5. Not checked

- Owner-only hardware, debloat, root/device, signing, tag, release, GitHub settings and history-rewrite steps.
- Real destructive actions, real Windows updates, app uninstall/update execution, real network downloads, and live elevation flows.
- Remaining V9-97 workflow/error cells tracked in `docs/readiness/FEATURE_AUDIT.md`.
- Rust gates (`cargo fmt`, `clippy`, `test`, `deny`, `audit`) and a fresh installer build were not re-run in this pass.
- The UI was verified by UIA and smoke checks, not by a new human visual review of screenshots or animations.

## 6. GitHub handoff

- Commit includes `.gitignore`, `.gitattributes`, the two audit timing fixes, this record, `CHANGELOG.md`, `docs/readiness/PROGRESS_LOG.md` and `AGENT_STATE.md`.
- Push target: `origin/main` (`github.com/farmanullah1/FPM`).
