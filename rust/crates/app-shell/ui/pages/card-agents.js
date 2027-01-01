// SPDX-License-Identifier: GPL-3.0-or-later
// v11 B1 page cards: agents.

(function () {
  window.FpmPages.mount([
["section",{"class":"card","id":"agents-card","aria-labelledby":"agents-heading","hidden":""},[
  ["div",{"class":"row"},[
    ["h2",{"id":"agents-heading"},"Agent management"],
    ["button",{"id":"agents-refresh","type":"button"},"Refresh"]
  ]],
  ["p",{"id":"agents-status","class":"status","role":"status"},"Measuring the installed agents and IDEs…"],
  ["h3",{},"Agent Security Sandbox"],
  ["p",{"id":"agents-sandbox-status","class":"status"}],
  ["p",{"id":"agents-sandbox-reason","class":"note"}],
  ["p",{"id":"agents-sandbox-guidance","class":"note"}],
  ["p",{"id":"agents-sandbox-options","class":"note"}],
  ["p",{"id":"agents-edition","class":"note"}],
  ["div",{"class":"inline-controls"},[
    ["button",{"id":"agents-create-sandbox","type":"button"},"Create sandbox and deploy"],
    ["button",{"id":"agents-enable-sandbox","type":"button","hidden":""},"Enable Windows Sandbox"],
    ["button",{"id":"agents-open-features","type":"button"},"Open Windows Features"],
    ["button",{"id":"agents-open-folder","type":"button"},"Sandbox folder"],
    ["span",{"id":"agents-restart-note","class":"note"},"Restart Windows after enabling the optional feature."]
  ]],
  ["div",{"id":"agents-enable-confirm","hidden":""},[
    ["p",{},"Enable Windows Sandbox?"],
    ["p",{"class":"note"},"FPM will ask Windows to enable the Containers-DisposableClientVM optional feature with DISM. Windows will request administrator permission. The command does not restart Windows; you must restart before the sandbox can run."],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"agents-enable-cancel","type":"button"},"Cancel"],
      ["button",{"id":"agents-enable-confirm-yes","type":"button"},"Confirm"]
    ]]
  ]],
  ["div",{"id":"agents-deploy-confirm","hidden":""},[
    ["p",{"id":"agents-deploy-confirm-title"},"Create a Windows Sandbox for this agent?"],
    ["p",{"id":"agents-deploy-confirm-body","class":"note"}],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"agents-deploy-cancel","type":"button"},"Cancel"],
      ["button",{"id":"agents-deploy-confirm-yes","type":"button"},"Confirm"]
    ]]
  ]],
  ["h3",{},"Detected AI agents & IDEs"],
  ["p",{"id":"agents-summary","class":"note"}],
  ["p",{"class":"note"},"Version, running state, supported temporary files and startup state come from this PC. Nothing is started, stopped or removed here."],
  ["div",{"class":"inline-controls"},[
    ["label",{"for":"agents-budget"},"Temporary files budget (GB)"],
    ["select",{"id":"agents-budget","aria-label":"Space for agent temporary files in gigabytes"}]
  ]],
  ["p",{"id":"agents-cache-budget","class":"note"}],
  ["p",{"id":"agents-cache-alert","class":"note"}],
  ["div",{"id":"agents-empty","hidden":""},[
    ["p",{},[
      ["strong",{},"No supported agents detected"]
    ]],
    ["p",{"id":"agents-empty-text","class":"note"}],
    ["button",{"id":"agents-refresh-empty","type":"button"},"Refresh discovery"]
  ]],
  ["ul",{"id":"agents-list","class":"cleanup-rows","aria-label":"Detected AI agents list"}],
  ["h3",{},"Agent footprint report"],
  ["p",{"class":"note"},"Read-only: startup entries, scheduled tasks, folder sizes and listening-port ownership."],
  ["p",{"id":"agents-footprint-summary","class":"note"}],
  ["button",{"id":"agents-export","type":"button"},"Export redacted Markdown"],
  ["h4",{},"Starts with Windows"],
  ["ul",{"id":"agents-startup-list","class":"cleanup-rows","aria-label":"Agent startup entries list"}],
  ["h4",{},"Scheduled tasks owned by agents"],
  ["ul",{"id":"agents-tasks-list","class":"cleanup-rows","aria-label":"Agent scheduled tasks list"}],
  ["h4",{},"Folders they write to (sizes only)"],
  ["ul",{"id":"agents-folders-list","class":"cleanup-rows","aria-label":"Agent folders list"}],
  ["h4",{},"Local listening ports owned by agent processes"],
  ["ul",{"id":"agents-ports-list","class":"cleanup-rows","aria-label":"Agent ports list"}],
  ["ul",{"id":"agents-notes-list","class":"cleanup-rows","aria-label":"Agent notes list"}]
]]
  ]);
})();
