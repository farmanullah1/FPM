# History rewrite report (card V9-01b)

| Item | Value |
|---|---|
| Date | _fill_ |
| Backup mirror path | _fill_ |
| Old HEAD / new HEAD | _fill_ / _fill_ |
| Paths removed (exact) | _fill_ |
| Command used | _fill_ |
| `git rev-list --objects --all` shows blob `b2b6cc9…`? | _must be no_ |
| `git fsck --full` | _fill_ |
| `git count-objects -vH` before / after | _fill_ |
| Build + tests from rewritten clone | _fill_ |
| Tags and branches preserved | _fill_ |
| Commits dropped (if any) and why | _fill_ |
| Other suspicious blobs found (asked, not removed) | Pre-scanned by card V10-05 (2026-12-22, local full history): `publish/` holds 494 old build-output files in 2 commits (not in the current tree, ~1.0 GB), incl. `publish/FPM-portable-3.23.3.0.zip` (666.4 MB, blob `5b2d06322a93…`), `publish/portable/FPM-portable-3.23.3.0.zip` (275.0 MB, blob `9cfb1d1a8bb5…`) and 6 large .NET DLLs (`PresentationFramework.dll`, `System.Windows.Forms.dll`, `System.Private.CoreLib.dll`, `PresentationCore.dll`, `System.Private.Xml.dll`, `System.Windows.Forms.Design.dll`). `docs/readiness/RELEASE_RUNBOOK.md` §0 removes `publish` with the same filter-repo command; record what was actually done. |

## Owner steps after reading this report (the agent never does these)
1. `git push --force-with-lease --all` and `git push --force-with-lease --tags`.
2. Ask GitHub Support to purge cached objects and pull-request refs.
3. Delete and recreate any Release that referenced the old tags.
4. Re-clone anywhere else the repo is checked out.

## Paths that V9-01b must remove from history (added by card V10-LIC-01, 2026-12-22)

- `app/src/Core/Assets/android/uad_lists.json` — UAD package list (GPL-3.0-only); removed from the tree by V10-LIC-01.
- `app/src/Core/Assets/android/UAD_NOTICE.txt` — notice for the removed UAD data; removed from the tree by V10-LIC-01.

Removing these files in a new commit does not purge them from history. V9-01b must rewrite all refs
to drop these paths (and the Microsoft PC Manager installer blob already tracked for removal), then the
owner force-pushes and asks GitHub Support to purge caches. Update the table above with the exact
result once the rewrite runs.
