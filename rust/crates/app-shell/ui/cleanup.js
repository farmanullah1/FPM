// SPDX-License-Identifier: GPL-3.0-or-later
// Storage page cleanup flow (cards V10-R2-02, V10-R2-03, V10-R2-04): read-only scan, explicit
// approval through the command gate ("proceed", "only 1, 2", "keep 1, 2"), review sheet and
// typed execution with optional quarantine. Nothing is deleted before an approved plan exists;
// a dry run never changes files; quarantined files can be restored.

(function () {
  'use strict';

  var S = window.FpmShell;
  var state = S.state;
  var card = document.getElementById('cleanup-card');
  var scanButton = document.getElementById('cleanup-scan');
  var statusEl = document.getElementById('cleanup-status');
  var notesEl = document.getElementById('cleanup-notes');
  var rowsEl = document.getElementById('cleanup-rows');
  var commandEl = document.getElementById('cleanup-command');
  var approveButton = document.getElementById('cleanup-approve');
  var approvalStatusEl = document.getElementById('cleanup-approval-status');
  var quarantineToggle = document.getElementById('cleanup-quarantine');
  var reviewEl = document.getElementById('cleanup-review');
  var reviewMessageEl = document.getElementById('cleanup-review-message');
  var reviewListEl = document.getElementById('cleanup-review-list');
  var dryRunButton = document.getElementById('cleanup-dry-run');
  var deleteButton = document.getElementById('cleanup-delete');
  var reportEl = document.getElementById('cleanup-report');
  var reportSummaryEl = document.getElementById('cleanup-report-summary');
  var reportListEl = document.getElementById('cleanup-report-list');
  var undoButton = document.getElementById('cleanup-undo-quarantine');
  var undoStatusEl = document.getElementById('cleanup-undo-status');
  var busy = false;
  var pendingPlanId = null;
  var reportEntryIds = [];

  function setStatus(el, message) {
    el.textContent = message;
  }

  function addLine(parent, className, text) {
    var line = document.createElement('p');
    line.className = className;
    line.textContent = text;
    parent.appendChild(line);
  }

  function addBox(parent, className, text) {
    var box = document.createElement('span');
    box.className = className;
    box.textContent = text;
    parent.appendChild(box);
  }

  function renderRow(row) {
    var item = document.createElement('li');
    item.className = 'cleanup-row';
    item.dataset.number = String(row.number);
    var head = document.createElement('div');
    head.className = 'cleanup-row-head';
    var label = document.createElement('label');
    label.className = 'cleanup-pick';
    var checkbox = document.createElement('input');
    checkbox.type = 'checkbox';
    checkbox.className = 'cleanup-check';
    checkbox.checked = Boolean(row.isSelected);
    checkbox.setAttribute('aria-label', 'Include row ' + row.number + ': ' + row.title);
    label.appendChild(checkbox);
    var title = document.createElement('strong');
    title.textContent = row.number + '. ' + row.title;
    label.appendChild(title);
    head.appendChild(label);
    var meta = document.createElement('span');
    meta.className = 'cleanup-meta';
    var tags = [row.tierText, row.confidenceText];
    if (row.isRunning) {
      tags.push('Running');
    }
    meta.textContent = row.sizeText + ' · ' + tags.join(' · ');
    head.appendChild(meta);
    item.appendChild(head);
    addLine(item, 'cleanup-detail', row.detailText);
    if (row.pathText) {
      addLine(item, 'cleanup-path', row.pathText);
    }
    addLine(item, 'cleanup-safety', row.safetyText + ' ' + row.rebuildText);
    rowsEl.appendChild(item);
  }

  function selectedNumbers() {
    return Array.prototype.slice.call(rowsEl.querySelectorAll('.cleanup-check'))
      .filter(function (box) { return box.checked; })
      .map(function (box) {
        return parseInt(box.closest('.cleanup-row').dataset.number, 10);
      });
  }

  function resetReview() {
    pendingPlanId = null;
    reportEntryIds = [];
    reviewEl.hidden = true;
    reviewListEl.innerHTML = '';
    reportEl.hidden = true;
    reportListEl.innerHTML = '';
    undoButton.hidden = true;
    undoButton.textContent = 'Undo quarantine';
    setStatus(undoStatusEl, '');
  }

  function renderScanResult(result) {
    rowsEl.innerHTML = '';
    resetReview();
    if (result.itemCount === 0) {
      setStatus(statusEl, 'Scan complete: no cleanable files found.');
    } else {
      var noun = result.itemCount === 1 ? 'row' : 'rows';
      setStatus(statusEl, 'Scan complete: ' + result.itemCount + ' ' + noun + ' · ' +
        result.totalText + '.');
    }
    var notes = result.notes || [];
    if (notes.length > 0) {
      notesEl.textContent = 'Notes: ' + notes.join(' ');
      notesEl.hidden = false;
    } else {
      notesEl.hidden = true;
    }
    (result.rows || []).forEach(renderRow);
  }

  function scan() {
    if (busy) {
      return;
    }
    busy = true;
    scanButton.disabled = true;
    setStatus(statusEl, 'Scanning…');
    resetReview();
    setStatus(approvalStatusEl, '');
    S.tauriInvoke('cleanup_scan')
      .then(function (payload) {
        busy = false;
        scanButton.disabled = false;
        renderScanResult(JSON.parse(payload));
      })
      .catch(function (err) {
        busy = false;
        scanButton.disabled = false;
        rowsEl.innerHTML = '';
        resetReview();
        setStatus(statusEl, String(err));
      });
  }

  function renderReview(result) {
    reviewListEl.innerHTML = '';
    reviewEl.hidden = false;
    pendingPlanId = result.planId;
    setStatus(reviewMessageEl, result.message);
    (result.items || []).forEach(function (item) {
      var li = document.createElement('li');
      li.className = 'cleanup-row';
      var title = document.createElement('strong');
      title.textContent = item.number + '. ' + item.title;
      li.appendChild(title);
      var meta = document.createElement('p');
      meta.className = 'cleanup-meta';
      meta.textContent = item.category + ' · ' + item.sizeText + ' · ' + item.actionText;
      li.appendChild(meta);
      addLine(li, 'cleanup-path', item.pathText);
      reviewListEl.appendChild(li);
    });
    dryRunButton.disabled = false;
    deleteButton.disabled = false;
  }

  function approve() {
    if (busy) {
      return;
    }
    busy = true;
    approveButton.disabled = true;
    resetReview();
    setStatus(approvalStatusEl, 'Checking approval…');
    var request = JSON.stringify({
      command: commandEl.value,
      selectedNumbers: selectedNumbers()
    });
    S.tauriInvoke('cleanup_approve', { request: request })
      .then(function (payload) {
        busy = false;
        approveButton.disabled = false;
        var result = JSON.parse(payload);
        if (result.kind === 'Approved') {
          setStatus(approvalStatusEl, 'Approved. Review the rows, then run a dry run or delete.');
          renderReview(result);
        } else {
          setStatus(approvalStatusEl, result.message);
        }
      })
      .catch(function (err) {
        busy = false;
        approveButton.disabled = false;
        setStatus(approvalStatusEl, String(err));
      });
  }

  function renderReport(report) {
    reviewEl.hidden = true;
    pendingPlanId = null;
    reportEl.hidden = false;
    reportListEl.innerHTML = '';
    var heading = report.expired ? 'The approval expired. Nothing was deleted.' : report.summary;
    setStatus(reportSummaryEl, heading);
    (report.items || []).forEach(function (row) {
      var li = document.createElement('li');
      li.className = 'cleanup-row';
      var head = document.createElement('div');
      head.className = 'cleanup-row-head';
      var title = document.createElement('strong');
      title.textContent = row.number + '. ' + row.title;
      head.appendChild(title);
      addBox(head, 'cleanup-meta', row.outcomeText);
      li.appendChild(head);
      addLine(li, 'cleanup-detail', row.message);
      reportListEl.appendChild(li);
    });
    if ((report.driveChanges || []).length > 0) {
      var drives = document.createElement('p');
      drives.className = 'cleanup-detail';
      drives.textContent = 'Measured free space: ' + report.driveChanges.join('; ');
      reportListEl.appendChild(drives);
    }
    (report.quarantineEntries || []).forEach(function (entry) {
      var li = document.createElement('li');
      li.className = 'cleanup-row';
      var head = document.createElement('div');
      head.className = 'cleanup-row-head';
      var title = document.createElement('strong');
      title.textContent = 'Quarantined: ' + entry.name;
      head.appendChild(title);
      addBox(head, 'cleanup-meta', entry.sizeText);
      li.appendChild(head);
      addLine(li, 'cleanup-path', entry.originalPath);
      reportListEl.appendChild(li);
    });
    reportEntryIds = (report.quarantineEntries || []).map(function (entry) {
      return entry.id;
    });
    var canUndo = report.canUndoQuarantine === true && !report.dryRun && !report.expired;
    undoButton.hidden = !canUndo;
    undoButton.textContent = 'Undo quarantine (' + reportEntryIds.length + ')';
    undoButton.disabled = false;
    setStatus(undoStatusEl, '');
  }

  function execute(dryRun) {
    if (busy || !pendingPlanId) {
      return;
    }
    busy = true;
    dryRunButton.disabled = true;
    deleteButton.disabled = true;
    setStatus(reportSummaryEl, dryRun ? 'Running dry run…' : 'Cleaning approved files…');
    reportEl.hidden = false;
    var request = JSON.stringify({
      planId: pendingPlanId,
      dryRun: dryRun,
      quarantine: Boolean(quarantineToggle.checked)
    });
    S.tauriInvoke('cleanup_execute', { request: request })
      .then(function (payload) {
        busy = false;
        renderReport(JSON.parse(payload));
        if (typeof S.refreshUndoCenter === 'function' && state.currentKey === 'storage') {
          S.refreshUndoCenter();
        }
      })
      .catch(function (err) {
        busy = false;
        dryRunButton.disabled = false;
        deleteButton.disabled = false;
        setStatus(reportSummaryEl, String(err));
      });
  }

  function undoQuarantine() {
    if (reportEntryIds.length === 0) {
      return;
    }
    undoButton.disabled = true;
    setStatus(undoStatusEl, 'Restoring quarantined files…');
    var request = JSON.stringify({ entryIds: reportEntryIds.slice() });
    S.tauriInvoke('quarantine_restore_many', { request: request })
      .then(function (payload) {
        var result = JSON.parse(payload);
        setStatus(undoStatusEl, result.message);
        if (result.success) {
          reportEntryIds = [];
          undoButton.hidden = true;
        } else {
          undoButton.disabled = false;
        }
        if (typeof S.refreshUndoCenter === 'function') {
          S.refreshUndoCenter();
        }
      })
      .catch(function (err) {
        undoButton.disabled = false;
        setStatus(undoStatusEl, 'The file could not be restored: ' + String(err));
      });
  }

  function showCleanupCard() {
    card.hidden = state.currentKey !== 'storage';
  }

  scanButton.addEventListener('click', scan);
  approveButton.addEventListener('click', approve);
  dryRunButton.addEventListener('click', function () { execute(true); });
  deleteButton.addEventListener('click', function () { execute(false); });
  undoButton.addEventListener('click', undoQuarantine);
  S.showCleanupCard = showCleanupCard;
})();
