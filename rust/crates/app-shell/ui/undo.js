// SPDX-License-Identifier: GPL-3.0-or-later
// Undo Center card (card V10-R2-04): quarantined files with Restore, protected paths, recent
// cleanup runs, Recycle Bin size, the restore timeline and the restore-point request.

(function () {
  'use strict';

  var S = window.FpmShell;
  var state = S.state;
  var card = document.getElementById('undo-card');
  var refreshButton = document.getElementById('undo-refresh');
  var statusEl = document.getElementById('undo-status');
  var quarantineSummaryEl = document.getElementById('undo-quarantine-summary');
  var quarantineListEl = document.getElementById('undo-quarantine-list');
  var protectedSummaryEl = document.getElementById('undo-protected-summary');
  var protectedListEl = document.getElementById('undo-protected-list');
  var historySummaryEl = document.getElementById('undo-history-summary');
  var historyListEl = document.getElementById('undo-history-list');
  var recycleSummaryEl = document.getElementById('undo-recycle-summary');
  var restorePointTextEl = document.getElementById('undo-restore-point-text');
  var restorePointButton = document.getElementById('undo-restore-point-create');
  var restorePointStatusEl = document.getElementById('undo-restore-point-status');
  var timelineListEl = document.getElementById('undo-timeline-list');
  var loaded = false;
  var busy = false;

  function setText(el, message) {
    el.textContent = message;
  }

  function addLine(parent, className, text) {
    var line = document.createElement('p');
    line.className = className;
    line.textContent = text;
    parent.appendChild(line);
    return line;
  }

  function clearList(el) {
    el.innerHTML = '';
  }

  function renderQuarantine(data) {
    setText(quarantineSummaryEl, data.quarantineSummary || 'Quarantine is empty.');
    clearList(quarantineListEl);
    (data.quarantine || []).forEach(function (entry) {
      var li = document.createElement('li');
      li.className = 'cleanup-row';
      var head = document.createElement('div');
      head.className = 'cleanup-row-head';
      var title = document.createElement('strong');
      title.textContent = entry.name;
      head.appendChild(title);
      var button = document.createElement('button');
      button.type = 'button';
      button.textContent = 'Restore';
      button.setAttribute('aria-label', 'Restore ' + entry.name + ' to its original path');
      button.addEventListener('click', function () {
        restore(entry.id, entry.name);
      });
      head.appendChild(button);
      li.appendChild(head);
      addLine(li, 'cleanup-detail', entry.detailText);
      addLine(li, 'cleanup-path', entry.originalPath);
      quarantineListEl.appendChild(li);
    });
  }

  function renderProtected(data) {
    setText(protectedSummaryEl, data.protectedSummary || 'No protected paths.');
    clearList(protectedListEl);
    (data.protectedPaths || []).forEach(function (path) {
      var li = document.createElement('li');
      li.className = 'cleanup-row';
      addLine(li, 'cleanup-path', path);
      protectedListEl.appendChild(li);
    });
  }

  function renderHistory(data) {
    setText(historySummaryEl, data.historySummary || 'No cleanup run has been recorded yet.');
    clearList(historyListEl);
    (data.recentRuns || []).forEach(function (run) {
      var li = document.createElement('li');
      li.className = 'cleanup-row';
      addLine(li, 'cleanup-detail', run.displayText);
      historyListEl.appendChild(li);
    });
  }

  function renderTimeline(data) {
    clearList(timelineListEl);
    (data.timeline || []).forEach(function (row) {
      var li = document.createElement('li');
      li.className = 'cleanup-row';
      var head = document.createElement('div');
      head.className = 'cleanup-row-head';
      var title = document.createElement('strong');
      title.textContent = row.title;
      head.appendChild(title);
      var meta = document.createElement('span');
      meta.className = 'cleanup-meta';
      meta.textContent = row.occurredText + ' · ' + row.type + ' · ' + row.actionText;
      head.appendChild(meta);
      li.appendChild(head);
      addLine(li, 'cleanup-detail', row.detail);
      if (!row.undoAvailable && row.reason) {
        addLine(li, 'note', row.reason);
      }
      timelineListEl.appendChild(li);
    });
  }

  function render(data) {
    renderQuarantine(data);
    renderProtected(data);
    renderHistory(data);
    setText(recycleSummaryEl, data.recycleBinSummary || 'Recycle Bin size is unavailable.');
    setText(restorePointTextEl, data.lastRestorePointText || 'No restore point created through FPM.');
    renderTimeline(data);
  }

  function refresh() {
    if (busy) {
      return;
    }
    busy = true;
    refreshButton.disabled = true;
    setText(statusEl, 'Refreshing Undo Center…');
    S.tauriInvoke('cleanup_overview')
      .then(function (payload) {
        busy = false;
        refreshButton.disabled = false;
        loaded = true;
        var data = JSON.parse(payload);
        render(data);
        setText(statusEl, data.statusMessage || 'Undo Center refreshed.');
      })
      .catch(function (err) {
        busy = false;
        refreshButton.disabled = false;
        setText(statusEl, 'Undo Center could not be refreshed: ' + String(err));
      });
  }

  function restore(entryId, name) {
    setText(statusEl, 'Restoring ' + name + '…');
    var request = JSON.stringify({ entryId: entryId });
    S.tauriInvoke('quarantine_restore', { request: request })
      .then(function (payload) {
        var result = JSON.parse(payload);
        setText(statusEl, result.message);
        refresh();
      })
      .catch(function (err) {
        setText(statusEl, 'The file could not be restored: ' + String(err));
      });
  }

  function requestRestorePoint() {
    restorePointButton.disabled = true;
    setText(restorePointStatusEl, 'Requesting a restore point…');
    S.tauriInvoke('restore_point_create')
      .then(function (payload) {
        restorePointButton.disabled = false;
        var result = JSON.parse(payload);
        setText(restorePointStatusEl, result.message);
        if (result.success) {
          refresh();
        }
      })
      .catch(function (err) {
        restorePointButton.disabled = false;
        setText(restorePointStatusEl, 'Restore point request failed: ' + String(err));
      });
  }

  function showUndoCard() {
    var visible = state.currentKey === 'storage';
    card.hidden = !visible;
    if (visible && !loaded) {
      refresh();
    } else if (visible && typeof S.refreshUndoCenter === 'function') {
      S.refreshUndoCenter();
    }
  }

  document.getElementById('undo-open-recycle').addEventListener('click', function () {
    S.tauriInvoke('undo_open_recycle_bin').then(function (message) {
      setText(statusEl, message);
    }).catch(function (err) {
      setText(statusEl, 'The Recycle Bin could not be opened: ' + String(err));
    });
  });
  document.getElementById('undo-open-reports').addEventListener('click', function () {
    S.tauriInvoke('open_data_target', { target: 'reports' }).then(function (message) {
      setText(statusEl, message);
    }).catch(function (err) {
      setText(statusEl, 'The reports folder could not be opened: ' + String(err));
    });
  });
  refreshButton.addEventListener('click', refresh);
  restorePointButton.addEventListener('click', requestRestorePoint);
  S.showUndoCard = showUndoCard;
  S.refreshUndoCenter = refresh;
})();
