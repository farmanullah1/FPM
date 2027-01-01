// SPDX-License-Identifier: GPL-3.0-or-later
// Three-way exit dialog (port of .NET ExitDialog): Exit everything, Exit but keep the toolbar,
// or Cancel, with an optional "Remember my choice" checkbox. The main process decides when the
// dialog is needed and performs the chosen action.

(function () {
  'use strict';

  var S = window.FpmShell;
  var overlay = null;
  var status = null;
  var remember = null;
  var cancelBtn = null;
  var exitAllBtn = null;
  var keepBtn = null;
  var open = false;
  var busy = false;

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
    overlay = make('div', 'overlay exit-overlay');
    overlay.id = 'exit-overlay';
    overlay.hidden = true;
    overlay.setAttribute('role', 'dialog');
    overlay.setAttribute('aria-modal', 'true');
    overlay.setAttribute('aria-labelledby', 'exit-title');

    var panel = make('section', 'panel exit-panel');
    panel.appendChild(make('h2', '', 'exit-title', 'Exit FPM?'));
    panel.appendChild(make('p', 'subtitle', 'exit-caption',
      'The floating toolbar can keep running after the main window closes, so Boost and the tools stay one click away.'));

    exitAllBtn = make('button', 'exit-choice', 'exit-all', 'Exit everything');
    exitAllBtn.type = 'button';
    keepBtn = make('button', 'exit-choice', 'exit-keep-toolbar', 'Exit but keep the toolbar');
    keepBtn.type = 'button';
    cancelBtn = make('button', '', 'exit-cancel', 'Cancel');
    cancelBtn.type = 'button';
    panel.appendChild(exitAllBtn);
    panel.appendChild(keepBtn);
    panel.appendChild(cancelBtn);

    var row = make('label', 'exit-remember');
    remember = document.createElement('input');
    remember.type = 'checkbox';
    remember.id = 'exit-remember';
    row.appendChild(remember);
    row.appendChild(make('span', '', '', 'Remember my choice'));
    panel.appendChild(row);

    status = make('p', 'status', 'exit-status', '');
    status.setAttribute('role', 'status');
    panel.appendChild(status);

    overlay.appendChild(panel);
    document.body.appendChild(overlay);

    exitAllBtn.addEventListener('click', function () { choose('ExitAll'); });
    keepBtn.addEventListener('click', function () { choose('ExitKeepToolbar'); });
    cancelBtn.addEventListener('click', function () { choose(null); });
  }

  function setBusy(active) {
    busy = active;
    exitAllBtn.disabled = active;
    keepBtn.disabled = active;
    cancelBtn.disabled = active;
    remember.disabled = active;
  }

  function close() {
    if (overlay) {
      overlay.hidden = true;
    }
    open = false;
  }

  function choose(choice) {
    if (busy) {
      return;
    }
    setBusy(true);
    var request = {
      choice: choice,
      remember: choice !== null && remember.checked === true
    };
    if (choice !== null) {
      close();
    }
    S.tauriInvoke('exit_choose', { request: JSON.stringify(request) })
      .then(function () {
        if (choice === null) {
          close();
        }
      })
      .catch(function (err) {
        setBusy(false);
        if (!overlay) { ensureOverlay(); }
        overlay.hidden = false;
        open = true;
        status.textContent = 'Could not exit: ' + err;
      });
  }

  function show() {
    ensureOverlay();
    if (open) {
      return;
    }
    setBusy(false);
    remember.checked = false;
    status.textContent = '';
    overlay.hidden = false;
    open = true;
    cancelBtn.focus();
  }

  document.addEventListener('keydown', function (event) {
    if (open && event.key === 'Escape') {
      event.preventDefault();
      event.stopImmediatePropagation();
      choose(null);
    }
  }, true);

  if (!window.__FPM_POPOUT_PAGE__ && window.__TAURI__ && window.__TAURI__.event &&
      window.__TAURI__.event.listen) {
    window.__TAURI__.event.listen('fpm-exit-prompt', function () {
      show();
    });
  }

  S.showExitPrompt = show;
  S.exitPromptOpen = function () { return open; };
})();
