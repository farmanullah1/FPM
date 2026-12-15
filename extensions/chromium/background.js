// SPDX-License-Identifier: GPL-3.0-or-later
import { isSupportedUrl, sendToFpm } from "./shared/native-bridge.js";

const MENU_ID = "fpm-send-link";

chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.create({
    id: MENU_ID,
    title: "Download with FPM",
    contexts: ["link"]
  });
});

chrome.contextMenus.onClicked.addListener(async (info, tab) => {
  if (info.menuItemId !== MENU_ID || !isSupportedUrl(info.linkUrl)) {
    return;
  }
  try {
    await sendToFpm(chrome.runtime, info.linkUrl, tab?.title ?? "");
  } catch (err) {
    console.warn("FPM native host unavailable:", err?.message ?? err);
  }
});
