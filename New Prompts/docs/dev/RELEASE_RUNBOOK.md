# Release runbook (card V9-95 verifies this against the real repo)

`[AGENT]` = local commands. `[OWNER]` = push, merge, tag, settings. The agent never pushes. Branch name: `net10` (Q-BF).
Source: plan §51.

## 0. Preconditions
1. `[OWNER]` V9-00a and V9-01b are finished: the rewrite touched **all refs including `net10`**; `docs/readiness/HISTORY_REWRITE.md` shows the blob gone.
2. `[AGENT]` `git status` clean; `git branch --show-current` → `net10`.

## 1. Verify `[AGENT]` (record numbers in PROGRESS_LOG; if anything fails, fix and re-run **all**)
```
dotnet build app/PCManager.sln -nodeReuse:false -m:1 --no-restore
cd app && dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false && cd ..
powershell -NoProfile -File tools/lint-xaml.ps1 -Strict
powershell -NoProfile -File tools/contrast-check.ps1
py -3 tools/repo-audit.py && py -3 tools/ignore-check.py
cd rust && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test && cargo deny check && cd ..
powershell -NoProfile -ExecutionPolicy Bypass -File .\build-installer.ps1 -Portable
```
(`python` instead of `py -3` if that is what the PC has.)

## 2. Commit `[AGENT]`
One conventional commit per card, signed off (`git commit -s`), with the session's attribution lines. Check: `git log --oneline origin/main..net10`.

## 3. Line endings `[AGENT]`
Only if `.gitattributes` changed: `git add --renormalize .` in its own commit `chore: renormalize line endings`.

## 4. Safety tag `[OWNER]`
`git fetch origin && git tag pre-net10 origin/main && git push origin pre-net10`

## 5. Bring `main` in `[OWNER or AGENT locally]`
`git fetch origin && git merge origin/main` (merge, not rebase). Resolve conflicts, then repeat step 1 completely.

## 6. Push the branch `[OWNER]`
`git push -u origin net10` (no force).

## 7. Pull request `[OWNER]`
`gh pr create --base main --head net10 --title "Move FPM to .NET 10; Rust download engine; v1.0.0 baseline" --body-file docs/readiness/PR_BODY.md`
Check: CI green; `git diff --stat origin/main...net10` shows no `reference/`, `rea/`, installers, secrets; the body lists what was **not** verified.

## 8. Merge `[OWNER]`
GitHub: **Create a merge commit** (no squash). CLI: `gh pr merge --merge`. Never force-push `main`.

## 9. After the merge `[OWNER]`
`git switch main && git pull`; repeat step 1 from `main`; then
`git tag -a v1.0.0 -m "FPM 1.0.0" && git push origin v1.0.0`.
The release workflow builds a **draft** release; verify checksums; publish. Delete the branch only after the tag: `git push origin --delete net10`.

## 10. Rollback
`git revert -m 1 <merge-commit>` on `main` (new commit), or return to tag `pre-net10`. Release problems: unpublish the draft; never delete a published tag without telling users.

## Before every later release
Re-run V9-75, V9-77, V9-79; owner matrix §10 + §54.2; `repo-audit` and `ignore-check` clean; README SmartScreen text matches reality (matrix row 23).
