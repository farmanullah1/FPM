# Folder consolidation (V10-R0-10, plan §27.2)

Owner request (2026-12-22): merge the folder `fpm-v10-r0-07` into the repo folder
`microsoft-pc-manager-3-23-3-0`, then delete `fpm-v10-r0-07`. The owner gave this explicit
confirmation in the session; the plan's stop rule is therefore satisfied for this folder pair.

| Item | Value |
|---|---|
| Folder A (destination, repo) | `C:\Users\farma\Desktop\microsoft-pc-manager-3-23-3-0` |
| Folder B (source, sibling worktree) | `C:\Users\farma\Desktop\fpm-v10-r0-07` |
| Branch / commit | A: `rust-port` (`9be06b4`), B: worktree branch `wip/v10-r0-07` (`6369b51`, already an ancestor of `rust-port`) |
| Method | Copied content from B's git index into A (never moved). Removed B with `git worktree remove --force`; branch `wip/v10-r0-07` kept (already merged). |
| Microsoft PC Manager material in B | **No.** B held only repository files; no Microsoft installer, exe, dll, art, icons or text. None was copied. |
| Microsoft PC Manager material in A | The existing git-ignored `microsoft-pc-manager-3-23-3-0.msixbundle` stays local and untracked; no Microsoft file was added. |

## Files merged from folder B (staged work in `fpm-v10-r0-07`)

| Path | In A | In B | Same SHA-256? | Decision |
|---|---|---|---|---|
| `.gitattributes` | Yes (old) | Yes (adds `contracts/golden/** text eol=lf`) | No | Copied from B |
| `.github/workflows/ci.yml` | Yes (old V10-R0-07) | Yes (V10-R0-07 with pinned actions, `golden-diff`, `repo-gates`, deny/audit, Rust SBOM) | No | Copied from B |
| `contracts/golden/README.md` | Yes (old) | Yes (adds LF/CI note) | No | Copied from B |
| `docs/dev/BUILD_RUST.md` | Yes (old) | Yes (SBOM + golden-diff docs) | No | Copied from B |
| `tools/generate-rust-sbom.py` | Yes (old) | Yes (CLI + determinism checks, 411 components) | No | Copied from B |
| `tools/tests/test_rust_sbom.py` | No | Yes (4 tests) | — | Copied from B |
| `AGENT_STATE.md` | Yes (newer) | Yes (V10-R0-07 entry) | No | Merged manually: kept A's V10-R0-08 and V10-R0-06 entries, replaced V10-R0-07 entry with B's updated entry |
| `CHANGELOG.md` | Yes (newer) | Yes (V10-R0-07 bullet) | No | Merged manually: replaced V10-R0-07 bullet with B's updated bullet |
| `docs/readiness/PROGRESS_LOG.md` | Yes (newer) | Yes (V10-R0-07 entry) | No | Merged manually: replaced V10-R0-07 section with B's updated section |
| `docs/freebuff/v10/cards/V10-R0-07.md` | Yes (v10.3 card) | Yes (old detailed card) | No | Kept A's v10.3 card |
| `app/src/PCManager/Properties/Strings.resx` | Yes | Yes | Differs only by CRLF/LF | Not copied (line-ending-only change) |
| `golden-oracle/` | No | Untracked artifact | — | Not copied (build/export artifact) |
| `.workflow-step-*.ps1` | No | Untracked temp scripts | — | Not copied (temporary tool files) |
| Ignored build output (`bin/`, `obj/`, `target/`, `installer-output/`) | Yes | Yes | — | Not copied |

## Branch and remote state (2026-12-22)

- Current branch: `rust-port` (`9be06b4`).
- Every local and remote branch tip is already an ancestor of `rust-port` (`main`, `net10`,
  `wip/v10-r0-07`, `origin/main`, `origin/net10`, remaining `origin/dependabot/*`), so no merge
  commit was needed. `git fetch --all --prune` removed 3 merged Dependabot action branches on GitHub.
- `git pull` on `rust-port` initially had no upstream because `origin/rust-port` did not exist;
  `git pull --no-rebase origin main` returned `Already up to date.` A concurrent session/owner
  commit `d119748` ("Add various tools for project management and checks") then imported the
  v10.3 package and merged sibling work, and pushed `origin/rust-port` (`d119748`); the branch
  now tracks `origin/rust-port`. V9-01b history rewrite is still open. No force-push was done.
- Folder B was removed with `git worktree remove --force ../fpm-v10-r0-07`; `git worktree list`
  now shows only the destination folder.
- Size audit: see `PROGRESS_LOG.md` entry for `V10-R0-10` / folder merge.

## Size audit (2026-12-22, V10-R0-10)

- **Read-only audit:** `python tools/size-audit.py --root . --top 25` → before ≈ **70.2 GB**:
  `rust/` 57.7 GB (`rust/target`), `artifacts/` 6.1 GB, `reference/` 2.7 GB, `publish/` 1.5 GB,
  `.git/` 1.2 GB, `app/` 738.6 MB, `installer-output/` 136.4 MB, `investigation.cany/` 62.9 MB,
  other ignored/tracked folders small. Regenerable list: **28 folders, 66.1 GB**. `--clean` dry
  run listed them; nothing was deleted.
- **Owner decision (2026-12-22):** approve deleting all except `artifacts/` and
  `installer-output/` (the tool lists `artifacts/`, which contains `artifacts/ui-spike/`; that
  stays untouched, and `installer-output/` is kept as the V10-03 build output).
- **Tooling:** added `--keep` to `tools/size-audit.py` (comma-separated repo-relative folders
  never deleted, reported as `Kept by --keep`) and a test in `tools/tests/test_audit_tools.py`.
- **Run 1:** `python tools/size-audit.py --root . --clean --yes --keep artifacts,installer-output --top 10`
  → deleted 25 folders (`publish`, app `bin`/`obj`, tools `IconGen` `bin`/`obj`, `__pycache__`,
  reference fixture `bin`/`obj`), freed ≈2.2 GB; `rust/target` failed with `WinError 5` because
  VS Code's `rust-analyzer` (PID 7264) held a DLL. The owner closed VS Code; `rust-analyzer`
  exited.
- **Run 2 (same command):** deleted `rust/target` (57.6 GB); exit 0, `Freed about 57.6 GB`.
- **After:** total ≈ **11.19 GB (10.42 GiB)**: `artifacts/` 6.1 GB (kept; `artifacts/ui-spike/`
  intact), `reference/` 2.7 GB, `.git/` 1.2 GB, `installer-output/` 136.4 MB (kept),
  `investigation.cany/` 62.9 MB (ignored owner folder, not regenerable), `app/` 30.3 MB,
  `rust/` 2.8 MB. Total freed ≈ **59.8 GB** (2.2 + 57.6).
- **Other Desktop folder (Q-V10-16, read-only):** `C:\Users\farma\Desktop\New folder` contains
  only `win11debloat/` (7.9 MB, MIT reference clone); no Microsoft PC Manager files; nothing was
  copied (the reference already lives at `reference/win11debloat`).
- **Not touched:** `artifacts/ui-spike/`, `installer-output/`, `reference/` content, `.git/`,
  `investigation.cany/`, `Screenshots/`, `New folder`. `.git` gc/rewrite is still open (V9-01b).
