# Elevated helper — threat model (card V9-73)

Fill every section from the real code; write "not implemented" where true. Attach the test names that prove each control.

## Assets
Windows system files, user files, registry, services, quarantine, restore points.

## Trust boundary
FPM.exe (user) → named pipe → FPM.Helper.exe (elevated).

## Questions to answer with evidence
| Topic | Question | Finding | Test |
|---|---|---|---|
| Pipe ACL | Who can connect? (must be the current user's SID only) | _fill_ | _fill_ |
| Caller identity | Is the client image path/signature checked? | _fill_ | _fill_ |
| Replay (AR-43) | Nonce/sequence per message? What happens on a replayed command? | _fill_ | _fill_ |
| Command set | Closed list of typed commands; unknown type refused? | _fill_ | _fill_ |
| Paths | Canonicalization, reparse points, `..`, UNC, 8.3 names, case tricks | _fill_ | _fill_ |
| Allow-lists | Per-command roots (e.g. `RemoveOrphanFolder` only under Program Files child folders) | _fill_ | _fill_ |
| Size/time limits | Message size, command duration, concurrency | _fill_ | _fill_ |
| Lifetime | Started on demand? exits when idle? | _fill_ | _fill_ |
| Logging | What is logged; no secrets/personal data | _fill_ | _fill_ |
| Failure | What happens if the helper crashes mid-command (journal/undo)? | _fill_ | _fill_ |

## Rules for new commands
No generic "run process" or "delete path" command. Each command is typed, validated, logged, and has a negative test for every refusal.
