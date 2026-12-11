# Elevated helper — threat model (card V9-73)

Every row below was read out of the code on 2026-12-11; nothing is assumed. Where a control does
not exist, the row says so and the consequence is written down. Test names are the proof.

## Assets

Windows system files and the hosts file, registry values FPM changes, Windows services it restarts,
the quarantine folder, System Restore points, and user files inside the fixed cleanup roots.

## Trust boundary

`FPM.exe` (unelevated, user token) → named pipe → `FPM.Helper.exe` (elevated, spawned on demand by
`Services/Elevation/ElevationService` through `runas`).

The client can send exactly one request per launch. The helper holds administrator rights, so the
pipe and the request schema are the whole attack surface.

| Topic | Question | Finding | Test |
|---|---|---|---|
| Pipe ACL | Who can connect? | **The signed-in user's SID only.** `Helper/PipeEndpoint.cs` builds the descriptor `D:P(A;;FA;;;<userSID>)S:(ML;;NW;;;ME)` — a protected DACL (no inherited ACE can widen it) granting full control to that SID, plus a Medium integrity label with no-write-up, and `maxNumberOfServerInstances: 1`. `PipeOptions.CurrentUserOnly` is deliberately **not** used, because an elevated token's owner is `BUILTIN\Administrators`, which would refuse the user's own filtered token (the reason is in the file header) | not automated — needs a second Windows account or a live elevated launch; **owner-blocked** |
| Caller identity | Is the client's image path or signature checked? | **Not implemented.** The ACL is the only identity control: any process running as the same user may connect. FPM is unsigned in v1.x, so an Authenticode check could not distinguish it from a same-user program anyway | — (documented gap, see replay) |
| Replay (AR-43) | Nonce or sequence per message? What happens on a replay? | **No nonce and no sequence number.** The helper is one-shot: wait for a connection (60 s), read one line, answer, exit. A recorded request cannot be re-sent on its own — it needs a fresh elevated launch, i.e. a new UAC consent. The real weakness is a **connection race**: a same-user process that connects before `FPM.exe` gets its own typed request executed (no arbitrary path or command line is possible — see the command set). **AR-43 stays open** with this reason: closing it needs the client image check plus a per-launch nonce, and the nonce alone would be readable from the command line by the same user, so it only helps together with the image check | — (open, reasoned) |
| Command set | Closed list? Unknown type refused? | **Closed.** `HelperCommand` (Core/Elevation) is dispatched by a `switch` in `Helper/Program.cs` whose default branch returns `"Unsupported helper command."`. Commands: `CleanRule`, `CreateRestorePoint`, `ManageHostsBlock`, `RunSfc`, `RunDism`, `RestartService`, `ChkdskScan`, `EnableSandboxFeature`, `ApplyTweak`/`RevertTweak`/`DetectTweak` | `ElevatedHelperTests.Accepts_only_the_fixed_machine_wide_rule_ids`, `Troubleshoot_arguments_are_allow_listed`, `Troubleshoot_arguments_reject_unknown_values` |
| Paths | Canonicalization, reparse points, `..`, UNC, 8.3, case tricks | The client sends **no path** for cleanup: `ElevatedCleanTargets` holds the fixed roots. A file is deleted only when `Path.GetFullPath` still starts with the canonical root prefix (ordinal-ignore-case), the file is not a reparse point, and it is older than the rule's minimum age; directory enumeration skips `FileAttributes.ReparsePoint` and never removes the root. The hosts path is composed from `SpecialFolder.System` | `Machine_wide_targets_stay_under_the_windows_or_programdata_roots`; domain strings now validated by `HostsDomainValidator` |
| Allow-lists | Per-command roots | `CleanRule` → `ElevatedCleanTargets` only (5 fixed ids, Windows/ProgramData roots, only the update cache stops services). `RestartService` → `TroubleshootCommandValidator` service allow-list. `ChkdskScan` → allow-listed volume. `RunSfc`/`RunDism` → two fixed modes each. `RunFixedProcess` starts only a fixed exe with fixed arguments | same three tests |
| Domain input | What can reach the elevated hosts writer? | Only strings passing `HostsDomainValidator.IsValid` (letters, digits, hyphens, dots; ≥ 2 labels; TLD ≥ 2 chars), lower-cased, de-duplicated, **max 100 per request** | `HelperThreatModelTests` — 19 refused shapes (paths, `..`, wildcards, scheme, port, IP literal, spaces, tabs, backslashes, over-long labels) and 5 accepted |
| Size/time limits | Message size, command duration | Request line capped at **8 192 bytes**, read one byte at a time so an endless client cannot exhaust memory; connect timeout **60 s**; per-command timeouts 3–30 min; one connection and one request per process | — (not automated; the reader is private to the helper) |
| Lifetime | On demand? exits when idle? | Started only by `ElevationService` for an approved plan; exits after one response, on connect timeout, or on failure. No service, no listener left behind | — |
| Logging | What is written? | `%LOCALAPPDATA%\FarmanullahPCManager\logs\helper-YYYYMMDD.log`: command name, rule id, domain count, service names, byte/file counts, exception messages, hosts backup path. **No secrets, no paths of user files, no user name.** **Inconsistency:** the app's data folder is `%LOCALAPPDATA%\FPM` in v9 while the helper still logs under the legacy `FarmanullahPCManager` name — recorded, not changed here | — |
| Failure | Crash mid-command? | The client sees pipe EOF and reports failure. The helper writes no journal of its own, so a crash after the first deletion can leave a partially applied cleanup **without** an undo entry — FPM's journals are written by the app, not the helper. Open | — |

## Rules for new commands

No generic "run process" or "delete path" command. Each command is typed, validated against a fixed
allow-list, logged, and has a negative test for every refusal. A new command that accepts a path,
command line, service name or feature name must add its validator **and** its refusal tests in the
same card — and must be able to run without a nonce until AR-43 is closed.

## Open items

1. **AR-43** — client image check + per-launch nonce, as described above.
2. The pipe ACL has no automated proof; it needs a second account or a live elevated run (owner).
3. The request reader (`ReadLimitedLineAsync`) is private to the helper, so the size limit has no
   unit test; extracting it would make the boundary testable.
4. Helper log folder name still differs from the app's v9 data folder.
