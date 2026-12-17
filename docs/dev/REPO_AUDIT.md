# Repository audit — V8-00d (§19.3)

Run on **2026-11-30** against `main` at `9a998a5`, Windows development machine. This replaces the
card R1 audit of 2026-11-25 in content; the earlier numbers are kept only where they explain a
change. Commands are reproducible and were run locally; nothing was pushed.

## 1. Headline numbers

| Measure | Value |
|---|---|
| Tracked files | **511** |
| Tracked working-tree bytes | **6.2 MB** |
| Tracked files over 1 MB | **none** |
| Object store (`.git`) | **1.2 GB** — history, not the working tree (see finding F2) |
| Tracked file types | 369 `.cs`, 42 `.xaml`, 29 `.md`, 16 `.png`, 15 `.svg`, 9 `.ps1`, 7 `.csproj`, 5 `.json` |
| Path hygiene | no case-only duplicate paths, no spaces in tracked paths, no symlinks, all modes `100644`/`100755` |
| Shapes | solution + 6 projects, tests, tools, installer script, assets, docs |

The working tree is small and text-heavy; the object store is not (F2).

## 2. Forbidden material — current state

| Class | Check | Result |
|---|---|---|
| Microsoft PC Manager installer | `git log --all --name-only` | **present in history** (F2); ignored today and never in the working tree |
| Reference sources (`reference/`, `platform-tools/`) | `git log --all --name-only \| grep -E 'reference/\|platform-tools/'` | none, ever |
| REA output (`REA_REFERENCE_AUDIT.md`, `/rea/`) | `git ls-files`, history scan | none tracked; both now ignored by root-scoped rules |
| Agent/plan/prompt files (`ORDER.md`, `AGENT_STATE.md`, `docs/freebuff/`, `FPM_Master_Plan_v9.md`, `FPM_Master_Plan_v8.2.md`, `Prompts/*.md`, `New Prompts/**/*.md`, `BUILD_STATUS.md`, `PROJECT_SPEC.md`) | `git ls-files -ci --exclude-standard` | tracked since 2026-12-17 (D-085, D-087) for reinstall handoff; `REA_REFERENCE_AUDIT.md`, non-Markdown `New Prompts/` files, zips and local data stay ignored |
| Build output (`bin/`, `obj/`, `artifacts/`, `installer-output/`, `publish/`, `*.trx`, `coverage/`) | `git ls-files`, `git check-ignore` | none tracked; all ignored |
| Installer/release binaries (`*.exe`, `*.msi`, `*.msix`, `*.zip`, `*.nupkg`) | `git ls-files` | none tracked |
| Secrets/signing (`.env*`, `*.pfx`, `*.p12`, `*.snk`, `*.pem`, `*.key`, `secrets.json`) | `git ls-files`, `git grep` patterns, `git log -S` | none tracked, no private-key or token pattern found in the tree or history |
| Local runtime data (`settings.json`, `cleanup_log.txt`, `debloat_log.txt`, `android_actions.log`, `journal/`, `backups/`, `quarantine/`, `Data/`) | `git check-ignore` on each sample | all ignored now (F1) |
| OS junk | `git ls-files` | none tracked |

No `git rm --cached` was needed: nothing forbidden is tracked.

## 3. Findings

**F1 — missing ignore rules (fixed).** `.gitignore` did not cover `installer-output/`,
`artifacts/`, `Data/`, `/rea/`, `.gemini/`, `.omnirush/`, `.codebuff/`, `cleanup_log.txt`,
`debloat_log.txt`, `journal/`, `backups/`, `quarantine/`, `*.trx` or `coverage/`. Every sample path
now answers `git check-ignore` as ignored. The agent-file rules (`AGENT_STATE.md`,
`BUILD_STATUS.md`, `PROJECT_SPEC.md`) were matching at **any depth**, which made the tracked
`docs/readiness/BUILD_STATUS.md` both tracked and ignored — a real trap for future `git add`
decisions. They are now root-only (`/AGENT_STATE.md`, …), and
`git ls-files -ci --exclude-standard` returns nothing.

**F2 — the Microsoft installer is in history (owner decision required).**
`Microsoft PC Manager Installer.exe` (blob `b2b6cc9…`, commits `91c5f14` and `6d211f3`) is in the
history, which is why `.git` is 1.2 GB. It is ignored today and not in the working tree. Removing
it means rewriting history, which is destructive and needs the owner's explicit approval, so it was
**not** done. Tracked as AR-28 in `docs/readiness/ACCEPTANCE_RUNS.md`.

**F3 — gitleaks is not installed (blocked).** `tools/secret-scan.ps1` pins gitleaks 8.30.1 and
would download it; the project rule forbids running downloaded third-party binaries on this machine,
so the history scan was not run here. The tracked-tree fallback (`git grep` for private keys, GitHub
tokens, AWS keys, OpenAI-style keys, plus `git log -S` for private keys) found nothing. AR-27.

**F4 — `Directory.Build.props` does not exist (recorded).** §19.3 expects it tracked; the version
still lives in `AppInfo.Version = "3.23.3"`. V8-02 owns the FPM SemVer + props file; AR-29.

**F5 — release tooling absent (expected).** `installer.iss` at the repo root and
`build-installer.ps1` do not exist yet; the old per-folder installer script was the only one. V8-02 moved it; this
audit did not touch it. AR-30.

**F6 — fresh-clone build not executed.** The working tree is small enough that a clone check is
cheap, but `dotnet restore` needs the package cache/network, so it was not run here. AR-31 gives the
exact commands.

## 4. Fresh-clone risk review

Tracked assets needed to build or package are present: `app/PCManager.sln`, seven `.csproj`,
`tools/icons/*.json` (IconGen input), `docs/images/*.png` (README), `Assets/` icons, `installer/`
script and text, `LICENSE`, `THIRD_PARTY_NOTICES.md`, `AGENTS.md`, `.gitattributes` (CRLF for
Windows, LF for `.sh`, binaries untouched). Ignored paths that a *reader* might expect
(`reference/`, `REA_REFERENCE_AUDIT.md`, `Screenshots/`, zips/installers) stay deliberately
local-only (D-085, D-087); the plan/prompt Markdown (`docs/freebuff/`, `AGENT_STATE.md`,
`ORDER.md`, `Prompts/*.md`, `New Prompts/**/*.md`, `BUILD_STATUS.md`, `PROJECT_SPEC.md`),
`docs/readiness/` — including this file — are tracked.

## 5. Proof commands

```
git status --short                       # clean at commit time
git ls-files | wc -l                     # 511
git ls-files -z | xargs -0 ls -l | awk '$5>1048576'   # none
git ls-files -ci --exclude-standard      # none
git check-ignore -v installer-output/x artifacts/x Data/settings.json rea/x .gemini/x \
    cleanup_log.txt journal/x backups/x quarantine/x x.trx coverage/x   # every path ignored
git log --all --name-only --pretty=format: | grep -Ei 'reference/|platform-tools/|\.pfx$|\.exe$'
git grep -lE 'BEGIN (RSA|OPENSSH|EC|PGP) PRIVATE KEY|ghp_[A-Za-z0-9]{20,}|AKIA[0-9A-Z]{16}' -- .
```

## 6. Not done here

Nothing was pushed, tagged, released or rewritten. The installer script and every `FPM.exe` were left
untouched. The history rewrite (F2), gitleaks (F3), props file (F4), installer pipeline (F5) and
fresh-clone build (F6) are owner/machine items recorded in `docs/readiness/ACCEPTANCE_RUNS.md`.
