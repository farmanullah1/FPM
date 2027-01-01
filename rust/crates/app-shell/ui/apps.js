// SPDX-License-Identifier: GPL-3.0-or-later
// Apps hub, Deep uninstall and App updates cards (card V10-R3-10). All decisions and text come
// from fpm-system; this file only renders them and sends typed commands.

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var loaded = { uninstall: false, updates: false, hub: false };
  var busy = false;
  var pendingKind = '';
  var detailsApp = null;

  function setText(id, text) {
    var el = byId(id);
    if (el) {
      el.textContent = text == null ? '' : String(text);
    }
  }

  function invoke(command, args) {
    if (busy) {
      return Promise.resolve(null);
    }
    busy = true;
    return S.tauriInvoke(command, args || {})
      .then(function (raw) {
        busy = false;
        return JSON.parse(raw);
      })
      .catch(function (err) {
        busy = false;
        setText('deep-uninstall-status', 'Apps action failed: ' + String(err));
        sidebarError(String(err));
        return null;
      });
  }

  function sidebarError(text) {
    var el = byId('app-updates-status');
    if (el && !el.textContent) {
      el.textContent = text;
    }
  }

  function button(label, onClick, disabled) {
    var el = document.createElement('button');
    el.type = 'button';
    el.textContent = label;
    el.disabled = !!disabled;
    el.addEventListener('click', onClick);
    return el;
  }

  function renderConfirm(pending) {
    var bar = byId('apps-confirm-bar');
    if (!bar) {
      return;
    }
    pendingKind = pending ? pending.kind : '';
    bar.hidden = !pending;
    setText('apps-confirm-title', pending ? pending.title : '');
    setText('apps-confirm-body', pending ? pending.body : '');
  }

  function renderHub(p) {
    setText('apps-hub-subtitle', p.subtitle);
    setText('apps-hub-summary', p.summary);
    var list = byId('apps-hub-rows');
    list.textContent = '';
    (p.rows || []).forEach(function (row) {
      var item = document.createElement('li');
      var text = document.createElement('span');
      text.textContent = row.title + ' — ' + row.description;
      item.appendChild(text);
      item.appendChild(button('Open ' + row.title, function () {
        if (row.target === 'store') {
          S.tauriInvoke('apps_open_store', {}).catch(function () {});
        } else if (typeof S.navigate === 'function') {
          S.navigate(row.target);
        }
      }));
      list.appendChild(item);
    });
  }

  function hideDetails() {
    detailsApp = null;
    byId('deep-uninstall-details').hidden = true;
  }

  function showDetails(app) {
    detailsApp = app;
    setText('deep-uninstall-details-name', app.name);
    setText('deep-uninstall-details-lines', [
      'Publisher: ' + (app.publisher || 'Publisher unavailable'),
      'Version: ' + (app.versionText || 'Version unavailable'),
      'Install folder: ' + (app.installPath || 'Install location unavailable'),
      'Size: ' + app.sizeText,
      'Installed: ' + app.installDateText,
      'Last used: ' + app.lastUsedText + ' — ' + app.rarelyUsedReason
    ].join(' · '));
    byId('deep-uninstall-details').hidden = false;
  }

  function scanLeftoversFor(app) {
    var request = { name: app.name };
    if (app.publisher) { request.publisher = app.publisher; }
    byId('leftovers-name').value = app.name;
    invoke('leftovers_scan', { request: JSON.stringify(request) })
      .then(function (next) { if (next) { renderUninstall(next); } });
  }

  function renderUninstall(p) {
    setText('deep-uninstall-status', p.statusMessage || '');
    setText('deep-uninstall-installed-summary', p.installedSummary);
    setText('deep-uninstall-store-summary', p.storeSummary);
    setText('deep-uninstall-usage-hint', p.usageHint);
    var search = byId('deep-uninstall-search');
    if (search && search.value !== (p.search || '')) {
      search.value = p.search || '';
    }
    var rarely = byId('deep-uninstall-rarely');
    if (rarely) {
      rarely.checked = p.rarelyUsedOnly === true;
    }
    var appsList = byId('deep-uninstall-apps');
    appsList.textContent = '';
    (p.apps || []).forEach(function (app) {
      var item = document.createElement('li');
      var label = app.name + ' — ' + app.subtitle + ' · ' + app.sizeText + ' · ' +
        app.installDateText + ' · ' + app.lastUsedText;
      var text = document.createElement('span');
      text.textContent = label;
      item.appendChild(text);
      if (app.rarelyUsed) {
        var badge = document.createElement('span');
        badge.className = 'cleanup-meta';
        badge.textContent = ' (' + app.rarelyUsedReason + ')';
        item.appendChild(badge);
      }
      item.appendChild(button('Details ' + app.name, function () { showDetails(app); }));
      item.appendChild(button('Leftovers ' + app.name, function () { scanLeftoversFor(app); }));
      item.appendChild(button('Uninstall ' + app.name, function () {
        hideDetails();
        invoke('uninstall_request', { request: JSON.stringify({ name: app.name }) })
          .then(function (next) { if (next) { renderUninstall(next); } });
      }));
      appsList.appendChild(item);
    });
    var storeList = byId('deep-uninstall-store');
    storeList.textContent = '';
    (p.storeApps || []).forEach(function (pkg) {
      var item = document.createElement('li');
      var text = document.createElement('span');
      text.textContent = pkg.name + ' — ' + pkg.subtitle;
      item.appendChild(text);
      item.appendChild(button('Remove ' + pkg.name, function () {
        invoke('store_uninstall_request', { request: JSON.stringify({ fullName: pkg.packageFullName }) })
          .then(function (next) { if (next) { renderUninstall(next); } });
      }, !pkg.canUninstall));
      storeList.appendChild(item);
    });
    var leftovers = p.leftovers;
    setText('leftovers-summary', leftovers ? leftovers.summary : p.leftoverInitial);
    byId('leftovers-clean').disabled = !(leftovers && leftovers.hasItems);
    byId('leftovers-confirm').hidden = true;
    var list = byId('leftovers-list');
    list.textContent = '';
    if (leftovers && leftovers.hasItems) {
      leftovers.items.forEach(function (row, index) {
        var item = document.createElement('li');
        var check = document.createElement('input');
        check.type = 'checkbox';
        check.checked = row.isSelected;
        check.disabled = !row.isSafeToRemove;
        check.setAttribute('aria-label', 'Select leftover ' + row.name);
        check.addEventListener('change', function () {
          invoke('leftovers_toggle', { request: JSON.stringify({ index: index }) })
            .then(function (next) { if (next) { renderUninstall(next); } });
        });
        item.appendChild(check);
        var text = document.createElement('span');
        text.textContent = ' ' + row.kindText + ' ' + row.name + ' — ' + row.targetPath +
          ' · ' + row.formattedSize + ' · ' + row.safetyReason;
        item.appendChild(text);
        list.appendChild(item);
      });
    }
    renderConfirm(p.pending);
  }

  function renderUpdates(p) {
    setText('app-updates-status', p.statusMessage || '');
    setText('app-updates-summary', p.summary);
    setText('app-updates-selection', p.selectionSummary);
    var unavailable = byId('app-updates-unavailable');
    unavailable.hidden = !p.isUnavailable;
    unavailable.textContent = p.isUnavailable ? p.unavailableMessage : '';
    var list = byId('app-updates-rows');
    list.textContent = '';
    (p.rows || []).forEach(function (row) {
      var item = document.createElement('li');
      var check = document.createElement('input');
      check.type = 'checkbox';
      check.checked = row.isSelected;
      check.setAttribute('aria-label', 'Select ' + row.name);
      check.addEventListener('change', function () {
        invoke('updates_toggle', { request: JSON.stringify({ id: row.id, selected: check.checked }) })
          .then(function (next) { if (next) { renderUpdates(next); } });
      });
      item.appendChild(check);
      var text = document.createElement('span');
      text.textContent = ' ' + row.name + ' (' + row.id + ') ' + row.installedVersion +
        ' → ' + row.availableVersion + ' · ' + row.source;
      item.appendChild(text);
      list.appendChild(item);
    });
    byId('app-updates-run').disabled = (p.selectedCount || 0) === 0;
    renderConfirm(p.pending);
  }

  function showCard(cardId, key) {
    var onPage = S.state.currentKey === key;
    byId(cardId).hidden = !onPage;
    return onPage;
  }

  function showAppsCards() {
    if (showCard('apps-hub-card', 'apps') && !loaded.hub) {
      loaded.hub = true;
      invoke('apps_hub_state').then(function (p) { if (p) { renderHub(p); } });
    }
    if (showCard('deep-uninstall-card', 'deep-uninstall') && !loaded.uninstall) {
      loaded.uninstall = true;
      invoke('deep_uninstall_state').then(function (p) { if (p) { renderUninstall(p); } });
    }
    if (showCard('app-updates-card', 'app-updates') && !loaded.updates) {
      loaded.updates = true;
      invoke('updates_state').then(function (p) { if (p) { renderUpdates(p); } });
    }
    if (S.state.currentKey !== 'apps' && S.state.currentKey !== 'deep-uninstall' &&
        S.state.currentKey !== 'app-updates') {
      byId('apps-confirm-bar').hidden = true;
    }
  }

  function settingsPayload() {
    return {
      request: JSON.stringify({
        search: byId('deep-uninstall-search').value,
        sort: byId('deep-uninstall-sort').value,
        rarelyOnly: byId('deep-uninstall-rarely').checked
      })
    };
  }

  function bind() {
    byId('deep-uninstall-refresh').addEventListener('click', function () {
      hideDetails();
      invoke('deep_uninstall_refresh').then(function (p) { if (p) { renderUninstall(p); } });
    });
    byId('deep-uninstall-details-close').addEventListener('click', hideDetails);
    byId('deep-uninstall-details-open').addEventListener('click', function () {
      if (!detailsApp) { return; }
      S.tauriInvoke('deep_uninstall_open_folder', { path: detailsApp.installPath || '' })
        .then(function (message) { setText('deep-uninstall-status', message); })
        .catch(function (err) { setText('deep-uninstall-status', String(err)); });
    });
    byId('deep-uninstall-details-leftovers').addEventListener('click', function () {
      if (!detailsApp) { return; }
      var app = detailsApp;
      hideDetails();
      scanLeftoversFor(app);
    });
    byId('deep-uninstall-details-uninstall').addEventListener('click', function () {
      if (!detailsApp) { return; }
      var app = detailsApp;
      hideDetails();
      invoke('uninstall_request', { request: JSON.stringify({ name: app.name }) })
        .then(function (next) { if (next) { renderUninstall(next); } });
    });
    byId('deep-uninstall-search').addEventListener('change', function () {
      invoke('deep_uninstall_set', settingsPayload()).then(function (p) { if (p) { renderUninstall(p); } });
    });
    byId('deep-uninstall-sort').addEventListener('change', function () {
      invoke('deep_uninstall_set', settingsPayload()).then(function (p) { if (p) { renderUninstall(p); } });
    });
    byId('deep-uninstall-rarely').addEventListener('change', function () {
      invoke('deep_uninstall_set', settingsPayload()).then(function (p) { if (p) { renderUninstall(p); } });
    });
    byId('leftovers-scan').addEventListener('click', function () {
      invoke('leftovers_scan', { request: JSON.stringify({ name: byId('leftovers-name').value }) })
        .then(function (p) { if (p) { renderUninstall(p); } });
    });
    byId('leftovers-export').addEventListener('click', function () {
      invoke('leftovers_export').then(function (p) { if (p) { renderUninstall(p); } });
    });
    byId('leftovers-clean').addEventListener('click', function () {
      byId('leftovers-confirm').hidden = false;
    });
    byId('leftovers-confirm-no').addEventListener('click', function () {
      byId('leftovers-confirm').hidden = true;
    });
    byId('leftovers-confirm-yes').addEventListener('click', function () {
      invoke('leftovers_clean').then(function (p) {
        if (p) { renderUninstall(p); }
      });
    });
    byId('app-updates-scan').addEventListener('click', function () {
      invoke('updates_scan').then(function (p) { if (p) { renderUpdates(p); } });
    });
    byId('app-updates-run').addEventListener('click', function () {
      invoke('updates_request').then(function (p) { if (p) { renderUpdates(p); } });
    });
    byId('apps-confirm-go').addEventListener('click', function () {
      var command = pendingKind === 'store' ? 'store_uninstall_confirm' :
        (pendingKind === 'update' ? 'updates_confirm' : 'uninstall_confirm');
      invoke(command).then(function (p) {
        if (!p) { return; }
        if (pendingKind === 'update') { renderUpdates(p); } else { renderUninstall(p); }
      });
    });
    byId('apps-confirm-cancel').addEventListener('click', function () {
      var command = pendingKind === 'update' ? 'updates_cancel' : 'uninstall_cancel';
      invoke(command).then(function (p) {
        if (!p) { return; }
        if (pendingKind === 'update') { renderUpdates(p); } else { renderUninstall(p); }
      });
    });
  }

  bind();
  S.showAppsCards = showAppsCards;
})();
