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
