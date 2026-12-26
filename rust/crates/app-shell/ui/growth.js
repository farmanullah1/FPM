// SPDX-License-Identifier: GPL-3.0-or-later
// Growth watch tab of the Disk analysis card (card V10-R3-04): snapshots, limits, retention,
// text-only alerts and the local export. Rendering and button commands live here; disk.js calls
// FpmGrowth.render when the shared state loads.

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var last = null;

  function render(payload) {
    last = payload;
    byId('growth-status').textContent = payload.statusMessage;
    byId('growth-snapshot').textContent = payload.snapshotText;
    byId('growth-alerts').textContent = payload.alertsText;
    byId('growth-paused').checked = Boolean(payload.isPaused);
    byId('growth-retention').value = String(payload.retention);
    byId('growth-export-folder').textContent = payload.exportFolderText;
    byId('growth-clear-title').textContent = payload.clearTitle;
    byId('growth-clear-body').textContent = payload.clearBody;

    var select = byId('growth-volume');
    select.innerHTML = '';
    (payload.volumeNames || []).forEach(function (name) {
      var option = document.createElement('option');
      option.value = name;
      option.textContent = name;
      select.appendChild(option);
    });
    if (payload.selectedVolume) {
      select.value = payload.selectedVolume;
    }
    select.disabled = (payload.volumeNames || []).length === 0;
    var minimum = byId('growth-minimum');
    var budget = byId('growth-budget');
    minimum.value = payload.minimumFreeText;
    budget.value = payload.budgetUsedText;

    var list = byId('growth-volumes');
    list.innerHTML = '';
    (payload.volumes || []).forEach(function (row) {
      var li = document.createElement('li');
      li.className = 'cleanup-row';
      li.setAttribute('aria-label', row.name + ' growth');
      var head = document.createElement('div');
      head.className = 'cleanup-row-head';
      var name = document.createElement('strong');
      name.textContent = row.name;
      head.appendChild(name);
      var confidence = document.createElement('span');
      confidence.className = 'cleanup-meta';
      confidence.textContent = row.confidenceText;
      head.appendChild(confidence);
      li.appendChild(head);
      [
        'Free ' + row.freeText + ' · Used ' + row.usedText + ' · ' + row.changeText,
        row.message
      ].forEach(function (line) {
        var detail = document.createElement('p');
        detail.className = 'cleanup-meta';
        detail.textContent = line;
        li.appendChild(detail);
      });
      (row.alerts || []).forEach(function (alert) {
        var warning = document.createElement('p');
        warning.className = 'cleanup-meta';
        warning.textContent = alert;
        li.appendChild(warning);
      });
      list.appendChild(li);
    });
  }

  function invoke(command, request) {
    var call = request === undefined
      ? S.tauriInvoke(command)
      : S.tauriInvoke(command, { request: JSON.stringify(request) });
    call.then(function (result) { render(JSON.parse(result)); })
      .catch(function (err) { byId('growth-status').textContent = String(err); });
  }

  function parseNumber(input) {
    var value = parseFloat(input.value);
    return Number.isFinite(value) ? value : null;
  }

  byId('growth-refresh').addEventListener('click', function () {
    invoke('disk_growth_refresh', { recordSnapshot: false });
  });
  byId('growth-paused').addEventListener('change', function (event) {
    invoke('disk_growth_set_paused', { paused: event.target.checked });
  });
  byId('growth-retention').addEventListener('change', function (event) {
    invoke('disk_growth_set_retention', { days: parseInt(event.target.value, 10) });
  });
  byId('growth-export').addEventListener('click', function () { invoke('disk_growth_export'); });
  byId('growth-open-export').addEventListener('click', function () {
    invoke('disk_growth_open_export');
  });
  byId('growth-clear').addEventListener('click', function () {
    byId('growth-clear-panel').hidden = false;
  });
  byId('growth-clear-cancel').addEventListener('click', function () {
    byId('growth-clear-panel').hidden = true;
  });
  byId('growth-clear-confirm').addEventListener('click', function () {
    byId('growth-clear-panel').hidden = true;
    invoke('disk_growth_clear_history');
  });
  byId('growth-volume').addEventListener('change', function (event) {
    invoke('disk_growth_select', { volume: event.target.value });
  });
  byId('growth-apply').addEventListener('click', function () {
    var volume = byId('growth-volume').value;
    invoke('disk_growth_set_limits', {
      volume: volume,
      minimumFreeGb: parseNumber(byId('growth-minimum')),
      budgetUsedGb: parseNumber(byId('growth-budget'))
    });
  });

  window.FpmGrowth = {
    render: render,
    current: function () { return last; }
  };
})();
