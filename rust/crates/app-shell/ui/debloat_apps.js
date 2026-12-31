// SPDX-License-Identifier: GPL-3.0-or-later
// Windows Debloat Apps tab (card V10-R4-06): catalog rows are selection-only for preset files;
// removal stays refused and nothing is queued.

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var lastPayload = null;
  var busy = false;
  var rendering = false;

  function invoke(command, args) {
    return args ? S.tauriInvoke(command, { request: JSON.stringify(args) })
      : S.tauriInvoke(command);
  }

  function matchesFilter(app, filter) {
    if (!filter || filter === 'All') { return true; }
    return String(app.recommendation || '').toLowerCase() === filter.toLowerCase();
  }

  function matchesSearch(app, text) {
    var needle = String(text || '').trim().toLowerCase();
    if (!needle) { return true; }
    var haystack = [app.title, app.id, app.packagesText, app.recommendation]
      .join(' ').toLowerCase();
    return haystack.indexOf(needle) >= 0;
  }

  function renderApps() {
    if (!lastPayload) { return; }
    var p = lastPayload;
    rendering = true;
    byId('debloat-apps-summary').textContent = p.appsSummary || '';
    var search = byId('debloat-app-search').value;
    var filter = byId('debloat-app-filter').value;
    var list = byId('debloat-apps');
    list.innerHTML = '';
    var shown = 0;
    (p.apps || []).forEach(function (app) {
      if (!matchesFilter(app, filter) || !matchesSearch(app, search)) { return; }
      shown += 1;
      var item = document.createElement('li');
      item.className = 'cleanup-row';
      item.setAttribute('aria-label', app.title);
      var label = document.createElement('label');
      var box = document.createElement('input');
      box.type = 'checkbox';
      box.checked = app.selected === true;
      box.setAttribute('aria-label', app.title);
      box.addEventListener('change', function () {
        if (rendering) { return; }
        toggleApp(app.id, box.checked);
      });
      label.appendChild(box);
      var title = document.createElement('strong');
      title.textContent = app.title;
      label.appendChild(title);
      item.appendChild(label);
      var packages = document.createElement('p');
      packages.className = 'cleanup-meta';
      packages.textContent = app.packagesText || '';
      item.appendChild(packages);
      var meta = document.createElement('p');
      meta.className = 'cleanup-meta';
      meta.textContent = (app.recommendation || '') + ' · ' + (app.removalText || '');
      item.appendChild(meta);
      list.appendChild(item);
    });
    if (shown === 0) {
      var empty = document.createElement('li');
      empty.className = 'cleanup-row';
      empty.textContent = 'No catalog app matches this filter.';
      list.appendChild(empty);
    }
    rendering = false;
  }

  function toggleApp(appId, selected) {
    if (busy) { return; }
    busy = true;
    invoke('debloat_toggle_app', { appId: appId, selected: selected })
      .then(function (result) {
        busy = false;
        if (typeof S.debloatApi === 'object' && S.debloatApi.render) {
          S.debloatApi.render(JSON.parse(result));
        }
      })
      .catch(function (err) {
        busy = false;
        if (S.debloatApi && S.debloatApi.setStatus) {
          S.debloatApi.setStatus('App selection failed: ' + err);
        }
      });
  }

  function render(p) {
    lastPayload = p;
    renderApps();
  }

  byId('debloat-app-search').addEventListener('input', renderApps);
  byId('debloat-app-filter').addEventListener('change', renderApps);

  S.debloatAppsRender = render;
})();
