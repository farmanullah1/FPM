// SPDX-License-Identifier: GPL-3.0-or-later
// v11 B1 page cards: health.

(function () {
  window.FpmPages.mount([
["section",{"class":"card","id":"health-score-card","aria-labelledby":"health-score-heading","hidden":""},[
  ["div",{"class":"row"},[
    ["h2",{"id":"health-score-heading"},"Health score"],
    ["strong",{"id":"health-score-value","class":"health-score-value"},"--"]
  ]],
  ["p",{"id":"health-score-band","class":"status"},"Health score unavailable"],
  ["p",{"id":"health-score-summary","class":"note"}],
  ["p",{"id":"health-score-message","class":"note"}],
  ["ul",{"id":"health-score-factors","class":"cleanup-rows","aria-label":"Health score factors"}],
  ["div",{"class":"inline-controls"},[
    ["button",{"id":"health-score-refresh","type":"button"},"Refresh score"]
  ]],
  ["p",{"id":"health-score-status","class":"status","role":"status"}]
]],
["section",{"class":"card","id":"health-check-card","aria-labelledby":"health-check-heading","hidden":""},[
  ["h2",{"id":"health-check-heading"},"Health check"],
  ["p",{"class":"subtitle"},"Seven read-only checks. Every stage is reported separately and marks Unavailable with its reason when a source cannot be read."],
  ["p",{"id":"health-check-previous","class":"note"}],
  ["div",{"class":"inline-controls"},[
    ["button",{"id":"health-check-run","type":"button"},"Run health check"],
    ["button",{"id":"health-check-cancel","type":"button","hidden":""},"Cancel"],
    ["button",{"id":"health-check-optimize","type":"button","disabled":""},"Optimize now"],
    ["button",{"id":"health-check-export","type":"button","disabled":""},"Export report"],
    ["button",{"id":"health-open-window","type":"button"},"Open window"]
  ]],
  ["p",{"id":"health-check-status","class":"status","role":"status"},"Not checked yet."],
  ["p",{"class":"note"},"Cancel stops the check at the next stage boundary and marks the report Incomplete. Network reports Unavailable because the network allow-list allows no probe."],
  ["ul",{"id":"health-check-stages","class":"cleanup-rows","aria-label":"Health check stages"}],
  ["div",{"id":"health-check-verdict","hidden":""},[
    ["h3",{"id":"health-check-verdict-title"}],
    ["p",{"id":"health-check-verdict-subtitle","class":"status","role":"status"}],
    ["p",{"id":"health-check-verdict-badge","class":"note"}]
  ]],
  ["ul",{"id":"health-check-cards","class":"cleanup-rows","aria-label":"Health check result cards"}],
  ["div",{"id":"health-check-report","hidden":""},[
    ["h3",{},"Report"],
    ["p",{"id":"health-check-report-summary","class":"status","role":"status"}],
    ["p",{"id":"health-check-export-status","class":"status","role":"status"}]
  ]]
]]
  ]);
})();
