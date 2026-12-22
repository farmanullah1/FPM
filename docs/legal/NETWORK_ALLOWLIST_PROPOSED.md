# Proposed rows for docs/legal/NETWORK_ALLOWLIST.md — NOT approved. The owner adds them or not.
| Component | Why | Scope | Default |
|---|---|---|---|
| `fpm-update` | signed update manifests for FPM, engine, tools, catalog | fixed GitHub release URLs; signature and SHA-256 verified | off until the person agrees |
| `fpm-dl-pipe` | local named pipe (uses tokio networking crates) | this PC only, no Internet | on |
| CI `catalog-sync` | read upstream repositories and open a PR | runs on GitHub, not on the person's PC | weekly |
