// SPDX-License-Identifier: GPL-3.0-or-later
// v11 B1 page cards: toolbox.

(function () {
  window.FpmPages.mount([
["section",{"class":"card","id":"toolbox-card","aria-labelledby":"toolbox-heading","hidden":""},[
  ["div",{"class":"card-head"},[
    ["h2",{"id":"toolbox-heading"},"Toolbox"]
  ]],
  ["p",{"class":"subtitle"},"Everyday utilities and the desktop-toolbar controls."],
  ["div",{"class":"row"},[
    ["label",{"for":"toolbox-floating-toolbar"},"Show floating toolbar"],
    ["input",{"id":"toolbox-floating-toolbar","type":"checkbox","aria-label":"Show floating toolbar"}]
  ]],
  ["p",{"id":"toolbox-toolbar-note","class":"note"}],
  ["div",{"class":"row"},[
    ["label",{"for":"toolbox-text-selection"},"Text selection toolbar"],
    ["input",{"id":"toolbox-text-selection","type":"checkbox","aria-label":"Text selection toolbar"}]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"toolbox-shortcut"},"Capture & Act shortcut"],
    ["input",{"id":"toolbox-shortcut","type":"text","autocomplete":"off","spellcheck":"false","aria-label":"Capture and Act shortcut"}]
  ]],
  ["div",{"class":"row"},[
    ["button",{"id":"toolbox-shortcut-record","type":"button"},"Record shortcut"],
    ["button",{"id":"toolbox-shortcut-clear","type":"button"},"Clear shortcut"]
  ]],
  ["p",{"id":"toolbox-shortcut-status","class":"status","role":"status"}],
  ["h3",{},"Tools"],
  ["div",{"id":"toolbox-categories","class":"chip-row","role":"group","aria-label":"Tool categories"}],
  ["div",{"id":"toolbox-tools","class":"toolbox-grid"}],
  ["div",{"class":"row"},[
    ["button",{"id":"toolbox-restore-hidden","type":"button"},"Restore hidden tools"],
    ["span",{"id":"toolbox-hidden-count","class":"note"}]
  ]],
  ["p",{"id":"toolbox-status","class":"status","role":"status"}]
]],
["section",{"class":"card","id":"toolbox-layout-card","aria-labelledby":"toolbox-layout-heading","hidden":""},[
  ["div",{"class":"card-head"},[
    ["h2",{"id":"toolbox-layout-heading"},"Toolbar layout"]
  ]],
  ["p",{"class":"subtitle"},"One ring plus up to three metric lines. Reorder, toggle, reset or exchange the layout file."],
  ["p",{"id":"toolbox-layout-preview","class":"note"}],
  ["ul",{"id":"toolbox-layout-list","class":"plain-list","aria-label":"Toolbar layout entries"}],
  ["div",{"class":"dialog-actions"},[
    ["button",{"id":"toolbox-layout-reset","type":"button"},"Reset layout"],
    ["button",{"id":"toolbox-layout-export","type":"button"},"Export layout"],
    ["button",{"id":"toolbox-layout-import","type":"button"},"Import layout"]
  ]],
  ["p",{"id":"toolbox-layout-status","class":"status","role":"status"}]
]]
  ]);
})();
