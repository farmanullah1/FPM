// SPDX-License-Identifier: GPL-3.0-or-later
// Protection page cards (card V10-R3-06): status banner, Defender quick scan, Windows Update,
// pop-up scan and allow list, hosts block state, DNS flush, speed endpoint and Settings actions.

(function () {
  'use strict';

  var S = window.FpmShell;
  var state = S.state;
  var byId = function (id) { return document.getElementById(id); };
  var loaded = false;
  var busy = false;
  var payload = null;

  function featureOn() {
    var match = (state.features || []).filter(function (f) {
      return f.id === 'protect.protection';
    })[0];
    return !match || match.enabled !== false;
  }

  function setText(id, text) {
    var node = byId(id);
    if (node) { node.textContent = text || ''; }
  }

  function renderQuick(quick) {
    if (!quick) { return; }
    setText('protection-quick-status', quick.status);
    setText('protection-quick-elapsed', quick.elapsed);
    byId('protection-quick-cancel').disabled = busy || !quick.running;
    var list = byId('protection-quick-history');
    list.innerHTML = '';
    (quick.history || []).forEach(function (line) {
      var li = document.createElement('li');
      li.className = 'cleanup-row';
      li.textContent = line;
      list.appendChild(li);
    });
  }

  function renderPopups(popups) {
    if (!popups) { return; }
    setText('protection-popup-summary', popups.summary);
    var list = byId('protection-popup-list');
    list.innerHTML = '';
    (popups.sources || []).forEach(function (source) {
      var li = document.createElement('li');
      li.className = 'cleanup-row';
      var text = document.createElement('span');
      text.textContent = source.processName + ' - ' + source.windowTitle + ' (' +
        source.windowCount + ' window(s), ' + source.seenLabel + ')';
      var button = document.createElement('button');
      button.type = 'button';
      button.textContent = source.isAllowed ? 'Allowed' : 'Allow';
      button.setAttribute('aria-label', (source.isAllowed ? 'Allowed ' : 'Allow ') + source.processName);
      button.addEventListener('click', function () {
        invoke('protection_popup_allow', {
          request: JSON.stringify({ process: source.processName, allowed: !source.isAllowed })
        });
      });
      li.appendChild(text);
      li.appendChild(document.createTextNode(' '));
      li.appendChild(button);
      list.appendChild(li);
    });
    byId('protection-allowed-wrap').hidden = !popups.hasAllowed;
    var allowedList = byId('protection-allowed-list');
    allowedList.innerHTML = '';
    (popups.allowed || []).forEach(function (name) {
      var li = document.createElement('li');
      li.className = 'cleanup-row';
      var text = document.createElement('span');
      text.textContent = name;
      var button = document.createElement('button');
      button.type = 'button';
      button.textContent = 'Revoke';
      button.setAttribute('aria-label', 'Revoke ' + name);
      button.addEventListener('click', function () {
        invoke('protection_popup_revoke', { request: JSON.stringify({ process: name }) });
      });
      li.appendChild(text);
      li.appendChild(document.createTextNode(' '));
      li.appendChild(button);
      allowedList.appendChild(li);
    });
  }

  function render(data) {
    payload = data;
    loaded = true;
    var banner = data.banner;
    byId('protection-banner').hidden = !banner;
    if (banner) {
      setText('protection-banner-title', banner.title);
      setText('protection-banner-detail', banner.detail);
      setText('protection-banner-action', banner.actionText);
    }
    setText('protection-status', data.statusMessage);
    setText('protection-defender-detail', data.defenderDetail);
    setText('protection-update-detail', data.updateDetail);
    renderQuick(data.quickScan);
    byId('protection-quick-scan').disabled = busy;
    renderPopups(data.popups);
    var hosts = data.hosts || {};
    setText('protection-hosts-path', hosts.path);
    if (document.activeElement !== byId('protection-hosts-input')) {
      byId('protection-hosts-input').value = hosts.input || '';
    }
    setText('protection-hosts-status', hosts.status);
    var network = data.network || {};
    setText('protection-network-summary', network.summary);
    var speed = data.speed || {};
    if (document.activeElement !== byId('protection-speed-endpoint')) {
      byId('protection-speed-endpoint').value = speed.endpoint || '';
    }
    setText('protection-speed-result', speed.result);
    setText('protection-browser-name', 'Default browser: ' + (data.browserName || 'Not detected'));
  }

  function fail(prefix) {
    return function (err) {
      busy = false;
      setText('protection-status', prefix + ' ' + String(err));
      byId('protection-quick-scan').disabled = false;
    };
  }

  function invoke(command, args, prefix) {
    if (busy) { return; }
    busy = true;
    byId('protection-quick-scan').disabled = true;
    S.tauriInvoke(command, args || {})
      .then(function (result) {
        busy = false;
        byId('protection-quick-scan').disabled = false;
        render(JSON.parse(result));
      })
      .catch(fail(prefix || 'Protection action failed:'));
  }

  function refresh() {
    if (busy) { return; }
    busy = true;
    byId('protection-refresh').disabled = true;
    setText('protection-status', 'Reading protection state...');
    S.tauriInvoke('protection_refresh')
      .then(function (result) {
        busy = false;
        byId('protection-refresh').disabled = false;
        render(JSON.parse(result));
      })
      .catch(function (err) {
        busy = false;
        byId('protection-refresh').disabled = false;
        setText('protection-status', 'Could not read protection status: ' + String(err));
      });
  }

  function action(name) {
    invoke('protection_action', { request: JSON.stringify({ action: name }) });
  }

  byId('protection-refresh').addEventListener('click', refresh);
  byId('protection-banner-action').addEventListener('click', function () { action('fix-banner'); });
  byId('protection-check-updates').addEventListener('click', function () { action('check-updates'); });
  byId('protection-quick-scan').addEventListener('click', function () {
    invoke('protection_quick_scan', { request: JSON.stringify({ action: 'start' }) }, 'Quick scan failed:');
  });
  byId('protection-quick-cancel').addEventListener('click', function () {
    invoke('protection_quick_scan', { request: JSON.stringify({ action: 'cancel' }) }, 'Quick scan failed:');
  });
  byId('protection-popup-scan').addEventListener('click', function () {
    invoke('protection_popup_scan', {}, 'Popup scan failed:');
  });
  byId('protection-popup-clear').addEventListener('click', function () {
    invoke('protection_popup_clear_history', {}, 'Could not clear history:');
  });
  byId('protection-popup-settings').addEventListener('click', function () { action('popup-settings'); });
  byId('protection-hosts-input').addEventListener('input', function () {
    if (payload && payload.hosts) { payload.hosts.input = byId('protection-hosts-input').value; }
  });
  byId('protection-hosts-apply').addEventListener('click', function () {
    invoke('protection_hosts_apply', {
      request: JSON.stringify({ input: byId('protection-hosts-input').value })
    }, 'Hosts block failed:');
  });
  byId('protection-hosts-remove').addEventListener('click', function () {
    invoke('protection_hosts_remove', {}, 'Removing the hosts block failed:');
  });
  byId('protection-network-diag').addEventListener('click', function () {
    invoke('protection_network_diagnostics', {}, 'Network diagnostics failed:');
  });
  byId('protection-flush-dns').addEventListener('click', function () {
    invoke('protection_flush_dns', {}, 'Flush DNS failed:');
  });
  byId('protection-speed-endpoint').addEventListener('input', function () {
    if (payload && payload.speed) { payload.speed.endpoint = byId('protection-speed-endpoint').value; }
  });
  byId('protection-speed-test').addEventListener('click', function () {
    invoke('protection_speed_test', {
      request: JSON.stringify({ endpoint: byId('protection-speed-endpoint').value })
    }, 'Speed test failed:');
  });
  byId('protection-browser-settings').addEventListener('click', function () { action('browser-settings'); });
  byId('protection-restore-apps').addEventListener('click', function () { action('restore-apps'); });
  byId('protection-taskbar').addEventListener('click', function () { action('taskbar-repair'); });

  function showCards() {
    var onPage = state.currentKey === 'protection' && featureOn();
    byId('protection-card').hidden = !onPage;
    if (onPage && !loaded && !busy) {
      refresh();
    }
  }

  S.showProtectionCards = showCards;
  S.protectionRefresh = refresh;
})();
