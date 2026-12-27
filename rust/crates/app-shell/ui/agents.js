// SPDX-License-Identifier: GPL-3.0-or-later
// Agents page card (card V10-R3-08): read-only discovery result, Sandbox guidance and actions,
// recommendation-only cache budget and redacted footprint report. No configuration, token or
// chat content is read; missing elevated helper is reported honestly.

(function () {
  'use strict';

  var S = window.FpmShell;
  var stateModel = S.state;
  var byId = function (id) { return document.getElementById(id); };
  var loaded = false;
  var busy = false;
  var payload = null;
  var pendingDeployId = '';
  var pendingDeployName = '';

  function featureOn() {
    var match = (stateModel.features || []).filter(function (f) {
      return f.id === 'tools.agents';
    })[0];
    return !match || match.enabled !== false;
  }

  function setText(id, text) {
    var node = byId(id);
    if (node) { node.textContent = text || ''; }
  }

  function fillList(id, values) {
    var list = byId(id);
    list.innerHTML = '';
    if (!values || values.length === 0) {
      var empty = document.createElement('li');
      empty.className = 'cleanup-row';
      empty.textContent = 'None found.';
      list.appendChild(empty);
      return;
    }
    values.forEach(function (value) {
      var li = document.createElement('li');
      li.className = 'cleanup-row';
      li.textContent = value;
      list.appendChild(li);
    });
  }

  function agentRow(agent) {
    var li = document.createElement('li');
    li.className = 'cleanup-row';
    var title = document.createElement('strong');
    title.textContent = agent.name;
    li.appendChild(title);
    var line1 = document.createElement('p');
    line1.className = 'note';
    line1.textContent = agent.categoryText + ' · ' + agent.versionDisplay;
    li.appendChild(line1);
    var line2 = document.createElement('p');
    line2.className = 'note';
    line2.textContent = agent.runningText;
    li.appendChild(line2);
    var line3 = document.createElement('p');
    line3.className = 'note';
    line3.textContent = 'Temporary files: ' + agent.cacheText + ' · ' + agent.startupText;
    li.appendChild(line3);
    var controls = document.createElement('div');
    controls.className = 'inline-controls';
    var run = document.createElement('button');
    run.type = 'button';
    run.textContent = 'Run in sandbox';
    run.setAttribute('aria-label', agent.runSandboxAutomationName);
    run.disabled = !(payload.sandbox && payload.sandbox.isAvailable) || !agent.isInstalled;
    run.addEventListener('click', function () {
      openDeployConfirm(agent.id, agent.name);
    });
    controls.appendChild(run);
    var clean = document.createElement('button');
    clean.type = 'button';
    clean.textContent = 'Clean temporary files';
    clean.setAttribute('aria-label', agent.cleanCacheAutomationName);
    clean.disabled = !agent.canCleanCache;
    clean.addEventListener('click', function () {
      if (busy) { return; }
      busy = true;
      S.tauriInvoke('agents_clean_cache', { request: JSON.stringify({ id: agent.id }) })
        .then(function (result) {
          busy = false;
          var data = JSON.parse(result);
          setText('agents-status', data.statusMessage);
          if (data.navigateTo) {
            S.agentCleanupRequest = data.requestJson;
            S.navigate(data.navigateTo);
          }
        })
        .catch(function (err) {
          busy = false;
          setText('agents-status', String(err));
        });
    });
    controls.appendChild(clean);
    li.appendChild(controls);
    return li;
  }

  function folderRow(folder) {
    var li = document.createElement('li');
    li.className = 'cleanup-row';
    li.setAttribute('aria-label', folder.automationName);
    var line = document.createElement('p');
    line.className = 'note';
    line.textContent = folder.agent + ' · ' + folder.kindText + ' · ' + folder.sizeText;
    li.appendChild(line);
    var path = document.createElement('p');
    path.className = 'note';
    path.textContent = folder.redactedPath;
    li.appendChild(path);
    return li;
  }

  function render(data) {
    payload = data;
    loaded = true;
    setText('agents-status', data.statusMessage);
    var sandbox = data.sandbox || {};
    setText('agents-sandbox-status', sandbox.statusText);
    setText('agents-sandbox-reason', sandbox.reason);
    setText('agents-sandbox-guidance', sandbox.guidance);
    setText('agents-sandbox-options', data.sandboxOptionsText);
    setText('agents-edition', data.editionText);
    var create = byId('agents-create-sandbox');
    create.textContent = data.sandboxActionText;
    create.disabled = !sandbox.isAvailable || !data.hasAgents;
    byId('agents-enable-sandbox').hidden = !data.isFeatureOff;
    byId('agents-open-features').hidden = Boolean(sandbox.isAvailable);
    setText('agents-summary', data.summaryText);
    var budget = byId('agents-budget');
    if (budget.options.length === 0) {
      (data.cacheBudgetOptions || []).forEach(function (value) {
        var option = document.createElement('option');
        option.value = String(value);
        option.textContent = String(value);
        budget.appendChild(option);
      });
    }
    budget.value = String(data.selectedCacheBudgetGb);
    setText('agents-cache-budget', data.cacheBudgetText);
    setText('agents-cache-alert', data.cacheAlertText);
    byId('agents-empty').hidden = !data.isEmpty;
    setText('agents-empty-text', data.emptyText);
    var list = byId('agents-list');
    list.innerHTML = '';
    (data.agents || []).forEach(function (agent) { list.appendChild(agentRow(agent)); });
    var footprint = data.footprint || {};
    setText('agents-footprint-summary', data.footprintSummary);
    fillList('agents-startup-list', footprint.startupEntries);
    fillList('agents-tasks-list', footprint.scheduledTasks);
    var folders = byId('agents-folders-list');
    folders.innerHTML = '';
    if (!footprint.folders || footprint.folders.length === 0) {
      fillList('agents-folders-list', []);
    } else {
      footprint.folders.forEach(function (folder) { folders.appendChild(folderRow(folder)); });
    }
    fillList('agents-ports-list', footprint.ports);
    fillList('agents-notes-list', footprint.notes);
    byId('agents-export').disabled = !data.hasFootprint;
    byId('agents-enable-confirm').hidden = true;
    byId('agents-deploy-confirm').hidden = true;
  }

  function invoke(method, args) {
    if (busy) { return; }
    busy = true;
    S.tauriInvoke(method, args || {})
      .then(function (result) {
        busy = false;
        render(JSON.parse(result));
      })
      .catch(function (err) {
        busy = false;
        setText('agents-status', 'Agent discovery failed: ' + String(err));
      });
  }

  function openDeployConfirm(id, name) {
    pendingDeployId = id;
    pendingDeployName = name || 'this agent';
    setText('agents-deploy-confirm-title', 'Create a Windows Sandbox for this agent?');
    setText('agents-deploy-confirm-body',
      'FPM will write a .wsb for ' + pendingDeployName + ', map its executable and data folders ' +
      'read-only, keep networking, clipboard and vGPU off, then ask Windows to start the ' +
      'sandbox. No agent configuration or token is read or copied.');
    byId('agents-deploy-confirm').hidden = false;
  }

  function runDeploy(method) {
    if (busy) { return; }
    busy = true;
    S.tauriInvoke(method, { request: JSON.stringify({ id: pendingDeployId }) })
      .then(function (result) {
        busy = false;
        var data = JSON.parse(result);
        setText('agents-status', data.statusMessage);
        byId('agents-deploy-confirm').hidden = true;
      })
      .catch(function (err) {
        busy = false;
        setText('agents-status', 'Sandbox deployment failed: ' + String(err));
      });
  }

  byId('agents-refresh').addEventListener('click', function () {
    invoke('agents_refresh');
  });
  byId('agents-refresh-empty').addEventListener('click', function () {
    invoke('agents_refresh');
  });
  byId('agents-budget').addEventListener('change', function () {
    var gb = Number(byId('agents-budget').value);
    busy = true;
    S.tauriInvoke('agents_set_cache_budget', { request: JSON.stringify({ gb: gb }) })
      .then(function (result) {
        busy = false;
        render(JSON.parse(result));
      })
      .catch(function (err) {
        busy = false;
        setText('agents-status', String(err));
      });
  });
  byId('agents-create-sandbox').addEventListener('click', function () {
    var first = (payload && payload.agents && payload.agents[0]) || null;
    if (!first) { return; }
    openDeployConfirm('', first.name);
  });
  byId('agents-deploy-cancel').addEventListener('click', function () {
    byId('agents-deploy-confirm').hidden = true;
    setText('agents-status', 'Cancelled before writing the sandbox configuration.');
  });
  byId('agents-deploy-confirm-yes').addEventListener('click', function () {
    runDeploy(pendingDeployId ? 'agents_run_in_sandbox' : 'agents_create_sandbox');
  });
  byId('agents-enable-sandbox').addEventListener('click', function () {
    byId('agents-enable-confirm').hidden = false;
  });
  byId('agents-enable-cancel').addEventListener('click', function () {
    byId('agents-enable-confirm').hidden = true;
    setText('agents-status', 'Cancelled before enabling Windows Sandbox.');
  });
  byId('agents-enable-confirm-yes').addEventListener('click', function () {
    if (busy) { return; }
    busy = true;
    S.tauriInvoke('agents_enable_sandbox')
      .then(function (result) {
        busy = false;
        var data = JSON.parse(result);
        setText('agents-status', data.statusMessage);
        byId('agents-enable-confirm').hidden = true;
      })
      .catch(function (err) {
        busy = false;
        setText('agents-status', 'Windows Sandbox could not be enabled: ' + String(err));
      });
  });
  byId('agents-open-features').addEventListener('click', function () {
    if (busy) { return; }
    busy = true;
    S.tauriInvoke('agents_open_windows_features')
      .then(function (result) {
        busy = false;
        setText('agents-status', JSON.parse(result).statusMessage);
      })
      .catch(function (err) {
        busy = false;
        setText('agents-status', String(err));
      });
  });
  byId('agents-open-folder').addEventListener('click', function () {
    if (busy) { return; }
    busy = true;
    S.tauriInvoke('agents_open_sandbox_folder')
      .then(function (result) {
        busy = false;
        setText('agents-status', JSON.parse(result).statusMessage);
      })
      .catch(function (err) {
        busy = false;
        setText('agents-status', String(err));
      });
  });
  byId('agents-export').addEventListener('click', function () {
    if (busy) { return; }
    busy = true;
    S.tauriInvoke('agents_export_footprint')
      .then(function (result) {
        busy = false;
        setText('agents-status', JSON.parse(result).statusMessage);
      })
      .catch(function (err) {
        busy = false;
        setText('agents-status', 'Report export failed: ' + String(err));
      });
  });

  function showCards() {
    var onPage = stateModel.currentKey === 'agents' && featureOn();
    byId('agents-card').hidden = !onPage;
    if (onPage && !loaded && !busy) {
      invoke('agents_state');
    }
  }

  S.showAgentsCards = showCards;
})();
