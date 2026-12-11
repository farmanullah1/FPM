# Downloads: external tools and their licences (card V9-80)

FPM's download engine will need three external programs for the features people expect: **yt-dlp**
(video pages), **ffmpeg** (joining separate picture and sound, remuxing) and **gallery-dl** (image
galleries). This file records what each one is, which licence applies, and what FPM does about it.

## Decision

**FPM does not bundle any of them.** It uses the copy the user already has, and says so when one is
missing. Nothing is downloaded by FPM itself in V9-E; the "install helper" flow is a later card and
must carry a hash check and the user's explicit consent when it lands.

Why: bundling ffmpeg means shipping a binary whose licence obligations (LGPL source offer, or GPL
for the whole app) and provenance (which build, which configure flags) follow FPM forever, for a
feature most users can satisfy with a copy they already have. The same reasoning applies to yt-dlp,
which changes weekly.

## The three tools

| Tool | Licence | What FPM does | What FPM must show |
|---|---|---|---|
| **yt-dlp** | Unlicense (public domain) | runs the user's `yt-dlp` from `PATH` or a path chosen in Settings | version in the About/diagnostics list; a missing tool is "Unavailable — yt-dlp is not installed", never a silent failure |
| **ffmpeg** | LGPL-2.1-or-later for a build without `--enable-gpl`; **GPL** if the build enables GPL components | runs the user's `ffmpeg` only for joining/remuxing; never re-encodes by default | the build's own `ffmpeg -version` banner is shown in diagnostics, because a GPL build changes what the user may redistribute |
| **gallery-dl** | GPL-2.0-or-later | runs the user's `gallery-dl` for image galleries | same as yt-dlp |

MDM's own ffmpeg recipe (`tools/ffmpeg/build.sh`) was read for this answer: its Windows build is
**LGPL 2.1 or later** (no `--enable-gpl`, TLS through Schannel) and its Android build is **LGPL 3 or
later** (OpenSSL 3 linked in). FPM does not reuse that recipe or its binaries.

## Rules that follow

1. **No download of a tool without consent, a pinned version and a SHA-256** — and the hash list must
   come from the tool's own signed release, not from a mirror.
2. **Never run a tool FPM did not find**: if `yt-dlp` is missing, the video feature says so and stops;
   it does not fall back to a bundled copy.
3. **No re-encoding by default.** Joining picture and sound is a stream copy; converting is a user
   choice with its own warning.
4. **The tool's output is untrusted input**: progress lines are parsed defensively, and a tool that
   exits non-zero is reported with its last lines, not retried silently.
5. **Nothing is fetched during development or CI.** Tests use the loopback lab server only
   (`reference/misterdownloadmanager/crates/labserver` is the model, not a dependency).

## Not decided here

- Whether FPM ever offers a one-click "install yt-dlp" (needs the consent + hash design above).
- Whether a future FPM build ships its own slim ffmpeg (would need the LGPL source offer and a
  reproducible build recipe; out of scope for V9).
