# Skill: fpm-rust-testing — how a Rust card proves it is done

**Pyramid:** unit tests → golden vectors (`fpm-golden`) → property tests (`proptest`) → fuzz targets (`rust/fuzz`, `cargo fuzz`) → integration (labserver, fake registry, temp dirs) → UIA audits (PowerShell) → owner hardware matrix.
- **Golden first:** write the Rust test from a vector; red → green.
- **Property tests** for: path normalisation, SafetyGuard, command parsers, size/ETA formatting, rule hysteresis, plan freshness, migrations.
- **Fuzz** every parser of untrusted data: update manifests, native-messaging frames, download metadata, `.reg`/JSON imports, document parsers, archive listings. Commit the corpus seeds, not crashes.
- **Benchmarks** (`criterion`): directory walk, hashing, scan, scroll-model; compare with `PERF_BASELINE.md`.
- **Fixtures:** temp directories only; fake `RegKey`; fake `adb` executor; loopback lab server for downloads; **never** real registry writes, real device actions, real network (except the allow-listed update client against a local fixture).
- **Network proof:** consent not given ⇒ zero connections (counted by a loopback proxy in tests); L35 dependency test in CI.
- **UI audits:** run the matching `tools/audit-*-uia.ps1` (Light/Dark × 360/460/640/1280, reduced motion, keyboard, dialogs/popups); 0 unnamed focusables, in-bounds, Esc closes.
- **Flake policy:** a flaky test is a bug; fix or quarantine with an issue note — never delete.
- **Evidence format (PROGRESS_LOG):** command · result numbers · tests before → after · vectors added · what was **not** checked.
- **Never** weaken or delete a test to get green; never raise a ratchet; never claim "tested" for code you did not run.
