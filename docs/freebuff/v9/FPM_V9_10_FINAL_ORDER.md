# FPM v9 slice 10 — FINAL canonical order (supersedes order lines in slices 01, 02, 04, 05, 06, 08 and START_HERE older tables)

> Extracted from `FPM_Master_Plan_v9.md` §54 (2026-12-15). If this file and the plan disagree, the plan wins; tell the owner.

Gates are hard stops: do not start the next gate until the current one is green and the owner steps (⚑) are done. `⚑` = owner runs it.

| Gate | Order | Cards / steps | Notes |
|---|---|---|---|
| **G0 Facts and safety** | 1 | V9-00a remote check | read-only |
| | 2 | V9-00 baseline (file map, existing Rust, references, licences) | read-only |
| | 3 | V9-01 hygiene (audit tools, `.gitignore`/`.gitattributes`, provenance, recovery doc, logo placement) | |
| | 4 | **V9-01b history rewrite** → ⚑ force-push all refs and tags, ⚑ ask GitHub Support to purge caches | rewrite **before** creating `net10` so the branch is born clean |
| | 5 | V9-02 Microsoft-material audit and renames ("Capture & Act") | |
| | 6 | V9-03 licence gates (UAD, MDM, gitleaks) | |
| **G1 Engineering baseline** | 7 | V9-86a install skills · create local branch `net10` | agent may create the local branch; never pushes |
| | 8 | V9-87 engineering baseline (`.editorconfig`, props, analyzers) | |
| | 9 | **V9-49 .NET 10 retarget** · V9-49b Rust workspace + CI stage | rollback = `pre-net10` tag |
| | 10 | V9-04/05 rule engine + Rules page | |
| | 11 | **V9-17a no-network IL test** (L26) | needs the allow-list file |
| | 12 | V9-73 helper threat model · V9-74 schema migrations · V9-76 governance files | |
| **G2 Stabilise and release v1.0.0** | 13 | V9-90 feature audit matrix → V9-91 stability framework → fix cards (V9-94…) until every row is PASS or recorded as known issue | debloat labelled Experimental |
| | 14 | V9-75 antivirus false-positive prep · V9-77 install/upgrade/uninstall tests · V9-79 perf budgets | |
| | 15 | V9-26 release dry run (draft) · V9-27 README/GitHub presentation · V9-95 runbook and PR body | agent writes files only |
| | 16 | ⚑ §51 steps 4–9: safety tag `pre-net10`, merge `main` into `net10`, push, PR, **merge commit**, tag **v1.0.0**, verify checksums, publish | |
| **G3 v1.1.0** | 17 | Downloads: V9-80 → V9-88 → V9-81 → V9-82 → V9-83 + V9-89 → V9-84 → V9-85 | |
| | 18 | Audio Guard: V9-10 → V9-11 → V9-12 | owner hardware matrix |
| | 19 | Debloat rebuild: V9-92 (Windows) → V9-93 (Android) | |
| | 20 | Cleaner v2: V9-13 → V9-14 → V9-15 | Tier 3/4 gated |
| | 21 | Process v2: V9-16 → V9-17 · About: V9-06 | |
| **G4 v1.2.0** | 22 | Popups/toolbar/window: V9-44, V9-45, V9-19, V9-20, V9-42, V9-43 | |
| | 23 | Cleaner features: V9-28…V9-30, V9-35…V9-37 · App features V9-31…V9-34 | |
| | 24 | Scroll/motion polish: V9-07, V9-08, V9-09 | |
| **G5 v1.3.0** | 25 | Organizer V9-38…V9-41 · V9-46, V9-47 · Toolbox V9-21, V9-22 · Urdu/RTL V9-48 | |
| **G6 v1.4 → v1.6** | 26 | Documents: V9-50 … V9-72, V9-86 (added families) | one wave per release |
| **Always** | — | Before **every** release: V9-75, V9-77, V9-79 re-run; owner matrix §10 + §54.2; `repo-audit` + `ignore-check` clean | |

Debloat rule card V9-78 (build-number guard) is part of V9-92.

### 54.1 Dependencies that must not be reordered
1. History rewrite (4) before any push of `net10` or any new branch.
2. `net10` retarget (9) before Rust CI work depends on the .NET 10 SDK pin.
3. Rule engine (10) before Audio Guard, Cleaner v2 and Process insights.
4. No-network test (11) before any card that adds network use, so L26 is enforced from the start.
5. Contract tests (V9-88) before the sidecar is wired into the UI (V9-82).
6. Feature audit (13) before the v1.0.0 tag, so "done" means evidence, not belief.

### 54.2 Owner hardware-matrix additions (extends §10)
| # | Test | Pass condition |
|---|---|---|
| 13 | Kill the download sidecar mid-download, restart FPM | download resumes from the journal; file completes and checksum matches |
| 14 | Scheduler "shut down after queue", then cancel during the 60 s countdown | PC stays on; countdown cancels |
| 15 | For **each** browser (Chrome, Edge, Brave, Opera, Vivaldi, Firefox): install integration, capture a download, remove integration | capture works; after removal the registry keys listed in `docs/dev/NATIVE_HOST.md` are gone; untested browsers show "Unavailable — not tested" |
| 16 | Video download of a video you have the right to download | file saved; tools hash-verified at start |
| 17 | Torrents enabled in Settings, one lawful torrent (e.g. an open-source OS image) | works only after enabling; seeding limits honoured |
| 18 | Enable the local API and MCP | token required; MCP tools ask for confirmation; every call appears in the Activity timeline |
| 19 | Open a document containing a macro | opens read-only in Protected View; the macro does not run |
| 20 | Upgrade 1.0 → newer on a profile with settings, rules overrides, quarantine | everything intact; a backup of the old data exists |
| 21 | Uninstall | auto-start values and native-host keys removed; asks before deleting user data |
| 22 | Scan the installer with Windows Security and VirusTotal (owner action; uploads the file to a third party) | no unexpected detections, or a false-positive report prepared |
| 23 | SmartScreen warning on the unsigned installer | wording in README matches what you see |

### 54.3 Items added by this audit
`tools/repo-audit.allow.json` · logo files in `docs/branding/` and `app/PCManager/Assets/Brand/` · templates `NATIVE_HOST.md`, `BUILD_RUST.md`, `FEATURE_AUDIT.md`, `PR_BODY.md` · written `RELEASE_RUNBOOK.md` (card V9-95 verifies it) · card V9-17a · `OPEN_QUESTIONS.md` · `.gitignore` entries for `/ORDER.md` and extension build outputs · `ORDER.md` (the agent's memory file).
