# Skill: fpm-rust-cleanup-safety — the deletion engine in Rust

**Chain:** scan (read-only) → review → explicit approval → typed action → verify → log → undo, with SafetyGuard veto, quarantine, restore point (L15, L17, L20).
1. **`ApprovedPlan` typestate.** Only the review/approval flow can construct it (private constructor, `pub(crate)` builder behind the approval module). Every destructive function takes `&ApprovedPlan`. No other path compiles.
2. **SafetyGuard** is a pure function `(path|registry key, context) → Allow | Deny(reason)` driven by data tables (`data/cleanup/safety.json`) + code invariants. Deny: `System32`, `WinSxS`, `Windows\Installer`, boot files, other users' profiles, user documents roots, FPM's own data and quarantine, Microsoft PC Manager, anything under reparse points. Vectors exported from the C# `SafetyGuard` tests are the minimum; add a **property test**: random paths + normalisation tricks (`..`, `\\?\`, case, trailing dots/spaces, 8.3, alternate data streams, UNC) never produce Allow for a denied root.
3. **Normalise once** (`fpm-core::paths`), compare case-insensitively, resolve final path **without following** junctions/symlinks; refuse if any component is a reparse point.
4. **Plan freshness:** re-measure right before action; abort rows whose size/mtime/identity changed; verify file identity (volume serial + file ID) at delete time (TOCTOU).
5. **Quarantine:** move, never delete, for Caution/T3; index with schema version; retention 30 days; restore path validated; undo round-trip test.
6. **Registry cleanup:** export `.reg` first; helper-only; never recursive on unknown hives; typed key allow-list.
7. **Locked/in-use files:** skip, report, never kill processes to free files (except documented app-close flows).
8. **Orphan scoring (Cleaner v2, after v2.0.0):** signals/weights in JSON; engine only **advises** (L17); T3 never pre-ticked; "Why?" lists top signals; local learning only; false-positive suite of 50 shared-folder layouts must pass (plan §12.1).
9. **Reports:** per-row outcome with reason, per-drive free-space before/after (measured, not estimated), export Markdown/CSV, no personal data.
10. **Never:** raw-delete system folders; follow junctions; delete without `ApprovedPlan`; hide a failure; estimate "freed" space.
