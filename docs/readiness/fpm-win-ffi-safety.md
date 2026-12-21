# Skill: fpm-win-ffi-safety — the only place `unsafe` is allowed

**Scope:** crate `fpm-win` only (L30). Everything else is `#![forbid(unsafe_code)]`.
**Rules**
1. `#![deny(unsafe_op_in_unsafe_fn)]`; **every** `unsafe` block has `// SAFETY:` stating the invariant and why it holds.
2. Use the `windows` crate bindings (generated from metadata). **Never hand-type a GUID/IID or vtable** (the C# build shipped wrong `IMMDevice`/`IPropertyStore` IIDs and a wrong `user32` export before V9-12 fixed them).
3. RAII for every handle/BSTR/PROPVARIANT/COM pointer (`Drop` closes/frees); no raw handles leave the crate; `ComScope` initialises COM per thread and is `!Send` where required.
4. Public API is safe and small: `RegKey` (trait with a **fake** for tests), `UserOnlyPipe`, `Dwm`, `Hotkey`, `Tray`, `ProcessInfo`, `IconExtractor`, `Wasapi`, `Bluetooth battery (cfgmgr32)`, `Power notifications`, `Token/Job limits`.
5. **User-only pipe:** create with a protected DACL granting only the current user SID (and SYSTEM if the helper needs it); verify in a test that another user/medium-integrity client is denied. This closes the DACL gap in `docs/dev/DOWNLOADS_IPC.md` and AR-43.
6. **Registry:** typed value kinds; read-only by default; writes only through plan executors; `.reg` backup before change; tests use the fake `RegKey`, **never the real registry**.
7. **Audio (Audio Guard):** enumerate endpoints and sessions through MMDevice/WASAPI bindings; mute/unmute with the previous state recorded (restore only what FPM changed, L19); device-change notifications via the notification client; act on **connected → disconnected transitions only**; per-app mute via audio sessions; safe-volume cap.
8. **Process/handles:** open with least access; never kill protected/critical processes (list in `fpm-core`); suspend/terminate only through typed commands.
9. **Elevation:** only `fpm-helper` runs elevated; typed closed command set; image/path check of the client; no free-form commands.
10. **Tracking:** `cargo geiger -p fpm-win` count is recorded per card and may only fall after the first stable version.
11. **Miri/loom** where applicable on pure logic wrappers; real-Windows tests are marked and run on the dev PC.
**Never:** `transmute` for convenience, `static mut`, leaking handles, ignoring `HRESULT`, calling Win32 from non-`fpm-win` crates.
