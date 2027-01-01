// SPDX-License-Identifier: GPL-3.0-or-later
// v11 B1 page cards: capture.

(function () {
  window.FpmPages.mount([
["section",{"class":"card","id":"capture-card","aria-labelledby":"capture-heading","hidden":""},[
  ["div",{"class":"card-head"},[
    ["h2",{"id":"capture-heading"},"Capture & Act"]
  ]],
  ["p",{"class":"subtitle"},"Capture a region, read text, pick colors and measure — locally on this PC."],
  ["div",{"id":"capture-tabs","class":"chip-row","role":"tablist","aria-label":"Capture & Act tools"}],
  ["div",{"id":"capture-panel-circle-to-act","class":"capture-panel","role":"tabpanel","hidden":""},[
    ["p",{"id":"capture-region-hint","class":"note"}],
    ["div",{"class":"row"},[
      ["button",{"id":"capture-region-start","type":"button"},"Capture region"],
      ["button",{"id":"capture-region-cancel","type":"button"},"Cancel capture"]
    ]],
    ["p",{"id":"capture-region-status","class":"status","role":"status"}]
  ]],
  ["div",{"id":"capture-panel-text-cleaner","class":"capture-panel","role":"tabpanel","hidden":""},[
    ["div",{"class":"row"},[
      ["label",{"for":"capture-clean-input"},"Text"],
      ["textarea",{"id":"capture-clean-input","rows":"4","aria-label":"Text to clean"}]
    ]],
    ["div",{"class":"row"},[
      ["label",{"for":"capture-clean-breaks"},"Remove line breaks"],
      ["input",{"id":"capture-clean-breaks","type":"checkbox"}]
    ]],
    ["div",{"class":"row"},[
      ["label",{"for":"capture-clean-spaces"},"Collapse spaces"],
      ["input",{"id":"capture-clean-spaces","type":"checkbox","checked":""}]
    ]],
    ["div",{"class":"row"},[
      ["label",{"for":"capture-clean-case"},"Letter case"],
      ["select",{"id":"capture-clean-case"},[
        ["option",{"value":"Keep"},"Unchanged"],
        ["option",{"value":"Upper"},"UPPERCASE"],
        ["option",{"value":"Lower"},"lowercase"],
        ["option",{"value":"Title"},"Title Case"]
      ]]
    ]],
    ["div",{"class":"row"},[
      ["button",{"id":"capture-clean-run","type":"button"},"Clean text"]
    ]],
    ["textarea",{"id":"capture-clean-output","rows":"4","readonly":"","aria-label":"Cleaned text"}],
    ["p",{"id":"capture-clean-status","class":"status","role":"status"}]
  ]],
  ["div",{"id":"capture-panel-unit-converter","class":"capture-panel","role":"tabpanel","hidden":""},[
    ["div",{"class":"row"},[
      ["label",{"for":"capture-unit-category"},"Category"],
      ["select",{"id":"capture-unit-category"}]
    ]],
    ["div",{"class":"row"},[
      ["label",{"for":"capture-unit-from"},"From"],
      ["select",{"id":"capture-unit-from"}]
    ]],
    ["div",{"class":"row"},[
      ["label",{"for":"capture-unit-to"},"To"],
      ["select",{"id":"capture-unit-to"}]
    ]],
    ["div",{"class":"row"},[
      ["label",{"for":"capture-unit-input"},"Value"],
      ["input",{"id":"capture-unit-input","type":"text","inputmode":"decimal","autocomplete":"off","aria-label":"Unit value"}]
    ]],
    ["div",{"class":"row"},[
      ["button",{"id":"capture-unit-run","type":"button"},"Convert"],
      ["strong",{"id":"capture-unit-result"}]
    ]],
    ["p",{"id":"capture-unit-status","class":"status","role":"status"}]
  ]],
  ["div",{"id":"capture-panel-color-picker","class":"capture-panel","role":"tabpanel","hidden":""},[
    ["p",{"id":"capture-color-hint","class":"note"}],
    ["div",{"class":"row"},[
      ["button",{"id":"capture-color-button","type":"button"},"Pick color from screen"]
    ]],
    ["p",{"id":"capture-color-hex","class":"status","aria-label":"HEX value"}],
    ["p",{"id":"capture-color-rgb","class":"status","aria-label":"RGB value"}],
    ["p",{"id":"capture-color-hsl","class":"status","aria-label":"HSL value"}],
    ["p",{"id":"capture-color-status","class":"status","role":"status"}]
  ]],
  ["div",{"id":"capture-panel-file-hash","class":"capture-panel","role":"tabpanel","hidden":""},[
    ["div",{"class":"row"},[
      ["label",{"for":"capture-hash-path"},"File path"],
      ["input",{"id":"capture-hash-path","type":"text","autocomplete":"off","spellcheck":"false","aria-label":"File path"}]
    ]],
    ["div",{"class":"row"},[
      ["label",{"for":"capture-hash-expected"},"Pasted hash (optional)"],
      ["input",{"id":"capture-hash-expected","type":"text","autocomplete":"off","spellcheck":"false","aria-label":"Pasted hash"}]
    ]],
    ["div",{"class":"row"},[
      ["button",{"id":"capture-hash-run","type":"button"},"Compute hashes"]
    ]],
    ["p",{"class":"note"},[
      "SHA-256 ",
      ["span",{"id":"capture-hash-sha256"}]
    ]],
    ["p",{"class":"note"},[
      "SHA-1 ",
      ["span",{"id":"capture-hash-sha1"}]
    ]],
    ["p",{"class":"note"},[
      "MD5 ",
      ["span",{"id":"capture-hash-md5"}]
    ]],
    ["p",{"id":"capture-hash-status","class":"status","role":"status"}]
  ]],
  ["div",{"id":"capture-panel-image-resize","class":"capture-panel","role":"tabpanel","hidden":""},[
    ["p",{"id":"capture-resize-hint","class":"note"}],
    ["div",{"class":"row"},[
      ["label",{"for":"capture-resize-input"},"Source image"],
      ["input",{"id":"capture-resize-input","type":"text","autocomplete":"off","spellcheck":"false"}]
    ]],
    ["div",{"class":"row"},[
      ["label",{"for":"capture-resize-output"},"Output image (PNG, JPG or BMP)"],
      ["input",{"id":"capture-resize-output","type":"text","autocomplete":"off","spellcheck":"false"}]
    ]],
    ["div",{"class":"row"},[
      ["label",{"for":"capture-resize-max"},"Maximum side (px)"],
      ["input",{"id":"capture-resize-max","type":"number","min":"16","max":"16384","value":"1920"}]
    ]],
    ["div",{"class":"row"},[
      ["label",{"for":"capture-resize-quality"},"JPEG quality"],
      ["input",{"id":"capture-resize-quality","type":"number","min":"1","max":"100","value":"90"}]
    ]],
    ["div",{"class":"row"},[
      ["button",{"id":"capture-resize-run","type":"button"},"Resize image"]
    ]],
    ["p",{"id":"capture-resize-status","class":"status","role":"status"}]
  ]],
  ["div",{"id":"capture-panel-focus-timer","class":"capture-panel","role":"tabpanel","hidden":""},[
    ["div",{"class":"row"},[
      ["label",{"for":"capture-focus-minutes"},"Minutes"],
      ["input",{"id":"capture-focus-minutes","type":"number","min":"1","max":"180","value":"25"}]
    ]],
    ["p",{"id":"capture-focus-display","class":"focus-display","aria-label":"Focus timer remaining"},"25:00"],
    ["div",{"class":"row"},[
      ["button",{"id":"capture-focus-start","type":"button"},"Start"],
      ["button",{"id":"capture-focus-pause","type":"button"},"Pause"],
      ["button",{"id":"capture-focus-reset","type":"button"},"Reset"]
    ]],
    ["p",{"id":"capture-focus-status","class":"status","role":"status"}]
  ]],
  ["div",{"id":"capture-panel-ocr","class":"capture-panel","role":"tabpanel","hidden":""},[
    ["p",{"id":"capture-ocr-status","class":"note"}]
  ]]
]]
  ]);
})();
