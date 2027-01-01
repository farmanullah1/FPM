// SPDX-License-Identifier: GPL-3.0-or-later
// v11 B1 page cards: storage.

(function () {
  window.FpmPages.mount([
["section",{"class":"card","id":"disk-card","aria-labelledby":"disk-heading","hidden":""},[
  ["h2",{"id":"disk-heading"},"Disk analysis"],
  ["div",{"class":"segmented","role":"group","aria-label":"Disk analysis tabs"},[
    ["button",{"id":"disk-tab-map","type":"button","aria-pressed":"true","aria-label":"Disk analysis Map tab"},"Map"],
    ["button",{"id":"disk-tab-treemap","type":"button","aria-pressed":"false","aria-label":"Disk analysis Treemap tab"},"Treemap"],
    ["button",{"id":"disk-tab-growth","type":"button","aria-pressed":"false","aria-label":"Disk analysis Growth tab"},"Growth"],
    ["button",{"id":"disk-tab-health","type":"button","aria-pressed":"false","aria-label":"Disk analysis Drive health tab"},"Drive health"]
  ]],
  ["div",{"id":"disk-panel-map"},[
    ["h3",{},"Storage map"],
    ["p",{"class":"note"},"Top folders by measured size. Read-only: nothing here deletes, moves or opens file contents."],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"disk-map-up","type":"button","aria-label":"Go to the parent folder","disabled":""},"Up"],
      ["button",{"id":"disk-map-scan","type":"button","aria-label":"Measure folder sizes"},"Scan folders"],
      ["button",{"id":"disk-map-open","type":"button","aria-label":"Open this folder in Explorer"},"Explorer"],
      ["input",{"id":"disk-map-filter","type":"text","placeholder":"Filter folders","aria-label":"Filter storage map folders","autocomplete":"off","spellcheck":"false"}]
    ]],
    ["p",{"id":"disk-map-path","class":"cleanup-meta"}],
    ["p",{"id":"disk-map-status","class":"status","role":"status"}],
    ["p",{"id":"disk-map-summary","class":"note"}],
    ["ul",{"id":"disk-map-list","class":"cleanup-rows","aria-label":"Storage folders list"}],
    ["p",{"id":"disk-map-empty","class":"empty","hidden":""}]
  ]],
  ["div",{"id":"disk-panel-treemap","hidden":""},[
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"disk-treemap-measure","type":"button","aria-label":"Measure treemap folders"},"Measure"]
    ]],
    ["p",{"id":"disk-treemap-status","class":"status","role":"status"},"Choose Treemap to measure the current folders."],
    ["div",{"id":"disk-treemap-list","class":"treemap-list","aria-label":"Folder size breakdown"}]
  ]],
  ["div",{"id":"disk-panel-growth","hidden":""},[
    ["h3",{},"Growth watch"],
    ["p",{"class":"note"},"Snapshots are FPM's own free-space readings, stored in the data folder. Alerts are text only — nothing is deleted or changed from this card."],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"growth-refresh","type":"button"},"Refresh"],
      ["label",{"for":"growth-paused"},"Pause snapshot recording"],
      ["input",{"id":"growth-paused","type":"checkbox","aria-label":"Pause snapshot recording"}],
      ["select",{"id":"growth-retention","aria-label":"Keep snapshots for thirty days"},[
        ["option",{"value":"7"},"7 days"],
        ["option",{"value":"30","selected":""},"30 days"],
        ["option",{"value":"90"},"90 days"],
        ["option",{"value":"0"},"Unlimited"]
      ]],
      ["button",{"id":"growth-export","type":"button","aria-label":"Export growth history"},"Export"],
      ["button",{"id":"growth-open-export","type":"button","aria-label":"Open growth export folder"},"Open exports"],
      ["button",{"id":"growth-clear","type":"button","aria-label":"Clear growth history"},"Clear history"]
    ]],
    ["div",{"id":"growth-clear-panel","class":"cleanup-approval","hidden":""},[
      ["h4",{"id":"growth-clear-title"},"Clear growth history?"],
      ["p",{"id":"growth-clear-body","class":"note"}],
      ["div",{"class":"inline-controls"},[
        ["button",{"id":"growth-clear-confirm","type":"button"},"Clear history"],
        ["button",{"id":"growth-clear-cancel","type":"button"},"Cancel"]
      ]]
    ]],
    ["p",{"id":"growth-status","class":"status","role":"status"}],
    ["p",{"id":"growth-snapshot","class":"status"}],
    ["ul",{"id":"growth-volumes","class":"cleanup-rows","aria-label":"Growth watch volumes"}],
    ["p",{"id":"growth-alerts","class":"note"}],
    ["fieldset",{"class":"growth-limits"},[
      ["legend",{},"Limits for the selected volume"],
      ["div",{"class":"inline-controls"},[
        ["label",{"for":"growth-volume"},"Volume for limits"],
        ["select",{"id":"growth-volume"}],
        ["label",{"for":"growth-minimum"},"Minimum free GB"],
        ["input",{"id":"growth-minimum","type":"text","inputmode":"decimal","value":"10","aria-label":"Minimum free gigabytes"}],
        ["label",{"for":"growth-budget"},"Used budget GB"],
        ["input",{"id":"growth-budget","type":"text","inputmode":"decimal","value":"0","aria-label":"Used space budget gigabytes"}],
        ["button",{"id":"growth-apply","type":"button","aria-label":"Apply volume limits"},"Apply"]
      ]]
    ]],
    ["p",{"id":"growth-export-folder","class":"note"},"Exports stay in the data folder."]
  ]],
  ["div",{"id":"disk-panel-health","hidden":""},[
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"disk-health-refresh","type":"button","aria-label":"Refresh physical drive health"},"Refresh"]
    ]],
    ["p",{"id":"disk-health-status","class":"status","role":"status"}],
    ["ul",{"id":"disk-health-list","class":"cleanup-rows","aria-label":"Drives list"}]
  ]]
]],
["section",{"class":"card","id":"files-card","aria-labelledby":"files-heading","hidden":""},[
  ["h2",{"id":"files-heading"},"Files"],
  ["div",{"class":"segmented","role":"group","aria-label":"Files tabs"},[
    ["button",{"id":"files-tab-downloads","type":"button","aria-pressed":"true","aria-label":"Downloads tab"},"Downloads"],
    ["button",{"id":"files-tab-large","type":"button","aria-pressed":"false","aria-label":"Large files tab"},"Large files"],
    ["button",{"id":"files-tab-duplicates","type":"button","aria-pressed":"false","aria-label":"Duplicates tab"},"Duplicates"]
  ]],
  ["div",{"class":"inline-controls"},[
    ["button",{"id":"files-scan","type":"button"},"Scan"],
    ["label",{"for":"files-scan-path"},"Folder or drive to scan"],
    ["input",{"id":"files-scan-path","type":"text","aria-label":"Large files scan path","autocomplete":"off","spellcheck":"false"}],
    ["button",{"id":"files-clear","type":"button","aria-label":"Clear file selection","disabled":""},"Clear"],
    ["button",{"id":"files-review-button","type":"button","aria-label":"Move selected files to the Recycle Bin","disabled":""},"Move selected to Recycle Bin"]
  ]],
  ["p",{"id":"files-status","class":"status","role":"status"},"Choose a tab to scan Downloads, Large files, or Duplicates."],
  ["div",{"id":"files-panel-downloads"},[
    ["div",{"class":"inline-controls"},[
      ["label",{"for":"files-downloads-filter"},"Downloads filter"],
      ["select",{"id":"files-downloads-filter","aria-label":"Downloads filter"}]
    ]],
    ["p",{"id":"files-downloads-summary","class":"note"},"Not scanned yet."],
    ["ul",{"id":"files-downloads-list","class":"cleanup-rows","aria-label":"Downloads list"}]
  ]],
  ["div",{"id":"files-panel-large","hidden":""},[
    ["div",{"class":"inline-controls","id":"files-threshold-chips","role":"group","aria-label":"Large file size threshold"}],
    ["div",{"class":"inline-controls"},[
      ["select",{"id":"files-category","aria-label":"Large file type filter"}],
      ["select",{"id":"files-sort","aria-label":"Large file sort"}]
    ]],
    ["p",{"id":"files-large-summary","class":"note"},"Not scanned yet."],
    ["ul",{"id":"files-large-list","class":"cleanup-rows","aria-label":"Large files list"}]
  ]],
  ["div",{"id":"files-panel-duplicates","hidden":""},[
    ["div",{"class":"inline-controls"},[
      ["select",{"id":"files-keep-rule","aria-label":"Duplicate keep rule"}],
      ["label",{"for":"files-preferred-folder"},"Preferred keep folder"],
      ["input",{"id":"files-preferred-folder","type":"text","aria-label":"Preferred folder when keeping copies in folder","autocomplete":"off","spellcheck":"false"}]
    ]],
    ["p",{"id":"files-duplicates-summary","class":"note"},"Not scanned yet."],
    ["ul",{"id":"files-duplicates-list","class":"cleanup-rows","aria-label":"Duplicate groups list"}]
  ]],
  ["div",{"id":"files-review","class":"cleanup-approval","hidden":""},[
    ["h3",{"id":"files-review-headline"}],
    ["ul",{"id":"files-review-lines","class":"cleanup-rows","aria-label":"Review preview list"}],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"files-review-cancel","type":"button","aria-label":"Cancel recycle review"},"Cancel"],
      ["button",{"id":"files-review-confirm","type":"button","aria-label":"Confirm move to Recycle Bin"},"Move selected to Recycle Bin"]
    ]]
  ]],
  ["p",{"id":"files-selection","class":"note"},"Nothing selected"],
  ["p",{"id":"files-note","class":"note"},"Recycle Bin only — nothing is permanently deleted; at least one copy of every duplicate is always kept."]
]],
["section",{"class":"card","id":"cleanup-card","aria-labelledby":"cleanup-heading","hidden":""},[
  ["h2",{"id":"cleanup-heading"},"Cleanup scan"],
  ["p",{"class":"subtitle"},"Reads temporary files, caches and other cleanable folders. The scan does not delete anything. Files are removed only after you approve a plan; a dry run still changes nothing."],
  ["ol",{"id":"cleanup-steps","class":"cleanup-steps","aria-label":"Cleanup steps"}],
  ["button",{"id":"cleanup-scan","type":"button"},"Scan for cleanable files"],
  ["button",{"id":"cleanup-open-window","type":"button"},"Open Deep cleanup window"],
  ["div",{"id":"cleanup-modes","class":"segmented","role":"group","aria-label":"Cleanup modes"}],
  ["div",{"class":"row"},[
    ["label",{"for":"cleanup-quarantine"},"Move files to quarantine so they can be restored"],
    ["input",{"id":"cleanup-quarantine","type":"checkbox","checked":""}]
  ]],
  ["p",{"class":"note"},"Delete removes approved files permanently. Quarantine keeps a restorable copy until the retention policy removes it."],
  ["p",{"id":"cleanup-status","class":"status","role":"status"},"Not scanned yet"],
  ["p",{"id":"cleanup-notes","class":"note","hidden":""}],
  ["p",{"id":"cleanup-selection","class":"status","role":"status"}],
  ["ul",{"id":"cleanup-rows","class":"cleanup-rows","aria-label":"Cleanup scan results"}],
  ["div",{"class":"cleanup-approval"},[
    ["label",{"for":"cleanup-command"},"Approval command"],
    ["div",{"class":"inline-controls"},[
      ["input",{"id":"cleanup-command","type":"text","autocomplete":"off","spellcheck":"false","placeholder":"proceed, only 1, 2 or keep 1, 2","aria-label":"Approval command"}],
      ["button",{"id":"cleanup-approve","type":"button"},"Approve plan"]
    ]],
    ["p",{"id":"cleanup-approval-status","class":"status","role":"status"}],
    ["p",{"class":"note"},[
      "Type ",
      ["strong",{},"proceed"],
      " for the ticked rows, or ",
      ["strong",{},"only 1, 2"],
      " / ",
      ["strong",{},"keep 1, 2"],
      " to pick rows. Ranges such as ",
      ["strong",{},"only 3-7"],
      " also work. Opt-in rows are never added unless you name them with only."
    ]]
  ]],
  ["div",{"id":"cleanup-review","class":"cleanup-review","hidden":""},[
    ["h3",{},"Approved plan"],
    ["p",{"id":"cleanup-review-headline","class":"status"}],
    ["p",{"id":"cleanup-review-message","class":"status","role":"status"}],
    ["p",{"id":"cleanup-review-tier","class":"note"}],
    ["p",{"id":"cleanup-review-method","class":"note"}],
    ["ul",{"id":"cleanup-review-list","class":"cleanup-rows","aria-label":"Approved plan rows"}],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"cleanup-dry-run","type":"button"},"Dry run"],
      ["button",{"id":"cleanup-delete","type":"button"},"Delete approved files"]
    ]]
  ]],
  ["div",{"id":"cleanup-report","class":"cleanup-report","hidden":""},[
    ["h3",{},"Result"],
    ["p",{"id":"cleanup-report-summary","class":"status","role":"status"}],
    ["p",{"id":"cleanup-report-freed","class":"status","role":"status"}],
    ["p",{"id":"cleanup-report-drive","class":"note"}],
    ["ul",{"id":"cleanup-report-list","class":"cleanup-rows","aria-label":"Cleanup result rows"}],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"cleanup-undo-quarantine","type":"button","hidden":""},"Undo quarantine"]
    ]],
    ["p",{"id":"cleanup-undo-status","class":"status","role":"status"}]
  ]]
]],
["section",{"class":"card","id":"undo-card","aria-labelledby":"undo-heading","hidden":""},[
  ["h2",{"id":"undo-heading"},"Undo Center"],
  ["p",{"class":"subtitle"},"Shows what FPM can give back: quarantined files, protected paths, recent cleanup runs, the Recycle Bin size and the restore timeline."],
  ["div",{"class":"inline-controls"},[
    ["button",{"id":"undo-refresh","type":"button"},"Refresh Undo Center"],
    ["button",{"id":"undo-open-recycle","type":"button"},"Open Recycle Bin"],
    ["button",{"id":"undo-open-reports","type":"button"},"Open reports folder"]
  ]],
  ["p",{"id":"undo-status","class":"status","role":"status"}],
  ["h3",{},"Quarantine"],
  ["p",{"id":"undo-quarantine-summary","class":"status","role":"status"}],
  ["ul",{"id":"undo-quarantine-list","class":"cleanup-rows","aria-label":"Quarantined files"}],
  ["p",{"class":"note"},"Restore puts a quarantined file back at its original path and refuses to overwrite a file that already exists there. This card removes nothing: quarantined files leave only through the retention policy."],
  ["h3",{},"Protected paths"],
  ["p",{"id":"undo-protected-summary","class":"status"}],
  ["ul",{"id":"undo-protected-list","class":"cleanup-rows","aria-label":"Protected paths"}],
  ["h3",{},"Recent cleanup runs"],
  ["p",{"id":"undo-history-summary","class":"status"}],
  ["ul",{"id":"undo-history-list","class":"cleanup-rows","aria-label":"Recent cleanup runs"}],
  ["h3",{},"Recycle Bin"],
  ["p",{"id":"undo-recycle-summary","class":"status"}],
  ["p",{"class":"note"},"Windows owns the Recycle Bin item list, so FPM shows its size instead of copying a list it cannot verify."],
  ["h3",{},"Restore point"],
  ["p",{"id":"undo-restore-point-text","class":"status"}],
  ["button",{"id":"undo-restore-point-create","type":"button"},"Request a restore point"],
  ["p",{"id":"undo-restore-point-status","class":"status","role":"status"}],
  ["h3",{},"Restore timeline"],
  ["ul",{"id":"undo-timeline-list","class":"cleanup-rows","aria-label":"Restore timeline"}]
]]
  ]);
})();
