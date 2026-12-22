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

  function initShell(data) {
    state.pages = data.pages;
    state.paletteEntries = data.palette;
    state.shortcuts = data.shortcuts;
    data.help.forEach(function (topic) {
      state.helpByKey[topic.key] = topic;
    });
    S.renderNavigation();
    S.initOverlays(data);
    S.renderPage();
  }

  Object.keys(S.themeButtons).forEach(function (key) {
    S.themeButtons[key].addEventListener('click', function () {
      S.setMode(key);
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
      initShell(JSON.parse(results[1]));
    })
    .catch(function (err) {
      console.error(err);
    });
})();
