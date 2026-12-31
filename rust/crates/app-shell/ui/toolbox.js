// SPDX-License-Identifier: GPL-3.0-or-later
// Toolbox page (card V10-R3-12): catalog grid, pin/hide, shortcut preference and layout editor.
// All text, filtering and layout rules come from the Rust shell.

(function () {
  'use strict';

  var S = window.FpmShell;
  var state = S.state;
  var byId = function (id) { return document.getElementById(id); };
  var data = null;
  var filter = 'All';

  function call(command, args) {
    return S.tauriInvoke(command, args || {});
  }

  function errorText(err) {
    return err && err.message ? err.message : String(err);
  }

  function renderCategories() {
    var container = byId('toolbox-categories');
    container.innerHTML = '';
    data.categories.forEach(function (name) {
      var button = document.createElement('button');
      button.type = 'button';
      button.textContent = name;
      button.setAttribute('aria-pressed', name === filter ? 'true' : 'false');
      button.addEventListener('click', function () {
        filter = name;
        renderCategories();
        renderTools();
      });
      container.appendChild(button);
    });
  }

  function renderTools() {
    var grid = byId('toolbox-tools');
    grid.innerHTML = '';
    var shown = data.tools.filter(function (tool) {
      if (tool.hidden) {
        return false;
      }
      return filter === 'All' || tool.category === filter;
    });
    if (shown.length === 0) {
      var empty = document.createElement('p');
      empty.className = 'empty';
      empty.textContent = 'No tool matches this category.';
      grid.appendChild(empty);
    }
    shown.forEach(function (tool) {
      var item = document.createElement('article');
      item.className = 'toolbox-tool';
      item.dataset.toolId = tool.id;
      var title = document.createElement('strong');
      title.textContent = tool.title + (tool.pinned ? ' (pinned)' : '');
      var description = document.createElement('p');
      description.className = 'note';
      description.textContent = tool.description;
      var actions = document.createElement('div');
      actions.className = 'row';
      var launch = document.createElement('button');
      launch.type = 'button';
      launch.textContent = 'Open';
      launch.addEventListener('click', function () { launchTool(tool.id); });
      var pin = document.createElement('button');
      pin.type = 'button';
      pin.textContent = tool.pinned ? 'Unpin' : 'Pin';
      pin.addEventListener('click', function () { mutate('toolbox_pin', { id: tool.id }); });
      var hide = document.createElement('button');
      hide.type = 'button';
      hide.textContent = 'Hide';
      hide.addEventListener('click', function () { mutate('toolbox_hide', { id: tool.id }); });
      actions.appendChild(launch);
      actions.appendChild(pin);
      actions.appendChild(hide);
      item.appendChild(title);
      item.appendChild(description);
      if (tool.requiresProvider) {
        var provider = document.createElement('p');
        provider.className = 'note';
        provider.textContent = 'Needs a provider configured in the browser page.';
        item.appendChild(provider);
      }
      item.appendChild(actions);
      grid.appendChild(item);
    });
    byId('toolbox-hidden-count').textContent = data.hiddenIds.length === 0
      ? 'No hidden tools.'
      : data.hiddenIds.length + ' hidden tool(s).';
    byId('toolbox-restore-hidden').disabled = data.hiddenIds.length === 0;
  }

  function renderLayout() {
    byId('toolbox-layout-preview').textContent = data.preview;
    var list = byId('toolbox-layout-list');
    list.innerHTML = '';
    data.layout.forEach(function (entry, index) {
      var row = document.createElement('li');
      row.className = 'toolbox-layout-row';
      row.dataset.layoutId = entry.id;
      var label = document.createElement('span');
      label.textContent = entry.title + ' — ' + entry.kind + ' — ' + entry.status;
      var controls = document.createElement('span');
      controls.className = 'row';
      var toggle = document.createElement('input');
      toggle.type = 'checkbox';
      toggle.checked = entry.enabled;
      toggle.setAttribute('aria-label', 'Enable ' + entry.title);
      toggle.addEventListener('change', function () {
        layoutCall('toolbox_layout_toggle', { id: entry.id, enabled: toggle.checked });
      });
      var up = document.createElement('button');
      up.type = 'button';
      up.textContent = 'Up';
      up.disabled = index === 0;
      up.addEventListener('click', function () {
        layoutCall('toolbox_layout_move', { id: entry.id, offset: -1 });
      });
      var down = document.createElement('button');
      down.type = 'button';
      down.textContent = 'Down';
      down.disabled = index === data.layout.length - 1;
      down.addEventListener('click', function () {
        layoutCall('toolbox_layout_move', { id: entry.id, offset: 1 });
      });
      controls.appendChild(toggle);
      controls.appendChild(up);
      controls.appendChild(down);
      row.appendChild(label);
      row.appendChild(controls);
      list.appendChild(row);
    });
  }

  function applyState(result) {
    data = result;
    byId('toolbox-floating-toolbar').checked = data.showFloatingToolbar === true;
    byId('toolbox-toolbar-note').textContent = data.toolbarNote;
    byId('toolbox-text-selection').checked = data.textSelectionToolbarEnabled === true;
    byId('toolbox-shortcut').value = data.shortcut;
    byId('toolbox-shortcut-status').textContent = data.shortcutStatus;
    byId('toolbox-status').textContent = data.status || '';
    renderCategories();
    renderTools();
    renderLayout();
    updateHomeStrip();
  }

  function updateHomeStrip() {
    var strip = byId('home-capture-shortcut');
    if (strip && data) {
      strip.textContent = data.shortcut
        ? 'Shortcut: ' + data.shortcut
        : 'No shortcut recorded. Capture & Act still works from its tile.';
    }
  }

  function load() {
    return call('toolbox_state')
      .then(function (json) { applyState(JSON.parse(json)); })
      .catch(function (err) { byId('toolbox-status').textContent = errorText(err); });
  }

  function mutate(command, payload) {
    return call(command, { request: JSON.stringify(payload) })
      .then(function (json) { applyState(JSON.parse(json)); })
      .catch(function (err) { byId('toolbox-status').textContent = errorText(err); });
  }

  function layoutCall(command, payload) {
    var args = payload ? { request: JSON.stringify(payload) } : {};
    return call(command, args)
      .then(function (json) {
        var result = JSON.parse(json);
        data.layout = result.layout;
        data.preview = result.preview;
        byId('toolbox-layout-status').textContent = result.status || '';
        renderLayout();
        updateHomeStrip();
      })
      .catch(function (err) { byId('toolbox-layout-status').textContent = errorText(err); });
  }

  function launchTool(id) {
    call('toolbox_launch', { request: JSON.stringify({ id: id }) })
      .then(function (json) {
        var result = JSON.parse(json);
        byId('toolbox-status').textContent = result.status || '';
        if (result.navigate) {
          S.navigate(result.navigate);
          if (result.navigate === 'capture') {
            var event = { detail: { tool: result.tool || id } };
            window.dispatchEvent(new CustomEvent('fpm-capture-tool', event));
          }
        }
      })
      .catch(function (err) { byId('toolbox-status').textContent = errorText(err); });
  }

  function showToolboxCards() {
    var onToolbox = state.currentKey === 'toolbox';
    byId('toolbox-card').hidden = !onToolbox;
    byId('toolbox-layout-card').hidden = !onToolbox;
    if (onToolbox && !data) {
      load();
    }
  }

  byId('toolbox-floating-toolbar').addEventListener('change', function (event) {
    var show = event.target.checked;
    call('settings_update', { request: JSON.stringify({ changes: { showFloatingToolbar: show } }) })
      .then(function (json) {
        var result = JSON.parse(json);
        return call(show ? 'toolbar_show' : 'toolbar_hide').then(function (msg) {
          var note = msg || result.status || data.toolbarNote;
          byId('toolbox-toolbar-note').textContent = note;
          if (typeof S.showToast === 'function') {
            S.showToast(note, { kind: 'info' });
          }
        });
      })
      .catch(function (err) { byId('toolbox-status').textContent = errorText(err); });
  });

  byId('toolbox-text-selection').addEventListener('change', function (event) {
    mutate('toolbox_set_text_selection', { enabled: event.target.checked });
  });

  byId('toolbox-shortcut-record').addEventListener('click', function () {
    call('toolbox_record_shortcut', { request: JSON.stringify({ chord: byId('toolbox-shortcut').value }) })
      .then(function (json) {
        var result = JSON.parse(json);
        byId('toolbox-shortcut-status').textContent = result.status;
        if (result.accepted) {
          byId('toolbox-shortcut').value = result.shortcut;
          var strip = byId('home-capture-shortcut');
          if (strip) {
            strip.textContent = 'Shortcut: ' + result.shortcut;
          }
        }
      })
      .catch(function (err) { byId('toolbox-shortcut-status').textContent = errorText(err); });
  });

  byId('toolbox-shortcut-clear').addEventListener('click', function () {
    call('toolbox_clear_shortcut')
      .then(function (json) {
        var result = JSON.parse(json);
        byId('toolbox-shortcut').value = '';
        byId('toolbox-shortcut-status').textContent = result.status;
        var strip = byId('home-capture-shortcut');
        if (strip) {
          strip.textContent = 'No shortcut recorded. Capture & Act still works from its tile.';
        }
      })
      .catch(function (err) { byId('toolbox-shortcut-status').textContent = errorText(err); });
  });

  byId('toolbox-restore-hidden').addEventListener('click', function () {
    mutate('toolbox_restore_hidden', {});
  });

  byId('toolbox-layout-reset').addEventListener('click', function () {
    layoutCall('toolbox_layout_reset', null);
  });
  byId('toolbox-layout-export').addEventListener('click', function () {
    layoutCall('toolbox_layout_export', null);
  });
  byId('toolbox-layout-import').addEventListener('click', function () {
    layoutCall('toolbox_layout_import', null);
  });

  byId('home-capture-open').addEventListener('click', function () {
    S.navigate('capture');
  });

  S.showToolboxCards = showToolboxCards;
  S.refreshToolbox = load;
})();
