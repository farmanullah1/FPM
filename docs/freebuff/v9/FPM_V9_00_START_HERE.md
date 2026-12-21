# FPM v9 — START HERE (agent entry point)

> Tracked for handoff (D-085, D-087). Read **AGENTS.md first**, then this file, then ONLY the card file you are working on and the slice files it names.
> Full text of everything: `FPM_Master_Plan_v9.md` (repo root). This file wins over older plan files.
> **Superseded for new work:** v10.1 (`FPM_Master_Plan_v10.md`) is the current plan; this v9 file is the detailed spec for existing features. All **written** v9 cards (36 files in `docs/freebuff/v9/cards/`) are DONE; later v9 waves were never written and are NOT implemented (v10 §1.1, `FEATURE_AUDIT.md` §4). `FEATURE_AUDIT.md` has 0 status cells marked `Not checked` for existing features only. Live position is in `AGENT_STATE.md`.

## 1. Read order for every session
1. `AGENTS.md` → this file → `AGENT_STATE.md` → `docs/readiness/skills/*.md` (older verification + safety skills, plus `fpm-agent-operating-rules`, `fpm-coding-standards-dotnet`, `fpm-coding-standards-rust`, `fpm-scripts-and-registry-safety`, `fpm-downloads-safety`, `fpm-audio-safety`, `fpm-documents-safety`).
2. The card file `docs/freebuff/v9/cards/<ID>.md` (written for the cards in §5 below; later cards are written when the wave is reached).
3. Only the slice files the card names (`FPM_V9_01…08`). Do not read the whole plan.

## 2. Session prompts
**A — Start a card**
```
Read AGENTS.md, docs/freebuff/v9/FPM_V9_00_START_HERE.md, AGENT_STATE.md, then the card file docs/freebuff/v9/cards/<ID>.md and only the sections it names.
Work on this single card. Never invent paths, APIs, package versions or file contents: open the file, run the command, read the licence text.
0 warnings / 0 errors, tests green, lint ratchet not raised, Light and Dark, 360/460/640/1280, reduced motion, keyboard + automation names.
No stubs, no TODO, no sample data: unavailable data says "Unavailable" and why.
Never push, tag, sign, change repo settings, or rewrite git history without my explicit confirmation in this session.
Finish with evidence in PROGRESS_LOG (including what was NOT checked), CHANGELOG, AGENT_STATE, one conventional commit.
Begin by telling me in one sentence what you are about to do.
```
**B — Resume:** `Resume from AGENT_STATE.md. Re-run the last build and test, report the numbers, then continue the current card file.`
**C — Evidence only:** `Do not change code. Run the gates, capture the screenshots the card lists (Light and Dark, 360/460/640/1280), write evidence into PROGRESS_LOG, list what you could not check.`
**D — Screenshot comparison:** `Compare FPM screenshots with reference/screenshots/ for structure and spacing only. Never copy Microsoft text, icons or art. Output differences as cards; fix nothing.`

## 3. Laws
**L1–L10** (v7 §2 / v8.2 §2): no stubs or fake data; scans are read-only and deletion only through an approved plan (scan → review → approval → typed action → verify → log → undo); no telemetry; never touch Microsoft PC Manager or Windows critical processes; no RAM-cleaner tricks or registry cleaners; and the remaining v7 safety laws as written there. Read them once in v8.2 §2.
**L11** never remove an FPM-original feature (keep a palette route) · **L12** look like Microsoft PC Manager, never copy it (no code, art, icons, text, trademarks) · **L13** Windows/Android debloat opt-in, off by default, hidden until enabled · **L14** every new window derives from `FpmWindow` · **L15** every Fix/Optimize goes through review/approval.
**L16** automation is opt-in and reversible · **L17** rules/"AI" advise, never approve; SafetyGuard has the final veto · **L18** no Microsoft or unlicensed third-party material; every non-original asset is in `docs/legal/ASSET_PROVENANCE.md` · **L19** FPM restores only what FPM changed · **L20** deletion scope tiers; Windows only through sanctioned tools; never raw-delete System32/WinSxS/Windows\Installer.
**L21** every document is untrusted: parse/render in the isolated `FPM.DocHost` process · **L22** nothing active runs (macros, scripts, OLE, external links, remote images) · **L23** documents stay on the PC · **L24** non-destructive editing (save as copy by default, `.fpm-bak` before overwrite, autosave, undo) · **L25** honest capability badges.
**L26** network allow-list: only the Downloads engine, manual update actions and the loopback AI helper may use the network; everything else is network-free and tested at IL level · **L27** no telemetry, ever · **L28** downloads are untrusted files (Mark of the Web, nothing auto-runs, Authenticode shown) · **L29** no DRM circumvention, no built-in torrent search, rights notice on first use.

## 4. Binding decisions (all owner-approved; details in slice 01 §21 and slice 08)
- **.NET 10 LTS** retarget before v1.0.0 (V9-49); keep a `net8` rollback branch until v1.0.0 is tagged. **No full Rust rewrite**; hybrid = WPF UI + Rust download-engine sidecar + optional native scan kernel only if ≥ 2× faster.
- Git history rewrite **approved**; the agent pushes or force-pushes only when the owner explicitly asks in the session; the history rewrite stays owner-only after reading `docs/readiness/HISTORY_REWRITE.md`.
- FPM stays **GPL-3.0-or-later**. UAD-derived data is dropped if UAD is "GPL-3.0-only"; kept if "or later" (V9-03 reads the licence text).
- Audio Guard coexists with the owner's Audio Guardian. Rust Audio Guardian is **not** in `reference/`; the Python one is. Email may appear in About/README (ask the owner for the address; never guess). "Capture & Act" is the name. **No code signing** for v1.x; README warns. Local-LLM explainer: yes, off by default, loopback only (§21.3).
- Branch is `net10`. Extensions: Chrome, Edge, Brave, Opera, Vivaldi (Chromium build) + Firefox; verify each browser's native-host path. Debrid/aria2/gallery-dl deferred; remote/geo excluded; platform-tools not bundled. Agent may write the release runbook and PR body (never pushes). Read budget before first edit: 6 files (plan §53).
- Installer size is no longer a constraint. CPU/RAM/idle budgets still are.
- Open questions are in slice 08; use the stated defaults until the owner answers.

## 5. Canonical card order (FINAL — plan §54; full table in `FPM_V9_10_FINAL_ORDER.md`)

**Rule for every card:** read `AGENTS.md`, `ORDER.md`, §0–§4 here, **only the sections your card names**, then do the card. Max ~15 files and one session per card; if bigger, split and say so. Gates are hard stops: finish a gate (and its owner steps ⚑) before the next.

| Gate | Cards in order | Release |
|---|---|---|
| G0 Facts and safety | V9-00a → V9-00 → V9-01 → **V9-01b (history rewrite; owner force-pushes)** → V9-02 → V9-03 | — |
| G1 Engineering baseline | V9-86a (+ local branch `net10`) → V9-87 → **V9-49 (.NET 10)** + V9-49b (Rust workspace/CI) → V9-04/05 → **V9-17a** → V9-73, 74, 76 | — |
| G2 Stabilise | V9-90 → V9-91 → fix cards V9-94… → V9-75, 77, 79 → V9-26, 27, 95 → ⚑ owner Git steps | **v1.0.0** |
| G3 | Downloads V9-80 → 88 → 81 → 82 → 83+89 → 84 → 85 · Audio Guard V9-10/11/12 · Debloat V9-92 → 93 · Cleaner v2 V9-13/14/15 · Process v2 V9-16/17 · About V9-06 | v1.1.0 |
| G4 | V9-44, 45, 19, 20, 42, 43 · V9-28–30, 35–37 · V9-31–34 · V9-07/08/09 | v1.2.0 |
| G5 | Organizer V9-38–41, 46/47 · Toolbox V9-21/22 · Urdu/RTL V9-48 | v1.3.0 |
| G6 | Documents V9-50–72 + 86, one wave per release | v1.4–1.6 |

**Do not reorder:** history rewrite before any push of `net10`; `net10` before Rust CI; rule engine before Audio Guard/Cleaner v2/Process insights; V9-17a before any card that adds network use; contract tests V9-88 before wiring the sidecar (V9-82); feature audit before the v1.0.0 tag.
**Card files written now:** V9-00a, 00, 01, 01b, 02, 03, 04, 05, 17a, 26, 27, 49, 49b, 73, 74, 76, 80–85, 86a, 87–93, 95 (folder `cards/`). Later cards use `cards/_TEMPLATE.md` and are written when their wave starts, so they reflect what earlier cards found.
**Open questions and defaults:** `OPEN_QUESTIONS.md`.
**Feature freeze rule:** no new feature cards in a release's final week; only fixes and evidence.

## 6. File-location map (inferred — V9-00 must confirm every row)

*Guessed from the V8 evidence; V9-00 must confirm every row by opening the real tree.*

| Concern | Likely location |
|---|---|
| Models, constants, `AuthorInfo` | `app/PCManager.Core/` |
| Services (cleanup, audio, process, rules) | `app/PCManager.Services/` |
| View-models | `app/PCManager.ViewModels/` |
| Views, styles, motion kit, Icon3D | `app/PCManager/` (`Views/`, `Themes/`, `Controls/`) |
| Elevated typed commands | `app/PCManager.Helper/` |
| Tests | `app/tests/PCManager.Tests/` |
| Rule data | `app/PCManager/Assets/rules/` |
| Scripts and gates | `tools/` (`lint-xaml.ps1`, `contrast-check.ps1`, new `repo-audit.ps1`, `motion-audit.ps1`) |
| Installer | `installer.iss`, `build-installer.ps1` (repo root) |
| Evidence | `docs/readiness/PROGRESS_LOG.md`, new `SCROLL_AUDIT.md`, `V9_BASELINE.md` |
| Legal | `docs/legal/ASSET_PROVENANCE.md`, `THIRD_PARTY_NOTICES.md` |

---

## 7. Unverified at the time of writing
Live state of `github.com/farmanullah1/FPM` (description, topics, releases, history) · the Python Audio Guardian code · Mister Download Manager code and `docs/ARCHITECTURE.md` · what Rust already exists in FPM · exact SDK and package versions · IconGen glyph provenance · whether the elevated helper's pipe has an ACL and replay protection (AR-43). Each is a V9-00/V9-80 task.
