# FPM v10.2 — start here (FreeBuff / DeepSeek)
Read: `ORDER.md` → `AGENTS.md` → `FPM_Master_Plan_v10.md` §0–§5, §10, §21–§27 → `AGENT_STATE.md` → ONE card in `cards/`.
**Order:** V10-R0-01 → V10-00 → **V10-LIC-01** → V10-01 → V10-02 → V10-RF-01 → V10-03…06 (C# v1 release, owner-paced) → V10-R0-02…06 → V10-R0-08 → V10-R0-07 → V10-R0-09/10 → R1 … R7 → VER/REL.
All cards up to v2.0.0 have files in `cards/`. For R8/R9 cards, write the file from `cards/_TEMPLATE.md` when you reach it and let the owner see it first.

## Paste-ready prompt (new session)
> Read ORDER.md, AGENTS.md and docs/freebuff/v10/FPM_V10_00_START_HERE.md. Read AGENT_STATE.md and pick the first card that is not DONE. Read the card and the skills it names. Tell me in one sentence what you will do, then do only that card. Never push except non-force to `rust-port` as ORDER.md allows. Finish with evidence in PROGRESS_LOG, including what you did not check.

## Paste-ready prompt (resume)
> Your context was reset. Re-read ORDER.md §0, §1, §5, §9 and AGENT_STATE.md. Continue the current card from its recorded step. Do not redo finished steps.
