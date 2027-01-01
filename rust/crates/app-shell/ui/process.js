// SPDX-License-Identifier: GPL-3.0-or-later
// Process page (card V10-R3-01): Apps · Background tabs, live refresh, search/sort and the
// graceful-close-then-confirm End flow. The Memory tab hosts the Memory Care panel (R3-03).

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var loaded = false;
  var tab = 'apps';
  var pendingPid = 0;

  function status(text) {
    byId('process-status').textContent = text;
  }

  function setTab(next) {
    tab = next;
    byId('process-tab-apps').setAttribute('aria-pressed', next === 'apps' ? 'true' : 'false');
    byId('process-tab-background').setAttribute('aria-pressed', next === 'background' ? 'true' : 'false');
    byId('process-tab-memory').setAttribute('aria-pressed', next === 'memory' ? 'true' : 'false');
    byId('process-apps-panel').hidden = next !== 'apps';
    byId('process-background-panel').hidden = next !== 'background';
    byId('memory-panel').hidden = next !== 'memory';
    byId('process-card').classList.toggle('memory-active', next === 'memory');
    if (next === 'memory' && typeof S.onMemoryTabShown === 'function') {
      S.onMemoryTabShown();
    }
  }

  function rowElement(row) {
    var item = document.createElement('li');
    item.className = 'cleanup-row';
    item.setAttribute('aria-label', row.pidText + ' ' + row.name);
    var head = document.createElement('div');
    head.className = 'cleanup-row-head';
    var name = document.createElement('strong');
    name.textContent = row.name;
    var chip = document.createElement('span');
    chip.className = 'cleanup-meta';
    chip.textContent = row.cpuText;
    var button = document.createElement('button');
    button.type = 'button';
    button.textContent = 'End';
    button.setAttribute('aria-label', 'End ' + row.name);
    button.addEventListener('click', function () {
      endProcess(row);
    });
    head.appendChild(name);
    head.appendChild(chip);
    head.appendChild(button);
    var detail = document.createElement('p');
    detail.className = 'cleanup-meta';
    detail.textContent = row.memoryLine;
    item.appendChild(head);
    item.appendChild(detail);
    return item;
  }

  function fillList(id, emptyId, rows) {
    var list = byId(id);
    list.innerHTML = '';
    rows.forEach(function (row) {
      list.appendChild(rowElement(row));
    });
    byId(emptyId).hidden = rows.length > 0;
  }

  function render(payload) {
    byId('process-summary').textContent = payload.summary;
    fillList('process-suggested', 'process-suggested-empty', payload.suggested);
    fillList('process-all', 'process-apps-empty', payload.apps);
    fillList('process-background', 'process-background-empty', payload.background);
  }

  function query() {
    if (!loaded) {
      return Promise.resolve();
    }
    var request = JSON.stringify({
      search: byId('process-search').value,
      sort: byId('process-sort').value
    });
    return S.tauriInvoke('process_query', { request: request })
      .then(function (result) {
        render(JSON.parse(result));
      })
      .catch(function (err) {
        console.error(err);
      });
  }

  function refresh() {
    status('Refreshing processes\u2026');
    byId('process-summary').textContent = 'Reading running applications\u2026';
    return S.tauriInvoke('process_refresh')
      .then(function (result) {
        loaded = true;
        render(JSON.parse(result));
        status('Process list refreshed.');
      })
      .catch(function (err) {
        status('Could not read running processes: ' + err);
      });
  }

  function showConfirm(payload) {
    pendingPid = payload.processId;
    byId('process-confirm-prompt').textContent = payload.prompt;
    byId('process-confirm').hidden = false;
  }

  function hideConfirm() {
    pendingPid = 0;
    byId('process-confirm').hidden = true;
  }

  function endProcess(row) {
    hideConfirm();
    var request = JSON.stringify({ processId: row.processId });
    S.tauriInvoke('process_end', { request: request })
      .then(function (result) {
        var payload = JSON.parse(result);
        status(payload.message);
        if (payload.needsConfirm) {
          showConfirm(payload);
        } else if (payload.success) {
          refresh();
        }
      })
      .catch(function (err) {
        status('Could not close ' + row.name + ': ' + err);
      });
  }

  function keepRunning() {
    S.tauriInvoke('process_cancel')
      .then(function (result) {
        status(JSON.parse(result).message);
        hideConfirm();
      })
      .catch(function (err) {
        console.error(err);
      });
  }

  function confirmEnd() {
    if (!pendingPid) {
      return;
    }
    var request = JSON.stringify({ processId: pendingPid });
    S.tauriInvoke('process_confirm', { request: request })
      .then(function (result) {
        var payload = JSON.parse(result);
        status(payload.message);
        hideConfirm();
        if (payload.success) {
          refresh();
        }
      })
      .catch(function (err) {
        status(String(err));
        hideConfirm();
      });
  }

  function showCard() {
    var card = byId('process-card');
    var onPage = S.state.currentKey === 'process';
    card.hidden = !onPage;
    if (onPage && !loaded) {
      refresh();
    }
  }

  byId('process-refresh').addEventListener('click', refresh);
  byId('process-tab-apps').addEventListener('click', function () { setTab('apps'); });
  byId('process-tab-background').addEventListener('click', function () { setTab('background'); });
  byId('process-tab-memory').addEventListener('click', function () { setTab('memory'); });
  byId('process-search').addEventListener('input', query);
  byId('process-sort').addEventListener('change', query);
  byId('process-keep').addEventListener('click', keepRunning);
  byId('process-end-confirm').addEventListener('click', confirmEnd);

  S.showProcessCard = showCard;
})();
