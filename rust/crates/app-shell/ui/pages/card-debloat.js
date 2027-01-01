// SPDX-License-Identifier: GPL-3.0-or-later
// v11 B1 page cards: debloat.

(function () {
  window.FpmPages.mount([
["section",{"class":"card","id":"debloat-card","aria-labelledby":"debloat-heading","hidden":""},[
  ["h2",{"id":"debloat-heading"},"Windows Debloat"],
  ["p",{"id":"debloat-subtitle","class":"subtitle"},"Reading debloat catalog…"],
  ["div",{"class":"inline-controls","role":"group","aria-label":"Debloat tabs"},[
    ["button",{"id":"debloat-tab-windows","type":"button","aria-pressed":"true","aria-label":"Windows tab"},"Windows"],
    ["button",{"id":"debloat-tab-apps","type":"button","aria-pressed":"false","aria-label":"Apps tab"},"Apps"],
    ["button",{"id":"debloat-tab-android","type":"button","aria-pressed":"false","aria-label":"Android tab","hidden":""},"Android"]
  ]],
  ["div",{"class":"card","id":"debloat-off","hidden":""},[
    ["h3",{},"Debloat is turned off"],
    ["p",{"id":"debloat-off-detail","class":"note"}]
  ]],
  ["div",{"id":"debloat-windows"},[
    ["h3",{},"User target"],
    ["p",{"class":"note"},"Apply to this account, an offline profile hive, or the Default user hive. The helper loads only a typed profile target and always unloads it."],
    ["div",{"class":"inline-controls"},[
      ["select",{"id":"debloat-target","aria-label":"Debloat user target"}],
      ["button",{"id":"debloat-refresh-targets","type":"button"},"Refresh profiles"]
    ]],
    ["p",{"id":"debloat-target-warning","class":"note"}],
    ["label",{"for":"debloat-preset-path"},"Preset file path"],
    ["input",{"id":"debloat-preset-path","type":"text","aria-label":"Preset file path"}],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"debloat-export-preset","type":"button","aria-label":"Export debloat preset"},"Export preset"],
      ["button",{"id":"debloat-import-preset","type":"button","aria-label":"Import debloat preset"},"Import preset"],
      ["button",{"id":"debloat-drift","type":"button","aria-label":"Check debloat drift"},"Check drift"]
    ]],
    ["p",{"id":"debloat-preset-file-text","class":"note"}],
    ["p",{"id":"debloat-drift-text","class":"note","aria-label":"Debloat drift result"}],
    ["h3",{},"Preset and restore point"],
    ["select",{"id":"debloat-preset","aria-label":"Debloat preset"}],
    ["p",{"id":"debloat-preset-description","class":"note"}],
    ["label",{"for":"debloat-restore-point"},[
      ["input",{"id":"debloat-restore-point","type":"checkbox","aria-label":"Create restore point first"}],
      " Create restore point first"
    ]],
    ["p",{"class":"note"},"Attempted before non-Low-risk runs; a disabled or unavailable System Restore is recorded as skipped."],
    ["h3",{},"Categories"],
    ["ul",{"id":"debloat-categories","class":"cleanup-rows","aria-label":"Debloat categories"}],
    ["label",{"for":"debloat-search"},"Search tweaks"],
    ["input",{"id":"debloat-search","type":"text","aria-label":"Search tweaks","title":"Search tweaks"}],
    ["ul",{"id":"debloat-tweaks","class":"cleanup-rows","aria-label":"Debloat tweaks"}],
    ["p",{"id":"debloat-plan-summary","class":"status"}],
    ["p",{"class":"note"},"Selection is turned into an ordered, OS-gated plan. Unsupported or protected tweaks are refused before elevation."],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"debloat-select-all","type":"button"},"Select all visible"],
      ["button",{"id":"debloat-clear","type":"button"},"Clear"],
      ["button",{"id":"debloat-review","type":"button","aria-label":"Review debloat changes"},"Review changes"],
      ["button",{"id":"debloat-detect","type":"button","aria-label":"Detect selected tweaks"},"Detect selected"]
    ]],
    ["div",{"class":"card","id":"debloat-review-card","hidden":""},[
      ["h3",{},"Review changes"],
      ["p",{"class":"note"},"Typed changes only. Current values are captured by the helper immediately before each write and saved to the .reg backup and journal."],
      ["ul",{"id":"debloat-plan-rows","class":"cleanup-rows","aria-label":"Debloat plan lines"}],
      ["ul",{"id":"debloat-review-items","class":"cleanup-rows","aria-label":"Debloat review notes"}],
      ["div",{"class":"inline-controls"},[
        ["button",{"id":"debloat-apply","type":"button","aria-label":"Apply selected tweaks"},"Apply selected"],
        ["button",{"id":"debloat-cancel-review","type":"button"},"Cancel"]
      ]]
    ]],
    ["div",{"class":"card","id":"debloat-report-card","hidden":""},[
      ["h3",{"id":"debloat-report-headline"}],
      ["p",{"id":"debloat-report-rolled-back","class":"note","hidden":""},"Partially rolled back"],
      ["p",{"id":"debloat-report-detail","class":"note"}],
      ["div",{"class":"inline-controls"},[
        ["button",{"id":"debloat-undo-run","type":"button","aria-label":"Undo debloat run"},"Undo this run"]
      ]]
    ]],
    ["div",{"class":"card","id":"debloat-error-card","hidden":""},[
      ["h3",{},"Something went wrong"],
      ["p",{"id":"debloat-error-text","class":"note"}]
    ]],
    ["h3",{},"History"],
    ["p",{"id":"debloat-history-text","class":"note"}],
    ["ul",{"id":"debloat-history","class":"cleanup-rows","aria-label":"Debloat history"}],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"debloat-undo","type":"button"},"Undo last run"]
    ]],
    ["p",{"class":"note"},"Every run is journaled under the app data folder."]
  ]],
  ["div",{"id":"debloat-apps-tab","hidden":""},[
    ["h3",{},"Preinstalled apps"],
    ["p",{"id":"debloat-apps-summary","class":"note"}],
    ["p",{"class":"note"},"Removal is not enabled on this tab: the engine refuses Appx changes until it can capture and journal each package's state. Selected apps are saved in preset files only; nothing is queued for removal."],
    ["div",{"class":"inline-controls"},[
      ["input",{"id":"debloat-app-search","type":"text","aria-label":"Search debloat apps","title":"Search app catalog"}],
      ["select",{"id":"debloat-app-filter","aria-label":"Debloat app filter"},[
        ["option",{"value":"All"},"All"],
        ["option",{"value":"Recommended safe"},"Recommended safe"],
        ["option",{"value":"Optional"},"Optional"],
        ["option",{"value":"Unsafe"},"Unsafe"]
      ]]
    ]],
    ["ul",{"id":"debloat-apps","class":"cleanup-rows","aria-label":"Debloat app catalog"}]
  ]],
  ["div",{"id":"debloat-android-tab","hidden":""},[
    ["h3",{},"Android device"],
    ["p",{"id":"android-download-note","class":"note"},"FPM does not download platform-tools in this build. Install Google's platform-tools yourself and set the path to adb.exe."],
    ["p",{"id":"android-adb-status","class":"status","role":"status"},"ADB status: not checked."],
    ["p",{"id":"android-adb-path","class":"note"},"ADB: not located"],
    ["p",{"id":"android-device-count","class":"note"},"No device listed"],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"android-refresh","type":"button","aria-label":"Refresh Android device list"},"Refresh ADB"]
    ]],
    ["label",{"for":"android-path"},"adb.exe path"],
    ["input",{"id":"android-path","type":"text","aria-label":"adb.exe path override","autocomplete":"off","spellcheck":"false"}],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"android-use-path","type":"button","aria-label":"Use this adb.exe path"},"Use path"]
    ]],
    ["p",{"id":"android-onboarding","class":"note","aria-label":"ADB help"}],
    ["p",{"id":"android-version-text","class":"note"}],
    ["p",{"id":"android-license-text","class":"note"}],
    ["p",{"id":"android-wireless-note","class":"note"},"Wireless ADB is not offered in this build because network use is outside the approved allow-list. Use a USB cable."],
    ["label",{"for":"android-device"},"Android device"],
    ["select",{"id":"android-device","aria-label":"Android device","disabled":""}],
    ["p",{"id":"android-device-info","class":"note"}],
    ["p",{"id":"android-profile-text","class":"note"}],
    ["p",{"id":"android-health-text","class":"note"}],
    ["ul",{"id":"android-profiles","class":"cleanup-rows","aria-label":"Android profiles"}],
    ["h3",{},"Package list"],
    ["p",{"id":"android-list-status","class":"note"}],
    ["p",{"id":"android-list-info","class":"note"}],
    ["label",{"for":"android-list-path"},"UAD list file path"],
    ["input",{"id":"android-list-path","type":"text","aria-label":"UAD list file path","autocomplete":"off","spellcheck":"false"}],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"android-import-list","type":"button","aria-label":"Import UAD package list"},"Import list"]
    ]],
    ["p",{"id":"android-list-diff","class":"note"}],
    ["p",{"id":"android-oem-note","class":"note","aria-label":"Chinese OEM note"}],
    ["h3",{},"Android packages"],
    ["label",{"for":"android-safety"},[
      ["input",{"id":"android-safety","type":"checkbox","aria-label":"Android safety acknowledgement"}],
      " I understand FPM does not back up Android data and removing system packages can make the phone unstable."
    ]],
    ["div",{"class":"inline-controls"},[
      ["label",{"for":"android-user"},"Android user"],
      ["select",{"id":"android-user","aria-label":"Android user profile","disabled":""}],
      ["button",{"id":"android-refresh-packages","type":"button","aria-label":"Refresh Android packages","disabled":""},"Refresh packages"]
    ]],
    ["p",{"id":"android-package-status","class":"status","role":"status"},"Packages unavailable."],
    ["div",{"class":"inline-controls"},[
      ["label",{"for":"android-search"},"Search packages"],
      ["input",{"id":"android-search","type":"text","aria-label":"Search Android packages","autocomplete":"off","spellcheck":"false"}],
      ["label",{"for":"android-filter-list"},"List"],
      ["select",{"id":"android-filter-list","aria-label":"Package list filter"},[
        ["option",{"value":"All"},"All"],
        ["option",{"value":"BuiltIn"},"BuiltIn"],
        ["option",{"value":"Imported"},"Imported"],
        ["option",{"value":"Device"},"Device"]
      ]],
      ["label",{"for":"android-filter-removal"},"Tier"],
      ["select",{"id":"android-filter-removal","aria-label":"Package risk tier filter"},[
        ["option",{"value":"All"},"All"],
        ["option",{"value":"Safe"},"Safe"],
        ["option",{"value":"Advanced"},"Advanced"],
        ["option",{"value":"Expert"},"Expert"],
        ["option",{"value":"Critical"},"Critical"],
        ["option",{"value":"Unlisted"},"Unlisted"]
      ]],
      ["label",{"for":"android-filter-state"},"State"],
      ["select",{"id":"android-filter-state","aria-label":"Package state filter"},[
        ["option",{"value":"All"},"All"],
        ["option",{"value":"Enabled"},"Enabled"],
        ["option",{"value":"Disabled"},"Disabled"],
        ["option",{"value":"Uninstalled"},"Uninstalled"]
      ]],
      ["label",{"for":"android-selected-only"},[
        ["input",{"id":"android-selected-only","type":"checkbox","aria-label":"Show selected packages only"}],
        " Selected only"
      ]]
    ]],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"android-select-all","type":"button","disabled":""},"Select all visible"],
      ["button",{"id":"android-clear","type":"button","disabled":""},"Clear"],
      ["button",{"id":"android-invert","type":"button","disabled":""},"Invert"],
      ["button",{"id":"android-recommended","type":"button","disabled":""},"Recommended safe preset"]
    ]],
    ["p",{"id":"android-selection-count","class":"note"}],
    ["ul",{"id":"android-packages","class":"cleanup-rows","aria-label":"Android packages"}],
    ["div",{"class":"card","id":"android-review-card"},[
      ["h3",{},"Review Android changes"],
      ["p",{"id":"android-review-text","class":"note"},"Select packages, then review."],
      ["label",{"for":"android-disable-instead"},[
        ["input",{"id":"android-disable-instead","type":"checkbox","aria-label":"Disable instead of uninstall"}],
        " Disable instead of uninstall"
      ]],
      ["label",{"for":"android-expert"},[
        ["input",{"id":"android-expert","type":"checkbox","aria-label":"Expert mode"}],
        " Expert mode"
      ]],
      ["label",{"for":"android-expert-confirm"},"Exact package id confirmation"],
      ["input",{"id":"android-expert-confirm","type":"text","aria-label":"Exact package id confirmation","autocomplete":"off","spellcheck":"false"}],
      ["div",{"class":"inline-controls"},[
        ["button",{"id":"android-review","type":"button","aria-label":"Review Android package changes","disabled":""},"Review changes"],
        ["button",{"id":"android-apply","type":"button","aria-label":"Apply Android package changes","disabled":""},"Apply selected"],
        ["button",{"id":"android-cancel-review","type":"button"},"Cancel"],
        ["button",{"id":"android-undo","type":"button","aria-label":"Undo last Android package batch","disabled":""},"Undo last batch"]
      ]],
      ["div",{"class":"card","id":"android-apply-confirm","hidden":""},[
        ["h4",{},"Apply Android package changes?"],
        ["p",{"class":"note"},"FPM does not back up Android data. Removing OEM or system packages can make the device unstable."],
        ["div",{"class":"inline-controls"},[
          ["button",{"id":"android-apply-confirm-button","type":"button"},"Confirm apply"],
          ["button",{"id":"android-apply-cancel","type":"button"},"Cancel apply"]
        ]]
      ]]
    ]],
    ["div",{"class":"card","id":"android-undo-confirm","hidden":""},[
      ["h4",{},"Undo the last Android package batch?"],
      ["p",{"class":"note"},"Only actions that succeeded in the last batch are reversed."],
      ["div",{"class":"inline-controls"},[
        ["button",{"id":"android-undo-confirm-button","type":"button"},"Confirm undo"],
        ["button",{"id":"android-undo-cancel","type":"button"},"Cancel undo"]
      ]]
    ]],
    ["p",{"id":"android-result-text","class":"note","aria-label":"Android result"}],
    ["h3",{},"Selection files and action log"],
    ["label",{"for":"android-selection-path"},"Selection file path"],
    ["input",{"id":"android-selection-path","type":"text","aria-label":"Android selection file path","autocomplete":"off","spellcheck":"false"}],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"android-export-text","type":"button","aria-label":"Export Android selection as text"},"Export text"],
      ["button",{"id":"android-export-json","type":"button","aria-label":"Export Android selection as JSON"},"Export JSON"],
      ["button",{"id":"android-import-selection","type":"button","aria-label":"Import Android package selection"},"Import selection"],
      ["button",{"id":"android-open-log","type":"button","aria-label":"Open Android action log"},"Open log"]
    ]],
    ["h3",{},"Snapshots"],
    ["label",{"for":"android-snapshot"},"Snapshot"],
    ["select",{"id":"android-snapshot","aria-label":"Android package snapshot","disabled":""}],
    ["div",{"class":"inline-controls"},[
      ["button",{"id":"android-create-snapshot","type":"button","aria-label":"Create Android package snapshot","disabled":""},"Create snapshot"],
      ["button",{"id":"android-restore-snapshot","type":"button","aria-label":"Restore Android package snapshot","disabled":""},"Restore snapshot"]
    ]],
    ["div",{"class":"card","id":"android-restore-confirm","hidden":""},[
      ["h4",{},"Restore Android package snapshot?"],
      ["p",{"id":"android-restore-confirm-text","class":"note"},"Missing packages are reported rather than assumed restored."],
      ["div",{"class":"inline-controls"},[
        ["button",{"id":"android-restore-confirm-button","type":"button"},"Confirm restore"],
        ["button",{"id":"android-restore-cancel","type":"button"},"Cancel restore"]
      ]]
    ]],
    ["p",{"id":"android-global-status","class":"status","role":"status"}]
  ]],
  ["p",{"id":"debloat-status","class":"status","role":"status"},"Not loaded yet"]
]]
  ]);
})();
