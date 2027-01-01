// SPDX-License-Identifier: GPL-3.0-or-later
// v11 B1 page cards: audio-guard.

(function () {
  window.FpmPages.mount([
["section",{"class":"card","id":"audio-guard-card","aria-labelledby":"audio-guard-heading","hidden":""},[
  ["div",{"class":"row"},[
    ["h2",{"id":"audio-guard-heading"},"Audio Guard"],
    ["button",{"id":"audio-guard-refresh","type":"button","aria-label":"Refresh Audio Guard readings"},"Refresh"]
  ]],
  ["p",{"id":"audio-guard-status","class":"status","role":"status"}],
  ["p",{"class":"cleanup-meta"},"State"],
  ["p",{},[
    ["strong",{"id":"audio-guard-state"},"Off"]
  ]],
  ["p",{"id":"audio-guard-detail","class":"note"}],
  ["p",{"id":"audio-guard-pause-status","class":"note","role":"status"}],
  ["p",{"id":"audio-guard-warning","class":"note","role":"alert","hidden":""}],
  ["p",{"class":"cleanup-meta"},"Default playback device"],
  ["p",{"id":"audio-guard-device"},"Unavailable"],
  ["p",{"class":"cleanup-meta"},"Connection"],
  ["p",{"id":"audio-guard-connection"},"Unavailable"],
  ["p",{"class":"cleanup-meta"},"Last event"],
  ["p",{"id":"audio-guard-last-event"},"No event yet this session."],
  ["p",{"class":"cleanup-meta"},"Journal"],
  ["p",{"id":"audio-guard-journal"}],
  ["p",{"class":"cleanup-meta"},"Earphone battery"],
  ["p",{},[
    ["strong",{"id":"audio-guard-battery-summary"},"Unavailable"]
  ]],
  ["p",{"id":"audio-guard-battery-parts","class":"note"}],
  ["p",{"id":"audio-guard-battery-unavailable","class":"note"}],
  ["div",{"class":"inline-controls"},[
    ["button",{"id":"audio-guard-pause-15","type":"button"},"Pause 15 min"],
    ["button",{"id":"audio-guard-pause-60","type":"button"},"Pause 1 h"],
    ["button",{"id":"audio-guard-pause","type":"button"},"Pause until restart"],
    ["button",{"id":"audio-guard-resume","type":"button"},"Resume"],
    ["button",{"id":"audio-guard-mute","type":"button"},"Mute now"],
    ["button",{"id":"audio-guard-restore","type":"button"},"Unmute all"],
    ["button",{"id":"audio-guard-undo","type":"button"},"Undo last"]
  ]],
  ["h3",{},"History"],
  ["div",{"class":"row"},[
    ["label",{"for":"audio-guard-history-filter"},"Filter"],
    ["select",{"id":"audio-guard-history-filter","aria-label":"Audio Guard history filter"}]
  ]],
  ["ul",{"id":"audio-guard-history","class":"cleanup-rows","aria-label":"Audio Guard history"}],
  ["p",{"id":"audio-guard-history-empty","class":"empty"},"No Audio Guard events yet this session."],
  ["h3",{},"Audio endpoints"],
  ["ul",{"id":"audio-guard-endpoints","class":"cleanup-rows","aria-label":"Audio endpoints"}],
  ["p",{"id":"audio-guard-endpoints-empty","class":"empty"}],
  ["h3",{},"Active audio apps"],
  ["ul",{"id":"audio-guard-sessions","class":"cleanup-rows","aria-label":"Active audio apps"}],
  ["p",{"id":"audio-guard-sessions-empty","class":"empty"}],
  ["h3",{},"Owned changes"],
  ["ul",{"id":"audio-guard-entries","class":"cleanup-rows","aria-label":"Owned audio changes"}],
  ["p",{"id":"audio-guard-entries-empty","class":"empty"}],
  ["h3",{},"Mode"],
  ["p",{"id":"audio-guard-mode-text","class":"note"}],
  ["div",{"class":"inline-controls"},[
    ["button",{"id":"audio-guard-mode-whole","type":"button"},"Whole system"],
    ["button",{"id":"audio-guard-mode-perapp","type":"button"},"Per app"]
  ]],
  ["h3",{},"Settings"],
  ["p",{},[
    ["label",{},[
      ["input",{"id":"audio-guard-autostart","type":"checkbox"}],
      " Start in the background at sign-in (FPM.exe --background)"
    ]]
  ]],
  ["p",{"id":"audio-guard-autostart-status","class":"note","role":"status"}],
  ["p",{},[
    ["label",{},[
      ["input",{"id":"audio-guard-notifications","type":"checkbox"}],
      " Audio Guard notifications"
    ]]
  ]],
  ["p",{"class":"note"},"Audio Guard notifications use FPM tray notifications. No sound is played."],
  ["p",{},[
    ["label",{},[
      ["input",{"id":"audio-guard-hotkey-enabled","type":"checkbox"}],
      " Global hotkey"
    ]]
  ]],
  ["p",{},[
    ["label",{},[
      "Shortcut ",
      ["input",{"id":"audio-guard-hotkey-text","type":"text","autocomplete":"off","spellcheck":"false","aria-label":"Audio Guard hotkey","value":"Ctrl+Alt+M"}]
    ]],
    ["button",{"id":"audio-guard-apply-hotkey","type":"button"},"Apply hotkey"]
  ]],
  ["p",{"id":"audio-guard-hotkey-error","class":"note","role":"alert","hidden":""}],
  ["p",{"id":"audio-guard-hotkey-status","class":"note","role":"status"}],
  ["h3",{},"Audio rules"],
  ["p",{"id":"audio-guard-rules-warning","class":"note","role":"alert","hidden":""}],
  ["ul",{"id":"audio-guard-rules","class":"cleanup-rows","aria-label":"Audio rules"}],
  ["p",{"id":"audio-guard-rules-empty","class":"empty"},"No audio rules are available."],
  ["h3",{},"Sound options"],
  ["p",{},[
    ["label",{},[
      ["input",{"id":"audio-guard-restore-reconnect","type":"checkbox"}],
      " Restore sound when earphones reconnect"
    ]]
  ]],
  ["p",{},[
    ["label",{},[
      "Reconnect restore delay in seconds ",
      ["input",{"id":"audio-guard-restore-delay","type":"number","min":"0","max":"60","step":"1","value":"0","aria-label":"Reconnect restore delay in seconds"}]
    ]],
    ["button",{"id":"audio-guard-save-delay","type":"button"},"Save restore delay"],
    ["span",{"class":"inline-controls","id":"audio-guard-delay-options","aria-label":"Restore delay options"}]
  ]],
  ["p",{},[
    ["label",{},[
      ["input",{"id":"audio-guard-memory","type":"checkbox"}],
      " Remember volume per device"
    ]]
  ]],
  ["p",{},[
    ["label",{},[
      ["input",{"id":"audio-guard-pause-media","type":"checkbox"}],
      " Pause media when earphones disconnect"
    ]]
  ]],
  ["p",{},[
    ["label",{},[
      "Safe volume cap percent ",
      ["input",{"id":"audio-guard-cap","type":"number","min":"5","max":"100","step":"1","value":"40","aria-label":"Safe volume cap percent"}]
    ]],
    ["button",{"id":"audio-guard-save-cap","type":"button"},"Save safe volume cap"],
    ["span",{"class":"inline-controls","id":"audio-guard-cap-options","aria-label":"Safe volume cap options"}]
  ]],
  ["h3",{},"Quiet hours"],
  ["p",{},[
    ["label",{},[
      ["input",{"id":"audio-guard-quiet-enabled","type":"checkbox"}],
      " Quiet hours"
    ]]
  ]],
  ["p",{},[
    ["label",{},[
      "Start ",
      ["input",{"id":"audio-guard-quiet-start","type":"time","value":"22:00","aria-label":"Quiet hours start"}]
    ]],
    ["label",{},[
      "End ",
      ["input",{"id":"audio-guard-quiet-end","type":"time","value":"07:00","aria-label":"Quiet hours end"}]
    ]]
  ]],
  ["fieldset",{},[
    ["legend",{},"Quiet hours weekdays"],
    ["label",{},[
      ["input",{"id":"audio-guard-quiet-day-0","type":"checkbox","aria-label":"Quiet hours Sunday"}],
      " Sun"
    ]],
    ["label",{},[
      ["input",{"id":"audio-guard-quiet-day-1","type":"checkbox","aria-label":"Quiet hours Monday"}],
      " Mon"
    ]],
    ["label",{},[
      ["input",{"id":"audio-guard-quiet-day-2","type":"checkbox","aria-label":"Quiet hours Tuesday"}],
      " Tue"
    ]],
    ["label",{},[
      ["input",{"id":"audio-guard-quiet-day-3","type":"checkbox","aria-label":"Quiet hours Wednesday"}],
      " Wed"
    ]],
    ["label",{},[
      ["input",{"id":"audio-guard-quiet-day-4","type":"checkbox","aria-label":"Quiet hours Thursday"}],
      " Thu"
    ]],
    ["label",{},[
      ["input",{"id":"audio-guard-quiet-day-5","type":"checkbox","aria-label":"Quiet hours Friday"}],
      " Fri"
    ]],
    ["label",{},[
      ["input",{"id":"audio-guard-quiet-day-6","type":"checkbox","aria-label":"Quiet hours Saturday"}],
      " Sat"
    ]],
    ["button",{"id":"audio-guard-save-quiet","type":"button"},"Save quiet hours"]
  ]],
  ["h3",{},"Per-app mode apps"],
  ["ul",{"id":"audio-guard-apps","class":"cleanup-rows","aria-label":"Per-app mode apps"}],
  ["p",{"id":"audio-guard-apps-empty","class":"empty"},"No audio apps are available."]
]]
  ]);
})();
