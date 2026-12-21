# Skill: fpm-rust-git-release — branches, pushes, CI, releases for the Rust conversion

**Authorised (owner, 2026-12-21):** create `rust-port` from `main`; **normal (non-force) pushes to `rust-port` only**. **Not authorised:** pushing `main`, tags, releases, GitHub settings, force-push, history rewrite, deleting branches/tags.
**Before the first push (V10-R0-08):** `py -3 tools/repo-audit.py` 0 errors · `py -3 tools/ignore-check.py` 0 problems · gitleaks clean · `git diff --stat origin/main...HEAD` shows no `reference/`, `rea/`, installers, screenshots, secrets · check the history-rewrite status (V9-01b; recommended first) · say in the session "I am about to push rust-port (n commits)".
**Commits:** one conventional commit per card (`feat:` `fix:` `chore:` `docs:` `test:`), `git commit -s`, attribution lines from the session; no unrelated changes; never commit `artifacts/`, `target/`, `reference/`.
**Sync:** weekly `git fetch origin && git merge origin/main` (merge, not rebase); rerun all gates after the merge.
**CI on `rust-port`:** Windows runner: Rust build/test/clippy/deny/audit · differential vectors (C# job + Rust job) · repo gates · L35 no-network test · SBOM · artifact upload; installer only on tags. Actions pinned by commit SHA (look SHAs up; never from memory).
**Releases:** Rust builds are **pre-releases** `v2.0.0-alpha.N`; `v1.0.x` stays the stable line; engine bundles `engine-v<ver>` (after v2.0.0). Assets: setup `.exe`, portable zip, `SHA256SUMS.txt`, `sbom.cdx.json`, provenance attestation. Only the owner tags/publishes.
**Parity merge (plan §15.4):** PR `rust-port → main`, **merge commit**, no squash; tag `legacy-csharp-1.x` on the last C# commit; a later card removes `app/`; owner tags `v2.0.0`.
**Rollback:** `git revert -m 1 <merge>` on `main` or tag `pre-rust-port`.
**Never** force-push, rewrite published history, tag, publish, or alter settings.
