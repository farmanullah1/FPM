// SPDX-License-Identifier: GPL-3.0-or-later
// Memory tab on the Process page (card V10-R3-03): real memory snapshot, pressure state,
// per-application selection, the explicit close confirmation and the measured relief report.

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var loaded = false;
  var pending = false;

  function fail(err) {
    byId('memory-status').textContent = String(err);
  }

  function rowElement(row) {
    var item = document.createElement('li');
    item.className = 'cleanup-row';
    item.setAttribute(
      'aria-label',
      row.processName + ' ' + row.pidText + ' working set ' + row.workingSetText +
        ' private ' + row.privateBytesText
    );
    var label = document.createElement('label');
    label.className = 'memory-row-label';
    var box = document.createElement('input');
    box.type = 'checkbox';
    box.checked = row.selected;
    box.disabled = !row.canRelieve;
    box.setAttribute('aria-label', 'Select ' + row.processName + ' ' + row.pidText);
    box.addEventListener('change', function () {
      select({ action: 'toggle', processId: row.processId, selected: box.checked });
    });
    var name = document.createElement('strong');
    name.textContent = row.processName;
    var pid = document.createElement('span');
    pid.className = 'cleanup-meta';
    pid.textContent = row.pidText;
    var working = document.createElement('span');
    working.textContent = row.workingSetText;
    var priv = document.createElement('span');
    priv.className = 'cleanup-meta';
    priv.textContent = row.privateBytesText;
    label.appendChild(box);
    label.appendChild(name);
    label.appendChild(pid);
    label.appendChild(working);
    label.appendChild(priv);
    if (row.isProtected) {
      var chip = document.createElement('span');
      chip.className = 'cleanup-meta';
      chip.textContent = 'Protected';
      label.appendChild(chip);
    }
    item.appendChild(label);
    return item;
  }

  function renderRows(rows) {
    var list = byId('memory-rows');
    list.innerHTML = '';
    rows.forEach(function (row) {
      list.appendChild(rowElement(row));
    });
    byId('memory-empty').hidden = rows.length > 0;
  }

  function apply(payload) {
    loaded = true;
    var l = payload.labels;
    byId('memory-title').textContent = payload.title;
    byId('memory-subtitle').textContent = payload.subtitle;
    byId('memory-refresh').textContent = l.refresh;
    byId('memory-system-heading').textContent = l.systemMemory;
    byId('memory-total').textContent = payload.totalPhysicalText;
    byId('memory-load-bar').value = payload.loadPercent;
    byId('memory-available').textContent = payload.availablePhysicalText;
    byId('memory-commit').textContent = payload.commitChargeText;
    byId('memory-pressure-label').textContent = l.pressure;
    byId('memory-pressure').textContent = payload.pressureText;
    byId('memory-pressure-description').textContent = payload.pressureDescription;
    byId('memory-relief-heading').textContent = l.relief;
    byId('memory-relief-subtitle').textContent = l.reliefSubtitle;
    byId('memory-select-safe').textContent = l.selectSafe;
    byId('memory-clear').textContent = l.clear;
    byId('memory-close').textContent = l.closeSelected;
    byId('memory-col-working').title = l.workingSetTooltip;
    byId('memory-col-private').title = l.privateBytesTooltip;
    byId('memory-note').textContent = l.protectedNote;
    byId('memory-status').textContent = payload.notice || payload.statusMessage;
    byId('memory-relief-report').hidden = !payload.hasReliefReport;
    byId('memory-relief-report').textContent = payload.reliefReportText;
    renderRows(payload.rows);
  }

  function refresh() {
    byId('memory-status').textContent = 'Reading memory diagnostics…';
    return S.tauriInvoke('memory_refresh')
      .then(function (result) {
        pending = false;
        byId('memory-confirm').hidden = true;
        apply(JSON.parse(result));
      })
      .catch(fail);
  }

  function select(request) {
    S.tauriInvoke('memory_select', { request: JSON.stringify(request) })
      .then(function (result) {
        apply(JSON.parse(result));
      })
      .catch(fail);
  }

  function closeSelected() {
    S.tauriInvoke('memory_close_selected')
      .then(function (result) {
        var payload = JSON.parse(result);
        apply(payload.payload);
        if (payload.needsConfirm) {
          pending = true;
          byId('memory-confirm-title').textContent = payload.confirm.title;
          byId('memory-confirm-message').textContent = payload.confirm.message;
          byId('memory-confirm').hidden = false;
        }
      })
      .catch(fail);
  }

  function confirmClose() {
    if (!pending) {
      return;
    }
    pending = false;
    byId('memory-confirm').hidden = true;
    byId('memory-status').textContent = 'Closing selected applications safely…';
    S.tauriInvoke('memory_confirm')
      .then(function (result) {
        apply(JSON.parse(result).payload);
      })
      .catch(fail);
  }

  function cancelClose() {
    pending = false;
    byId('memory-confirm').hidden = true;
    S.tauriInvoke('memory_cancel')
      .then(function (result) {
        apply(JSON.parse(result));
      })
      .catch(fail);
  }

  byId('memory-refresh').addEventListener('click', refresh);
  byId('memory-select-safe').addEventListener('click', function () {
    select({ action: 'safe' });
  });
  byId('memory-clear').addEventListener('click', function () {
    select({ action: 'clear' });
  });
  byId('memory-close').addEventListener('click', closeSelected);
  byId('memory-confirm-ok').addEventListener('click', confirmClose);
  byId('memory-confirm-cancel').addEventListener('click', cancelClose);

  S.onMemoryTabShown = function () {
    if (!loaded) {
      refresh();
    }
  };
})();
