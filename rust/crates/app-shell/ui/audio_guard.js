// SPDX-License-Identifier: GPL-3.0-or-later
// Audio Guard page (cards V10-R4-01, V10-R4-02): status, controls, battery, rules and options.
// Everything shown is measured or says Unavailable with a reason; the page never invents values.

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var busy = false;
  var rendering = false;

  function setText(id, text) {
    byId(id).textContent = text || '';
  }

  function listRow(lines, ariaLabel) {
    var item = document.createElement('li');
    item.className = 'cleanup-row';
    item.setAttribute('aria-label', ariaLabel);
    lines.forEach(function (line, index) {
      var element = document.createElement(index === 0 ? 'strong' : 'p');
      if (index > 0) {
        element.className = 'cleanup-meta';
      }
      element.textContent = line;
      item.appendChild(element);
    });
    return item;
  }

  function renderList(listId, emptyId, rows, emptyText) {
    var list = byId(listId);
    list.innerHTML = '';
    rows.forEach(function (row) {
      list.appendChild(row);
    });
    byId(emptyId).hidden = rows.length > 0;
    byId(emptyId).textContent = emptyText;
  }

  function pad(value) {
    return (value < 10 ? '0' : '') + value;
  }

  function minutesToTime(minutes) {
    var safe = Math.max(0, Math.min(1439, Number(minutes) || 0));
    return pad(Math.floor(safe / 60)) + ':' + pad(safe % 60);
  }

  function timeToMinutes(text, fallback) {
    var parts = String(text || '').split(':');
    var hours = parseInt(parts[0], 10);
    var mins = parseInt(parts[1], 10);
    if (isNaN(hours) || isNaN(mins)) { return fallback; }
    return Math.max(0, Math.min(1439, hours * 60 + mins));
  }

  function setChecked(id, value) {
    byId(id).checked = value === true;
  }

  function renderOptions(options) {
    var o = options || {};
    setChecked('audio-guard-restore-reconnect', o.restoreOnReconnect);
    setChecked('audio-guard-memory', o.rememberVolumePerDevice);
    setChecked('audio-guard-pause-media', o.pauseMediaOnDisconnect);
    setChecked('audio-guard-quiet-enabled', o.quietHoursEnabled);
    byId('audio-guard-restore-delay').value = String(o.restoreDelaySeconds || 0);
    byId('audio-guard-cap').value = String(Math.round(Number(o.safeVolumeCapPercent) || 40));
    byId('audio-guard-quiet-start').value = minutesToTime(o.quietStartMinutes);
    byId('audio-guard-quiet-end').value = minutesToTime(o.quietEndMinutes);
    var days = o.quietDays || [];
    for (var day = 0; day <= 6; day += 1) {
      setChecked('audio-guard-quiet-day-' + day, days.indexOf(day) >= 0);
    }
  }

  function ruleRow(rule) {
    var item = document.createElement('li');
    item.className = 'cleanup-row';
    item.setAttribute('aria-label', 'Audio rule ' + rule.id);
    var title = document.createElement('strong');
    title.textContent = rule.title || rule.id;
    item.appendChild(title);
    var meta = document.createElement('p');
    meta.className = 'cleanup-meta';
    meta.textContent = rule.description || '';
    item.appendChild(meta);
    if (rule.resultText) {
      var result = document.createElement('p');
      result.className = 'cleanup-meta';
      result.textContent = rule.resultText;
      item.appendChild(result);
    }
    var label = document.createElement('label');
    var toggle = document.createElement('input');
    toggle.type = 'checkbox';
    toggle.checked = rule.enabled === true;
    toggle.setAttribute('aria-label', 'Enable rule ' + rule.id);
    toggle.addEventListener('change', function () {
      if (rendering) { return; }
      call('audio_guard_toggle_rule', { ruleId: rule.id, enabled: toggle.checked });
    });
    label.appendChild(toggle);
    label.appendChild(document.createTextNode(' Enabled'));
    item.appendChild(label);
    var test = document.createElement('button');
    test.type = 'button';
    test.textContent = 'Test now';
    test.setAttribute('aria-label', 'Test rule ' + rule.id);
    test.addEventListener('click', function () {
      call('audio_guard_test_rule', { ruleId: rule.id });
    });
    item.appendChild(test);
    return item;
  }

  function appRow(app) {
    var item = document.createElement('li');
    item.className = 'cleanup-row';
    item.setAttribute('aria-label', 'Per-app app ' + app.processName);
    var label = document.createElement('label');
    var toggle = document.createElement('input');
    toggle.type = 'checkbox';
    toggle.checked = app.selected === true;
    toggle.setAttribute('aria-label', 'Include ' + app.processName + ' in per-app mode');
    toggle.addEventListener('change', function () {
      if (rendering) { return; }
      call('audio_guard_toggle_app', { processName: app.processName, selected: toggle.checked });
    });
    label.appendChild(toggle);
    label.appendChild(document.createTextNode(' ' + app.processName));
    item.appendChild(label);
    var meta = document.createElement('p');
    meta.className = 'cleanup-meta';
    meta.textContent = app.live ? 'Running now' : 'Not running now';
    item.appendChild(meta);
    return item;
  }

  function render(p) {
    rendering = true;
    setText('audio-guard-status', p.statusMessage || '');
    setText('audio-guard-state', p.stateText || 'Off');
    setText('audio-guard-detail', p.stateDetail || '');
    setText('audio-guard-pause-status', p.pauseStatusText || '');
    var warning = byId('audio-guard-warning');
    warning.textContent = p.warningText || '';
    warning.hidden = !p.warningText;
    setText('audio-guard-device', p.defaultDeviceText || 'Unavailable');
    setText('audio-guard-connection', p.connectionText || 'Unavailable');
    setText('audio-guard-last-event', p.lastEventText || 'No event yet this session.');
    setText('audio-guard-journal', p.journalText || '');
    byId('audio-guard-card').dataset.state = p.state || 'Off';

    var battery = p.battery || {};
    setText('audio-guard-battery-summary', battery.summary || 'Unavailable');
    setText('audio-guard-battery-parts', battery.partsText || '');
    setText('audio-guard-battery-unavailable', battery.unavailableText || '');

    setText('audio-guard-mode-text', p.modeText || '');
    byId('audio-guard-mode-whole').disabled = p.mode === 'WholeSystem';
    byId('audio-guard-mode-perapp').disabled = p.mode === 'PerApp';

    byId('audio-guard-pause').disabled =
      !p.enabled || p.state === 'Off' || p.state === 'Paused';
    byId('audio-guard-pause-15').disabled = byId('audio-guard-pause').disabled;
    byId('audio-guard-pause-60').disabled = byId('audio-guard-pause').disabled;
    byId('audio-guard-resume').disabled = p.isPaused !== true;
    byId('audio-guard-mute').disabled = p.canAct !== true;

    var entries = p.activeEntries || [];
    byId('audio-guard-restore').disabled =
      entries.length === 0 && p.pendingRecovery !== true;
    byId('audio-guard-undo').disabled = p.canUndo !== true;

    renderList('audio-guard-entries', 'audio-guard-entries-empty',
      entries.map(function (entry) {
        return listRow([
          entry.reason || 'Owned change',
          (entry.isSession ? 'App session' : 'Playback device') + ' · ' +
            entry.endpointId,
          'Original volume ' + (entry.previousVolumeText || 'Unavailable') +
            (entry.targetVolumeText ? ' · Cap ' + entry.targetVolumeText : '') +
            ' · ' + (entry.recordedAt || '')
        ], 'Owned audio change ' + (entry.reason || ''));
      }), 'No owned changes are waiting to be restored.');

    renderList('audio-guard-endpoints', 'audio-guard-endpoints-empty',
      (p.endpoints || []).map(function (endpoint) {
        var bits = [endpoint.isPlayback ? 'Playback' : 'Capture'];
        if (endpoint.isDefaultPlayback) { bits.push('Default playback'); }
        if (endpoint.isDefaultCapture) { bits.push('Default capture'); }
        if (endpoint.isBluetooth) { bits.push('Bluetooth'); }
        return listRow([endpoint.name || 'Unavailable', bits.join(' · ')],
          'Audio endpoint ' + (endpoint.name || 'Unavailable'));
      }), 'No audio endpoints are available while Audio Guard is off.');

    renderList('audio-guard-sessions', 'audio-guard-sessions-empty',
      (p.sessions || []).map(function (session) {
        var bits = [session.isMuted ? 'Muted' : 'Unmuted', session.volumeText || 'Unavailable'];
        if (session.hasActiveCapture) { bits.push('Meeting input active'); }
        return listRow([session.processName || 'Unknown app', bits.join(' · ')],
          'Audio app ' + (session.processName || 'Unknown app'));
      }), 'No active audio apps were found.');

    var rulesWarning = byId('audio-guard-rules-warning');
    rulesWarning.textContent = p.rulesWarning || '';
    rulesWarning.hidden = !p.rulesWarning;
    renderList('audio-guard-rules', 'audio-guard-rules-empty',
      (p.rules || []).map(ruleRow), 'No audio rules are available.');
    renderList('audio-guard-apps', 'audio-guard-apps-empty',
      (p.perAppApps || []).map(appRow), 'No audio apps are available.');

    renderOptions(p.options);
    if (typeof S.renderAudioGuardR403 === 'function') {
      S.renderAudioGuardR403(p);
    }
    rendering = false;
  }

  function invoke(command, args) {
    return args ? S.tauriInvoke(command, { request: JSON.stringify(args) })
      : S.tauriInvoke(command);
  }

  function call(command, args) {
    if (busy) {
      return;
    }
    busy = true;
    invoke(command, args)
      .then(function (result) {
        busy = false;
        render(JSON.parse(result));
      })
      .catch(function (err) {
        busy = false;
        setText('audio-guard-status', 'Audio Guard readings could not be refreshed: ' + err);
      });
  }

  S.audioGuardCall = call;

  function showCard() {
    var onPage = S.state.currentKey === 'audio-guard';
    byId('audio-guard-card').hidden = !onPage;
    if (onPage) {
      call('audio_guard_state');
    }
  }

  function bindCheckbox(id, key) {
    byId(id).addEventListener('change', function () {
      if (rendering) { return; }
      call('audio_guard_set_option', { key: key, enabled: byId(id).checked });
    });
  }

  byId('audio-guard-refresh').addEventListener('click', function () {
    call('audio_guard_refresh');
  });
  byId('audio-guard-pause').addEventListener('click', function () {
    call('audio_guard_pause');
  });
  byId('audio-guard-resume').addEventListener('click', function () {
    call('audio_guard_resume');
  });
  byId('audio-guard-mute').addEventListener('click', function () {
    call('audio_guard_mute_now');
  });
  byId('audio-guard-restore').addEventListener('click', function () {
    call('audio_guard_restore_all');
  });
  byId('audio-guard-undo').addEventListener('click', function () {
    call('audio_guard_undo_last');
  });
  byId('audio-guard-mode-whole').addEventListener('click', function () {
    call('audio_guard_set_mode', { mode: 'WholeSystem' });
  });
  byId('audio-guard-mode-perapp').addEventListener('click', function () {
    call('audio_guard_set_mode', { mode: 'PerApp' });
  });
  bindCheckbox('audio-guard-restore-reconnect', 'restoreOnReconnect');
  bindCheckbox('audio-guard-memory', 'rememberVolumePerDevice');
  bindCheckbox('audio-guard-pause-media', 'pauseMediaOnDisconnect');
  bindCheckbox('audio-guard-quiet-enabled', 'quietHoursEnabled');
  byId('audio-guard-save-delay').addEventListener('click', function () {
    var seconds = parseInt(byId('audio-guard-restore-delay').value, 10);
    if (isNaN(seconds)) { seconds = 0; }
    call('audio_guard_set_restore_delay', { seconds: seconds });
  });
  byId('audio-guard-save-cap').addEventListener('click', function () {
    var percent = parseFloat(byId('audio-guard-cap').value);
    if (isNaN(percent)) { percent = 40; }
    call('audio_guard_set_cap', { percent: percent });
  });
  byId('audio-guard-save-quiet').addEventListener('click', function () {
    var days = [];
    for (var day = 0; day <= 6; day += 1) {
      if (byId('audio-guard-quiet-day-' + day).checked) { days.push(day); }
    }
    call('audio_guard_set_quiet_hours', {
      enabled: byId('audio-guard-quiet-enabled').checked,
      startMinutes: timeToMinutes(byId('audio-guard-quiet-start').value, 22 * 60),
      endMinutes: timeToMinutes(byId('audio-guard-quiet-end').value, 7 * 60),
      days: days
    });
  });

  S.showAudioGuardCard = showCard;
})();
