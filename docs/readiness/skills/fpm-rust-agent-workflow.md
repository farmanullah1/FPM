# Skill: fpm-rust-agent-workflow — working as DeepSeek V4.1 Flash Efficient (free preset, long context, low reasoning effort)

1. **Start:** `AGENTS.md` → `ORDER.md` → plan v10.1 §0–§5, §10 → `AGENT_STATE.md` → one card → the skill files for that card (plan §20). Say in one sentence what you will do.
2. **Small steps:** ≤ 15 files per card, one crate where possible; split big cards and say so. Plan the steps as a numbered list **before** editing; tick them off in `AGENT_STATE.md`.
3. **Facts over memory:** open each file before editing; run commands instead of recalling output; read crate source in `~/.cargo/registry/src/` or compile a 10-line probe; read licence texts. If you cannot verify, write "Unverified".
4. **Re-read rhythm:** every ~30 tool calls re-read `ORDER.md` §5, plan §10 and the card's "Done when". Before every commit: gates + evidence.
5. **Output hygiene:** `| tail -40`, `rg -n`, redirect long logs to `artifacts/` (git-ignored). Never paste whole files into the chat.
6. **Stuck protocol:** two honest attempts → stop → write in `AGENT_STATE.md`: what you tried, the exact error, the smallest alternative design → continue with the alternative or ask the owner only if the decision is theirs (plan §18).
7. **Honesty:** never claim green without running it; list what you did not check; never invent an API, path, version or licence.
8. **Safety stops:** anything that pushes, tags, publishes, changes settings, touches the real registry/devices, needs admin, adds network use, or reads/prints a secret ⇒ stop and ask.
9. **Evidence entry (PROGRESS_LOG):** `### <card> — <title> (date) — DONE/PARTIAL` · commands + numbers · files changed · vectors/tests before→after · differences found · **Not checked:** …
10. **Reporting to the owner:** one or two sentences: what changed, the numbers, the next card.
