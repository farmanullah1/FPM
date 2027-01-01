// SPDX-License-Identifier: GPL-3.0-or-later
// Shell bootstrap: wires theme, motion, window buttons and overlays, then loads Rust data.

(function () {
  'use strict';

  var S = window.FpmShell;
  var state = S.state;
  var el = S.el;

  function applyMotion() {
    el.root.classList.toggle('reduced', el.reduceMotion.checked);
  }

  function applyShellData(data) {
    state.pages = data.pages;
    state.paletteEntries = data.palette;
    state.features = data.features || [];
    state.chooserNeeded = data.chooserNeeded === true;
    state.appearance = data.appearance || null;
    if (state.appearance) {
      state.mode = themeName(state.appearance.themeMode);
      Object.keys(S.themeButtons).forEach(function (key) {
        S.themeButtons[key].setAttribute('aria-pressed', key === state.mode ? 'true' : 'false');
      });
    }
    if (typeof S.applyLanguage === 'function') {
      S.applyLanguage(data.i18n);
    }
    if (state.tokens) {
      S.applyTokens();
    }
    if (!state.helpLoaded && data.help) {
      state.shortcuts = data.shortcuts;
      data.help.forEach(function (topic) {
        state.helpByKey[topic.key] = topic;
      });
      S.initOverlays(data);
      state.helpLoaded = true;
    }
    if (!S.pageFor(state.currentKey)) {
      state.currentKey = 'home';
      state.historyBack = [];
      state.historyForward = [];
    }
    S.renderNavigation();
    S.renderPage();
    if (typeof S.renderFeatures === 'function') {
      S.renderFeatures();
    }
    if (typeof S.renderAppearance === 'function') {
      S.renderAppearance();
    }
    if (typeof S.renderLanguages === 'function') {
      S.renderLanguages();
    }
  }

  function themeName(value) {
    if (value === 1) { return 'light'; }
    if (value === 2) { return 'dark'; }
    return 'system';
  }

  function themeValue(key) {
    if (key === 'light') { return 1; }
    if (key === 'dark') { return 2; }
    return 3;
  }

  Object.keys(S.themeButtons).forEach(function (key) {
    S.themeButtons[key].addEventListener('click', function () {
      S.setMode(key);
      S.tauriInvoke('save_appearance', { request: JSON.stringify({ theme: themeValue(key) }) })
        .then(function (result) {
          S.applyShellData(JSON.parse(result));
        })
        .catch(function (err) {
          console.error(err);
        });
    });
  });
  el.reduceMotion.addEventListener('change', applyMotion);
  if (typeof S.motionQuery.addEventListener === 'function') {
    S.motionQuery.addEventListener('change', function (event) {
      el.reduceMotion.checked = event.matches;
      applyMotion();
    });
  }
  el.reduceMotion.checked = S.motionQuery.matches;
  applyMotion();

  if (el.searchPill) {
    el.searchPill.addEventListener('click', S.openPalette);
  }
  el.back.addEventListener('click', S.goBack);
  el.forward.addEventListener('click', S.goForward);
  el.paletteQuery.addEventListener('input', function () {
    state.paletteIndex = 0;
    S.renderPalette();
  });
  el.paletteClose.addEventListener('click', S.closeOverlays);
  el.shortcutsClose.addEventListener('click', S.closeOverlays);
  el.helpClose.addEventListener('click', S.closeOverlays);
  document.addEventListener('keydown', S.onKeyDown);
  S.applyShellData = applyShellData;

  var actions = { minimize: 'minimize_window', maximize: 'toggle_maximize', close: 'close_window' };
  Object.keys(actions).forEach(function (id) {
    document.getElementById(id).addEventListener('click', function () {
      S.tauriInvoke(actions[id]).catch(function (err) {
        console.error(err);
      });
    });
  });

  Promise.all([S.tauriInvoke('design_tokens'), S.tauriInvoke('shell_data')])
    .then(function (results) {
      state.tokens = JSON.parse(results[0]);
      S.applyTokens();
      var shellData = JSON.parse(results[1]);
      var popoutPage = typeof window.__FPM_POPOUT_PAGE__ === 'string'
        ? window.__FPM_POPOUT_PAGE__ : null;
      var popoutSurface = typeof window.__FPM_POPOUT_SURFACE__ === 'string'
        ? window.__FPM_POPOUT_SURFACE__ : null;
      if (popoutPage) {
        document.body.classList.add('popout-mode');
        if (popoutSurface === 'health-check' || popoutSurface === 'deep-cleanup') {
          document.body.classList.add('surface-' + popoutSurface);
        }
        state.currentKey = popoutPage === 'memory' ? 'process' : popoutPage;
        state.chooserNeeded = false;
      }
      if (typeof S.prepareOnboarding === 'function') {
        S.prepareOnboarding(popoutPage ? { onboardingNeeded: false } : shellData);
      }
      applyShellData(shellData);
      if (popoutSurface === 'health-check') {
        el.pageTitle.textContent = 'Health check';
        el.pageSubtitle.textContent = 'Seven read-only checks across this PC';
      } else if (popoutSurface === 'deep-cleanup') {
        el.pageTitle.textContent = 'Deep cleanup';
        el.pageSubtitle.textContent = 'Scan, review, then one confirm';
      }
      if (!popoutPage) {
        if (typeof S.showSplash === 'function') {
          S.showSplash(shellData.splash);
        }
        if (typeof S.showOnboarding === 'function') {
          S.showOnboarding(shellData);
        }
      }
    })
    .catch(function (err) {
      console.error(err);
    });
})();
