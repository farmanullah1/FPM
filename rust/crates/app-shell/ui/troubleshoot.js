// SPDX-License-Identifier: GPL-3.0-or-later
// Troubleshoot page card (card V10-R3-07): fixed catalog categories, fix preview with
// confirmation, and honest results. Elevated helper fixes report SKIPPED_ELEVATION; network
// diagnostics reports Unavailable under L26; DNS flush uses the local ipconfig command.

(function () {
  'use strict';

  var S = window.FpmShell;
  var stateModel = S.state;
  var byId = function (id) { return document.getElementById(id); };
  var loaded = false;
  var busy = false;
  var category = 'Internet';
  var payload = null;
  var selected = null;

  function featureOn() {
    var match = (stateModel.features || []).filter(function (f) {
      return f.id === 'tools.troubleshoot';
    })[0];
    return !match || match.enabled !== false;
  }

  function setText(id, text) {
    var node = byId(id);
    if (node) { node.textContent = text || ''; }
  }

  function markCategory() {
    var buttons = byId('troubleshoot-categories').querySelectorAll('button');
    buttons.forEach(function (button) {
      button.setAttribute('aria-pressed', String(button.dataset.category === category));
    });
  }

  function fixRow(fix) {
    var li = document.createElement('li');
    var button = document.createElement('button');
    button.type = 'button';
    button.className = 'cleanup-row';
    button.setAttribute('aria-label', fix.title);
    button.dataset.fixId = fix.id;
    var title = document.createElement('strong');
    title.textContent = fix.title;
    button.appendChild(title);
    var explanation = document.createElement('span');
    explanation.className = 'note';
    explanation.textContent = ' ' + fix.explanation + ' ' + fix.preview;
    button.appendChild(explanation);
    button.addEventListener('click', function () {
      if (busy) { return; }
      S.tauriInvoke('troubleshoot_select', { request: JSON.stringify({ id: fix.id }) })
        .then(function (result) {
          var data = JSON.parse(result);
          selected = data.selected;
          byId('troubleshoot-confirm').hidden = !data.confirmVisible;
          if (selected) {
            setText('troubleshoot-selected-title', selected.title);
            setText('troubleshoot-selected-explanation', selected.explanation);
            setText('troubleshoot-selected-preview', selected.preview);
          }
          if (data.runResult) { setText('troubleshoot-result', data.runResult); }
        })
        .catch(function (err) {
          setText('troubleshoot-result', 'Troubleshoot failed: ' + String(err));
        });
    });
    li.appendChild(button);
    return li;
  }

  function render(data) {
    payload = data;
    loaded = true;
    if (data.category) { category = data.category; }
    markCategory();
    setText('troubleshoot-status', data.statusMessage);
    if (!selected) {
      setText('troubleshoot-result', data.runResult);
      setText('troubleshoot-selected-preview', 'Choose a category, then review one fix.');
    }
    var list = byId('troubleshoot-fixes');
    list.innerHTML = '';
    (data.fixes || []).forEach(function (fix) { list.appendChild(fixRow(fix)); });
  }

  function load() {
    if (busy) { return; }
    busy = true;
    S.tauriInvoke('troubleshoot_state', { category: category })
      .then(function (result) {
        busy = false;
        selected = null;
        byId('troubleshoot-confirm').hidden = true;
        setText('troubleshoot-selected-title', 'Choose a fix');
        setText('troubleshoot-selected-explanation', 'Choose a category, then review one fix.');
        setText('troubleshoot-selected-preview', 'No fix is selected.');
        render(JSON.parse(result));
      })
      .catch(function (err) {
        busy = false;
        setText('troubleshoot-result', 'Could not load troubleshoot fixes: ' + String(err));
      });
  }

  byId('troubleshoot-refresh').addEventListener('click', load);
  byId('troubleshoot-categories').addEventListener('click', function (event) {
    var button = event.target.closest('button[data-category]');
    if (!button) { return; }
    category = button.dataset.category;
    load();
  });
  byId('troubleshoot-cancel').addEventListener('click', function () {
    selected = null;
    byId('troubleshoot-confirm').hidden = true;
    setText('troubleshoot-result', 'Fix cancelled. Nothing was run.');
  });
  byId('troubleshoot-confirm-run').addEventListener('click', function () {
    if (!selected || busy) { return; }
    busy = true;
    setText('troubleshoot-result', 'Running ' + selected.title + '...');
    S.tauriInvoke('troubleshoot_run', { request: JSON.stringify({ id: selected.id }) })
      .then(function (result) {
        busy = false;
        var data = JSON.parse(result);
        byId('troubleshoot-confirm').hidden = !data.confirmVisible;
        setText('troubleshoot-result', data.runResult);
        setText('troubleshoot-status', data.runResult);
      })
      .catch(function (err) {
        busy = false;
        setText('troubleshoot-result', 'Failed · ' + String(err));
      });
  });

  function showCards() {
    var onPage = stateModel.currentKey === 'troubleshoot' && featureOn();
    byId('troubleshoot-card').hidden = !onPage;
    if (onPage && !loaded && !busy) {
      load();
    }
  }

  S.showTroubleshootCards = showCards;
})();
