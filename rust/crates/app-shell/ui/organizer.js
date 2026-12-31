// SPDX-License-Identifier: GPL-3.0-or-later
// Smart Folder Organizer UI: preview -> explicit approve -> move -> one-click undo.

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var lastPlan = null;

  function renderPlan(plan) {
    lastPlan = plan;
    var list = byId('organizer-preview-list');
    var summary = byId('organizer-status');
    var applyBtn = byId('organizer-apply');
    var undoBtn = byId('organizer-undo');
    if (!list || !summary || !applyBtn || !undoBtn) {
      return;
    }
    summary.textContent = plan.message || '';
    undoBtn.disabled = !plan.canUndo;
    applyBtn.disabled = !plan.moves || plan.moves.length === 0;
    list.innerHTML = '';
    var cats = plan.countsByCategory || {};
    Object.keys(cats).sort().forEach(function (cat) {
      var li = document.createElement('li');
      li.className = 'cleanup-row';
      li.textContent = cat + ': ' + cats[cat] + ' file(s)';
      list.appendChild(li);
    });
  }

  function showCard() {
    var card = byId('organizer-card');
    if (!card) {
      return;
    }
    card.hidden = S.state.currentKey !== 'storage';
  }

  function runUndo() {
    S.tauriInvoke('organizer_undo')
      .then(function (json) {
        var res = JSON.parse(json);
        byId('organizer-status').textContent = res.message || '';
        byId('organizer-undo').disabled = !res.canUndo;
        if (typeof S.showToast === 'function') {
          S.showToast(res.message, { kind: 'ok' });
        }
      })
      .catch(function (err) {
        byId('organizer-status').textContent = String(err);
      });
  }

  function bind() {
    var previewBtn = byId('organizer-preview');
    var applyBtn = byId('organizer-apply');
    var undoBtn = byId('organizer-undo');
    var input = byId('organizer-folder');
    if (!previewBtn || !applyBtn || !undoBtn || !input) {
      return;
    }
    previewBtn.addEventListener('click', function () {
      S.tauriInvoke('organizer_preview', { folder: input.value })
        .then(function (json) { renderPlan(JSON.parse(json)); })
        .catch(function (err) {
          byId('organizer-status').textContent = String(err);
          applyBtn.disabled = true;
        });
    });
    applyBtn.addEventListener('click', function () {
      if (!lastPlan || !lastPlan.moves || lastPlan.moves.length === 0) {
        return;
      }
      applyBtn.disabled = true;
      S.tauriInvoke('organizer_apply', { folder: input.value })
        .then(function (json) {
          var res = JSON.parse(json);
          byId('organizer-status').textContent = res.message || '';
          byId('organizer-preview-list').innerHTML = '';
          undoBtn.disabled = !res.canUndo;
          if (typeof S.showToast === 'function') {
            S.showToast(res.message, { kind: 'ok', onUndo: res.canUndo ? runUndo : null });
          }
        })
        .catch(function (err) {
          byId('organizer-status').textContent = String(err);
        });
    });
    undoBtn.addEventListener('click', runUndo);
  }

  S.showOrganizerCard = showCard;
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', bind);
  } else {
    bind();
  }
})();
