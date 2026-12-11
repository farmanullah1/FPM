# Remote check (card V9-00a)

**Verdict: yes — the Microsoft installer blob is public.** It is reachable from `origin/main`
(and therefore from every clone) and from all seven `refs/pull/*/head` refs, on a public
repository. The history rewrite the owner approved (V9-01b) is still needed; nothing was
pushed, tagged or changed by this card.

| Question | Answer | How checked |
|---|---|---|
| Blob `b2b6cc9…` in local history? | **Yes** — `b2b6cc9757aa2b786b35a4f1207663ee9b614077`, path `Microsoft PC Manager Installer.exe`, **813,088 bytes** | `git rev-list --objects --all \| grep b2b6cc9`, `git cat-file -s` |
| Which commits introduced it? | `6d211f3` ("reference types enabled") and `91c5f14` ("refactor: remove empty file list from context") | `git log --all --oneline -- "Microsoft PC Manager Installer.exe"` |
| Refs containing those commits | local `main`, `origin/main`, `origin/HEAD` | `git branch -a --contains <commit>` |
| Present on the remote? | **Yes.** `git rev-list origin/main --objects` matches the blob, so it is in the pushed history of `main` | `git rev-list origin/main --objects \| grep -c b2b6cc9` → `1` |
| Pull refs | all seven open/closed `refs/pull/*/head` refs contain the blob (`22bb13b`, `c46775f`, `f12745b`, `646a469`, `62e5948`, `3e31171`, `cd4cd49`) | `git ls-remote origin 'refs/pull/*/head'`, then `git rev-list --objects <ref>` |
| Local/remote divergence at check time | `origin/main` = `0c8df5c`; local `main` four commits ahead, nothing behind | `git ls-remote origin`, `git rev-list --left-right --count` |
| Pack size | 3 packs, **1.19 GiB** on disk, 5,956 objects in pack, 754 loose (10.03 MiB) | `git count-objects -vH` |
| Tags / Releases | **none** — no tags, no releases | `gh release list`, `gh api repos/farmanullah1/FPM/tags` |
| Default branch, licence | `main`; **GPL-3.0** (`licenseInfo.key = gpl-3.0`) | `gh repo view --json` |
| Visibility, description, topics | **PUBLIC**; description still says ".NET 8 & WPF MVVM"; 18 topics (incl. `ram-cleaner`, `task-manager`); issues enabled | `gh repo view --json` |
| What could not be checked | the GitHub **file search** for the installer name (the code-search API needs a scope this token may not have; not attempted), and whether any fork exists (forks keep their own history after a rewrite) | — |

## Consequence for V9-01b

A rewrite of `main` removes the blob from new clones only if (a) the owner force-pushes the
rewritten `main`, (b) the seven `refs/pull/*` heads are deleted or the PRs closed with their
branches deleted, and (c) GitHub support purges the unreachable objects — a force-push alone
leaves the old commits cached for a while and reachable through any existing fork or PR ref.
No releases or tags exist, so no release assets need re-creating.

_Checked 2026-12-11 with git 2.x and `gh` 2.105.0. Never pushed, never rewrote._
