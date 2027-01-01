// SPDX-License-Identifier: GPL-3.0-or-later
// v11 B1 page cards: startup.

(function () {
  window.FpmPages.mount([
["section",{"class":"card","id":"startup-card","aria-labelledby":"startup-heading","hidden":""},[
  ["h2",{"id":"startup-heading"},"Startup"],
  ["p",{"id":"startup-subtitle","class":"subtitle"},"Reading startup apps…"],
  ["div",{"class":"inline-controls"},[
    ["button",{"id":"startup-refresh","type":"button"},"Refresh startup apps"],
    ["select",{"id":"startup-filter","aria-label":"Filter startup apps","disabled":""},[
      ["option",{"value":"All"},"All"],
      ["option",{"value":"Enabled"},"Enabled"],
      ["option",{"value":"Disabled"},"Disabled"],
      ["option",{"value":"New"},"New"]
    ]],
    ["button",{"id":"startup-baseline","type":"button","disabled":""},"Set New baseline"],
    ["button",{"id":"startup-undo","type":"button","disabled":""},"Undo"],
    ["button",{"id":"startup-open-settings","type":"button"},"Open Windows startup settings"]
  ]],
  ["p",{"id":"startup-status","class":"status","role":"status"},"Not refreshed yet"],
  ["ul",{"id":"startup-apps","class":"cleanup-rows","aria-label":"Startup apps"}],
  ["p",{"id":"startup-empty","class":"empty","hidden":""},"No startup entry matches this filter"],
  ["p",{"id":"startup-note","class":"note"}]
]],
["section",{"class":"card","id":"boot-time-card","aria-labelledby":"boot-time-heading","hidden":""},[
  ["h2",{"id":"boot-time-heading"},"Boot time"],
  ["button",{"id":"boot-refresh","type":"button"},"Refresh boot time"],
  ["p",{"id":"boot-status","class":"status","role":"status"}],
  ["p",{"id":"boot-last","class":"status"}],
  ["p",{"id":"boot-availability","class":"status"}],
  ["p",{"id":"boot-average","class":"note"}],
  ["p",{"id":"boot-trend","class":"note"}],
  ["ul",{"id":"boot-samples","class":"cleanup-rows","aria-label":"Boot samples"}],
  ["p",{"id":"boot-source","class":"note"}]
]]
  ]);
})();
