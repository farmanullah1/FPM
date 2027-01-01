// SPDX-License-Identifier: GPL-3.0-or-later
// Pop-out button wiring: supported pages open a dedicated window with the same page view.

(function () {
  'use strict';

  var S = window.FpmShell;

  function openKey(key, button) {
    if (window.__FPM_POPOUT_PAGE__) {
      return;
    }
    button.disabled = true;
    S.tauriInvoke('popout_open', { request: JSON.stringify({ page: key }) })
      .catch(function (err) {
        if (typeof S.showToast === 'function') {
          S.showToast(String(err), { kind: 'info' });
        }
      })
      .then(function () {
        button.disabled = false;
      });
  }

  var button = document.getElementById('page-popout');
  if (button) {
    button.addEventListener('click', function () {
      openKey(S.state.currentKey, button);
    });
  }
  var healthButton = document.getElementById('health-open-window');
  if (healthButton) {
    healthButton.addEventListener('click', function () {
      openKey('health-check', healthButton);
    });
  }
  var cleanupButton = document.getElementById('cleanup-open-window');
  if (cleanupButton) {
    cleanupButton.addEventListener('click', function () {
      openKey('deep-cleanup', cleanupButton);
    });
  }
})();
