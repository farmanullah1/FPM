## What this PR does
<!-- one paragraph: merge rust-port into main - C# v1.0.0 fixes and the Rust port WIP -->

## Cards included
<!-- list card IDs (e.g. V9-xx, V10-xx), one line each, with the commit hash -->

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
- [ ] `git diff --stat origin/main...rust-port` shows no `reference/`, `rea/`, `installer-output/`, `Screenshots/`, `.exe` or `.zip`
- [ ] No Microsoft material (provenance table updated)
- [ ] No new network use outside `docs/legal/NETWORK_ALLOWLIST.md`
- [ ] Debloat still off by default
- [ ] Merge method: **merge commit** (no squash, no force-push)
