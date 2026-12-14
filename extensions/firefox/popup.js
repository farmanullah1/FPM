// SPDX-License-Identifier: GPL-3.0-or-later
import { isSupportedUrl, sendToFpm } from "./shared/native-bridge.js";

const button = document.getElementById("sendBtn");
const status = document.getElementById("status");

button.addEventListener("click", async () => {
  status.textContent = "Sending...";
  try {
    const [tab] = await browser.tabs.query({ active: true, currentWindow: true });
    if (!tab?.url || !isSupportedUrl(tab.url)) {
      status.textContent = "Only http and https pages can be sent to FPM.";
      return;
    }
    const response = await sendToFpm(browser.runtime, tab.url, tab.title ?? "");
    status.textContent = response?.ok
      ? `Queued in FPM (${response.id ?? "ok"}).`
      : (response?.error ?? "FPM did not accept the request.");
  } catch (err) {
    status.textContent = `FPM native host unavailable: ${err?.message ?? err}`;
  }
});
