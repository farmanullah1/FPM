# Skill: Documents safety (apply to every viewer/editor/converter change)

1. Every document is untrusted. Parse and render only in the isolated `FPM.DocHost` process (low privilege, Job Object limits, timeouts).
2. Never run or fetch active content: macros, scripts, OLE, `javascript:` in PDFs, form submit URLs, external links, remote images.
3. Files from the Internet zone open read-only (Protected View) until the user clicks "Enable editing".
4. Edits are non-destructive: save as copy by default; overwrite needs confirmation and writes `<name>.fpm-bak` first; autosave to recovery; undo/redo.
5. Archives: normalise paths (zip-slip), cap size/ratio/entries/depth (zip bombs), never auto-extract executables.
6. Signatures: report what is verified; never say "legally valid"; offline revocation = "Unknown (offline)".
7. DRM or password-protected content: ask for the password, never bypass.
8. Documents assemblies reference no networking APIs (IL-level test). Text sent to a local model needs per-document consent.
9. Fixtures are self-made; fuzz truncated/oversized/malformed input; each family has a round-trip test.
