// SPDX-License-Identifier: GPL-3.0-or-later
// Shell front-end: applies design tokens from the Rust command, theme mode and reduced motion.

(function () {
  'use strict';

  var root = document.documentElement;
  var tokens = null;
  var mode = 'system';
  var themeButtons = {
    light: document.getElementById('theme-light'),
    dark: document.getElementById('theme-dark'),
    system: document.getElementById('theme-system')
  };
  var reduceBox = document.getElementById('reduce-motion');
  var motionQuery = window.matchMedia('(prefers-reduced-motion: reduce)');

  function tauriInvoke(command) {
    if (window.__TAURI__ && window.__TAURI__.core) {
      return window.__TAURI__.core.invoke(command);
    }
    return Promise.reject(new Error('Tauri runtime not available'));
  }

  function setVar(name, value) {
    root.style.setProperty(name, value);
  }

  function applyTokens() {
    if (!tokens) {
      return;
    }
    var prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
    var resolved = mode === 'dark' || (mode === 'system' && prefersDark) ? 'dark' : 'light';
    var pair = tokens[resolved];
    setVar('--accent', pair.accent);
    setVar('--accent-text', resolved === 'dark' ? tokens.dark.background : tokens.light.surface);
    setVar('--bg', pair.background);
    setVar('--surface', pair.surface);
    setVar('--surface-hover', pair.surface_hover);
    setVar('--text', pair.text);
    setVar('--text-secondary', pair.text_secondary);
    setVar('--border', pair.border);
    setVar('--danger', pair.danger);
    setVar('--warn', pair.warn);
    setVar('--space-xs', tokens.spacing.xs + 'px');
    setVar('--space-sm', tokens.spacing.sm + 'px');
    setVar('--space-md', tokens.spacing.md + 'px');
    setVar('--space-lg', tokens.spacing.lg + 'px');
    setVar('--radius-sm', tokens.radius.sm + 'px');
    setVar('--radius-lg', tokens.radius.lg + 'px');
    setVar('--font-body', tokens.type.body + 'px');
    setVar('--font-heading', tokens.type.heading + 'px');
    setVar('--font-title', tokens.type.title + 'px');
    setVar('--motion-fast', tokens.motion.fast_ms + 'ms');
    setVar('--motion-base', tokens.motion.base_ms + 'ms');
    document.body.dataset.theme = resolved;
  }

  function setMode(next) {
    mode = next;
    Object.keys(themeButtons).forEach(function (key) {
      themeButtons[key].setAttribute('aria-pressed', key === mode ? 'true' : 'false');
    });
    applyTokens();
  }

  function applyMotion() {
    root.classList.toggle('reduced', reduceBox.checked);
  }

  Object.keys(themeButtons).forEach(function (key) {
    themeButtons[key].addEventListener('click', function () {
      setMode(key);
    });
  });

  reduceBox.addEventListener('change', applyMotion);
  if (typeof motionQuery.addEventListener === 'function') {
    motionQuery.addEventListener('change', function (event) {
      reduceBox.checked = event.matches;
      applyMotion();
    });
  }
  reduceBox.checked = motionQuery.matches;
  applyMotion();

  var actions = {
    minimize: 'minimize_window',
    maximize: 'toggle_maximize',
    close: 'close_window'
  };
  Object.keys(actions).forEach(function (id) {
    document.getElementById(id).addEventListener('click', function () {
      tauriInvoke(actions[id]).catch(function (err) {
        console.error(err);
      });
    });
  });

  tauriInvoke('design_tokens')
    .then(function (json) {
      tokens = JSON.parse(json);
      applyTokens();
    })
    .catch(function (err) {
      console.error(err);
    });
})();
