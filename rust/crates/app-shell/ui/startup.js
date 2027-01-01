// SPDX-License-Identifier: GPL-3.0-or-later
// Startup and boot-time page: startup entries with filters, baseline and enable/disable toggle
// (StartupApproved registry value or shortcut rename), plus the measured boot diagnostics card.

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var loaded = false;
  var lastUndo = null;

  function status(text) {
    byId('startup-status').textContent = text;
  }

  function rowElement(row) {
    var item = document.createElement('li');
    item.className = 'cleanup-row';
    item.setAttribute('aria-label', row.name + ' startup entry');
    var head = document.createElement('div');
    head.className = 'cleanup-row-head';
    var name = document.createElement('strong');
    name.textContent = row.name;
    var badge = document.createElement('span');
    badge.className = 'cleanup-meta';
    badge.textContent = row.isEnabled ? 'Enabled' : 'Disabled';
    head.appendChild(name);
    head.appendChild(badge);
    if (row.isSystem) {
      var systemBadge = document.createElement('span');
      systemBadge.className = 'cleanup-meta';
      systemBadge.textContent = 'Built-in Windows task';
      head.appendChild(systemBadge);
    }
    item.appendChild(head);
    [row.command, row.sourceText, row.publisherText, row.signatureText, row.impactText]
      .forEach(function (line) {
        var detail = document.createElement('p');
        detail.className = 'cleanup-meta';
        detail.textContent = line;
        item.appendChild(detail);
      });
    var toggle = document.createElement('button');
    toggle.type = 'button';
    toggle.textContent = row.isEnabled ? 'Disable' : 'Enable';
    toggle.setAttribute('aria-label', (row.isEnabled ? 'Disable ' : 'Enable ') + row.name);
    toggle.disabled = !row.canToggle;
    toggle.addEventListener('click', function () {
      toggle.disabled = true;
      var next = !row.isEnabled;
      var expected = row.name + ' will ' + (next ? 'start' : 'not start') + ' with Windows.';
      S.tauriInvoke('startup_toggle', {
        request: JSON.stringify({ id: row.id, enabled: next })
      }).then(function (result) {
        var payload = JSON.parse(result);
        if (payload.statusMessage === expected) {
          lastUndo = { id: row.id, name: row.name, enabled: row.isEnabled };
        }
        render(payload);
        status(payload.statusMessage || 'Startup entry updated.');
      }).catch(function (err) {
        status(String(err));
      });
    });
    item.appendChild(toggle);
    return item;
  }

  function renderRows(rows) {
    var list = byId('startup-apps');
    list.innerHTML = '';
    rows.forEach(function (row) {
      list.appendChild(rowElement(row));
    });
    byId('startup-empty').hidden = rows.length > 0;
    byId('startup-note').textContent =
      'Disable or enable uses the StartupApproved registry value for Run entries and renames ' +
      'Startup folder shortcuts, like Task Manager. System entries and HKCU entries denied by ' +
      'Windows stay unchanged.';
  }

  function renderBoot(boot) {
    byId('boot-status').textContent = boot.statusText;
    byId('boot-last').textContent = boot.lastBootText;
    byId('boot-availability').textContent = boot.availabilityText;
    byId('boot-average').textContent = boot.averageText;
    byId('boot-trend').textContent = boot.trendText;
    byId('boot-source').textContent = boot.sourceText;
    var list = byId('boot-samples');
    list.innerHTML = '';
    boot.samples.forEach(function (sample) {
      var item = document.createElement('li');
      item.className = 'cleanup-row';
      item.textContent = sample.timestampText + ' · ' + sample.secondsText;
      list.appendChild(item);
    });
  }

  function render(payload) {
    byId('startup-subtitle').textContent = payload.headerText;
    byId('startup-filter').value = payload.filter;
    byId('startup-filter').disabled = false;
    byId('startup-baseline').disabled = false;
    var undo = byId('startup-undo');
    undo.disabled = lastUndo === null;
    undo.textContent = lastUndo ? ('Undo: ' + lastUndo.name) : 'Undo';
    if (payload.statusMessage) {
      status(payload.statusMessage);
    }
    renderRows(payload.rows);
    renderBoot(payload.boot);
  }

  function filter() {
    var request = JSON.stringify({ filter: byId('startup-filter').value });
    S.tauriInvoke('startup_filter', { request: request })
      .then(function (result) {
        render(JSON.parse(result));
      })
      .catch(function (err) {
        status(String(err));
      });
  }

  function refresh() {
    status('Refreshing startup apps\u2026');
    byId('startup-subtitle').textContent = 'Reading startup apps\u2026';
    S.tauriInvoke('startup_refresh')
      .then(function (result) {
        loaded = true;
        var payload = JSON.parse(result);
        render(payload);
        status(payload.statusMessage || 'Startup list refreshed.');
      })
      .catch(function (err) {
        status('Could not read startup apps: ' + err);
      });
  }

  function setBaseline() {
    S.tauriInvoke('startup_set_baseline')
      .then(function (result) {
        render(JSON.parse(result));
      })
      .catch(function (err) {
        status(String(err));
      });
  }

  function refreshBoot() {
    byId('boot-status').textContent = 'Reading boot diagnostics\u2026';
    S.tauriInvoke('startup_refresh_boot')
      .then(function (result) {
        var payload = JSON.parse(result);
        byId('startup-subtitle').textContent = payload.headerText;
        renderBoot(payload.boot);
      })
      .catch(function (err) {
        byId('boot-status').textContent = 'Boot time could not be read: ' + err;
      });
  }

  function showCard() {
    var onPage = S.state.currentKey === 'startup';
    byId('startup-card').hidden = !onPage;
    byId('boot-time-card').hidden = !onPage;
    if (onPage && !loaded) {
      refresh();
    }
  }

  byId('startup-refresh').addEventListener('click', refresh);
  byId('startup-filter').addEventListener('change', filter);
  byId('startup-baseline').addEventListener('click', setBaseline);
  byId('startup-undo').addEventListener('click', function () {
    if (!lastUndo) { return; }
    var undo = lastUndo;
    lastUndo = null;
    S.tauriInvoke('startup_toggle', {
      request: JSON.stringify({ id: undo.id, enabled: undo.enabled })
    }).then(function (result) {
      var payload = JSON.parse(result);
      var expected = undo.name + ' will ' + (undo.enabled ? 'start' : 'not start') + ' with Windows.';
      if (payload.statusMessage === expected) {
        payload.statusMessage = 'Undid the change to ' + undo.name + '.';
      } else {
        lastUndo = undo;
      }
      render(payload);
      status(payload.statusMessage || 'Undid the change to ' + undo.name + '.');
    }).catch(function (err) {
      lastUndo = undo;
      var button = byId('startup-undo');
      button.disabled = false;
      button.textContent = 'Undo: ' + undo.name;
      status(String(err));
    });
  });
  byId('startup-open-settings').addEventListener('click', function () {
    S.tauriInvoke('startup_open_settings').then(function (result) {
      status(result);
    }).catch(function (err) {
      status('Could not open Windows startup settings: ' + String(err));
    });
  });
  byId('boot-refresh').addEventListener('click', refreshBoot);

  S.showStartupCard = showCard;
})();
