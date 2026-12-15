## What this PR does
<!-- one paragraph: Move FPM to .NET 10; Rust download engine; v1.0.0 baseline -->

## Cards included
<!-- list V9-xx IDs, one line each, with the commit hash -->

## Evidence (copy the numbers from PROGRESS_LOG)
| Gate | Result |
|---|---|
| dotnet build | 0 warnings / 0 errors |
| dotnet test | __ passed / __ total |
| lint-xaml -Strict | |
| contrast-check | |
| repo-audit / ignore-check | |
| cargo fmt / clippy / test / deny / audit | |
| installer built (+ portable, SBOM, checksums) | |

## NOT verified (required section — do not delete)
<!-- e.g. hardware matrix rows not yet run by the owner, browsers not tested, installer not scanned -->

## Safety checklist
- [ ] `git diff --stat origin/main...net10` shows no `reference/`, `rea/`, installers, secrets
- [ ] No Microsoft material (provenance table updated)
- [ ] No new network use outside `docs/legal/NETWORK_ALLOWLIST.md`
- [ ] Debloat still off by default
- [ ] Merge method: **merge commit** (no squash, no force-push)
