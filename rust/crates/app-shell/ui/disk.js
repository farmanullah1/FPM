// SPDX-License-Identifier: GPL-3.0-or-later
// Disk analysis card (card V10-R3-04): Storage map, Treemap and Drive health tabs. Growth watch
// lives in growth.js. Read-only: no command here deletes, moves or opens file contents.

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var loaded = false;
  var tab = 'map';
  var state = { map: null };
  var growthOpened = false;

  function tabButton(name) {
    return byId('disk-tab-' + name);
  }

  function setTab(name) {
    tab = name;
    ['map', 'treemap', 'growth', 'health'].forEach(function (key) {
      tabButton(key).setAttribute('aria-pressed', key === name ? 'true' : 'false');
      byId('disk-panel-' + key).hidden = key !== name;
    });
    if (name === 'treemap') {
      measureTreemap();
    } else if (name === 'growth' && !growthOpened) {
      growthOpened = true;
      S.tauriInvoke('disk_growth_refresh', { request: JSON.stringify({ recordSnapshot: true }) })
        .then(function (result) { window.FpmGrowth.render(JSON.parse(result)); })
        .catch(function (err) { byId('growth-status').textContent = String(err); });
    } else if (name === 'health') {
      refreshHealth();
    }
  }

  function folderRow(item, buttons) {
    var li = document.createElement('li');
    li.className = 'cleanup-row';
    li.setAttribute('aria-label', item.name + ' ' + item.formattedSize);
    var head = document.createElement('div');
    head.className = 'cleanup-row-head';
    var name = document.createElement('strong');
    name.textContent = item.name;
    head.appendChild(name);
    var badge = document.createElement('span');
    badge.className = 'cleanup-meta';
    badge.textContent = item.formattedSize + ' · ' + item.percentOfDrive + '% of drive';
    head.appendChild(badge);
    var category = document.createElement('span');
    category.className = 'cleanup-meta';
    category.textContent = item.category;
    head.appendChild(category);
    li.appendChild(head);
    var controls = document.createElement('div');
    controls.className = 'inline-controls';
    buttons.forEach(function (entry) {
      var button = document.createElement('button');
      button.type = 'button';
      button.textContent = entry.label;
      button.setAttribute('aria-label', entry.aria);
      button.addEventListener('click', entry.action);
      controls.appendChild(button);
    });
    li.appendChild(controls);
    return li;
  }

  function renderMap(map) {
    state.map = map;
    byId('disk-map-path').textContent = map.currentPath;
    byId('disk-map-up').disabled = !map.canGoUp;
    var filter = byId('disk-map-filter');
    if (document.activeElement !== filter) {
      filter.value = map.query;
    }
    byId('disk-map-status').textContent = map.statusMessage;
    byId('disk-map-summary').textContent = map.summaryText;
    var list = byId('disk-map-list');
    list.innerHTML = '';
    map.visibleFolders.forEach(function (item) {
      list.appendChild(folderRow(item, [
        {
          label: 'Drill in',
          aria: 'Drill into this folder',
          action: function () { invokeMap('disk_map_drill', { path: item.fullPath }); }
        },
        {
          label: 'Explorer',
          aria: 'Open this folder in Explorer',
          action: function () {
            S.tauriInvoke('disk_map_open', { request: JSON.stringify({ path: item.fullPath }) })
              .catch(function (err) { byId('disk-map-status').textContent = String(err); });
          }
        }
      ]));
    });
    var empty = byId('disk-map-empty');
    empty.hidden = map.hasFolders;
    empty.textContent = map.hasFolders ? '' : map.emptyText;
  }

  function invokeMap(command, request) {
    var call = request === undefined
      ? S.tauriInvoke(command)
      : S.tauriInvoke(command, { request: JSON.stringify(request) });
    call.then(function (result) { renderMap(JSON.parse(result)); })
      .catch(function (err) { byId('disk-map-status').textContent = String(err); });
  }

  function renderTreemap(treemap) {
    byId('disk-treemap-status').textContent = treemap.status;
    var list = byId('disk-treemap-list');
    list.innerHTML = '';
    treemap.items.forEach(function (item) {
      var row = document.createElement('div');
      row.className = 'treemap-row';
      row.setAttribute('aria-label', item.name + ' ' + item.formattedSize);
      var label = document.createElement('p');
      label.className = 'cleanup-meta';
      label.textContent = item.name + ' · ' + item.formattedSize + ' · ' + item.percentOfDrive + '% of drive';
      var track = document.createElement('div');
      track.className = 'treemap-track';
      var bar = document.createElement('div');
      bar.className = 'treemap-bar';
      bar.style.width = Math.max(1, Math.min(100, item.percentOfDrive)) + '%';
      track.appendChild(bar);
      row.appendChild(label);
      row.appendChild(track);
      list.appendChild(row);
    });
  }

  function measureTreemap() {
    byId('disk-treemap-status').textContent = 'Measuring folder sizes\u2026';
    S.tauriInvoke('disk_treemap_measure')
      .then(function (result) { renderTreemap(JSON.parse(result)); })
      .catch(function (err) { byId('disk-treemap-status').textContent = String(err); });
  }

  function renderHealth(health) {
    byId('disk-health-status').textContent = health.status;
    var list = byId('disk-health-list');
    list.innerHTML = '';
    health.drives.forEach(function (drive) {
      var li = document.createElement('li');
      li.className = 'cleanup-row';
      li.setAttribute('aria-label', drive.model + ' drive');
      var head = document.createElement('div');
      head.className = 'cleanup-row-head';
      var name = document.createElement('strong');
      name.textContent = drive.model;
      head.appendChild(name);
      [drive.mediaType, drive.busType].forEach(function (text) {
        var badge = document.createElement('span');
        badge.className = 'cleanup-meta';
        badge.textContent = text;
        head.appendChild(badge);
      });
      var size = document.createElement('span');
      size.className = 'cleanup-meta';
      size.textContent = drive.sizeText;
      head.appendChild(size);
      li.appendChild(head);
      [drive.healthLine, drive.hardwareLine, drive.trimText].forEach(function (line) {
        var detail = document.createElement('p');
        detail.className = 'cleanup-meta';
        detail.textContent = line;
        li.appendChild(detail);
      });
      list.appendChild(li);
    });
  }

  function refreshHealth() {
    byId('disk-health-status').textContent = 'Reading physical drive health\u2026';
    S.tauriInvoke('disk_health_refresh')
      .then(function (result) { renderHealth(JSON.parse(result)); })
      .catch(function (err) { byId('disk-health-status').textContent = String(err); });
  }

  function load() {
    S.tauriInvoke('disk_state')
      .then(function (result) {
        var payload = JSON.parse(result);
        renderMap(payload.map);
        renderTreemap(payload.treemap);
        window.FpmGrowth.render(payload.growth);
        renderHealth(payload.health);
        loaded = true;
        setTab(tab);
      })
      .catch(function (err) { byId('disk-map-status').textContent = String(err); });
  }

  function showCard() {
    var onPage = S.state.currentKey === 'storage';
    byId('disk-card').hidden = !onPage;
    if (onPage && !loaded) {
      load();
    }
  }

  ['map', 'treemap', 'growth', 'health'].forEach(function (key) {
    tabButton(key).addEventListener('click', function () { setTab(key); });
  });
  byId('disk-map-scan').addEventListener('click', function () { invokeMap('disk_map_scan'); });
  byId('disk-map-up').addEventListener('click', function () { invokeMap('disk_map_up'); });
  byId('disk-map-open').addEventListener('click', function () {
    if (state.map) {
      S.tauriInvoke('disk_map_open', { request: JSON.stringify({ path: state.map.currentPath }) })
        .catch(function (err) { byId('disk-map-status').textContent = String(err); });
    }
  });
  byId('disk-map-filter').addEventListener('input', function (event) {
    invokeMap('disk_map_query', { query: event.target.value });
  });
  byId('disk-treemap-measure').addEventListener('click', measureTreemap);
  byId('disk-health-refresh').addEventListener('click', refreshHealth);

  S.showDiskCard = showCard;
})();
