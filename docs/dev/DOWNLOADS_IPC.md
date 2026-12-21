# Downloads sidecar — IPC contract (card V9-80)

The contract between `FPM.exe` (C#) and the Rust download engine (`fpm-downloads.exe`). Written
before any code exists so both sides can be built against it. The messages and the `ipc.json`
discovery file are implemented in `rust/crates/ipc` (`fpm-dl-ipc`, `tests/protocol.rs`), the pipe and
the three-line handshake in `rust/crates/pipe` (`fpm-dl-pipe`, `tests/pipe.rs`). `fpm-downloads.exe`
(`rust/crates/sidecar`) serves the contract, and the C# supervisor
(`app/src/Services/Downloads/DownloadsSidecarSupervisor.cs`) starts, handshakes and restarts it; no
UI surface calls the supervisor yet (card V9-82).

## Transport

- **Named pipe**, not a TCP port: `\\.\pipe\fpm-downloads-<sid-hash>`, one server instance.
  Implemented in `rust/crates/pipe`: `PipeServer::bind` claims the name with `first_pipe_instance`,
  so a second sidecar — or a process squatting on the name — gets an error rather than a share of
  the connections, and the claiming instance is kept (a dropped one would release the name again).
- The pipe's DACL is the same shape the elevated helper uses (`Helper/PipeEndpoint.cs`): a protected
  DACL granting full control to the signed-in user's SID only, plus a Medium no-write-up label. No
  network listener exists, so Windows never shows a firewall prompt and nothing is reachable from
  another machine.
- **Deviation, 2026-12-13:** the sidecar's pipe is created with `tokio::net::windows::named_pipe`,
  whose safe API gives the process default DACL (the signed-in user, `SYSTEM` and `Administrators`)
  rather than the user-only protected one above; setting a custom DACL needs the `unsafe`
  Windows-sys calls this workspace forbids. What still protects it is the name (per-user SID hash)
  and the token, which is required before any command is accepted — so a local administrator, or
  `SYSTEM`, could open the pipe but still could not drive the engine without the token from
  `ipc.json`, which only the user can read. Both are already more privileged than FPM on their own
  machine, so this is a reduction in surface, not in who can act on that surface. Revisit if the
  workspace ever allows audited `unsafe`.
- **Update, card V10-R0-03 (2026-12-21):** `rust/crates/win` (`fpm-win`) now provides the audited
  `UserOnlyPipe` wrapper with the protected DACL `D:P(A;;FA;;;<current user SID>)` (plus
  `PIPE_REJECT_REMOTE_CLIENTS`), and a real-Windows test proves that a token without the current
  user SID is refused with `ERROR_ACCESS_DENIED` while the signed-in user can connect. The
  existing `fpm-dl-pipe` sidecar path still uses Tokio's safe API and the process-default DACL;
  wiring it to `UserOnlyPipe` is still open, and the token handshake remains required.
- The sidecar writes `%LOCALAPPDATA%\FPM\downloads\ipc.json` — `{ "pipe": "...", "token": "...",
  "pid": 1234, "protocol": 1 }` — with an ACL that admits only the current user, and deletes it on
  exit. The file is the discovery mechanism; the token is the second factor.

## Framing

- One UTF-8 JSON object per line (`\n`), no pretty printing.
- **Maximum message: 1 MiB.** A longer line is refused and the connection closed; the sidecar never
  buffers an unbounded line.
- Unknown properties are ignored; unknown `type` values are answered with `error/unknown-type`
  rather than closing the pipe.

## Handshake

1. Sidecar → client: `{"type":"hello","protocol":1,"version":"0.1.0"}`
2. Client → sidecar: `{"type":"init","protocol":1,"token":"<token from ipc.json>"}`
3. Sidecar → client: `{"type":"ready","protocol":1}`

Rules: a wrong token, a protocol mismatch, or no `init` within **5 s** ends the connection. A
protocol mismatch is reported to the user as "FPM and its download engine are different versions —
update FPM", never retried silently. The sidecar exits with code **3** on a protocol mismatch.

## Commands (client → sidecar)

| `type` | Fields | Answer |
|---|---|---|
| `add` | `url`, `dir`, `name?`, `checksum?`, `kind` (`http`/`torrent`/`video`/`gallery`), `connections?` | `added` with `id` |
| `pause` / `resume` / `cancel` | `id` | `state` with the new state |
| `list` | — | `items` with every known download |
| `limits` | `maxConnections?`, `maxBytesPerSecond?` | `limits` |
| `shutdown` | — | `bye`, then the process exits 0 |

`dir` must be an absolute path the client already validated; the sidecar re-checks that it exists and
is writable, and refuses otherwise. `checksum` is `sha256:<hex>` or a bare hex value.

## Events (sidecar → client)

| `type` | Fields |
|---|---|
| `progress` | `id`, `received`, `total?`, `bytesPerSecond`, `connections`, `state` |
| `completed` | `id`, `path`, `bytes`, `sha256` |
| `failed` | `id`, `code`, `message` |
| `state` | `id`, `state` (`queued`/`running`/`paused`/`done`/`failed`/`cancelled`) |
| `error` | `code`, `message` (a command that could not be accepted) |

Progress is coalesced: at most **one event per download per 500 ms**, plus one on every state change.
`total` is absent when the server does not send a length — the UI shows "size unknown", never 0 %.

## Error codes (closed list)

`bad-json`, `unknown-type`, `unauthorized`, `protocol`, `bad-path`, `bad-url`, `bad-checksum`,
`duplicate`, `not-found`, `disk-full`, `network`, `cancelled`, `internal`.

## Lifetime and timeouts

- Started on demand by the client, one instance per user; a second launch exits 0 immediately.
- Idle with no active download for **60 s** → exits 0 (the client restarts it on the next `add`).
- Command acknowledgement within **10 s**; a download that produces no progress for **5 min** is
  marked `failed/network` with the last error text.
- On `shutdown`, the sidecar finishes writing its state file, answers `bye`, and exits 0.

## State on disk

`%LOCALAPPDATA%\FPM\downloads\state.json` — the queue, per-download progress and the resume data,
written atomically (temp file + move) and versioned with `schemaVersion` like every other FPM store
(card V9-74). A file from a newer FPM is never overwritten. Implemented in `rust/crates/store`
(`fpm-dl-store`): the items are the same `DownloadItem` shape `list` answers with, so the file and
the protocol cannot drift apart. Resume data inside an item is still open (see below).

## Security rules

1. The sidecar never listens on the network and never accepts a connection from another user.
2. The token is compared in constant time; a wrong token is not retried and is logged without the
   value.
3. URLs are validated by the client (scheme allow-list: `http`, `https`, `magnet`) and re-checked by
the sidecar; `file:` and `ftp:` are refused. The sidecar's re-checks are implemented in
`rust/crates/ipc` (`check_url`, `check_dir`, `check_checksum`) and answer `bad-url`, `bad-path` and
`bad-checksum`; a folder is probed with a created-and-removed empty file, not judged by attributes.
4. The sidecar writes only inside the chosen download folder and its own data folder.
5. No telemetry, no analytics, no remote logging — the same law that governs the rest of FPM (L26).

## Open questions

- Whether the sidecar should also expose a loopback HTTP endpoint for the browser extension (MDM
  does); not in V9-E.
- Whether resume data should be per-download files instead of one `state.json`; decided when the
  engine crate is vendored (V9-81).

## What an `add` without a `name` does (observed 2026-12-14)

The contract lets `name` be omitted. The sidecar then keeps the *folder* as the destination and
resolves the real file name from the server's `Content-Disposition` while the transfer runs. Two
consequences, both seen live against the loopback lab server:

- `list` used to report the folder's own last segment as the item's `name` (`FPM` for
  `…\Downloads\FPM`), so a queued row was named after its folder. `Job::item()` now reports
  `name: null` while the destination is still the folder (Rust test
  `a_queued_item_with_only_a_folder_has_no_name`), and the page falls back to the link's file name.
- A folder destination that cannot reach its server stays `running` with `received = 0` and no
  failure message: the engine keeps retrying. `list` then reports an unfinished row for a link that
  will never finish. **Open:** an unreachable server should become a `failed` with a code after the
  engine's own timeout, which is not configured yet.
- With the server reachable the same add completes normally: the engine's `state.json` recorded
  `"state": "done", "received": 2097152, "total": 2097152` and the page showed `Done / 2.0 MB`
  after a refresh, so the live `list` counters and the persisted state do agree.

## Resume, cancel and progress, observed 2026-12-14

| Observation | What happened | Consequence |
|---|---|---|
| `resume` after a pause (fixed 2026-12-14) | It used to start a **new job** named `slow (1).bin` beside the paused `slow.bin`: the resume state is keyed by the destination the job *started* with (the folder when `add` has no name), and `resume` recomputed that key from the resolved file name, found nothing and started over. `Job::resume_state` now keeps the original key, and a resume with no state is refused with a sentence instead of restarting. | Proven by `a_paused_download_resumes_into_the_file_it_started` and by the page: `running 237,568` → `paused 352,256` → `running 622,080`, one item, same name. **Not established:** one run's first add reported `slow (1).bin` although the folder was clean, which suggested a fresh add inheriting stale state from `resume/`. Two things argue against that: a finished download deletes its own state file (`engine/src/download.rs`), and the attempted fix (keying each job's state by its id instead of its destination) **could not be shown to change anything** — a test that adds a second link after a finished one passes with both implementations — so it was reverted rather than kept. The likelier explanation is the engine's own numbering because the earlier run's downloaded file was still in the folder. |
| `cancel` | The item disappeared from `list` entirely — `state.json` held no items — so no `Cancelled` row remains. | The contract has a `cancelled` state, but nothing keeps a record of it. A user cancelling loses the row. |
| A slow transfer | `?rate=64K` on the lab server slowed the body enough to pause mid-transfer; `list` reported `running` with `received`/`total`, and the page drew the partial bar correctly. | Progress in `list` is live. The row shows the **total** size only; the `progress` event's `received`/`bytes_per_second` are not consumed by the page yet. |
