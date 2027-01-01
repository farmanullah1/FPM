// SPDX-License-Identifier: GPL-3.0-or-later
// v11 B1 page cards: process.

(function () {
  window.FpmPages.mount([
["section",{"class":"card","id":"process-card","aria-labelledby":"process-heading","hidden":""},[
  ["h2",{"id":"process-heading"},"Process"],
  ["p",{"class":"subtitle"},"End apps you don't need to free memory"],
  ["div",{"class":"segmented","role":"group","aria-label":"Process tabs"},[
    ["button",{"id":"process-tab-apps","type":"button","aria-pressed":"true","aria-label":"Apps tab"},"Apps"],
    ["button",{"id":"process-tab-background","type":"button","aria-pressed":"false","aria-label":"Background tab"},"Background"],
    ["button",{"id":"process-tab-memory","type":"button","aria-pressed":"false","aria-label":"Memory tab"},"Memory"]
  ]],
  ["p",{},[
    ["button",{"id":"process-refresh","type":"button"},"Refresh processes"]
  ]],
  ["p",{"id":"process-status","class":"status","role":"status"},"Not refreshed yet"],
  ["div",{"id":"process-apps-panel"},[
    ["p",{"id":"process-summary","class":"status"},"Reading running applications…"],
    ["div",{"class":"inline-controls"},[
      ["input",{"id":"process-search","type":"text","placeholder":"Search by name","aria-label":"Search processes","autocomplete":"off","spellcheck":"false"}],
      ["select",{"id":"process-sort","aria-label":"Sort processes"},[
        ["option",{"value":"Memory"},"Memory"],
        ["option",{"value":"CPU"},"CPU"],
        ["option",{"value":"Name"},"Name"]
      ]]
    ]],
    ["h3",{},"End these apps if needed"],
    ["ul",{"id":"process-suggested","class":"cleanup-rows","aria-label":"Suggested apps to end"}],
    ["p",{"id":"process-suggested-empty","class":"empty","hidden":""},"No suggested app matches this search"],
    ["h3",{},"All apps"],
    ["ul",{"id":"process-all","class":"cleanup-rows","aria-label":"All running apps"}],
    ["p",{"id":"process-apps-empty","class":"empty","hidden":""},"No running app matches this search"]
  ]],
  ["div",{"id":"process-background-panel","hidden":""},[
    ["p",{"class":"note"},"Processes running without a window. System processes are never listed here."],
    ["ul",{"id":"process-background","class":"cleanup-rows","aria-label":"Background processes"}],
    ["p",{"id":"process-background-empty","class":"empty","hidden":""},"No background process matches this search"]
  ]],
  ["div",{"id":"process-confirm","class":"cleanup-approval","hidden":""},[
    ["p",{"id":"process-confirm-prompt","class":"status","role":"status"}],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"process-keep","type":"button"},"Keep the app running"],
      ["button",{"id":"process-end-confirm","type":"button"},"End task"]
    ]]
  ]],
  ["div",{"id":"memory-panel","hidden":""},[
    ["h2",{"id":"memory-title"},"Memory Care"],
    ["p",{"id":"memory-subtitle","class":"subtitle"},"Real diagnostics, memory pressure metrics, and non-destructive per-application relief."],
    ["p",{},[
      ["button",{"id":"memory-refresh","type":"button"},"Refresh"]
    ]],
    ["p",{"id":"memory-status","class":"status","role":"status"}],
    ["h3",{"id":"memory-system-heading"},"System Memory"],
    ["p",{"id":"memory-total","class":"cleanup-meta"},"-"],
    ["progress",{"id":"memory-load-bar","max":"100","value":"0","aria-label":"Memory load"}],
    ["p",{"id":"memory-available","class":"cleanup-meta"},"-"],
    ["p",{"id":"memory-commit","class":"cleanup-meta"},"-"],
    ["p",{"class":"cleanup-meta"},[
      ["span",{"id":"memory-pressure-label"},"Pressure Level:"],
      ["strong",{"id":"memory-pressure"},"Healthy"]
    ]],
    ["p",{"id":"memory-pressure-description","class":"note"}],
    ["p",{"id":"memory-relief-report","class":"status","role":"status","hidden":""}],
    ["h3",{"id":"memory-relief-heading"},"Applications & Memory Relief"],
    ["p",{"id":"memory-relief-subtitle","class":"subtitle"},"Select user applications to close gracefully. Saves unsaved work first."],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"memory-select-safe","type":"button"},"Select Safe"],
      ["button",{"id":"memory-clear","type":"button"},"Clear"],
      ["button",{"id":"memory-close","type":"button"},"Close Selected"]
    ]],
    ["div",{"class":"memory-columns","aria-hidden":"true"},[
      ["span",{"id":"memory-col-working","title":"Working set (physical RAM used)"},"Working set"],
      ["span",{"id":"memory-col-private","title":"Private committed bytes"},"Private bytes"]
    ]],
    ["ul",{"id":"memory-rows","class":"cleanup-rows","aria-label":"Applications and memory relief"}],
    ["p",{"id":"memory-empty","class":"empty","hidden":""},"No applications with a window are listed."],
    ["p",{"id":"memory-note","class":"note"},"System and security processes are protected and cannot be closed."],
    ["div",{"id":"memory-confirm","class":"cleanup-approval","hidden":""},[
      ["h3",{"id":"memory-confirm-title"},"Close Selected Applications"],
      ["p",{"id":"memory-confirm-message","class":"status","role":"status"}],
      ["div",{"class":"inline-controls"},[
        ["button",{"id":"memory-confirm-cancel","type":"button"},"Cancel"],
        ["button",{"id":"memory-confirm-ok","type":"button"},"Close applications"]
      ]]
    ]]
  ]]
]]
  ]);
})();
