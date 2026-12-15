# Skill: Agent operating rules (read on EVERY card)

Written for an efficient model with a modest effective context. Follow literally.

1. One card, at most 15 files, one session. If it grows, stop, split it, record the split in AGENT_STATE.
2. Read the card file first, then at most 6 source files before your first edit. Find usages with search; do not read whole projects.
3. Write a numbered checklist (≤ 10 items) in AGENT_STATE, then do the items in order and tick them off.
4. Build after every small group of edits (one project at a time); run that project's tests when it is green. Never stack many edits before a build.
5. Never guess an API, package version, path, flag or licence. Verify: `dotnet list package`, `cargo doc` / `cargo tree`, `--help`, open the source, read the licence file. If you cannot verify, write "Unavailable/unknown" and ask.
6. No big-bang changes: no mass renames, no formatting-only diffs mixed with logic, no folder moves unless the card says so (`git mv`, one project per commit).
7. Keep outputs small: send long command output to a file and show the last 40 lines. Never paste whole files into chat; use targeted edits.
8. Checkpoint into AGENT_STATE about every 30 tool calls: done, next, last build/test result.
9. Stop and ask when: a licence is unclear; a change could delete user data; a new network call; a new helper command; a push/tag/merge/setting; a test needs a real device; the same gate fails twice for the same reason.
10. Evidence means command output, numbers, screenshots, and a list of what was NOT checked. "Should work" is not evidence.
11. Review-failing habits: stubs/TODOs/fake data; swallowed exceptions; `.Result`/`.Wait()`; `Task.Run` around blocking I/O; `unwrap()` outside tests; Microsoft wording; personal paths in logs; raising the lint ratchet; disabling a failing test.
12. Git: commit per green card (conventional message, `-s`, session attribution lines). Never push, tag, merge to main, force-push, or change repo settings.
13. Definition of done: build 0/0 · tests green incl. new ones · gates (lint, contrast, IconGen, i18n, repo-audit, ignore-check, Rust gates if touched) · no new network use outside the allow-list · 4 widths × 2 themes, reduced motion · keyboard + automation names · no UI freeze > 100 ms in touched flows · PROGRESS_LOG with "not checked" · CHANGELOG · AGENT_STATE · one commit.
