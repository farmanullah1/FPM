# FPM Browser Extensions & Native Messaging Host (`docs/dev/NATIVE_HOST.md`)

This document records the verified per-browser Native Messaging registration paths, manifest requirements, and security boundaries for FPM's Downloads integration (card V9-89).

## 1. Host identity & manifest folder

- **Host name:** `com.farmanullah.fpm.downloads`
- **Manifest folder (per-user):** `%LOCALAPPDATA%\FPM\nmhost\`
  - Chromium manifest: `%LOCALAPPDATA%\FPM\nmhost\com.farmanullah.fpm.downloads.chromium.json`
  - Firefox manifest: `%LOCALAPPDATA%\FPM\nmhost\com.farmanullah.fpm.downloads.firefox.json`
- **Native host binary:** `fpm-nmhost.exe` (installed beside `FPM.exe` and `fpm-downloads.exe`).

Every browser registry entry points its `(Default)` `REG_SZ` value at the browser family's JSON manifest file (not directly at `fpm-nmhost.exe`).

## 2. Per-browser Windows registry keys (`HKCU` only)

FPM registers **only** under `HKEY_CURRENT_USER` (`HKCU`) on explicit user action ("Install integration"), never `HKLM`, and never silently on startup.

| Browser | HKCU Registry Key | Manifest `allowed_*` field | Documentation |
|---|---|---|---|
| **Google Chrome** | `HKCU\Software\Google\Chrome\NativeMessagingHosts\com.farmanullah.fpm.downloads` | `allowed_origins` (`chrome-extension://<id>/`) | [Chrome Native Messaging](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging) |
| **Microsoft Edge** | `HKCU\Software\Microsoft\Edge\NativeMessagingHosts\com.farmanullah.fpm.downloads` | `allowed_origins` (`chrome-extension://<id>/`) | [Edge Native Messaging](https://learn.microsoft.com/en-us/microsoft-edge/extensions-chromium/developer-guide/native-messaging) |
| **Brave** | `HKCU\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\com.farmanullah.fpm.downloads` | `allowed_origins` (`chrome-extension://<id>/`) | [Chromium / Brave vendor key](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging) |
| **Opera / Opera GX** | `HKCU\Software\Opera Software\NativeMessagingHosts\com.farmanullah.fpm.downloads` | `allowed_origins` (`chrome-extension://<id>/`) | [Chromium / Opera vendor key](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging) |
| **Vivaldi** | `HKCU\Software\Vivaldi\NativeMessagingHosts\com.farmanullah.fpm.downloads` | `allowed_origins` (`chrome-extension://<id>/`) | [Chromium / Vivaldi vendor key](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging) |
| **Mozilla Firefox** | `HKCU\Software\Mozilla\NativeMessagingHosts\com.farmanullah.fpm.downloads` | `allowed_extensions` (`fpm-downloads@farmanullah.local`) | [MDN Native Messaging](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/Native_messaging) |

> Note: Microsoft Edge documents falling back to Chrome's `NativeMessagingHosts` key if Edge's own key is missing, but FPM writes Edge's dedicated key explicitly so Install/Remove is transparent and reversible per browser.

## 3. Extension manifests & minimal permissions

- **Chromium (`extensions/chromium/manifest.json`)**: Manifest V3 (`manifest_version: 3`), service worker (`background.service_worker`), `permissions: ["nativeMessaging", "contextMenus", "activeTab"]`, **no `<all_urls>`**, **no remote code**, **no `webRequest` interception**.
- **Firefox (`extensions/firefox/manifest.json`)**: Manifest V3 (`manifest_version: 3`), `background.scripts: ["background.js"]` (MV3 event page), `browser_specific_settings.gecko.id: "fpm-downloads@farmanullah.local"` (`strict_min_version: "109.0"`), `permissions: ["nativeMessaging", "contextMenus", "activeTab"]`.
- **Data sent on user action**: only the target URL (`http://` or `https://`), optional suggested filename/title (`pageTitle`), and explicit user-initiated action (`Send to FPM`). No cookies, browsing history, or page DOM leave the browser.

## 4. Install / Remove integration

The same registration is available in the app: **Downloads → Browser integration**. It shows the six
keys and the manifest folder before anything is written, needs the Chromium extension id (32 letters,
`a`–`p`, copied from `chrome://extensions` with Developer mode on), writes both manifests and the six
keys on the click, reads every value back, and removes exactly what it wrote. When `fpm-nmhost.exe` is
not beside `FPM.exe` the card says so instead of offering an install that cannot work.

For scripted or repair use, `tools/nmhost-integration.ps1`:
- `-Action List` — prints the exact HKCU keys and `%LOCALAPPDATA%\FPM\nmhost\` manifest paths.
- `-Action Install -ChromiumExtensionId <32-char-id>` — writes the manifests and HKCU keys for selected browsers (default: all 6).
- `-Action Remove` — removes all HKCU keys and `%LOCALAPPDATA%\FPM\nmhost\` manifests cleanly, leaving zero keys behind.
