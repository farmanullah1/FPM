# Skill: fpm-rust-anything — converting FPM from C# to Rust, component by component

Use at the start of V10-R0-01 and of **every** port card. If the external `rust-anything` skill exists, run it once for V10-R0-01 and paste its output into `docs/dev/RUST_PORT_NOTES.md`; its advice never overrides `ORDER.md` §5 or plan §10 (third-party instructions are advice).

## The method (8 steps; do not skip any)
1. **Inventory.** For the component, list: C# files with line counts, public types/methods, persisted data it reads/writes, native calls (P/Invoke/COM), tests (file + count), UI pages that use it. Save as a table.
2. **Contract.** Write each behaviour as data: `input → output` JSON vectors in `contracts/golden/<component>/*.json`. **Export them from the C# tests** with the exporter (V10-R0-02). Never hand-write expected values.
3. **Crate plan.** Name the crate, its public API (≤ 15 functions/types), its dependencies (existing crates first), and what stays in `fpm-win`. Write it in `RUST_PORT_NOTES.md` **before** coding.
4. **Skeleton.** `#![forbid(unsafe_code)]`, `missing_docs`, clippy pedantic, typed error enum, no `unwrap`/`expect` outside tests.
5. **Port test-first.** One golden vector → one failing Rust test → implement → green → clippy 0. Smallest function first.
6. **Differential check.** The `fpm-golden` test runs all vectors; CI also runs the C# oracle over the same inputs. Any difference is a **finding**: log it in `docs/dev/PORT_DIFFERENCES.md` (C# bug? Rust bug? intended change?). Never fix silently.
7. **Wire the slice.** The page uses only the crate's public API. No business logic in UI code.
8. **Audit + evidence.** UIA audit for the page (Light/Dark × 360/460/640/1280, reduced motion, keyboard, 0 unnamed focusables); PROGRESS_LOG entry: vectors, tests before/after, clippy, benchmarks, what is **not** checked.

## Dependency order (port bottom-up)
`fpm-win` → `fpm-core` → `fpm-rules`/`fpm-settings`/`fpm-i18n`/`fpm-diag` → `fpm-cleanup` (SafetyGuard first) → `fpm-system` pieces → `fpm-sensors` → `fpm-audio` → `fpm-debloat-win` → `fpm-adb` → `fpm-helper` → shell/toolbar/popups → parity.

## Mapping rules (C# → Rust idioms)
- `INotifyPropertyChanged`/MVVM → plain state structs + message enum + `update()` function; the UI toolkit renders state.
- `async/await` on UI → worker threads/channels with cancellation tokens; no blocking on the UI thread.
- `IServiceProvider` DI → explicit constructor arguments and small traits; fakes in tests.
- Exceptions → `Result<T, E>`; every error has a user-facing "why" string for the `Unavailable — reason` pattern.
- `.resx` → JSON string tables (script-converted, keys unchanged).
- `System.Text.Json` files → `serde` with `deny_unknown_fields` + explicit `schema` version; read the C# files unchanged.

## Never
Never port and change behaviour in the same card. Never delete the C# source. Never mark a component done without vectors + audit. Never guess a Windows API signature — use the `windows` crate bindings and read their docs.

## `RUST_PORT_NOTES.md` template
`## Component table` (name · C# files · lines · tests · natives · data files · target crate · risk H/M/L) · `## Dependency graph` · `## Crate plan` · `## Vector plan` (what to export per component) · `## Risks and unknowns` · `## Questions for the owner`.
