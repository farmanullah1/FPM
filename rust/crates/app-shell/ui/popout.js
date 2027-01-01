// SPDX-License-Identifier: GPL-3.0-or-later
// Pop-out button wiring: supported pages open a dedicated window with the same page view.

(function () {
  'use strict';

  var S = window.FpmShell;
  var button = document.getElementById('page-popout');
  if (!button) {
    return;
  }

  button.addEventListener('click', function () {
    var page = S.state.currentKey;
    if (window.__FPM_POPOUT_PAGE__) {
      return;
    }
    button.disabled = true;
    S.tauriInvoke('popout_open', { request: JSON.stringify({ page: page }) })
      .catch(function (err) {
        if (typeof S.showToast === 'function') {
          S.showToast(String(err), { kind: 'info' });
        }
      })
      .then(function () {
        button.disabled = false;
      });
  });
})();
