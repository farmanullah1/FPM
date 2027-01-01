// SPDX-License-Identifier: GPL-3.0-or-later
// Restore page cards (card V10-R3-07): Default settings drift, restore points and the undo
// timeline. Restore point creation uses the elevated helper; default-settings rows measure
// live drift and route Windows-owned associations to Settings.

(function () {
  'use strict';

  var S = window.FpmShell;
  var stateModel = S.state;
  var byId = function (id) { return document.getElementById(id); };
  var loaded = false;
  var busy = false;
  var payload = null;
  var activeTab = 'defaults';
  var timelineFilter = 'All';
  var timelineDate = 'Any time';
  var pendingSetting = null;

  function featureOn() {
    var match = (stateModel.features || []).filter(function (f) {
      return f.id === 'protect.restore';
    })[0];
    return !match || match.enabled !== false;
  }

  function setText(id, text) {
    var node = byId(id);
    if (node) { node.textContent = text || ''; }
  }

  function action(name, extra, reloadOnSuccess) {
    if (busy) { return; }
    busy = true;
    S.tauriInvoke('restore_action', {
      request: JSON.stringify(Object.assign({ action: name }, extra || {}))
    })
      .then(function (result) {
        busy = false;
        var data = JSON.parse(result);
        var message = data.statusMessage || data.restorePointStatus;
        setText('restore-point-status', data.restorePointStatus || message);
        setText('restore-status', message);
        byId('restore-confirm').hidden = true;
        byId('restore-default-confirm').hidden = true;
        pendingSetting = null;
        if (data.restorePointStatus === 'Restore point request completed.') { load(); }
        if (reloadOnSuccess && data.reloaded) { load(); }
        if (data.navigateTo && S.navigate) { S.navigate(data.navigateTo); }
      })
      .catch(function (err) {
        busy = false;
        setText('restore-point-status', String(err));
        setText('restore-status', String(err));
      });
  }

  function defaultRow(row) {
    var li = document.createElement('li');
    li.className = 'cleanup-row';
    var title = document.createElement('strong');
    title.textContent = row.title;
    li.appendChild(title);
    var description = document.createElement('p');
    description.className = 'note';
    description.textContent = row.description;
    li.appendChild(description);
    var values = document.createElement('p');
    values.className = 'note';
    values.textContent = 'Current: ' + row.currentValue + ' · Baseline: ' + row.baselineValue;
    li.appendChild(values);
    var reason = document.createElement('p');
    reason.className = 'note';
    reason.textContent = row.availabilityReason;
    li.appendChild(reason);
    var controls = document.createElement('div');
    controls.className = 'inline-controls';
    var apply = document.createElement('button');
    apply.type = 'button';
    apply.textContent = row.actionText;
    apply.disabled = !row.isAvailable;
    apply.addEventListener('click', function () {
      if (!row.isAvailable) { return; }
      if (row.id === 'proxy') {
        pendingSetting = row.id;
        setText('restore-default-confirm-text',
          'FPM will write the accepted baseline proxy value: ' + row.baselineValue + '.');
        byId('restore-default-confirm').hidden = false;
        return;
      }
      action('restore-setting', { id: row.id });
    });
    controls.appendChild(apply);
    var keep = document.createElement('button');
    keep.type = 'button';
    keep.textContent = 'Keep current';
    keep.setAttribute('aria-label', 'Keep the current value as the baseline');
    keep.disabled = !row.isAvailable;
    keep.addEventListener('click', function () {
      if (row.isAvailable) { action('keep-setting', { id: row.id }, true); }
    });
    controls.appendChild(keep);
    li.appendChild(controls);
    return li;
  }

  function timelineRow(row) {
    var li = document.createElement('li');
    li.className = 'cleanup-row';
    var title = document.createElement('strong');
    title.textContent = row.title + ' · ' + row.type;
    li.appendChild(title);
    var detail = document.createElement('p');
    detail.className = 'note';
    detail.textContent = row.detail + ' · ' + row.occurredText;
    li.appendChild(detail);
    var reason = document.createElement('p');
    reason.className = 'note';
    reason.textContent = row.reason;
    li.appendChild(reason);
    var button = document.createElement('button');
    button.type = 'button';
    button.textContent = row.actionText;
    button.disabled = !row.canAct;
    button.addEventListener('click', function () {
      if (row.undoAvailable && row.id.indexOf('quarantine:') === 0) {
        S.tauriInvoke('quarantine_restore', {
          request: JSON.stringify({ entryId: row.id.slice('quarantine:'.length) })
        }).then(function (result) {
          var data = JSON.parse(result);
          setText('restore-status', data.statusMessage || 'Restore requested.');
          load();
        }).catch(function (err) {
          setText('restore-status', String(err));
        });
      } else if (row.actionText.indexOf('System Protection') >= 0) {
        action('open-protection');
      } else if (row.actionText.indexOf('System Restore') >= 0) {
        action('open-restore');
      } else {
        setText('restore-status', row.reason || row.actionText);
      }
    });
    li.appendChild(button);
    return li;
  }

  function renderTimeline() {
    var rows = (payload && payload.timeline) || [];
    var days = timelineDate === 'Last 7 days' ? 7 : timelineDate === 'Last 30 days' ? 30 : 0;
    var cutoff = days > 0 ? (Date.now() / 1000) - days * 86400 : 0;
    var filtered = rows.filter(function (row) {
      var typeOk = timelineFilter === 'All' ||
        String(row.type || '').toLowerCase() === timelineFilter.toLowerCase();
      var dateOk = !days || Number(row.occurredUnix || 0) >= cutoff;
      return typeOk && dateOk;
    });
    setText('restore-timeline-summary', filtered.length === 0
      ? 'No timeline entries match this filter.'
      : filtered.length + ' timeline entries.');
    var list = byId('restore-timeline-list');
    list.innerHTML = '';
    filtered.forEach(function (row) { list.appendChild(timelineRow(row)); });
  }

  function render(data) {
    payload = data;
    loaded = true;
    setText('restore-status', data.statusMessage);
    setText('restore-recommendation', data.recommendation);
    setText('restore-summary', data.summary);
    setText('restore-changed', data.changedText);
    setText('restore-last-point', data.lastRestorePointText);
    setText('restore-point-status', data.restorePointStatus);
    byId('restore-protection-off').hidden = !data.isSystemProtectionOff;
    byId('restore-default-confirm').hidden = true;
    pendingSetting = null;
    var defaults = byId('restore-defaults-list');
    defaults.innerHTML = '';
    (data.defaultSettings || []).forEach(function (row) {
      defaults.appendChild(defaultRow(row));
    });
    var points = byId('restore-points-list');
    points.innerHTML = '';
    (data.restorePoints || []).forEach(function (point) {
      var li = document.createElement('li');
      li.className = 'cleanup-row';
      li.textContent = point.displayText || '';
      points.appendChild(li);
    });
    var typeSelect = byId('restore-timeline-filter');
    if (typeSelect.options.length === 0) {
      (data.timelineTypes || []).forEach(function (value) {
        var option = document.createElement('option');
        option.value = value;
        option.textContent = value;
        typeSelect.appendChild(option);
      });
    }
    var dateSelect = byId('restore-timeline-date');
    if (dateSelect.options.length === 0) {
      (data.timelineDates || []).forEach(function (value) {
        var option = document.createElement('option');
        option.value = value;
        option.textContent = value;
        dateSelect.appendChild(option);
      });
    }
    typeSelect.value = timelineFilter;
    dateSelect.value = timelineDate;
    applyTab();
    renderTimeline();
  }

  function applyTab() {
    var defaults = activeTab === 'defaults';
    byId('restore-tab-defaults').setAttribute('aria-pressed', String(defaults));
    byId('restore-tab-timeline').setAttribute('aria-pressed', String(!defaults));
    byId('restore-defaults-panel').hidden = !defaults;
    byId('restore-timeline-panel').hidden = defaults;
  }

  function load() {
    if (busy) { return; }
    busy = true;
    S.tauriInvoke('restore_state')
      .then(function (result) {
        busy = false;
        render(JSON.parse(result));
      })
      .catch(function (err) {
        busy = false;
        setText('restore-status', 'Restore page could not be refreshed: ' + String(err));
      });
  }

  byId('restore-refresh').addEventListener('click', load);
  byId('restore-tab-defaults').addEventListener('click', function () {
    activeTab = 'defaults';
    applyTab();
  });
  byId('restore-tab-timeline').addEventListener('click', function () {
    activeTab = 'timeline';
    applyTab();
    renderTimeline();
  });
  byId('restore-timeline-filter').addEventListener('change', function () {
    timelineFilter = byId('restore-timeline-filter').value;
    renderTimeline();
  });
  byId('restore-timeline-date').addEventListener('change', function () {
    timelineDate = byId('restore-timeline-date').value;
    renderTimeline();
  });
  byId('restore-create-point').addEventListener('click', function () {
    byId('restore-confirm').hidden = false;
  });
  byId('restore-confirm-no').addEventListener('click', function () {
    action('cancel-create');
  });
  byId('restore-confirm-yes').addEventListener('click', function () {
    action('create-restore-point', null, true);
  });
  byId('restore-default-confirm-no').addEventListener('click', function () {
    pendingSetting = null;
    byId('restore-default-confirm').hidden = true;
    setText('restore-status', 'Proxy restore cancelled.');
  });
  byId('restore-default-confirm-yes').addEventListener('click', function () {
    if (!pendingSetting) { return; }
    action('restore-setting', { id: pendingSetting }, true);
  });
  byId('restore-open-protection').addEventListener('click', function () {
    action('open-protection');
  });
  byId('restore-open-restore').addEventListener('click', function () {
    action('open-restore');
  });

  function showCards() {
    var onPage = stateModel.currentKey === 'restore' && featureOn();
    byId('restore-card').hidden = !onPage;
    if (onPage && !loaded && !busy) {
      load();
    }
  }

  S.showRestoreCards = showCards;
})();
