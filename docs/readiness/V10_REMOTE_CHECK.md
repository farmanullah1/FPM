# V10-01 — GitHub remote state check (read-only)

Checked: **2026-12-21 08:42 UTC** (snapshot; live state can change after later pushes). Nothing on GitHub was changed by this card.
How checked: public GitHub REST API with an unauthenticated read-only request (`https://api.github.com/repos/farmanullah1/FPM/...`), `git ls-remote origin`, and the workflow/job metadata returned by the API. The `gh` CLI is **not installed** on this PC. Response copies were saved in ignored `artifacts/v10-remote-check/` for local inspection.
Latest commit at check time: `main` = `19b274cd39c76de62a2cf00a1c479a81dfea0692` (V10-00 commit just pushed).

## Summary

| Area | Remote state |
|---|---|
| Repository | `farmanullah1/FPM`, **public**, not archived, GPL-3.0 (`license.spdx_id = GPL-3.0`), default branch `main`, created 2026-11-20, pushed 2026-12-21T08:41:33Z; 0 stars, 0 forks, 0 open issues/PRs |
| Description | Stale: `"High-performance Windows 10/11 system utility built in C# (.NET 8 & WPF MVVM). Features live memory boost, deep multi-tier disk cleanup, process & startup manager, Windows Defender/Update protection, and quick toolbox."` — still says .NET 8 and misses Audio Guard, Downloads, debloat, GPL/Rust |
| Homepage | `null` |
| Topics (18) | `cleanup-utility`, `csharp`, `developer-tools`, `disk-cleaner`, `dotnet`, `fluent-design`, `memory-cleaner`, `mvvm`, `pc-manager`, `performance-optimization`, `ram-cleaner`, `system-monitor`, `system-utility`, `task-manager`, `windows`, `windows10`, `windows11`, `wpf` — no `gpl-3`, `privacy`, `debloat`, `download-manager`, `native-messaging`, etc. |
| Features | issues enabled; wiki enabled; projects enabled; discussions disabled |
| Branches (10) | `main` `19b274c`; `net10` `7b767ba` (local/remote older merged pointer, **not** `net8` and not a rollback tag); 8 Dependabot NuGet branches (`Microsoft.Extensions.DependencyInjection`, `Microsoft.Extensions.DependencyInjection.Abstractions`, `System.Drawing.Common`, `System.Management`, `System.ServiceProcess.ServiceController`, `Microsoft.NET.Test.Sdk`; some duplicate path variants). No `rust-port` branch yet. Remote Dependabot action branches are gone even though local remote-tracking names may exist. |
| Tags | **None on remote** (`GET /tags` = `[]`, `git ls-remote --tags` empty). A local-only tag `readiness-baseline-ccdbff4` exists and was not pushed. **No `v1.0.0` and no `pre-net10` tag.** |
| Releases | **None** (`GET /releases` = `[]`). No draft or published release; `Release` workflow is active but has no runs in the fetched history. |
| Pull requests | **0 open** (`GET /pulls?state=open` = `[]`). 23 historical `refs/pull/*/head` refs exist on the remote. |
| Workflows | `CI` (`ci.yml`, active), `CodeQL` (`codeql.yml`, active), `Release` (`release.yml`, active), `Dependabot Updates` (active) |
| CI runs (all history fetched: 386 runs) | `CI` on `main`: **182 runs — 78 failure, 71 cancelled, 32 success, 1 in progress** at snapshot. Last successful `CI` on `main`: **2026-12-08T07:06:56Z**, commit `b527511c66` (`50761403738` was CodeQL, not CI). `CodeQL` on `main`: 119 runs — 84 success, 34 cancelled, 1 in progress. |
| Latest `CI` status | Commit `19b274c` (V10-00): run `50762418336` **in progress** at 08:42 UTC. Previous runs: `7090aa8` cancelled, `678e510` cancelled, `2c834cd` cancelled (new pushes cancel older runs through workflow concurrency), `94b7be8` **failure** at 08:07 UTC. |
| Latest failed `CI` reason | Run `50757042232` at `94b7be8` `2026-12-21T08:07:09Z`: jobs `Rust (fmt, clippy, test)`, `Build and test`, and `UI gates (tokens, contrast, icons)` **success**; job **`Secret scan (full history)` failed at step 3 `Scan every commit with gitleaks`**. Exact leak report is not visible without authenticated job logs; `gitleaks` is not installed locally (V10-02). |
| Dependabot update jobs | 2026-12-18: `nuget in /app` success, `github_actions in /.` success, **`cargo in /rust` failure** (the cargo update run metadata; reason not visible unauthenticated). 8 NuGet Dependabot branches and some earlier CI runs remain on the remote. |
| Branch protection / settings | **Unknown** — `GET /branches/main/protection` and `GET /vulnerability-alerts` returned **HTTP 401 Unauthorized** without a token. |

## Evidence details

- Repo metadata: `full_name=farmanullah1/FPM`, `private=false`, `visibility=public`, `default_branch=main`, `description` as quoted above, `homepage=null`, `topics` list above, `has_issues=true`, `has_discussions=false`, `has_wiki=true`, `has_projects=true`, `open_issues_count=0`, `forks_count=0`, `stargazers_count=0`, `pushed_at=2026-12-21T08:41:33Z`.
- `git ls-remote --heads origin`: 10 heads (main, net10, eight `dependabot/nuget/...`); `git ls-remote --tags origin`: 0; `git ls-remote origin 'refs/pull/*/head'`: 23 refs.
- Workflow runs: API `total_count=386`; all 4 pages fetched (100 + 100 + 100 + 86) for the counts above. `CodeQL` latest completed runs mostly `success`; `CI` latest completed `success` is 2026-12-08.
- Failed-run job detail: `CI` run `50757042232` jobs: `Rust (fmt, clippy, test)` success, `Build and test` success, `UI gates (tokens, contrast, icons)` success, `Secret scan (full history)` failure (step 3 `Scan every commit with gitleaks`). The step is defined by `.github/workflows/ci.yml` lines 107–119 and runs `tools/secret-scan.ps1` with full history.
- The 3 most recent CI runs were cancelled, not failed: each new push to `main` (our documentation commits this session) started a new run that cancelled the previous in-progress run. The V10-00 push `19b274c` had an in-progress run at snapshot time, not a result.
- `refs/pull/*/head` count is 23 even though 0 PRs are open now; these historical pull refs still exist.

## What this means / owner actions (no agent change made)

1. **CI is not green on `main` since 2026-12-08.** The latest non-cancelled failure is the **gitleaks full-history secret scan**; the other three CI jobs passed. Fixing or allow-listing the finding needs the gitleaks report/log and the owner's decision; V10-02 installs `gitleaks` and `cargo-deny`/`cargo-audit` and records a clean scan. Do not weaken the secret gate silently.
2. **Description and topics are stale** (see V10 §14.1): update description (remove “.NET 8”, mention Audio Guard/Downloads/opt-in debloat/Rust port/no telemetry) and add topics; current topics lack `gpl-3`, `privacy`, `debloat`, `download-manager`, `native-messaging`, `rust`.
3. **No tags or releases exist.** `v1.0.0` is not tagged and no release assets exist; the release workflow has not run. V10-03 must prove the installer before a release; V9-01b history rewrite remains owner-gated.
4. **Stale Dependabot branches** remain (8 NuGet heads, plus one failed cargo update run). The owner can delete or let Dependabot close them; no agent branch deletion.
5. **Branch protection, Dependabot alerts, secret-scanning settings and other GitHub settings are unknown** because unauthenticated API returned 401. The owner can paste them or run an authenticated read-only check later.
6. **No `rust-port` branch exists yet** (V10-R0-08 creates it after the §15.1 preconditions, including V9-01b status and a clean diff).

## What was not checked

- Authenticated GitHub settings: branch protection, required status checks, Dependabot/secret scanning alerts, Actions permissions, environments, webhooks, deploy keys, repository rulesets.
- The content of the gitleaks finding/log and the Dependabot cargo failure log (authenticated log endpoints; `gh` absent; `gitleaks` not installed locally).
- Forks/network and GitHub code-search results (no fork count >0 in repo metadata; search not attempted).
- Release workflow run history beyond the 386 fetched runs (none found) and draft releases (API unauthenticated returned none visible).
- Any remote change after the 08:42 UTC snapshot (including the final result of the in-progress `19b274c` runs).

_Read-only check; nothing was pushed, tagged, released or edited on GitHub by this card._
