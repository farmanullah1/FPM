# FPM v9 support package — where each file goes

Unzip at the **repo root** of `farmanullah1/FPM` (it mirrors the repo layout). Nothing here is applied automatically.

| In this package | Goes to | Git |
|---|---|---|
| `FPM_Master_Plan_v9.md` | repo root | **ignored** (agent file) |
| `ORDER.md` — **the agent's project memory (v4)**; read first, re-read every ~30 tool calls | repo root | **ignored** (agent file) |
| `docs/freebuff/v9/**` (START_HERE, slice files 01–10, `OPEN_QUESTIONS.md`, 31 card files incl. V9-17a, template) | same path | **ignored** (agent files) |
| `docs/readiness/skills/` — **4 new skill files (v9.5):** `fpm-agent-operating-rules`, `fpm-coding-standards-dotnet`, `fpm-coding-standards-rust`, `fpm-scripts-and-registry-safety` | `docs/readiness/skills/` | tracked |
| `docs/freebuff/v9/FPM_V9_09_ARCHITECTURE_STANDARDS_GIT.md` and cards V9-86a…V9-95 | same path | **ignored** |
| `AGENTS.md` | repo root (replaces the old one) | tracked |
| `.gitignore`, `.gitattributes` | repo root — run `python tools/ignore-check.py` first | tracked |
| `tools/repo-audit.py`, `tools/repo-audit.allow.json`, `tools/ignore-check.py`, `tools/tests/test_audit_tools.py` | `tools/` | tracked (on Windows use `py -3` if `python` is not found) |
| `docs/branding/author-logo.png`, `app/PCManager/Assets/Brand/author-logo.png` (the owner's logo, listed in the allow-list and ASSET_PROVENANCE) | same paths | tracked |
| `SECURITY.md`, `PRIVACY.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `THIRD_PARTY_NOTICES.md` | repo root | tracked |
| `.github/**` (issue forms, PR template, dependabot, CODEOWNERS) | `.github/` | tracked |
| `.gitleaks.toml` | repo root | tracked |
| `docs/legal/**`, `docs/dev/**` (adds `RELEASE_RUNBOOK`, `NATIVE_HOST`, `BUILD_RUST` templates), `docs/GITHUB_SETTINGS.md` | `docs/` | tracked |
| `docs/readiness/**` (templates incl. `FEATURE_AUDIT.md`, `PR_BODY.md`, skill files, state snippets) | `docs/readiness/` | tracked |
| `rust/UPSTREAM.md`, `rust/rust-toolchain.toml`, `rust/deny.toml` | `rust/` (create the folder in V9-49b) | tracked |
| `app/PCManager.Core/AuthorInfo.cs` | Core project — check the namespace matches | tracked |
| `app/PCManager/Assets/rules/*.json` | rules folder (starter rules need their fact names checked in V9-04) | tracked |
| `README.draft.md` | becomes `README.md` in card V9-27 after real screenshots exist | tracked |
| `PROFILE_README_FPM_ENTRY.md` | your **profile** repo, not FPM | n/a |

## Tested here vs not tested
- **Tested (Python 3.13):** `repo-audit.py`, `ignore-check.py` (4 unit tests pass, including "outside a git repo is an error, not a pass"; the case-insensitive ignore trap reproduced on real git), YAML files parse, rules schema validates the starter rules and rejects a bad rule.
- **Not tested (no .NET, PowerShell, Rust or Windows here):** `AuthorInfo.cs` (compile), `deny.toml` (run `cargo deny check`), Inno/installer, anything touching Windows. The agent must run those gates.
- **Not supplied on purpose:** GitHub workflow files (action SHAs must be looked up, not guessed), `global.json` (needs the real SDK version), later-wave card files (written when reached).

## Package version
v3 (2026-12-14 16:11): adds owner decisions §53 (branch net10; Brave/Opera/Vivaldi extension targets; read budget 6 files; runbook allowed). v2 (2026-12-14): adds the v9.5 addendum (§44–§52) to the plan, slice file 09, 9 new card files, 4 new skill files, and updated START_HERE/AGENTS.md. Everything else is unchanged from v1.

v4 (2026-12-15): adds §54 final canonical order to the plan, slice 10, `ORDER.md`, `OPEN_QUESTIONS.md`, card V9-17a, runbook/PR-body/native-host/Rust-build/feature-audit files, the logo and its allow-list, `.gitignore` entries, and fixes both audit tools to fail (exit 2) when run outside a git repo. Self-check: the package was copied into a fresh git repo and `repo-audit` (0 errors, 6 wording warnings to review) and `ignore-check` (0 problems) passed.
