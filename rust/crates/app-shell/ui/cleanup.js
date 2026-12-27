// SPDX-License-Identifier: GPL-3.0-or-later
// Storage page cleanup flow (cards V10-R2-02 … V10-R2-05): read-only scan, mode chooser,
// five-step header, live selection summary, explicit approval through the command gate
// ("proceed", "only 1, 2", "keep 1, 2"), review sheet and typed execution with optional
// quarantine. Nothing is deleted before an approved plan exists; a dry run never changes
// files; quarantined files can be restored.

(function () {
  'use strict';

  var S = window.FpmShell;
  var V = window.FpmCleanupView;
  var state = S.state;
  var card = document.getElementById('cleanup-card');
  var scanButton = document.getElementById('cleanup-scan');
  var statusEl = document.getElementById('cleanup-status');
  var notesEl = document.getElementById('cleanup-notes');
  var stepsEl = document.getElementById('cleanup-steps');
  var modesEl = document.getElementById('cleanup-modes');
  var selectionEl = document.getElementById('cleanup-selection');
  var rowsEl = document.getElementById('cleanup-rows');
  var commandEl = document.getElementById('cleanup-command');
  var approveButton = document.getElementById('cleanup-approve');
  var approvalStatusEl = document.getElementById('cleanup-approval-status');
  var quarantineToggle = document.getElementById('cleanup-quarantine');
  var reviewEl = document.getElementById('cleanup-review');
  var reviewHeadlineEl = document.getElementById('cleanup-review-headline');
  var reviewMessageEl = document.getElementById('cleanup-review-message');
  var reviewTierEl = document.getElementById('cleanup-review-tier');
  var reviewMethodEl = document.getElementById('cleanup-review-method');
  var reviewListEl = document.getElementById('cleanup-review-list');
  var dryRunButton = document.getElementById('cleanup-dry-run');
  var deleteButton = document.getElementById('cleanup-delete');
  var reportEl = document.getElementById('cleanup-report');
  var reportSummaryEl = document.getElementById('cleanup-report-summary');
  var reportFreedEl = document.getElementById('cleanup-report-freed');
  var reportDriveEl = document.getElementById('cleanup-report-drive');
  var reportListEl = document.getElementById('cleanup-report-list');
  var undoButton = document.getElementById('cleanup-undo-quarantine');
  var undoStatusEl = document.getElementById('cleanup-undo-status');
  var busy = false;
  var pendingPlanId = null;
  var reviewResult = null;
  var reportEntryIds = [];
  var undoRestoredText = 'Quarantine restored';

  function setStatus(el, message) {
    el.textContent = message;
  }

  function setStep(index) {
    Array.prototype.slice.call(stepsEl.children).forEach(function (item, position) {
      item.classList.toggle('done', position < index);
      item.classList.toggle('current', position === index);
      if (position === index) {
        item.setAttribute('aria-current', 'step');
      } else {
        item.removeAttribute('aria-current');
      }
    });
  }

  function setActiveMode(modeId) {
    Array.prototype.slice.call(modesEl.querySelectorAll('button')).forEach(function (button) {
      button.setAttribute('aria-pressed', button.dataset.mode === modeId ? 'true' : 'false');
    });
  }

  function applyMode(modeId) {
    if (busy) {
      return;
    }
    busy = true;
    S.tauriInvoke('cleanup_apply_mode', { request: JSON.stringify({ modeId: modeId }) })
      .then(function (payload) {
        busy = false;
        var result = JSON.parse(payload);
        (result.rows || []).forEach(function (row) {
          var li = rowsEl.querySelector('.cleanup-row[data-number="' + row.number + '"]');
          if (li) {
            var box = li.querySelector('.cleanup-check');
            if (box) {
              box.checked = Boolean(row.isSelected);
            }
          }
        });
        setActiveMode(result.modeId);
        setStatus(statusEl, result.statusMessage);
        setStatus(selectionEl, result.selectionText);
        resetReview();
      })
      .catch(function (err) {
        busy = false;
        setStatus(statusEl, String(err));
      });
  }

  function selectedNumbers() {
    return Array.prototype.slice.call(rowsEl.querySelectorAll('.cleanup-check'))
      .filter(function (box) { return box.checked; })
      .map(function (box) {
        return parseInt(box.closest('.cleanup-row').dataset.number, 10);
      });
  }

  function updateSelection() {
    if (rowsEl.children.length === 0) {
      return;
    }
    var request = JSON.stringify({ selectedNumbers: selectedNumbers() });
    S.tauriInvoke('cleanup_selection', { request: request })
      .then(function (payload) {
        var result = JSON.parse(payload);
        setStatus(selectionEl, result.selectionText);
      })
      .catch(function () {
        // The scan is gone; the next scan will restore the summary.
      });
  }

  function resetReview() {
    pendingPlanId = null;
    reviewResult = null;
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
    V.renderSteps(stepsEl, result.steps);
    V.renderModes(modesEl, result.modes, applyMode);
    setActiveMode(null);
    setStatus(selectionEl, result.selectionText || '');
    setStep(1);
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
    (result.rows || []).forEach(function (row) {
      V.renderRow(rowsEl, row);
    });
  }

  function applyHandoff(command, request) {
    S.tauriInvoke(command, { request: request })
      .then(function (handoffPayload) {
        var result = JSON.parse(handoffPayload);
        (result.rows || []).forEach(function (row) {
          var li = rowsEl.querySelector('.cleanup-row[data-number="' + row.number + '"]');
          if (li) {
            var box = li.querySelector('.cleanup-check');
            if (box) { box.checked = Boolean(row.isSelected); }
          }
        });
        setStatus(statusEl, result.statusMessage);
        setStatus(selectionEl, result.selectionText || '');
        resetReview();
      })
      .catch(function (err) {
        setStatus(statusEl, String(err));
      });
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
        var pending = S.healthCleanupRequest;
        if (pending) {
          S.healthCleanupRequest = null;
          applyHandoff('cleanup_apply_health_request', pending);
        }
        var agentPending = S.agentCleanupRequest;
        if (agentPending) {
          S.agentCleanupRequest = null;
          applyHandoff('cleanup_apply_agent_request', agentPending);
        }
      })
      .catch(function (err) {
        busy = false;
        scanButton.disabled = false;
        rowsEl.innerHTML = '';
        resetReview();
        setStatus(statusEl, String(err));
      });
  }

  function applyReviewMethods() {
    if (!reviewResult) {
      return;
    }
    var quarantine = Boolean(quarantineToggle.checked);
    setStatus(reviewMethodEl, quarantine
      ? reviewResult.methodNoteQuarantine : reviewResult.methodNoteDelete);
    Array.prototype.slice.call(reviewListEl.querySelectorAll('.cleanup-review-method'))
      .forEach(function (el) {
        el.textContent = quarantine ? el.dataset.quarantine : el.dataset.delete;
      });
  }

  function renderReview(result) {
    reviewEl.hidden = false;
    pendingPlanId = result.planId;
    reviewResult = result;
    setStatus(reviewHeadlineEl, result.headline || '');
    setStatus(reviewMessageEl, result.message);
    setStatus(reviewTierEl, result.tierText || '');
    V.renderReviewList(reviewListEl, result.items);
    applyReviewMethods();
    setStep(2);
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
    reviewResult = null;
    reportEl.hidden = false;
    var heading = report.expired ? 'The approval expired. Nothing was deleted.' : report.summary;
    setStatus(reportSummaryEl, heading);
    setStatus(reportFreedEl, 'Space released: ' + (report.freedText || '') + ' · ' +
      (report.skippedText || ''));
    setStatus(reportDriveEl, report.driveText || '');
    V.renderReportList(reportListEl, report);
    reportEntryIds = (report.quarantineEntries || []).map(function (entry) {
      return entry.id;
    });
    var canUndo = report.canUndoQuarantine === true && !report.dryRun && !report.expired;
    undoButton.hidden = !canUndo;
    undoButton.textContent = report.undoText || ('Undo quarantine (' + reportEntryIds.length + ')');
    undoRestoredText = report.undoRestoredText || 'Quarantine restored';
    undoButton.disabled = false;
    setStatus(undoStatusEl, '');
    setStep(4);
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
    setStep(3);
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
          undoButton.textContent = undoRestoredText;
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
    if (!card.hidden && S.healthCleanupRequest && !busy) {
      scan();
    }
  }

  rowsEl.addEventListener('change', function (event) {
    if (event.target && event.target.classList.contains('cleanup-check')) {
      updateSelection();
    }
  });
  quarantineToggle.addEventListener('change', applyReviewMethods);
  scanButton.addEventListener('click', scan);
  approveButton.addEventListener('click', approve);
  dryRunButton.addEventListener('click', function () { execute(true); });
  deleteButton.addEventListener('click', function () { execute(false); });
  undoButton.addEventListener('click', undoQuarantine);
  S.showCleanupCard = showCleanupCard;
})();
