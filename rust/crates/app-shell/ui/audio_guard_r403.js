// SPDX-License-Identifier: GPL-3.0-or-later
// Audio Guard R4-03 extras: history filters, timed pause, auto-start, notifications, hotkey and
// option buttons. Uses the page renderer in audio_guard.js through shared shell hooks.

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var filter = 'All';
  var lastPayload = null;

  function setText(id, text) {
    byId(id).textContent = text || '';
  }

  function buildOptionButtons(containerId, values, labelFor, onClick) {
    var container = byId(containerId);
    container.innerHTML = '';
    values.forEach(function (value) {
      var button = document.createElement('button');
      button.type = 'button';
      button.textContent = labelFor(value);
      button.setAttribute('aria-label', labelFor(value));
      button.addEventListener('click', function () { onClick(value); });
      container.appendChild(button);
    });
  }

  function renderHistory(payload) {
    var select = byId('audio-guard-history-filter');
    if (select.options.length === 0) {
      (payload.historyFilters || ['All', 'Mute', 'Restore', 'Event']).forEach(function (option) {
        var entry = document.createElement('option');
        entry.value = option;
        entry.textContent = option;
        select.appendChild(entry);
      });
      select.value = filter;
    }
    var rows = (payload.history || []).filter(function (row) {
      return filter === 'All' || row.kind === filter;
    });
    var list = byId('audio-guard-history');
    list.innerHTML = '';
    rows.forEach(function (row) {
      var item = document.createElement('li');
      item.className = 'cleanup-row';
      item.setAttribute('aria-label', 'History ' + (row.text || ''));
      var text = document.createElement('strong');
      text.textContent = row.text || '';
      item.appendChild(text);
      var meta = document.createElement('p');
      meta.className = 'cleanup-meta';
      meta.textContent = (row.kind || 'Event') + ' · ' + (row.time || '');
      item.appendChild(meta);
      list.appendChild(item);
    });
    var empty = byId('audio-guard-history-empty');
    empty.hidden = rows.length > 0;
    empty.textContent = (payload.history || []).length > 0
      ? 'No Audio Guard history rows match this filter.'
      : 'No Audio Guard events yet this session.';
  }

  S.renderAudioGuardR403 = function (payload) {
    lastPayload = payload;
    var options = payload.options || {};
    byId('audio-guard-autostart').checked = options.autoStart === true;
    setText('audio-guard-autostart-status', payload.autoStartStatusText || '');
    byId('audio-guard-notifications').checked = options.notificationsEnabled === true;
    byId('audio-guard-hotkey-enabled').checked = options.hotkeyEnabled === true;
    var hotkeyInput = byId('audio-guard-hotkey-text');
    if (!payload.hotkeyError) {
      hotkeyInput.value = payload.hotkeyText || options.hotkey || 'Ctrl+Alt+M';
    }
    var hotkeyError = byId('audio-guard-hotkey-error');
    hotkeyError.textContent = payload.hotkeyError || '';
    hotkeyError.hidden = !payload.hotkeyError;
    setText('audio-guard-hotkey-status', payload.hotkeyStatusText || '');
    renderHistory(payload);
  };

  function bindCheckbox(id, key) {
    byId(id).addEventListener('change', function () {
      S.audioGuardCall('audio_guard_set_option', { key: key, enabled: byId(id).checked });
    });
  }

  byId('audio-guard-pause-15').addEventListener('click', function () {
    S.audioGuardCall('audio_guard_pause_for', { minutes: 15 });
  });
  byId('audio-guard-pause-60').addEventListener('click', function () {
    S.audioGuardCall('audio_guard_pause_for', { minutes: 60 });
  });
  byId('audio-guard-history-filter').addEventListener('change', function () {
    filter = byId('audio-guard-history-filter').value || 'All';
    if (lastPayload) { renderHistory(lastPayload); }
  });
  bindCheckbox('audio-guard-autostart', 'autoStart');
  bindCheckbox('audio-guard-notifications', 'notificationsEnabled');
  bindCheckbox('audio-guard-hotkey-enabled', 'hotkeyEnabled');
  byId('audio-guard-apply-hotkey').addEventListener('click', function () {
    S.audioGuardCall('audio_guard_apply_hotkey', { text: byId('audio-guard-hotkey-text').value });
  });

  buildOptionButtons('audio-guard-delay-options', ['0', '3', '5', '10'], function (value) {
    return value + ' s';
  }, function (value) {
    S.audioGuardCall('audio_guard_set_restore_delay', { seconds: parseInt(value, 10) });
  });
  buildOptionButtons('audio-guard-cap-options', ['30', '40', '50', '60'], function (value) {
    return value + '%';
  }, function (value) {
    S.audioGuardCall('audio_guard_set_cap', { percent: parseFloat(value) });
  });

  if (window.__TAURI__ && window.__TAURI__.event && window.__TAURI__.event.listen) {
    window.__TAURI__.event.listen('fpm-open-page', function (event) {
      if (!window.__FPM_POPOUT_PAGE__ && event && event.payload) {
        S.navigate(event.payload);
      }
    });
    window.__TAURI__.event.listen('audio-guard-changed', function () {
      if (S.state.currentKey === 'audio-guard') {
        S.audioGuardCall('audio_guard_refresh');
      }
    });
  }
})();
