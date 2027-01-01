// SPDX-License-Identifier: GPL-3.0-or-later
// v11 B1 page cards: downloads.

(function () {
  window.FpmPages.mount([
["section",{"class":"card","id":"downloads-card","aria-label":"Downloads","hidden":""},[
  ["h2",{},"Downloads"],
  ["p",{"id":"downloads-summary","class":"note"},"The queue has not been read yet."],
  ["p",{"id":"downloads-restart-policy","class":"note"}],
  ["div",{"class":"inline-controls"},[
    ["button",{"id":"downloads-refresh","type":"button","aria-label":"Refresh download queue"},"Refresh queue"],
    ["button",{"id":"downloads-toggle-add","type":"button","aria-label":"Add download","aria-expanded":"false"},"Add download"],
    ["button",{"id":"downloads-toggle-integration","type":"button","aria-label":"Browser integration","aria-expanded":"false"},"Browser integration"]
  ]],
  ["div",{"class":"card","id":"downloads-unavailable-card","hidden":""},[
    ["h3",{},"Download engine unavailable"],
    ["p",{"id":"downloads-unavailable-text","class":"note"}]
  ]],
  ["div",{"class":"card","id":"downloads-add-panel","hidden":""},[
    ["h3",{},"Add download"],
    ["label",{"for":"downloads-add-url"},"Link (http, https or magnet)"],
    ["input",{"id":"downloads-add-url","type":"text","aria-label":"Download URL","autocomplete":"off","spellcheck":"false"}],
    ["label",{"for":"downloads-add-folder"},"Save folder"],
    ["input",{"id":"downloads-add-folder","type":"text","aria-label":"Download save folder","autocomplete":"off","spellcheck":"false"}],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"downloads-add-submit","type":"button","aria-label":"Queue download"},"Queue download"],
      ["button",{"id":"downloads-add-cancel","type":"button","aria-label":"Cancel add download"},"Cancel"]
    ]],
    ["p",{"id":"downloads-add-status","class":"status","role":"status"}]
  ]],
  ["ul",{"id":"downloads-queue","class":"cleanup-rows","aria-label":"Download queue"}],
  ["div",{"class":"card","id":"downloads-gates-card"},[
    ["h3",{},"Optional Downloads features"],
    ["p",{"id":"downloads-gates-summary","class":"note"}],
    ["p",{"id":"downloads-gates-note","class":"note"}]
  ]],
  ["div",{"class":"card","id":"downloads-integration-panel","hidden":""},[
    ["h3",{},"Browser integration"],
    ["p",{"id":"downloads-integration-summary","class":"note"}],
    ["p",{"id":"downloads-manifest-folder","class":"note"}],
    ["p",{"id":"downloads-host-unavailable","class":"note","hidden":""}],
    ["label",{"for":"downloads-extension-id"},"Chromium extension id"],
    ["input",{"id":"downloads-extension-id","type":"text","aria-label":"Chromium extension id","autocomplete":"off","spellcheck":"false"}],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"downloads-integration-refresh","type":"button","aria-label":"Refresh browser integration"},"Refresh"],
      ["button",{"id":"downloads-integration-install","type":"button","aria-label":"Install browser integration","disabled":""},"Install"],
      ["button",{"id":"downloads-integration-remove","type":"button","aria-label":"Remove browser integration"},"Remove"]
    ]],
    ["p",{"id":"downloads-integration-status","class":"status","role":"status"}],
    ["ul",{"id":"downloads-browsers","class":"cleanup-rows","aria-label":"Supported browsers"}]
  ]],
  ["p",{"id":"downloads-status","class":"status","role":"status"}]
]]
  ]);
})();
