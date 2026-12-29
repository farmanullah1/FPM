// SPDX-License-Identifier: GPL-3.0-or-later
// Audio Guard page (card V10-R4-01): core status, pause/resume, mute/unmute and undo.
// Everything shown is measured or says Unavailable with a reason; the page never invents values.

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var busy = false;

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

  function render(p) {
    setText('audio-guard-status', p.statusMessage || '');
    setText('audio-guard-state', p.stateText || 'Off');
    setText('audio-guard-detail', p.stateDetail || '');
    var warning = byId('audio-guard-warning');
    warning.textContent = p.warningText || '';
    warning.hidden = !p.warningText;
    setText('audio-guard-device', p.defaultDeviceText || 'Unavailable');
    setText('audio-guard-connection', p.connectionText || 'Unavailable');
    setText('audio-guard-last-event', p.lastEventText || 'No event yet this session.');
    setText('audio-guard-journal', p.journalText || '');
    byId('audio-guard-card').dataset.state = p.state || 'Off';

    byId('audio-guard-pause').disabled =
      !p.enabled || p.state === 'Off' || p.state === 'Paused';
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
  }

  function call(command) {
    if (busy) {
      return;
    }
    busy = true;
    S.tauriInvoke(command)
      .then(function (result) {
        busy = false;
        render(JSON.parse(result));
      })
      .catch(function (err) {
        busy = false;
        setText('audio-guard-status', 'Audio Guard readings could not be refreshed: ' + err);
      });
  }

  function showCard() {
    var onPage = S.state.currentKey === 'audio-guard';
    byId('audio-guard-card').hidden = !onPage;
    if (onPage) {
      call('audio_guard_state');
    }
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

  S.showAudioGuardCard = showCard;
})();
