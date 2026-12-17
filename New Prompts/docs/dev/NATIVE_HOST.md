# Native messaging host — install, verify, remove

Status: **template; filled by card V9-89 from each browser's current official documentation, never from memory.**
Rule: a browser row stays "Unavailable — not tested" until the owner's matrix row 15 passes for it.

Per browser the card records, with the documentation URL and the date it was read:
| Browser | Manifest location (registry key under HKCU) | Manifest `allowed_origins` / `allowed_extensions` format | Install command | Remove command | Verified by owner |
|---|---|---|---|---|---|
| Chrome | Unverified | Unverified | | | no |
| Edge | Unverified | Unverified | | | no |
| Brave | Unverified | Unverified | | | no |
| Opera | Unverified | Unverified | | | no |
| Vivaldi | Unverified | Unverified | | | no |
| Firefox | Unverified | Unverified | | | no |

Rules
1. HKCU only; never HKLM, never admin.
2. The host speaks only over stdin/stdout framing and a local named pipe to FPM; no Internet (allow-list row `fpm-nmhost.exe`).
3. Uninstall removes **exactly** the keys listed here, and the manifest file FPM wrote (law L19: restore only what FPM changed).
4. The extension id is pinned in the manifest; sideload-only until the owner decides otherwise (Q-AK).
