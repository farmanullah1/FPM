# Privacy

FPM sends **no telemetry**, has **no accounts**, and does not upload your files, file names, hardware information or usage.

## What stays on your PC
Settings, rules overrides, logs, quarantine, journals and download history live in `%LOCALAPPDATA%\FPM` (or beside the program in portable mode).
Support bundles are created only when you ask, redact user names and paths by default, and are never uploaded automatically.

## When FPM uses the network
Only these features may connect to the Internet, and only for addresses you provide or actions you click:
1. **Downloads** (the download engine and, if you install it, the browser extension).
2. **Manual** "Check for updates" / "Update yt-dlp" actions, which fetch only from the release locations shown in the app and verify checksums.
3. An optional **local AI helper** that talks to a model server **on this PC** (`127.0.0.1`) — never the Internet.
Every other part of FPM (cleaner, process manager, audio, organizer, documents) is built and tested to be network-free.

## Third parties
Websites you download from, and tools such as yt-dlp acting on your request, receive the requests you make. FPM does not add identifiers to them.
