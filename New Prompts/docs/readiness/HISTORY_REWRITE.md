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
| Other suspicious blobs found (asked, not removed) | _fill_ |

## Owner steps after reading this report (the agent never does these)
1. `git push --force-with-lease --all` and `git push --force-with-lease --tags`.
2. Ask GitHub Support to purge cached objects and pull-request refs.
3. Delete and recreate any Release that referenced the old tags.
4. Re-clone anywhere else the repo is checked out.
