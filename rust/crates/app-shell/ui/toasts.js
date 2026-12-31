// SPDX-License-Identifier: GPL-3.0-or-later
// Reusable toast/snackbar stack: aria-live="polite", 6 s auto-dismiss (matching
// dialogs_toasts::UNDO_TOAST_LIFETIME), pause on hover, optional Undo action.

(function () {
  'use strict';

  var S = window.FpmShell;
  var DEFAULT_MS = 6000;
  var host = null;

  function ensureHost() {
    if (host && document.contains(host)) {
      return host;
    }
    host = document.createElement('div');
    host.id = 'fpm-toast-host';
    host.className = 'fpm-toast-host';
    host.setAttribute('aria-live', 'polite');
    host.setAttribute('aria-atomic', 'false');
    document.body.appendChild(host);
    return host;
  }

  function showToast(message, options) {
    if (!message) {
      return;
    }
    var opts = options || {};
    var kind = opts.kind || 'info';
    var duration = typeof opts.durationMs === 'number' ? opts.durationMs : DEFAULT_MS;
    var container = ensureHost();
    while (container.children.length >= 4) {
      container.removeChild(container.firstChild);
    }

    var toast = document.createElement('div');
    toast.className = 'fpm-toast';
    toast.setAttribute('role', 'status');
    toast.setAttribute('data-kind', kind);

    var text = document.createElement('span');
    text.className = 'fpm-toast-text';
    text.textContent = String(message);
    toast.appendChild(text);

    var timer = null;
    function dismiss() {
      if (timer) {
        clearTimeout(timer);
        timer = null;
      }
      if (toast.parentNode) {
        toast.parentNode.removeChild(toast);
      }
    }

    if (typeof opts.onUndo === 'function') {
      var undoBtn = document.createElement('button');
      undoBtn.type = 'button';
      undoBtn.className = 'fpm-toast-undo';
      undoBtn.textContent = opts.undoLabel || 'Undo';
      undoBtn.addEventListener('click', function () {
        dismiss();
        opts.onUndo();
      });
      toast.appendChild(undoBtn);
    }

    var closeBtn = document.createElement('button');
    closeBtn.type = 'button';
    closeBtn.className = 'fpm-toast-close';
    closeBtn.setAttribute('aria-label', 'Dismiss notification');
    closeBtn.textContent = '×';
    closeBtn.addEventListener('click', dismiss);
    toast.appendChild(closeBtn);

    function startTimer() {
      if (duration > 0 && !timer) {
        timer = setTimeout(dismiss, duration);
      }
    }

    toast.addEventListener('mouseenter', function () {
      if (timer) {
        clearTimeout(timer);
        timer = null;
      }
    });
    toast.addEventListener('mouseleave', startTimer);

    container.appendChild(toast);
    startTimer();
  }

  S.showToast = showToast;
})();
