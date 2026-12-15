// SPDX-License-Identifier: GPL-3.0-or-later
// Shared user-action native messaging helper for FPM browser extensions.
// Sends only the user-selected http(s) URL and page title to com.farmanullah.fpm.downloads.

export const HOST_NAME = "com.farmanullah.fpm.downloads";

export function isSupportedUrl(rawUrl) {
  if (typeof rawUrl !== "string" || rawUrl.length === 0 || rawUrl.length > 8192) {
    return false;
  }
  try {
    const parsed = new URL(rawUrl);
    return parsed.protocol === "http:" || parsed.protocol === "https:";
  } catch {
    return false;
  }
}

export function buildAddPayload(url, pageTitle) {
  if (!isSupportedUrl(url)) {
    throw new Error("Only http and https URLs can be sent to FPM.");
  }
  const title = typeof pageTitle === "string" ? pageTitle.trim().slice(0, 260) : "";
  return title.length > 0
    ? { action: "add", url, pageTitle: title }
    : { action: "add", url };
}

export async function sendToFpm(runtimeApi, url, pageTitle) {
  const payload = buildAddPayload(url, pageTitle);
  return await runtimeApi.sendNativeMessage(HOST_NAME, payload);
}
