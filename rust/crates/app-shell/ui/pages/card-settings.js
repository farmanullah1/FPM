// SPDX-License-Identifier: GPL-3.0-or-later
// v11 B1 page cards: settings.

(function () {
  window.FpmPages.mount([
["section",{"class":"card","id":"settings-search-card","aria-labelledby":"settings-search-heading","hidden":""},[
  ["h2",{"id":"settings-search-heading"},"Find a setting"],
  ["div",{"class":"row"},[
    ["label",{"for":"settings-search"},"Search settings"],
    ["input",{"id":"settings-search","type":"search","placeholder":"Type words, for example quarantine","autocomplete":"off"}]
  ]],
  ["p",{"id":"settings-search-status","class":"status","role":"status"}],
  ["nav",{"id":"settings-section-nav","class":"settings-section-nav","aria-label":"Settings sections","hidden":""}]
]],
["section",{"class":"card","id":"language-card","data-section":"general","aria-labelledby":"language-heading","hidden":""},[
  ["h2",{"id":"language-heading","data-i18n":"Shell_Language"},"Language"],
  ["p",{"class":"subtitle","data-i18n":"Shell_LanguageIntro"},"Choose the display language. Draft translations show some English until a native speaker reviews them."],
  ["div",{"id":"language-options","class":"segmented","role":"group","aria-label":"Display language","data-i18n-aria":"Shell_LanguageGroup"}],
  ["p",{"id":"language-status","class":"status","role":"status"}]
]],
["section",{"class":"card","id":"appearance-card","data-section":"appearance","aria-labelledby":"appearance-heading","hidden":""},[
  ["h2",{"id":"appearance-heading","data-i18n":"Shell_Appearance"},"Appearance"],
  ["p",{"class":"subtitle","data-i18n":"Shell_AppearanceIntro"},"Accent colour, size and window defaults. Changes apply at once."],
  ["h3",{"data-i18n":"Shell_AccentColour"},"Accent colour"],
  ["div",{"id":"accent-presets","class":"accent-presets","role":"group","aria-label":"Accent presets"}],
  ["div",{"class":"row"},[
    ["label",{"for":"accent-custom","data-i18n":"Shell_CustomColour"},"Custom colour"],
    ["div",{"class":"inline-controls"},[
      ["input",{"id":"accent-custom","type":"text","maxlength":"7","placeholder":"#F59E0B","aria-label":"Custom accent colour","autocomplete":"off","spellcheck":"false"}],
      ["button",{"id":"accent-apply","type":"button","data-i18n":"Shell_ApplyColour"},"Apply colour"]
    ]]
  ]],
  ["p",{"id":"accent-contrast","class":"status","role":"status"}],
  ["h3",{"data-i18n":"Shell_Density"},"Density"],
  ["div",{"id":"density-group","class":"segmented","role":"group","aria-label":"Density"},[
    ["button",{"type":"button","data-density":"compact","aria-pressed":"false","data-i18n":"Shell_Compact"},"Compact"],
    ["button",{"type":"button","data-density":"standard","aria-pressed":"true","data-i18n":"Shell_Standard"},"Standard"],
    ["button",{"type":"button","data-density":"roomy","aria-pressed":"false","data-i18n":"Shell_Roomy"},"Roomy"]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"font-scale","data-i18n":"Shell_FontScale"},"Font scale"],
    ["div",{"class":"inline-controls"},[
      ["input",{"id":"font-scale","type":"range","min":"80","max":"150","step":"5","value":"100"}],
      ["span",{"id":"font-scale-value"},"100%"]
    ]]
  ]],
  ["h3",{"data-i18n":"Shell_WindowDefaults"},"Window defaults"],
  ["div",{"class":"row"},[
    ["label",{"for":"window-width","data-i18n":"Shell_WindowWidth"},"Window width"],
    ["input",{"id":"window-width","type":"number","min":"360","max":"3840","step":"10"}]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"window-height","data-i18n":"Shell_WindowHeight"},"Window height"],
    ["input",{"id":"window-height","type":"number","min":"480","max":"2160","step":"10"}]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"window-x","data-i18n":"Shell_WindowX"},"Window X position"],
    ["input",{"id":"window-x","type":"number","placeholder":"Centered"}]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"window-y","data-i18n":"Shell_WindowY"},"Window Y position"],
    ["input",{"id":"window-y","type":"number","placeholder":"Centered"}]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"window-remember","data-i18n":"Shell_RememberWindow"},"Remember last window size and position"],
    ["input",{"id":"window-remember","type":"checkbox"}]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"window-maximized","data-i18n":"Shell_StartMaximised"},"Start maximised"],
    ["input",{"id":"window-maximized","type":"checkbox"}]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"temperature-fahrenheit"},"Show Fahrenheit (°F)"],
    ["input",{"id":"temperature-fahrenheit","type":"checkbox"}]
  ]],
  ["p",{"class":"note"},"ACPI thermal zones need administrator rights on many machines. FPM never labels a zone reading as a CPU temperature."],
  ["div",{"class":"dialog-actions"},[
    ["button",{"id":"appearance-reset","type":"button","data-i18n":"Shell_ResetDefault"},"Reset to default"],
    ["button",{"id":"window-save","type":"button","data-i18n":"Shell_SaveWindow"},"Save window defaults"]
  ]],
  ["p",{"id":"appearance-status","class":"status","role":"status"}]
]],
["section",{"class":"card","data-section":"appearance","aria-label":"Theme and motion","data-i18n-aria":"Shell_ThemeMotion"},[
  ["h2",{"data-i18n":"Shell_ThemeMotion"},"Theme and motion"],
  ["div",{"class":"row"},[
    ["span",{"id":"theme-label","data-i18n":"Shell_Theme"},"Theme"],
    ["div",{"class":"segmented","role":"group","aria-labelledby":"theme-label"},[
      ["button",{"type":"button","id":"theme-light","aria-pressed":"false","data-i18n":"Shell_Light"},"Light"],
      ["button",{"type":"button","id":"theme-dark","aria-pressed":"false","data-i18n":"Shell_Dark"},"Dark"],
      ["button",{"type":"button","id":"theme-system","aria-pressed":"true","data-i18n":"Shell_System"},"System"]
    ]]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"reduce-motion","data-i18n":"Shell_ReduceMotion"},"Reduce motion"],
    ["input",{"id":"reduce-motion","type":"checkbox"}]
  ]]
]],
["section",{"class":"card","id":"settings-general-card","data-section":"general","aria-labelledby":"settings-general-heading","hidden":""},[
  ["div",{"class":"card-head"},[
    ["h2",{"id":"settings-general-heading"},"General"],
    ["button",{"type":"button","data-reset-section":"general"},"Reset section"]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"settings-remember-last"},"Remember last page"],
    ["input",{"id":"settings-remember-last","type":"checkbox","data-setting":"rememberLastPage","data-kind":"bool"}]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"settings-restore-toolbar"},"Restore toolbar at sign-in"],
    ["input",{"id":"settings-restore-toolbar","type":"checkbox","data-setting":"restoreToolbarAtSignIn","data-kind":"bool"}]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"settings-show-splash"},"Show splash screen"],
    ["input",{"id":"settings-show-splash","type":"checkbox","data-setting":"showSplash","data-kind":"bool"}]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"settings-close-tray"},"Close button sends FPM to the tray"],
    ["input",{"id":"settings-close-tray","type":"checkbox","data-setting":"closeToTray","data-kind":"bool"}]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"settings-home-tips"},"Show tips on Home"],
    ["input",{"id":"settings-home-tips","type":"checkbox","data-setting":"showHomeTips","data-kind":"bool"}]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"settings-start-windows"},"Start with Windows"],
    ["input",{"id":"settings-start-windows","type":"checkbox","data-setting":"startWithWindows","data-kind":"bool"}]
  ]],
  ["p",{"id":"settings-start-windows-note","class":"note"},"HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run → FPM"],
  ["p",{"id":"settings-start-windows-blocked","class":"note"}]
]],
["section",{"class":"card","id":"settings-performance-card","data-section":"performance","aria-labelledby":"settings-performance-heading","hidden":""},[
  ["div",{"class":"card-head"},[
    ["h2",{"id":"settings-performance-heading"},"Performance"],
    ["button",{"type":"button","data-reset-section":"performance"},"Reset section"]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"settings-smart-boost"},"Smart Boost"],
    ["input",{"id":"settings-smart-boost","type":"checkbox","data-setting":"smartBoostEnabled","data-kind":"bool"}]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"settings-smart-threshold"},"Trim memory above %"],
    ["input",{"id":"settings-smart-threshold","type":"number","min":"50","max":"95","step":"1","data-setting":"smartBoostThreshold","data-kind":"int"}]
  ]],
  ["p",{"id":"settings-threshold-text","class":"note"}],
  ["div",{"class":"row"},[
    ["label",{"for":"settings-temp-consent"},"Temporary files during Boost"],
    ["select",{"id":"settings-temp-consent","data-setting":"boostTempConsent","data-kind":"consent","aria-label":"Temporary files during Boost"},[
      ["option",{"value":"Ask"},"Ask every time"],
      ["option",{"value":"SafeOnly"},"Safe temp files only"],
      ["option",{"value":"Never"},"Never"]
    ]]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"settings-usage-tracking"},"Local usage tracking"],
    ["input",{"id":"settings-usage-tracking","type":"checkbox","data-setting":"usageTrackingEnabled","data-kind":"bool"}]
  ]]
]],
["section",{"class":"card","id":"settings-toolbar-card","data-section":"desktop-toolbar","aria-labelledby":"settings-toolbar-heading","hidden":""},[
  ["div",{"class":"card-head"},[
    ["h2",{"id":"settings-toolbar-heading"},"Desktop toolbar"],
    ["button",{"type":"button","data-reset-section":"desktop-toolbar"},"Reset section"]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"settings-floating-toolbar"},"Show desktop toolbar"],
    ["input",{"id":"settings-floating-toolbar","type":"checkbox","data-setting":"showFloatingToolbar","data-kind":"bool"}]
  ]],
  ["p",{"class":"note"},"The floating toolbar stays on top of other windows and shows live memory with Boost and Open buttons. The follows-desktops options move the toolbar or main window to the desktop you are viewing."],
  ["div",{"class":"row"},[
    ["label",{"for":"settings-toolbar-desktops"},"Toolbar follows virtual desktops"],
    ["input",{"id":"settings-toolbar-desktops","type":"checkbox","data-setting":"toolbarFollowDesktops","data-kind":"bool"}]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"settings-main-desktops"},"Main window follows virtual desktops"],
    ["input",{"id":"settings-main-desktops","type":"checkbox","data-setting":"mainWindowFollowDesktops","data-kind":"bool"}]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"settings-hotkey"},"Global hotkey (Ctrl+Alt+Shift+H)"],
    ["input",{"id":"settings-hotkey","type":"checkbox","data-setting":"globalHotkeyEnabled","data-kind":"bool"}]
  ]],
  ["p",{"class":"note","id":"settings-hotkey-status","role":"status"},""]
]],
["section",{"class":"card","id":"settings-cleanup-card","data-section":"cleanup","aria-labelledby":"settings-cleanup-heading","hidden":""},[
  ["div",{"class":"card-head"},[
    ["h2",{"id":"settings-cleanup-heading"},"Cleanup"],
    ["button",{"type":"button","data-reset-section":"cleanup"},"Reset section"]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"settings-quarantine-default"},"Quarantine instead of delete"],
    ["input",{"id":"settings-quarantine-default","type":"checkbox","data-setting":"cleanupQuarantineByDefault","data-kind":"bool"}]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"settings-restore-point"},"Create a restore point before cleanup"],
    ["input",{"id":"settings-restore-point","type":"checkbox","data-setting":"cleanupCreateRestorePoint","data-kind":"bool"}]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"settings-retention-days"},"Quarantine retention (days)"],
    ["input",{"id":"settings-retention-days","type":"number","min":"1","max":"365","step":"1","data-setting":"quarantineRetentionDays","data-kind":"int"}]
  ]],
  ["div",{"class":"row"},[
    ["label",{"for":"settings-quarantine-gb"},"Quarantine size limit (GB)"],
    ["input",{"id":"settings-quarantine-gb","type":"number","min":"1","max":"100","step":"1","data-kind":"gb"}]
  ]],
  ["p",{"id":"settings-quarantine-text","class":"note"}]
]],
["section",{"class":"card","id":"settings-notifications-card","data-section":"notifications","aria-labelledby":"settings-notifications-heading","hidden":""},[
  ["h2",{"id":"settings-notifications-heading"},"Notifications"],
  ["p",{"class":"note"},"Quiet mode and notification switches are not in the Rust settings file yet. FPM shows no tray notifications or toasts in this build."]
]],
["section",{"class":"card","id":"settings-privacy-card","data-section":"privacy","aria-labelledby":"settings-privacy-heading","hidden":""},[
  ["div",{"class":"card-head"},[
    ["h2",{"id":"settings-privacy-heading"},"Privacy & data"],
    ["button",{"type":"button","data-reset-section":"privacy"},"Reset section"]
  ]],
  ["div",{"class":"dialog-actions"},[
    ["button",{"id":"privacy-refresh","type":"button"},"Refresh report"],
    ["button",{"id":"privacy-open-data","type":"button"},"Open data folder"]
  ]],
  ["p",{"id":"privacy-root","class":"note"}],
  ["p",{"id":"privacy-mode","class":"note"}],
  ["p",{"id":"privacy-count","class":"status","role":"status"}],
  ["ul",{"id":"privacy-locations","class":"cleanup-rows","aria-label":"FPM data locations"}],
  ["h3",{},"Network"],
  ["p",{"id":"privacy-network","class":"subtitle"}],
  ["h3",{},"Never stored"],
  ["p",{"id":"privacy-not-stored","class":"subtitle"}]
]],
["section",{"class":"card","id":"settings-help-card","data-section":"help","aria-labelledby":"settings-help-heading","hidden":""},[
  ["h2",{"id":"settings-help-heading"},"Help"],
  ["div",{"class":"dialog-actions"},[
    ["button",{"id":"help-open-current","type":"button"},"Open help for this page"],
    ["button",{"id":"help-open-shortcuts","type":"button"},"Show keyboard shortcuts"],
    ["button",{"id":"help-open-data","type":"button"},"Open data folder"],
    ["button",{"id":"help-open-logs","type":"button"},"Open log folder"],
    ["button",{"id":"help-replay-tour","type":"button"},"Replay the guided tour"],
    ["button",{"id":"help-run-readiness","type":"button"},"Run readiness check"]
  ]],
  ["p",{"id":"help-status","class":"status","role":"status"}],
  ["p",{"id":"help-readiness-summary","class":"status","role":"status"},"Check FPM subsystems, data folder, rule catalog, and storage headroom."],
  ["ul",{"id":"help-readiness-list","class":"cleanup-rows","aria-label":"Readiness checks","hidden":""}],
  ["p",{"class":"note"},"The guided tour opens nine coach marks. Page help (F1), the shortcut map (Ctrl+/) and the local readiness check are real."]
]],
["section",{"class":"card","id":"settings-about-card","data-section":"about","aria-labelledby":"settings-about-heading","hidden":""},[
  ["h2",{"id":"settings-about-heading"},"About & data"],
  ["p",{"id":"about-version","class":"subtitle"}],
  ["p",{"id":"about-commit","class":"note"}],
  ["p",{"id":"about-build-date","class":"note"}],
  ["p",{"id":"about-channel","class":"note"}],
  ["p",{"id":"about-licence","class":"note"}],
  ["p",{"id":"about-email","class":"note"}],
  ["p",{"id":"about-repository","class":"note"}],
  ["div",{"class":"dialog-actions"},[
    ["button",{"type":"button","data-about-link":"repository"},"Repository"],
    ["button",{"type":"button","data-about-link":"licence"},"Licence"],
    ["button",{"type":"button","data-about-link":"notices"},"Third-party notices"],
    ["button",{"type":"button","data-about-link":"releases"},"Releases"],
    ["button",{"type":"button","data-about-link":"issues"},"Issues"],
    ["button",{"id":"about-feedback","type":"button"},"Feedback page"]
  ]],
  ["p",{"id":"about-status","class":"status","role":"status"}]
]],
["section",{"class":"card","id":"features-card","data-section":"features","aria-labelledby":"features-heading","hidden":""},[
  ["h2",{"id":"features-heading","data-i18n":"Shell_Features"},"Features"],
  ["p",{"class":"subtitle","data-i18n":"Shell_FeaturesIntro"},"Turn features on or off. Pages of off features are hidden everywhere."],
  ["p",{"id":"features-count","class":"status","role":"status"}],
  ["div",{"id":"features-groups","class":"feature-groups"}],
  ["p",{"id":"features-status","class":"status","role":"status"}]
]]
  ]);
})();
