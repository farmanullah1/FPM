# Skill: fpm-update-safety — updating the Downloads engine, tools and FPM itself (plan §9)

1. **Track ≠ install.** Upstream tracking is a CI pull request (`upstream-sync.yml`) with a vetting report; it is never auto-merged (L34). Installing on a PC is user-controlled: Manual / Notify (default) / Auto-install when idle.
2. **Consent first.** No network call before the user answers the consent dialog (asserted by test). Dialog states: host contacted (GitHub release host), what is sent (a normal HTTPS request; IP visible), how often (≤ 1/24 h, on Downloads open or click).
3. **Manifest** `engine-manifest.json` / `fpm-manifest.json`: schema-versioned, `deny_unknown_fields`, fields in plan §9.2. **ed25519 signature** over the manifest with a **pinned public key**. The private key is the owner's; the agent never sees, stores or prints it. Key rotation = new key shipped in an FPM release.
4. **Download:** fixed URL allow-list, TLS via the vendored stack, redirect only within release hosts, size cap, resume allowed, staging directory.
5. **Verify:** signature → SHA-256 per file → size → Authenticode status (shown, unsigned is expected). Any failure ⇒ delete staging, keep current, show reason. **No "install anyway".**
6. **Self-test before swap:** run the new binary's `--self-test` in staging against the loopback lab fixture: handshake with the contract version FPM expects, tiny download, resume after kill, MOTW write.
7. **Swap:** only when idle or after "Pause downloads and update" (journal pause/resume); atomic rename into `engine/<ver>/`; `current.json` pointer; keep previous for rollback.
8. **Health watch:** 3 crashes / handshake failures in 10 min ⇒ automatic rollback + notice. Revoked versions refused; downgrades only via explicit "Roll back".
9. **Tools (yt-dlp, ffmpeg):** pinned hashes, same verify-before-use flow, manual update action, first-use legal notice (L29).
10. **FPM self-update:** signed manifest, installer verified, silent install only after confirmation, last two installers kept, "skip this version".
11. **GPL compliance:** each engine bundle includes licence text, upstream commit, FPM commit and the URL of the corresponding source tag.
12. **Never** run an unverified binary; never fetch from a URL not in the allow-list; never log secrets; never auto-merge upstream; never add network use without the allow-list row.
