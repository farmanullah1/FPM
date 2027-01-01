// SPDX-License-Identifier: GPL-3.0-or-later
// Local crash report dialog (port of .NET CrashDialogWindow): shows the redacted report with
// Restart FPM and Close. Nothing is uploaded. Also captures unhandled frontend errors.

(function () {
  'use strict';

  var S = window.FpmShell;
  if (window.__FPM_POPOUT_PAGE__) {
    return;
  }
  var overlay = null;
  var reportBox = null;
  var status = null;
  var restartBtn = null;
  var closeBtn = null;
  var open = false;
  var busy = false;
  var reporting = false;

  function make(tag, className, id, text) {
    var node = document.createElement(tag);
    if (className) { node.className = className; }
    if (id) { node.id = id; }
    if (text !== undefined) { node.textContent = text; }
    return node;
  }

  function ensureOverlay() {
    if (overlay) {
      return;
    }
    overlay = make('div', 'overlay crash-overlay');
    overlay.id = 'crash-overlay';
    overlay.hidden = true;
    overlay.setAttribute('role', 'dialog');
    overlay.setAttribute('aria-modal', 'true');
    overlay.setAttribute('aria-labelledby', 'crash-title');

    var panel = make('section', 'panel crash-panel');
    panel.appendChild(make('h2', '', 'crash-title', 'FPM ran into an unexpected error'));
    panel.appendChild(make('p', 'subtitle', 'crash-subtitle',
      'A redacted diagnostic report was saved locally. Nothing is uploaded.'));

    reportBox = make('textarea', 'crash-report', 'crash-report');
    reportBox.readOnly = true;
    reportBox.setAttribute('aria-label', 'Redacted crash report');
    reportBox.spellcheck = false;
    panel.appendChild(reportBox);

    var actions = make('div', 'crash-actions');
    status = make('p', 'status', 'crash-status', '');
    status.setAttribute('role', 'status');
    restartBtn = make('button', 'crash-primary', 'crash-restart', 'Restart FPM');
    restartBtn.type = 'button';
    closeBtn = make('button', '', 'crash-close', 'Close');
    closeBtn.type = 'button';
    actions.appendChild(status);
    actions.appendChild(restartBtn);
    actions.appendChild(closeBtn);
    panel.appendChild(actions);

    overlay.appendChild(panel);
    document.body.appendChild(overlay);

    restartBtn.addEventListener('click', function () {
      if (busy) { return; }
      setBusy(true);
      S.tauriInvoke('crash_restart')
        .then(function () { close(); })
        .catch(function (err) {
          setBusy(false);
          status.textContent = String(err);
        });
    });
    closeBtn.addEventListener('click', function () { dismiss(); });
  }

  function setBusy(active) {
    busy = active;
    restartBtn.disabled = active;
    closeBtn.disabled = active;
  }

  function close() {
    if (overlay) {
      overlay.hidden = true;
    }
    open = false;
    busy = false;
  }

  function dismiss() {
    if (busy) {
      return;
    }
    setBusy(true);
    S.tauriInvoke('crash_dismiss')
      .then(close)
      .catch(function (err) {
        setBusy(false);
        status.textContent = String(err);
      });
  }

  function show(text) {
    ensureOverlay();
    setBusy(false);
    status.textContent = '';
    reportBox.value = text || '';
    overlay.hidden = false;
    open = true;
    closeBtn.focus();
  }

  function capture(source, message, detail) {
    if (reporting || !message) {
      return;
    }
    reporting = true;
    S.tauriInvoke('crash_capture', {
      request: JSON.stringify({
        source: source,
        message: String(message),
        detail: String(detail || '')
      })
    }).then(function (result) {
      reporting = false;
      var data = JSON.parse(result);
      if (data && data.text) {
        show(data.text);
      }
    }).catch(function () {
      reporting = false;
    });
  }

  document.addEventListener('keydown', function (event) {
    if (open && event.key === 'Escape') {
      event.preventDefault();
      event.stopImmediatePropagation();
      dismiss();
    }
  }, true);

  if (window.__TAURI__ && window.__TAURI__.event && window.__TAURI__.event.listen) {
    window.addEventListener('error', function (event) {
      var detail = (event.error && event.error.stack) || '';
      if (!detail && event.filename) {
        detail = event.filename + ':' + event.lineno + ':' + event.colno;
      }
      capture('Frontend error', event.message, detail);
    });
    window.addEventListener('unhandledrejection', function (event) {
      var reason = event.reason;
      var message = reason && reason.message ? reason.message : String(reason);
      var stack = reason && reason.stack ? reason.stack : '';
      capture('Unhandled promise rejection', message, stack);
    });
  }

  S.tauriInvoke('crash_state')
    .then(function (result) {
      var data = JSON.parse(result);
      if (data && data.pending === true && data.text) {
        show(data.text);
      }
    })
    .catch(function () { /* no pending report or bridge unavailable */ });

  S.showCrashDialog = show;
  S.crashDialogOpen = function () { return open; };
})();
