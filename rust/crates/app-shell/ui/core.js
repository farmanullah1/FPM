// SPDX-License-Identifier: GPL-3.0-or-later
// Shell core: shared state, element references, Tauri calls, design tokens, theme and motion.

(function () {
  'use strict';

  function byId(id) {
    return document.getElementById(id);
  }

  var shell = {};
  shell.state = {
    tokens: null,
    pages: [],
    paletteEntries: [],
    shortcuts: [],
    helpByKey: {},
    helpLoaded: false,
    features: [],
    chooserNeeded: false,
    currentKey: 'home',
    historyBack: [],
    historyForward: [],
    refreshLabels: {},
    paletteOpen: false,
    paletteResults: [],
    paletteIndex: -1,
    lastFocus: null,
    mode: 'system'
  };
  shell.el = {
    root: document.documentElement,
    rail: byId('rail'),
    compactBar: byId('compact-bar'),
    back: byId('back'),
    forward: byId('forward'),
    pageTitle: byId('page-title'),
    pageSubtitle: byId('page-subtitle'),
    pageStatus: byId('page-status'),
    paletteOverlay: byId('palette-overlay'),
    paletteQuery: byId('PaletteQuery'),
    paletteList: byId('palette-list'),
    paletteEmpty: byId('palette-empty'),
    paletteClose: byId('palette-close'),
    shortcutsOverlay: byId('shortcuts-overlay'),
    shortcutsList: byId('shortcuts-list'),
    shortcutsClose: byId('shortcuts-close'),
    helpOverlay: byId('help-overlay'),
    helpTitle: byId('help-title'),
    helpSummary: byId('help-summary'),
    helpPoints: byId('help-points'),
    helpClose: byId('help-close'),
    reduceMotion: byId('reduce-motion')
  };
  shell.themeButtons = {
    light: byId('theme-light'),
    dark: byId('theme-dark'),
    system: byId('theme-system')
  };
  shell.motionQuery = window.matchMedia('(prefers-reduced-motion: reduce)');

  shell.tauriInvoke = function (command, args) {
    if (window.__TAURI__ && window.__TAURI__.core) {
      return window.__TAURI__.core.invoke(command, args || {});
    }
    return Promise.reject(new Error('Tauri runtime not available'));
  };

  shell.setVar = function (name, value) {
    shell.el.root.style.setProperty(name, value);
  };

  function px(value) {
    return value + 'px';
  }

  shell.applyTokens = function () {
    var tokens = shell.state.tokens;
    if (!tokens) {
      return;
    }
    var prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
    var mode = shell.state.mode;
    var resolved = mode === 'dark' || (mode === 'system' && prefersDark) ? 'dark' : 'light';
    var pair = tokens[resolved];
    shell.setVar('--accent', pair.accent);
    shell.setVar('--accent-text', tokens.dark.background);
    shell.setVar('--bg', pair.background);
    shell.setVar('--surface', pair.surface);
    shell.setVar('--surface-hover', pair.surface_hover);
    shell.setVar('--surface-active', pair.surface_active);
    shell.setVar('--text', pair.text);
    shell.setVar('--text-secondary', pair.text_secondary);
    shell.setVar('--border', pair.border);
    shell.setVar('--border-focus', pair.border_focus);
    shell.setVar('--danger', pair.danger);
    shell.setVar('--danger-surface', pair.danger_surface);
    shell.setVar('--warn', pair.warn);
    shell.setVar('--warn-surface', pair.warn_surface);
    shell.setVar('--ok', pair.ok);
    shell.setVar('--ok-surface', pair.ok_surface);
    shell.setVar('--space-xs', px(tokens.spacing.xs));
    shell.setVar('--space-sm', px(tokens.spacing.sm));
    shell.setVar('--space-md', px(tokens.spacing.md));
    shell.setVar('--space-lg', px(tokens.spacing.lg));
    shell.setVar('--space-xl', px(tokens.spacing.xl));
    shell.setVar('--radius-sm', px(tokens.radius.sm));
    shell.setVar('--radius-md', px(tokens.radius.md));
    shell.setVar('--radius-lg', px(tokens.radius.lg));
    shell.setVar('--radius-xl', px(tokens.radius.xl));
    shell.setVar('--font-caption', px(tokens.type.caption));
    shell.setVar('--font-body', px(tokens.type.body));
    shell.setVar('--font-heading', px(tokens.type.heading));
    shell.setVar('--font-title', px(tokens.type.title));
    shell.setVar('--motion-fast', tokens.motion.fast_ms + 'ms');
    shell.setVar('--motion-base', tokens.motion.base_ms + 'ms');
    shell.setVar('--motion-slow', tokens.motion.slow_ms + 'ms');
    shell.setVar('--hairline', '1px');
    shell.setVar('--titlebar-height', '40px');
    shell.setVar('--focus-width', '2px');
    shell.setVar('--focus-offset', '2px');
    shell.setVar('--focus-color', pair.text);
    shell.setVar('--card-max-width', '560px');
    document.body.dataset.theme = resolved;
  };

  shell.setMode = function (next) {
    shell.state.mode = next;
    Object.keys(shell.themeButtons).forEach(function (key) {
      shell.themeButtons[key].setAttribute('aria-pressed', key === next ? 'true' : 'false');
    });
    shell.applyTokens();
  };

  window.FpmShell = shell;
})();
