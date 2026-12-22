# Skill: fpm-rust-downloads-engine — the MDM-based download manager in Rust

**Source of truth:** `rust/crates/engine` and `rust/crates/labserver` are vendored MDM (GPL-3.0-or-later). The pinned commit is in `UPSTREAM.md`. Never edit vendored files in place; changes go through the patch list (`rust/vendor-patches/`), each patch with a reason.
- **Own code** lives in `fpm-dl` (adapter, queue, UI models), never inside `engine`.
- **Network law (L35):** only `fpm-dl`, `fpm-update`, `engine`, `labserver`, `fpm-ai-local`, `sidecar` may depend on networking crates. Run `python tools/rust-nonetwork-check.py` after any dependency change.
- **Consent:** zero connections until the owner enables Downloads in Settings → Features. Test it with the loopback counter.
- **Features are specified in plan §8.** If a feature is not in the code, the card says "Unavailable — reason"; no stubs, no fake rows, no fake progress.
- **Tools (yt-dlp, ffmpeg):** installed only through `fpm-update` (hash-verified, signed manifest), into the FPM tools folder, never `PATH`. Run them as child processes with an argument array (never a shell string), a timeout, and a kill-on-drop guard.
- **Unsafe URLs:** reject `file:`, `javascript:`, `data:` and private-range hosts unless the owner opens "Local network downloads". Save files with Mark-of-the-Web (`motw` crate).
- **Disk safety:** write to `*.fpmpart`, preallocate only when free space ≥ 2× size, atomic rename at the end, resume only with matching validators (ETag / Last-Modified).
- **Never** bundle debrid keys, cookies or tokens in the repo or logs; redact URLs' query strings in logs.
- Evidence: loopback lab server tests for resume, redirect, range-refusal, checksum mismatch, disk-full, cancel at 0/50/100 %.
