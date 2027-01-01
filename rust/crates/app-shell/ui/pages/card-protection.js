// SPDX-License-Identifier: GPL-3.0-or-later
// v11 B1 page cards: protection.

(function () {
  window.FpmPages.mount([
["section",{"class":"card","id":"restore-card","aria-labelledby":"restore-heading","hidden":""},[
  ["div",{"class":"row"},[
    ["h2",{"id":"restore-heading"},"Restore"],
    ["button",{"id":"restore-refresh","type":"button"},"Refresh"]
  ]],
  ["div",{"class":"inline-controls"},[
    ["button",{"id":"restore-tab-defaults","type":"button","aria-pressed":"true"},"Default settings"],
    ["button",{"id":"restore-tab-timeline","type":"button","aria-pressed":"false"},"Undo & recovery"]
  ]],
  ["p",{"id":"restore-status","class":"status","role":"status"},"Not loaded."],
  ["div",{"id":"restore-defaults-panel"},[
    ["h3",{},"These default settings were changed"],
    ["p",{"id":"restore-recommendation","class":"status"}],
    ["p",{"id":"restore-summary","class":"note"}],
    ["p",{"id":"restore-changed","class":"note"}],
    ["ul",{"id":"restore-defaults-list","class":"cleanup-rows","aria-label":"Default settings list"}],
    ["div",{"id":"restore-default-confirm","hidden":""},[
      ["p",{"id":"restore-default-confirm-text"}],
      ["div",{"class":"inline-controls"},[
        ["button",{"id":"restore-default-confirm-no","type":"button"},"Cancel"],
        ["button",{"id":"restore-default-confirm-yes","type":"button"},"Restore proxy"]
      ]]
    ]]
  ]],
  ["div",{"id":"restore-timeline-panel","hidden":""},[
    ["label",{"for":"restore-timeline-filter"},"Restore timeline filter"],
    ["select",{"id":"restore-timeline-filter","aria-label":"Restore timeline filter"}],
    ["label",{"for":"restore-timeline-date"},"Restore timeline date filter"],
    ["select",{"id":"restore-timeline-date","aria-label":"Restore timeline date filter"}],
    ["p",{"id":"restore-timeline-summary","class":"status","role":"status"}],
    ["ul",{"id":"restore-timeline-list","class":"cleanup-rows","aria-label":"Activity timeline list"}]
  ]],
  ["div",{"id":"restore-points-wrap"},[
    ["h3",{},"Restore points"],
    ["p",{"id":"restore-last-point","class":"note"}],
    ["p",{"id":"restore-point-status","class":"status","role":"status"}],
    ["p",{"id":"restore-protection-off","class":"note","hidden":""},"System Protection is off. Turn it on in System Protection settings before relying on restore points."],
    ["ul",{"id":"restore-points-list","class":"cleanup-rows","aria-label":"Restore points list"}],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"restore-create-point","type":"button"},"Create restore point now"],
      ["button",{"id":"restore-open-protection","type":"button"},"Open System Protection"],
      ["button",{"id":"restore-open-restore","type":"button"},"Open System Restore"]
    ]],
    ["div",{"id":"restore-confirm","hidden":""},[
      ["p",{},"Create a restore point?"],
      ["p",{"class":"note"},"Windows will ask for administrator approval. FPM only requests the restore point; Windows creates it."],
      ["div",{"class":"inline-controls"},[
        ["button",{"id":"restore-confirm-no","type":"button"},"Cancel"],
        ["button",{"id":"restore-confirm-yes","type":"button"},"Confirm"]
      ]]
    ]]
  ]]
]],
["section",{"class":"card","id":"troubleshoot-card","aria-labelledby":"troubleshoot-heading","hidden":""},[
  ["div",{"class":"row"},[
    ["h2",{"id":"troubleshoot-heading"},"Troubleshoot"],
    ["button",{"id":"troubleshoot-refresh","type":"button"},"Refresh"]
  ]],
  ["div",{"id":"troubleshoot-categories","class":"inline-controls","role":"group","aria-label":"Troubleshoot categories"},[
    ["button",{"type":"button","data-category":"Internet","aria-pressed":"true"},"Internet"],
    ["button",{"type":"button","data-category":"Windows Update","aria-pressed":"false"},"Windows Update"],
    ["button",{"type":"button","data-category":"Taskbar","aria-pressed":"false"},"Taskbar"],
    ["button",{"type":"button","data-category":"System files","aria-pressed":"false"},"System files"],
    ["button",{"type":"button","data-category":"Audio","aria-pressed":"false"},"Devices"],
    ["button",{"type":"button","data-category":"Disk","aria-pressed":"false"},"Disk"],
    ["button",{"type":"button","data-category":"FPM","aria-pressed":"false"},"FPM"]
  ]],
  ["p",{"id":"troubleshoot-status","class":"status","role":"status"},"Choose a fix to see exactly what it will run."],
  ["ul",{"id":"troubleshoot-fixes","class":"cleanup-rows","aria-label":"Troubleshoot fixes list"}],
  ["div",{"id":"troubleshoot-confirm","hidden":""},[
    ["h3",{"id":"troubleshoot-selected-title"},"Choose a fix"],
    ["p",{"id":"troubleshoot-selected-explanation","class":"note"},"Choose a category, then review one fix."],
    ["p",{"id":"troubleshoot-selected-preview","class":"note"},"No fix is selected."],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"troubleshoot-cancel","type":"button"},"Cancel"],
      ["button",{"id":"troubleshoot-confirm-run","type":"button"},"Confirm and run"]
    ]]
  ]],
  ["p",{"id":"troubleshoot-result","class":"status","role":"status"},"No troubleshoot action has been run."]
]],
["section",{"class":"card","id":"protection-card","aria-labelledby":"protection-heading","hidden":""},[
  ["div",{"class":"row"},[
    ["h2",{"id":"protection-heading"},"Protection"],
    ["button",{"id":"protection-refresh","type":"button"},"Refresh status"]
  ]],
  ["div",{"id":"protection-banner","hidden":""},[
    ["h3",{"id":"protection-banner-title"}],
    ["p",{"id":"protection-banner-detail","class":"status"}],
    ["button",{"id":"protection-banner-action","type":"button"}]
  ]],
  ["p",{"id":"protection-status","class":"status","role":"status"},"Not checked yet."],
  ["h3",{},"Windows Defender"],
  ["p",{"id":"protection-defender-detail","class":"note"}],
  ["div",{"class":"inline-controls"},[
    ["button",{"id":"protection-quick-scan","type":"button"},"Quick Scan"],
    ["button",{"id":"protection-quick-cancel","type":"button","disabled":""},"Cancel"]
  ]],
  ["p",{"id":"protection-quick-status","class":"status","role":"status"}],
  ["p",{"id":"protection-quick-elapsed","class":"note"}],
  ["ul",{"id":"protection-quick-history","class":"cleanup-rows","aria-label":"Quick scan history"}],
  ["h3",{},"Windows Update"],
  ["p",{"id":"protection-update-detail","class":"note"}],
  ["button",{"id":"protection-check-updates","type":"button"},"Check updates"],
  ["h3",{},"App pop-ups"],
  ["p",{"id":"protection-popup-summary","class":"status","role":"status"},"Scan to list apps that currently own visible windows."],
  ["div",{"class":"inline-controls"},[
    ["button",{"id":"protection-popup-scan","type":"button"},"Scan open windows"],
    ["button",{"id":"protection-popup-settings","type":"button"},"Notification settings"],
    ["button",{"id":"protection-popup-clear","type":"button"},"Clear sighting history"]
  ]],
  ["ul",{"id":"protection-popup-list","class":"cleanup-rows","aria-label":"Popup apps"}],
  ["div",{"id":"protection-allowed-wrap","hidden":""},[
    ["h4",{},"Allowed apps"],
    ["ul",{"id":"protection-allowed-list","class":"cleanup-rows","aria-label":"Allowed popup apps"}]
  ]],
  ["h3",{},"Hosts file"],
  ["p",{"id":"protection-hosts-path","class":"note"}],
  ["label",{"for":"protection-hosts-input"},"Comma- or newline-separated domains, e.g. ads.example.com"],
  ["input",{"id":"protection-hosts-input","type":"text","aria-label":"Comma- or newline-separated domains, e.g. ads.example.com"}],
  ["div",{"class":"inline-controls"},[
    ["button",{"id":"protection-hosts-apply","type":"button"},"Block domains"],
    ["button",{"id":"protection-hosts-remove","type":"button"},"Remove block"]
  ]],
  ["p",{"id":"protection-hosts-status","class":"status","role":"status"}],
  ["h3",{},"Network and speed"],
  ["p",{"id":"protection-network-summary","class":"status","role":"status"}],
  ["div",{"class":"inline-controls"},[
    ["button",{"id":"protection-network-diag","type":"button"},"Test Network"],
    ["button",{"id":"protection-flush-dns","type":"button"},"Flush DNS"]
  ]],
  ["label",{"for":"protection-speed-endpoint"},"Absolute http(s) URL that returns bytes for the download test"],
  ["input",{"id":"protection-speed-endpoint","type":"text","aria-label":"Absolute http(s) URL that returns bytes for the download test"}],
  ["div",{"class":"inline-controls"},[
    ["button",{"id":"protection-speed-test","type":"button"},"Speed test"]
  ]],
  ["p",{"id":"protection-speed-result","class":"status","role":"status"}],
  ["h3",{},"Browser and taskbar"],
  ["p",{"id":"protection-browser-name","class":"note"}],
  ["div",{"class":"inline-controls"},[
    ["button",{"id":"protection-browser-settings","type":"button"},"Default browser protection"],
    ["button",{"id":"protection-restore-apps","type":"button"},"Restore default apps"],
    ["button",{"id":"protection-taskbar","type":"button"},"Taskbar repair"]
  ]]
]]
  ]);
})();
