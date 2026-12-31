// SPDX-License-Identifier: GPL-3.0-or-later
// Downloads page (card V10-R5-01): queue view, Add panel, Browser integration card,
// and honest off-by-default sub-feature gate status.

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var loaded = false;
  var busy = false;

  function setText(id, text) {
    var element = byId(id);
    if (element) { element.textContent = text || ''; }
  }

  function invoke(command, args) {
    return args === undefined ? S.tauriInvoke(command)
      : S.tauriInvoke(command, { request: JSON.stringify(args) });
  }

  function renderBrowsers(browsers) {
    var list = byId('downloads-browsers');
    if (!list) { return; }
    list.innerHTML = '';
    (browsers || []).forEach(function (row) {
      var item = document.createElement('li');
      item.className = 'cleanup-row';
      item.setAttribute('aria-label', row.browser + ' native messaging registration');
      var title = document.createElement('strong');
      title.textContent = row.browser + ' (' + row.family + ') · ' +
        (row.isRegistered ? 'Registered' : 'Not registered');
      item.appendChild(title);
      var key = document.createElement('p');
      key.className = 'cleanup-meta';
      key.textContent = row.registryKeyPath;
      item.appendChild(key);
      list.appendChild(item);
    });
  }

  function renderQueue(items) {
    var list = byId('downloads-queue');
    if (!list) { return; }
    list.innerHTML = '';
    (items || []).forEach(function (row) {
      var item = document.createElement('li');
      item.className = 'cleanup-row';
      var title = document.createElement('strong');
      title.textContent = row.name;
      item.appendChild(title);
      var meta = document.createElement('p');
      meta.className = 'cleanup-meta';
      meta.textContent = row.sizeText + ' · ' + row.statusText;
      item.appendChild(meta);
      list.appendChild(item);
    });
  }

  function renderGates(gates, disabledMessage) {
    var summary = byId('downloads-gates-summary');
    if (!summary || !gates) { return; }
    summary.textContent =
      'Videos: ' + (gates.videos ? 'On' : 'Off') +
      ' · Torrents: ' + (gates.torrents ? 'On' : 'Off') +
      ' · Local API: ' + (gates.localApi ? 'On' : 'Off') +
      ' · MCP: ' + (gates.mcp ? 'On' : 'Off');
    setText('downloads-gates-note', disabledMessage || '');
  }

  function render(p) {
    setText('downloads-summary', p.summary);
    setText('downloads-restart-policy', p.restartPolicy || '');
    setText('downloads-status', p.statusMessage);
    var unavailableCard = byId('downloads-unavailable-card');
    if (unavailableCard) {
      unavailableCard.hidden = !p.isUnavailable;
      setText('downloads-unavailable-text', p.unavailableMessage);
    }
    var folderInput = byId('downloads-add-folder');
    if (folderInput && !folderInput.value && p.defaultFolder) {
      folderInput.value = p.defaultFolder;
    }
    setText('downloads-add-status', p.addStatus);
    renderQueue(p.items);
    renderGates(p.featureGates, p.featureGatesDisabledMessage);

    setText('downloads-integration-summary', p.integrationSummary);
    setText('downloads-integration-status', p.integrationStatus);
    setText('downloads-manifest-folder', p.manifestFolder ? ('Manifest folder: ' + p.manifestFolder) : '');
    var hostNote = byId('downloads-host-unavailable');
    if (hostNote) {
      hostNote.hidden = p.integrationAvailable === true;
      hostNote.textContent = p.integrationUnavailableMessage || '';
    }
    var installBtn = byId('downloads-integration-install');
    if (installBtn) {
      installBtn.disabled = p.integrationAvailable !== true;
    }
    renderBrowsers(p.browsers);
  }

  function run(command, args) {
    if (busy) { return; }
    busy = true;
    invoke(command, args).then(function (raw) {
      render(JSON.parse(raw));
    }).catch(function (error) {
      setText('downloads-status', String(error));
    }).finally(function () {
      busy = false;
    });
  }

  function bindOnce() {
    var refreshBtn = byId('downloads-refresh');
    if (refreshBtn) {
      refreshBtn.addEventListener('click', function () { run('downloads_refresh'); });
    }
    var toggleAdd = byId('downloads-toggle-add');
    if (toggleAdd) {
      toggleAdd.addEventListener('click', function () {
        var panel = byId('downloads-add-panel');
        var open = panel.hidden;
        panel.hidden = !open;
        toggleAdd.setAttribute('aria-expanded', open ? 'true' : 'false');
      });
    }
    var cancelAdd = byId('downloads-add-cancel');
    if (cancelAdd) {
      cancelAdd.addEventListener('click', function () {
        byId('downloads-add-panel').hidden = true;
        byId('downloads-toggle-add').setAttribute('aria-expanded', 'false');
      });
    }
    var addSubmit = byId('downloads-add-submit');
    if (addSubmit) {
      addSubmit.addEventListener('click', function () {
        run('downloads_add', {
          url: byId('downloads-add-url').value,
          folder: byId('downloads-add-folder').value
        });
      });
    }
    var toggleInt = byId('downloads-toggle-integration');
    if (toggleInt) {
      toggleInt.addEventListener('click', function () {
        var panel = byId('downloads-integration-panel');
        var open = panel.hidden;
        panel.hidden = !open;
        toggleInt.setAttribute('aria-expanded', open ? 'true' : 'false');
        if (open) { run('downloads_integration_refresh'); }
      });
    }
    var intRefresh = byId('downloads-integration-refresh');
    if (intRefresh) {
      intRefresh.addEventListener('click', function () { run('downloads_integration_refresh'); });
    }
    var intInstall = byId('downloads-integration-install');
    if (intInstall) {
      intInstall.addEventListener('click', function () {
        run('downloads_integration_install', {
          extensionId: byId('downloads-extension-id').value
        });
      });
    }
    var intRemove = byId('downloads-integration-remove');
    if (intRemove) {
      intRemove.addEventListener('click', function () { run('downloads_integration_remove'); });
    }
  }

  S.showDownloadsCard = function () {
    var card = byId('downloads-card');
    if (!card) { return; }
    var active = S.state.currentKey === 'downloads';
    card.hidden = !active;
    if (!active) { return; }
    if (!loaded) {
      loaded = true;
      bindOnce();
    }
    run('downloads_state');
  };
})();
