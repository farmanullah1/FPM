# Skill: fpm-rust-port-parity — the C# app is the oracle

1. **Oracle rule (L31).** Until the parity gate (plan §15.4) passes, the C# build defines correct behaviour. It gets only bug and security fixes; each fix is mirrored in the vectors.
2. **Golden vectors** live in `contracts/golden/<component>/` as JSON: `{ "schema":1, "name":"…", "input":{…}, "expected":{…}, "source":"<C# test name>" }`. One file per behaviour group; keep each < 400 lines.
3. **Differential CI (L36).** Job A runs the C# tests and re-emits outputs; job B runs `cargo test -p fpm-golden`. A single difference fails the build. New vectors are added **with** the C# test that proves them.
4. **Data compatibility.** The Rust build must read data written by the C# build (`%LOCALAPPDATA%\FPM`: settings, quarantine index, journals, rule overrides — schema-versioned by V9-74) and the C# build must still read data the Rust build wrote until the merge. A newer schema is never overwritten. Test both directions with fixtures.
5. **Behaviour-difference log** `docs/dev/PORT_DIFFERENCES.md`: id · component · C# behaviour · Rust behaviour · verdict (C# bug / Rust bug / intended) · owner decision needed? Intended changes need the owner's yes.
6. **Parity matrix** `docs/readiness/PARITY.md`: one row per `FEATURE_AUDIT.md` row; columns as in that file plus "Rust build result". A row is PASS only with evidence (audit CSV, test names).
7. **Safety surfaces get extra vectors:** SafetyGuard deny/allow tables, plan freshness, command parser, quarantine round trip, helper command set, debloat journal/undo, Audio Guard rule transitions (connected→disconnected only), Android denylist.
8. **Performance parity** is measured against `docs/dev/PERF_BASELINE.md` (startup p50, idle RAM, scan files/s, 10k-row scroll at 40 Hz). A miss is recorded and needs the owner's acceptance.
9. **Never** compare by eye; never relax a vector to make Rust pass; never delete a vector because it is inconvenient.
