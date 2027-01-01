// SPDX-License-Identifier: GPL-3.0-or-later
// v11 B1 page cards: apps.

(function () {
  window.FpmPages.mount([
["section",{"class":"card","id":"apps-hub-card","aria-labelledby":"apps-hub-heading","hidden":""},[
  ["div",{"class":"card-head"},[
    ["h2",{"id":"apps-hub-heading"},"Apps"],
    ["button",{"id":"apps-hub-refresh","type":"button","hidden":""},"Refresh apps"]
  ]],
  ["p",{"id":"apps-hub-subtitle","class":"note"},"Processes, installed apps, startup and updates"],
  ["p",{"id":"apps-hub-summary","class":"status","role":"status"},"Reading running applications…"],
  ["ul",{"id":"apps-hub-rows","class":"plain-list"}]
]],
["section",{"class":"card","id":"deep-uninstall-card","aria-labelledby":"deep-uninstall-heading","hidden":""},[
  ["div",{"class":"card-head"},[
    ["h2",{"id":"deep-uninstall-heading"},"Deep uninstall"],
    ["button",{"id":"deep-uninstall-refresh","type":"button"},"Refresh app list"]
  ]],
  ["p",{"id":"deep-uninstall-status","class":"status","role":"status"}],
  ["p",{"id":"deep-uninstall-installed-summary","class":"note"},"Reading installed applications…"],
  ["label",{"for":"deep-uninstall-search"},"Search installed apps"],
  ["input",{"id":"deep-uninstall-search","type":"search","aria-label":"Search installed apps"}],
  ["label",{"for":"deep-uninstall-sort"},"Sort apps"],
  ["select",{"id":"deep-uninstall-sort","aria-label":"Sort installed apps"},[
    ["option",{"value":"Size"},"Size"],
    ["option",{"value":"Install date"},"Install date"],
    ["option",{"value":"Last used"},"Last used"]
  ]],
  ["label",{},[
    ["input",{"id":"deep-uninstall-rarely","type":"checkbox"}],
    " Rarely used only"
  ]],
  ["p",{"id":"deep-uninstall-usage-hint","class":"note"}],
  ["ul",{"id":"deep-uninstall-apps","class":"plain-list"}],
  ["div",{"id":"deep-uninstall-details","hidden":""},[
    ["h3",{"id":"deep-uninstall-details-name"},"Details"],
    ["p",{"id":"deep-uninstall-details-lines","class":"note"}],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"deep-uninstall-details-open","type":"button"},"Open install folder"],
      ["button",{"id":"deep-uninstall-details-leftovers","type":"button"},"Leftovers"],
      ["button",{"id":"deep-uninstall-details-uninstall","type":"button"},"Uninstall"],
      ["button",{"id":"deep-uninstall-details-close","type":"button"},"Close"]
    ]]
  ]],
  ["p",{"id":"deep-uninstall-store-summary","class":"note"},"Reading Store/MSIX packages…"],
  ["ul",{"id":"deep-uninstall-store","class":"plain-list"}],
  ["h3",{},"Leftovers"],
  ["label",{"for":"leftovers-name"},"Application name for leftover scan"],
  ["input",{"id":"leftovers-name","type":"text","aria-label":"Application name for leftover scan"}],
  ["button",{"id":"leftovers-scan","type":"button"},"Scan leftovers"],
  ["button",{"id":"leftovers-export","type":"button"},"Export registry backup"],
  ["button",{"id":"leftovers-clean","type":"button","disabled":""},"Clean selected leftovers"],
  ["div",{"id":"leftovers-confirm","class":"confirm-bar","hidden":""},[
    ["p",{"id":"leftovers-confirm-text"},"Folders go to the Recycle Bin and registry keys are backed up first."],
    ["button",{"id":"leftovers-confirm-yes","type":"button"},"Confirm clean"],
    ["button",{"id":"leftovers-confirm-no","type":"button"},"Cancel"]
  ]],
  ["p",{"id":"leftovers-summary","class":"note"},"Scan for orphaned folders and registry remnants of uninstalled applications."],
  ["ul",{"id":"leftovers-list","class":"plain-list"}]
]],
["section",{"class":"card","id":"app-updates-card","aria-labelledby":"app-updates-heading","hidden":""},[
  ["div",{"class":"card-head"},[
    ["h2",{"id":"app-updates-heading"},"App updates"],
    ["button",{"id":"app-updates-scan","type":"button"},"Scan for updates"]
  ]],
  ["p",{"id":"app-updates-status","class":"status","role":"status"}],
  ["p",{"id":"app-updates-summary","class":"note"},"Check winget for available app updates. Nothing is updated automatically."],
  ["p",{"id":"app-updates-unavailable","class":"note","hidden":""}],
  ["ul",{"id":"app-updates-rows","class":"plain-list"}],
  ["p",{"id":"app-updates-selection","class":"note"},"Nothing selected"],
  ["button",{"id":"app-updates-run","type":"button","disabled":""},"Update selected apps"]
]]
  ]);
})();
