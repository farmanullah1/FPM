# v1.0.0 release runbook (owner steps)

Card V10-05, written 2026-12-22 from the real repo (`rust-port` @ `927491e` + V10-05 commit).
Sources: `FPM_Master_Plan_v10.md` §14.3, §15, §21, §28; v9 §51; cards V9-01b, V9-26, V10-03, V10-05.
Every command is run by **you (the owner)**. The agent never pushes `main`, tags, releases, changes GitHub settings, force-pushes, rewrites history or deletes branches/tags.

`gh` is **not installed** on the dev PC and `git filter-repo` is not either (0.1 installs it); web-UI steps are given for every `gh` command. On the dev PC: git, python 3.15 + pip, .NET SDK 10, Rust (pinned 1.100.0; use `$env:RUSTUP_TOOLCHAIN='stable'` if it cannot download), Inno Setup 6.7.3, gitleaks, actionlint.

## Owner decisions applied here (2026-12-22)

1. **Tag `v1.0.0` on `main` after merging `rust-port` into `main` now**, one PR + merge commit. This deviates from plan §15.4 (parity gate), so the Rust port WIP lands on `main` early. Keep `rust-port`: port cards still push there and later PRs merge it again. Do not delete it.
2. **`release.yml` now always creates a draft release for a `v*.*.*` tag push** (V10-05). You verify the draft and click **Publish release**; the tag push publishes nothing. A manual **Run workflow** honours `draft` (`true` = draft, `false` = publish an existing tag directly).

## Order (do not reorder)

| # | Step | Why |
|---|---|---|
| 0 | History rewrite (V9-01b) | Changes every hash; before tags, protection, releases |
| 1 | Dry run with scratch tag `v0.0.1` | Proves the workflow; draft only |
| 2 | GitHub settings | Description, topics, security, branch protection |
| 3 | Merge `rust-port` -> `main` (PR, merge commit) | Puts the verified v1.0.0 tree on `main` |
| 4 | Clean-machine install/upgrade/uninstall (V10-03) | Proves the installer before tagging |
| 5 | Tag `v1.0.0`, verify draft, publish | The release |
| 6 | Rollback and later releases | v1.0.x, alpha, engine bundles |

## Current state (updated 2026-12-22 after the v1.0.0 publication)

- **Already done (outside the original order):** repo description (221 chars) + 20 topics applied; release
  `v1.0.0` (FPM 1.0.0) published 2026-12-22T09:49:49Z with `FPM-Setup-1.0.0.exe`,
  `FPM-portable-1.0.0.zip`, `SHA256SUMS.txt`, `sbom.cdx.json` (hashes verified against the local V10-03
  build). No build-provenance attestation is attached (assets uploaded manually). Tag `v1.0.0` is a
  lightweight tag on old `main` `6369b51` (still has the UAD files and old `installer.iss`), **not** on
  `rust-port` `bc7c8cf` that built the assets. The tag push started Release workflow run 51026557427 on
  `6369b51` (check its result before doing anything else).
- **Do not reorder the remaining steps:** history rewrite V9-01b is still pending and now must include
  tag `v1.0.0` and the published release; the owner must decide how to reconcile the tag/main mismatch
  (never delete or move a published tag without an explicit owner decision; a fix can ship as `v1.0.1`
  after merging `rust-port` into `main`). The clean-machine V10-03 test is still pending.
- Remote heads: `main` `6369b51`, `net10` `7b767ba`, `rust-port` (latest), 8 `dependabot/nuget/*`.
  Remote tags: `v1.0.0` → `6369b51`. Releases: `FPM 1.0.0` (published). `main` is older than `rust-port`;
  the C# v1.0.0 fixes (V10-LIC-01, V10-03, V10-04, V10-05) are on `rust-port` only. `net10` is an older
  merged branch.
- History still has blob `b2b6cc9757aa2b786b35a4f1207663ee9b614077`
  (`Microsoft PC Manager Installer.exe`), the two UAD files, and 494 old build-output files under
  `publish/` (~1.0 GB in 2 commits, incl. two old portable zips). Local `.git` is ~1.2 GB.
- `installer-output/` has the local V10-03 build of 1.0.0; your clean-machine test is pending.
- The dev PC clone has local-only refs not on GitHub: `main` at `d97d714` (2 commits ahead of
  `origin/main`), `wip/v10-r0-07`, tag `readiness-baseline-ccdbff4`. After the rewrite use a fresh
  clone; never push those old refs.

## 0. History rewrite (V9-01b) - owner only

Goal: remove the Microsoft installer blob and the GPL-3.0-only UAD files from **every commit** (the V10-LIC-01 delete did not purge history), plus the old `publish/` output.

### 0.1 Install git-filter-repo
```powershell
python -m pip install --user git-filter-repo
$env:PATH += ";$env:APPDATA\Python\Python315\Scripts"
git filter-repo --version
```
If git still says "not a git command", open a new terminal or add `%APPDATA%\Python\Python315\Scripts` to your user PATH.

### 0.2 Backup mirror outside the repo (keep it)
```powershell
cd $env:USERPROFILE
git clone --mirror https://github.com/farmanullah1/FPM.git fpm-backup-2026-12-22.git
git --git-dir="$env:USERPROFILE\fpm-backup-2026-12-22.git" show-ref
```
Keep it until the rewrite is verified on GitHub and Support has purged the cache.

### 0.3 Fresh clone with local branches for every branch to rewrite
```powershell
cd $env:USERPROFILE
git clone https://github.com/farmanullah1/FPM.git fpm-rewrite
cd fpm-rewrite
git switch -c rust-port origin/rust-port
git switch -c net10 origin/net10
git switch main
git branch
```
Expect `main`, `net10`, `rust-port`; do not create local `dependabot/*` branches (deleted in 0.7).

### 0.4 Filter
```powershell
git filter-repo --invert-paths `
  --path "Microsoft PC Manager Installer.exe" `
  --path "app/src/Core/Assets/android/uad_lists.json" `
  --path "app/src/Core/Assets/android/UAD_NOTICE.txt" `
  --path "publish"
```
First 3 are required (installer blob, owner-approved V9-01b; UAD files GPL-3.0-only, plan §28 C1). `publish` removes the 494 old build-output files (~1.0 GB, 2 commits; no source; nothing under `publish/` is tracked today) - remove that line to keep it. filter-repo removes `origin` by design.

### 0.5 Verify locally (before any network step)
```powershell
git remote add origin https://github.com/farmanullah1/FPM.git
git rev-list --objects --all | Select-String -Pattern 'b2b6cc9|uad_lists\.json|UAD_NOTICE\.txt| publish/'
git log --all --oneline -- "Microsoft PC Manager Installer.exe" "app/src/Core/Assets/android/uad_lists.json" "app/src/Core/Assets/android/UAD_NOTICE.txt" publish
git fsck --full
git count-objects -vH
git branch -vv
git rev-list --count main; git rev-list --count rust-port; git rev-list --count net10
git --git-dir="$env:USERPROFILE\fpm-backup-2026-12-22.git" rev-list --count main
git --git-dir="$env:USERPROFILE\fpm-backup-2026-12-22.git" rev-list --count rust-port
```
Expect: the two search commands print **nothing**; fsck reports no errors; the 3 branches exist. Counts are lower than the backup (commits whose only changes were removed files become empty and are dropped); record them. Then build and test before pushing:
```powershell
dotnet build app/PCManager.sln -nodeReuse:false -m:1
cd app; dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false; cd ..
cd rust; cargo fmt --check; cargo test --locked --workspace; cd ..
python tools/repo-audit.py
python tools/ignore-check.py
```
All must pass (0 warnings/0 errors, all tests, repo-audit 0 errors, ignore-check 0 problems). First Rust build is slow (`rust/target` was deleted by V10-R0-10).

### 0.6 Fill the report and commit it on `rust-port`
Fill every row of `docs/readiness/HISTORY_REWRITE.md`: date, backup path, old/new HEADs, exact paths, command, blob gone (no), fsck, count-objects before/after, build+tests, tags/branches preserved, commits dropped and why, other blobs found (`publish/` removed or kept). Then:
```powershell
git switch rust-port
git add docs/readiness/HISTORY_REWRITE.md
git commit -s -m "docs: record history rewrite results (V9-01b)"
```

### 0.7 Delete stale Dependabot branches, then force-push with lease
The 8 remote `dependabot/nuget/*` branches still point at old history and would keep the blob reachable. Delete them on GitHub (Branches page), or:
```powershell
git ls-remote --heads origin "refs/heads/dependabot/*" | ForEach-Object { $b = ($_ -split "`t")[1] -replace '^refs/heads/',''; git push origin --delete $b }
git ls-remote --heads origin
```
Dependabot recreates them from the rewritten history. Then:
```powershell
git fetch origin
git push --force-with-lease --all
git push --force-with-lease --tags
```
`--all` pushes only local `main`, `rust-port`, `net10`; `--force-with-lease` refuses if someone pushed meanwhile - never use plain `--force`. `--tags` pushes nothing here (fresh clone, no remote tags); never push the old `readiness-baseline-ccdbff4` or old-clone refs. The fetch re-downloads old objects into this clone only; this clone is discarded in 0.8.

### 0.8 Purge on GitHub and verify from a brand-new clone
1. Ask GitHub Support to purge cached/unreachable objects and pull-request refs: https://support.github.com/contact - "History rewrite of `farmanullah1/FPM` on 2026-12-22: purge cached objects and pull-request refs; old blob `b2b6cc9757aa2b786b35a4f1207663ee9b614077`; old refs `main`, `rust-port`, `net10`, `dependabot/*` force-replaced/deleted."
2. Delete and recreate any Release that references an old tag (none today).
3. Re-clone everywhere the repo is checked out, including the dev PC working copy (old `.git` holds old objects). Tell the agent the new clone path; do not push from old clones.
4. Verify from a brand-new clone:
```powershell
cd $env:USERPROFILE
git clone https://github.com/farmanullah1/FPM.git fpm-verify
cd fpm-verify
git rev-list --objects --all | Select-String -Pattern 'b2b6cc9|uad_lists\.json|UAD_NOTICE\.txt| publish/'
git ls-remote --heads --tags origin
```
Expect no search output; heads `main`, `rust-port`, `net10` (+ recreated Dependabot heads); no tags. **Stop and tell the agent if anything still shows the blob or old paths. Do not tag until clean.**

## 1. Release dry run (scratch `0.0.1`) - owner only

Proves the workflow without publishing. Do **not** use `0.0.0-test`: `build-installer.ps1` needs a numeric `x.y.z` version and the workflow needs the tag to equal `v` + Version. `0.0.1` / `v0.0.1` is numeric and below `v1.0.0`. In the fresh rewritten clone:
```powershell
cd $env:USERPROFILE\fpm-verify
git switch -c rust-port origin/rust-port
git switch -c release-dry-run
```
1. Edit `app/Directory.Build.props` (scratch branch only): `<Version>1.0.0</Version>` -> `<Version>0.0.1</Version>`; `1.0.0.0` -> `0.0.1.0` (both lines).
2. Edit `CHANGELOG.md`: insert above `## [Unreleased]`:
```markdown
## [0.0.1] - 2026-12-22

### Dry run
- Scratch build to prove the release workflow; not a real release.
```
3. Commit, push branch, tag, push tag:
```powershell
git add app/Directory.Build.props CHANGELOG.md
git commit -s -m "chore(release): scratch 0.0.1 for release dry run"
git push -u origin release-dry-run
git tag -a v0.0.1 -m "FPM 0.0.1 dry run"
git push origin v0.0.1
```
4. Watch https://github.com/farmanullah1/FPM/actions -> **Release** on `v0.0.1` -> green (10-20 min, first Rust compile). The tag push creates the draft; do not also run workflow_dispatch. On failure, read the failing step and send it to the agent; to re-run without a tag push: Actions -> Release -> Run workflow, tag `v0.0.1`, draft `true`.
5. https://github.com/farmanullah1/FPM/releases must show a **draft** "FPM 0.0.1" (not public) with `FPM-Setup-0.0.1.exe`, `FPM-portable-0.0.1.zip`, `SHA256SUMS.txt`, `sbom.cdx.json`.
6. Download the 4 assets to `%USERPROFILE%\Downloads\fpm-dry-run` and verify:
```powershell
cd $env:USERPROFILE\Downloads\fpm-dry-run
Get-FileHash .\FPM-Setup-0.0.1.exe, .\FPM-portable-0.0.1.zip, .\sbom.cdx.json -Algorithm SHA256 | Format-Table Hash, Path
Get-Content .\SHA256SUMS.txt
```
Each hash equals the lowercase hash in `SHA256SUMS.txt` (Git Bash/WSL: `sha256sum -c SHA256SUMS.txt`). Attestation: `gh attestation verify .\FPM-Setup-0.0.1.exe --repo farmanullah1/FPM` and the zip -> "Verification succeeded"; without `gh` see https://github.com/farmanullah1/FPM/attestations.
7. Delete the draft, tag and branch:
   - Web: Releases -> draft FPM 0.0.1 -> Delete; Tags -> `v0.0.1` -> Delete; Branches -> `release-dry-run` -> Delete.
   - Or with `gh`:
```powershell
gh release delete v0.0.1 --yes
git push origin --delete v0.0.1
git push origin --delete release-dry-run
git tag -d v0.0.1
git branch -D release-dry-run
git switch rust-port
```
Confirm: no FPM 0.0.1 release; `git ls-remote --tags origin` empty; `git status` clean; `app/Directory.Build.props` on `rust-port` still `1.0.0`. Record the run URL, asset names and hashes for PROGRESS_LOG (V9-26 / V10-05).

## 2. GitHub settings - owner only

1. **Description and topics:** follow `docs/GITHUB_SETTINGS.md` (221-character description + 20 topics). Use repo page -> About -> gear, or the `gh repo edit ...` command copied from that file.
2. **Settings -> Code security:** secret scanning **on**; push protection **on**; Dependabot alerts **on**; Dependabot security updates **on**; private vulnerability reporting **on**.
3. **Settings -> Actions -> General:** Workflow permissions -> **Read and write permissions** (needed so the Release job can create the release and the attestation); allow only actions you trust; require approval for first-time contributors. Do not enable "Allow GitHub Actions to create and approve pull requests".
4. **Settings -> General:** upload `docs/images/social-preview.png` as the social preview; Discussions optional.
5. **Settings -> Branches** (or Rulesets) -> protect `main` **after** step 0: require a pull request before merging; require status checks to pass (`Build and test`, `Rust (fmt, clippy, test)`, `Repo gates (audit, ignore, i18n, tool tests)`, `Secret scan (full history)`, `UI gates (tokens, contrast, icons)`, `Golden vectors (C# oracle + Rust)`); do not allow force-pushes; do not allow deletions. Allow administrators to bypass only if you need to merge your own PRs.
6. **Releases:** nothing to pre-set; tag pushes now create drafts.

## 3. Merge `rust-port` -> `main` - owner only

### 3.1 Preconditions
Step 0 verified from a fresh clone; step 2 done; CI green on the latest `rust-port` commit (Actions: **CI** and **CI (rust-port)**); clean clone on `rust-port`, in sync with `origin`.

### 3.2 Prepare the `1.0.0` changelog on `rust-port` (before the PR)
The release workflow extracts the first `## [1.0.0]` section of `CHANGELOG.md`. In `CHANGELOG.md`:
1. Insert a new empty `## [Unreleased]` heading (plus a blank line) at the top, above the existing `## [Unreleased]` line.
2. Change the existing `## [Unreleased]` line to `## [1.0.0] - 2026-12-22`.
3. Change the older `## [1.0.0] - 2026-12-10` line to `## [1.0.0-preview] - 2026-12-10` (never tagged or published; this leaves exactly one `## [1.0.0]` heading).
```powershell
git switch rust-port
git pull --ff-only
# edit CHANGELOG.md as above
git add CHANGELOG.md
git commit -s -m "docs(changelog): prepare the 1.0.0 section for release"
git push origin rust-port
python -c "import pathlib; print([l for l in pathlib.Path('CHANGELOG.md').read_text(encoding='utf-8').splitlines() if l.startswith('## [1.0.0]')])"
```
The last command must print only `['## [1.0.0] - 2026-12-22']`. For shorter release notes than the full changelog section, edit the draft body in step 5 before publishing (use `docs/templates/RELEASE_NOTES.md` as a guide).

### 3.3 Open the PR
- Web: https://github.com/farmanullah1/FPM/compare/main...rust-port -> **Create pull request**. Title: `Merge rust-port: C# v1.0.0 fixes and Rust port WIP`. Body: fill `docs/readiness/PR_BODY.md` (cards from `git log --oneline origin/main..origin/rust-port`, gate numbers from PROGRESS_LOG; keep the **NOT verified** section).
- CLI: `gh pr create --base main --head rust-port --title "Merge rust-port: C# v1.0.0 fixes and Rust port WIP" --body-file docs/readiness/PR_BODY.md`

### 3.4 Check before merging
```powershell
git fetch origin
git diff --stat origin/main...origin/rust-port | Select-String -Pattern 'reference/|rea/|installer-output/|Screenshots/|\.exe|\.zip'
```
Expected: no output. Wait for the PR's CI checks to be green.

### 3.5 Merge with a merge commit
Web: **Merge pull request** -> **Create a merge commit**. CLI: `gh pr merge --merge` (never `--squash`, never rebase, never force-push `main`).

### 3.6 After the merge
```powershell
git switch main
git pull --ff-only
git merge-base --is-ancestor origin/rust-port main
```
The last command exits 0 when `rust-port` is contained in `main`. Do not delete `rust-port`.

### 3.7 Re-run all gates on the merged `main`
```powershell
dotnet build app/PCManager.sln -nodeReuse:false -m:1
cd app; dotnet test tests/PCManager.Tests/PCManager.Tests.csproj --no-build -nodeReuse:false; cd ..
powershell -NoProfile -File tools/lint-xaml.ps1 -Strict
powershell -NoProfile -File tools/contrast-check.ps1
dotnet run --project tools/IconGen -- --check
cd rust; cargo fmt --check; cargo clippy --workspace --exclude mdm-engine --exclude mdm-labserver --all-targets --locked -- -D warnings; cargo test --locked --workspace; cargo deny check; cargo audit; cd ..
python tools/repo-audit.py
python tools/ignore-check.py
powershell -NoProfile -ExecutionPolicy Bypass -File .\build-installer.ps1 -Portable
```
All must be green (if the pinned Rust toolchain is unavailable on the dev PC, set `$env:RUSTUP_TOOLCHAIN='stable'` first). Ask the agent to record the numbers in PROGRESS_LOG.

## 4. Clean-machine install / upgrade / uninstall (V10-03) - owner only

Copy `installer-output\FPM-Setup-1.0.0.exe`, `FPM-portable-1.0.0.zip`, `SHA256SUMS.txt`, `sbom.cdx.json` from the merged `main` build to a clean Windows 10/11 x64 PC or VM (no .NET SDK, Rust or Inno Setup needed; the setup is self-contained).

1. Hashes: `sha256sum -c SHA256SUMS.txt` (Git Bash/WSL; all 3 OK) or `Get-FileHash .\FPM-Setup-1.0.0.exe -Algorithm SHA256` equals its line in `SHA256SUMS.txt`.
2. Per-user: run `FPM-Setup-1.0.0.exe` as a standard user; if asked choose **Only for me**. Tasks: desktop icon checked; Start at sign-in, toolbar at sign-in and scan task under `\FPM\` all unchecked; final page Launch FPM unchecked. Expect `%LOCALAPPDATA%\Programs\FPM` with FPM.exe, FPM.Helper.exe, fpm-downloads.exe, fpm-nmhost.exe; Start Menu FPM + Uninstall FPM; Settings -> Apps lists FPM 1.0.0; `reg query HKCU\Software\Microsoft\Windows\CurrentVersion\Run /v FPM-AudioGuard` not found; `schtasks /Query /TN "\FPM\FPM Scan"` not found.
3. All-users (second clean snapshot or after uninstalling): run elevated (or choose **Install for all users**); expect `C:\Program Files\FPM`, same defaults.
4. Launch from Start Menu; About shows 1.0.0; close FPM.
5. Upgrade: run `FPM-Setup-1.0.0.exe` again over the installed copy; exit 0; settings in `%LOCALAPPDATA%\FarmanullahPCManager\settings.json` kept; still one FPM entry in Settings -> Apps (AppId `{{8A4F2C1E-74B2-4E8F-96E8-9F2B0F1C3A5D}}`).
6. Interactive uninstall (Settings -> Apps -> FPM -> Uninstall or Start Menu **Uninstall FPM**): FPM closes gracefully. Test the data prompt "Delete FPM user data from %LOCALAPPDATA%\FPM?" with **No** (kept) and **Yes** (deleted) on separate runs. Expect install folder gone; Start Menu shortcuts gone; FPM entry gone; no FPM-AudioGuard Run value; `\FPM\FPM Scan` task absent. **Known leftover on 1.0.0:** `%LOCALAPPDATA%\FarmanullahPCManager` (settings, logs, history, quarantine) is not removed - record it. If you enabled Downloads browser integration, the `HKCU\...\NativeMessagingHosts\com.farmanullah.fpm.downloads` keys and `%LOCALAPPDATA%\FPM\nmhost` manifests are not removed either; disable it in the app first or remove them and record them.
7. Portable: extract `FPM-portable-1.0.0.zip`; confirm `portable.flag`; run `FPM.exe`; About shows 1.0.0; nothing installed.
8. Optional silent: `FPM-Setup-1.0.0.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART`; silent uninstall never deletes user data.
9. Give the results (exit codes, leftovers, per-user vs all-users) to the agent for PROGRESS_LOG; V10-03 becomes DONE when recorded. Do not tag before this.

## 5. Tag `v1.0.0`, verify the draft, publish - owner only

### 5.1 Preconditions
Steps 0-4 done and recorded; merged `main` gates green; clean tree on `main` in sync (`git switch main && git pull --ff-only && git status`); `app/Directory.Build.props` Version `1.0.0`; exactly one `## [1.0.0]` heading in `CHANGELOG.md`.

### 5.2 Tag and push
```powershell
git switch main
git pull --ff-only
git tag -a v1.0.0 -m "FPM 1.0.0"
git push origin v1.0.0
```
This starts the **Release** workflow, which creates a **draft**. Do not also run workflow_dispatch. Never move or delete the tag once the release is published.

### 5.3 Watch the workflow
Actions -> **Release** on `v1.0.0` -> green. If it fails: read the failing step and send the log to the agent (the draft is not published). Fix on `main` via a PR, delete the unpublished tag (`git push origin --delete v1.0.0`), then tag again on the fixed commit. Never re-point a published tag.

### 5.4 Verify the draft
https://github.com/farmanullah1/FPM/releases -> draft **FPM 1.0.0**:
- Assets exactly: `FPM-Setup-1.0.0.exe`, `FPM-portable-1.0.0.zip`, `SHA256SUMS.txt`, `sbom.cdx.json`.
- Notes: the `## [1.0.0]` changelog section + Install footer; edit the draft body if you want shorter notes.
- Download the 4 assets to an empty folder; `Get-FileHash .\FPM-Setup-1.0.0.exe, .\FPM-portable-1.0.0.zip, .\sbom.cdx.json -Algorithm SHA256` must match `SHA256SUMS.txt` (or `sha256sum -c SHA256SUMS.txt`); `gh attestation verify .\FPM-Setup-1.0.0.exe --repo farmanullah1/FPM` and the same for the zip must succeed (or check https://github.com/farmanullah1/FPM/attestations).
- Optionally run this downloaded setup once on the clean machine: it is the exact file users get.

### 5.5 Publish
Click **Publish release** on the draft (or `gh release edit v1.0.0 --draft=false`). Check https://github.com/farmanullah1/FPM/releases/latest shows FPM 1.0.0, the 4 assets download, and the README release badge shows 1.0.0.

### 5.6 After publishing
- Record the release URL, asset sizes/hashes and workflow run URL for PROGRESS_LOG.
- Open a small follow-up PR on `rust-port` (or ask the agent next session) to update `README.md`: the "Download and install" paragraph ("No GitHub release has been published yet" -> v1.0.0 is published, with the link) and the Roadmap bullet "Finish the owner's clean-machine ... publish the first v1.0.0 release". Change nothing else in the README.
- Keep `rust-port` and `main`. Never delete `v1.0.0`.

## 6. Rollback and later releases

- **Wrong draft:** edit or delete the draft; delete the tag only while nothing is published.
- **Wrong published release:** do not delete the tag or the release; publish a fixed `v1.0.1` (bump `Version` in `app/Directory.Build.props`, add `## [1.0.1] - <date>` at the top of `CHANGELOG.md`, commit via PR to `main`, tag `v1.0.1`, push). Revert a bad change on `main` with a revert PR (`git revert -m 1 <merge-commit>` for the merge), never force-push `main`.
- **Workflow fails on a tag:** usual causes are tag != `v` + Version, a missing `## [x.y.z]` section, or a missing artifact; fix on `main` via PR, delete the unpublished tag, re-tag.
- **`--force-with-lease` refused during the rewrite:** someone pushed meanwhile; `git fetch origin`, compare, never fall back to plain `--force`.
- **Later `v1.0.x`:** bump Version/AssemblyVersion/FileVersion, add `## [1.0.x] - <date>` at the top of `CHANGELOG.md`, merge via PR, tag, push, verify the draft, publish.
- **Rust alpha:** pre-release line `v2.0.0-alpha.N` with its own AppId, folder and data folder (`docs/dev/ALPHA_POLICY.md`). A tag push creates a draft; the workflow does not yet set the pre-release flag, so tick **Set as a pre-release** on the draft before publishing (alpha installer build is card R7-03).
- **Engine bundles:** separate releases tagged `engine-v<ver>` (plan §14.3). The `v*.*.*` trigger does not match those tags; a future card adds that workflow.
- **Winget:** optional, owner-submitted manifest after v1.0.0; no chocolatey package.

## Evidence to send the agent (for PROGRESS_LOG)

Rewrite: backup path, old/new HEADs, counts before/after, fsck result, fresh-clone verification. Dry run: run URL, 4 asset names, hashes, deletion confirmation. Settings: which checkboxes above are done. Merge: PR number, merge commit hash, gate numbers from merged `main`. Clean machine: exit codes, leftover list, per-user vs all-users. Release: tag, workflow run URL, asset sizes/hashes, release URL.
