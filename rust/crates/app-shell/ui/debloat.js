// SPDX-License-Identifier: GPL-3.0-or-later
// Windows Debloat page (card V10-R4-06): feature gate, tabs, targets, presets, tweaks,
// review, report, history and honest Android unavailable note. No apply/detect/undo runs
// until the user activates the matching button.

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var loaded = false;
  var busy = false;
  var rendering = false;
  var lastPayload = null;
  var currentTab = 'windows';
  var selectedCategory = 'All tweaks';
  var searchTimer = null;

  function setText(id, text) {
    byId(id).textContent = text || '';
  }

  function invoke(command, args) {
    return args ? S.tauriInvoke(command, { request: JSON.stringify(args) })
      : S.tauriInvoke(command);
  }

  function makeOption(value, text, selected) {
    var option = document.createElement('option');
    option.value = value;
    option.textContent = text;
    option.selected = selected === true;
    return option;
  }

  function makeRow(lines, ariaLabel) {
    var item = document.createElement('li');
    item.className = 'cleanup-row';
    if (ariaLabel) { item.setAttribute('aria-label', ariaLabel); }
    lines.forEach(function (line, index) {
      var element = document.createElement(index === 0 ? 'strong' : 'p');
      if (index > 0) { element.className = 'cleanup-meta'; }
      element.textContent = line;
      item.appendChild(element);
    });
    return item;
  }

  function renderCategories(p) {
    var list = byId('debloat-categories');
    list.innerHTML = '';
    (p.categories || []).forEach(function (category) {
      var item = document.createElement('li');
      item.className = 'cleanup-row';
      var button = document.createElement('button');
      button.type = 'button';
      button.textContent = category.name + ' (' + category.count + ')';
      button.setAttribute('aria-label', 'Category ' + category.name);
      button.setAttribute('aria-pressed', category.selected === true ? 'true' : 'false');
      button.addEventListener('click', function () {
        setFilter(category.name, byId('debloat-search').value);
      });
      item.appendChild(button);
      list.appendChild(item);
    });
  }

  function renderTweaks(p) {
    var list = byId('debloat-tweaks');
    list.innerHTML = '';
    (p.tweaks || []).forEach(function (row) {
      var item = document.createElement('li');
      item.className = 'cleanup-row';
      item.setAttribute('aria-label', row.automationName || row.title);
      var label = document.createElement('label');
      var box = document.createElement('input');
      box.type = 'checkbox';
      box.checked = row.selected === true;
      box.disabled = row.selectable !== true;
      box.setAttribute('aria-label', row.automationName || row.title);
      box.addEventListener('change', function () {
        if (rendering) { return; }
        act('debloat_toggle_tweak', { tweakId: row.tweakId, selected: box.checked });
      });
      label.appendChild(box);
      var title = document.createElement('strong');
      title.textContent = row.title;
      label.appendChild(title);
      item.appendChild(label);
      var meta = document.createElement('p');
      meta.className = 'cleanup-meta';
      meta.textContent = row.stateText || '';
      item.appendChild(meta);
      if (row.applied === true) {
        var chip = document.createElement('p');
        chip.className = 'cleanup-meta';
        chip.textContent = 'Applied';
        chip.setAttribute('aria-label', 'Applied');
        item.appendChild(chip);
      }
      list.appendChild(item);
    });
  }

  function renderList(id, lines) {
    var list = byId(id);
    list.innerHTML = '';
    (lines || []).forEach(function (line) {
      list.appendChild(makeRow([typeof line === 'string' ? line : (line.title || '')], ''));
    });
  }

  function renderPlanRows(rows) {
    var list = byId('debloat-plan-rows');
    list.innerHTML = '';
    (rows || []).forEach(function (row) {
      var item = document.createElement('li');
      item.className = 'cleanup-row';
      var title = document.createElement('strong');
      title.textContent = row.title;
      item.appendChild(title);
      var meta = document.createElement('p');
      meta.className = 'cleanup-meta';
      meta.textContent = (row.riskText || '') + ' · ' + (row.statusText || '');
      item.appendChild(meta);
      list.appendChild(item);
    });
  }

  function renderWindows(p) {
    var target = byId('debloat-target');
    target.innerHTML = '';
    (p.targets || []).forEach(function (option) {
      target.appendChild(makeOption(option.token, option.displayName, option.selected));
    });
    if (p.selectedTarget) { target.value = p.selectedTarget; }
    setText('debloat-target-warning', p.targetWarning);
    var path = byId('debloat-preset-path');
    if (document.activeElement !== path && path.value !== (p.presetFilePath || '')) {
      path.value = p.presetFilePath || '';
    }
    setText('debloat-preset-file-text', p.presetFileText);
    setText('debloat-drift-text', p.driftText);

    var preset = byId('debloat-preset');
    preset.innerHTML = '';
    (p.presets || []).forEach(function (item) {
      preset.appendChild(makeOption(item.id, item.name, item.id === p.selectedPreset));
    });
    if (p.selectedPreset) { preset.value = p.selectedPreset; }
    setText('debloat-preset-description', p.presetDescription);
    byId('debloat-restore-point').checked = p.createRestorePoint === true;

    selectedCategory = p.selectedCategory || 'All tweaks';
    renderCategories(p);
    var search = byId('debloat-search');
    if (document.activeElement !== search && search.value !== (p.searchText || '')) {
      search.value = p.searchText || '';
    }
    renderTweaks(p);
    setText('debloat-plan-summary', p.planSummary);

    byId('debloat-clear').disabled = p.hasSelection !== true;
    byId('debloat-review').disabled = p.hasSelection !== true;
    byId('debloat-detect').disabled = p.hasSelection !== true;

    byId('debloat-review-card').hidden = p.reviewOpen !== true;
    renderPlanRows(p.planRows);
    renderList('debloat-review-items', p.reviewItems);

    byId('debloat-report-card').hidden = p.reportVisible !== true;
    setText('debloat-report-headline', p.reportHeadline);
    setText('debloat-report-detail', p.reportDetail);
    byId('debloat-report-rolled-back').hidden = p.reportRolledBack !== true;
    byId('debloat-undo-run').disabled = p.canUndo !== true;

    byId('debloat-error-card').hidden = p.hasError !== true;
    setText('debloat-error-text', p.errorText);

    setText('debloat-history-text', p.historyText);
    renderList('debloat-history', p.historyRows);
    byId('debloat-undo').disabled = p.historyCanUndo !== true;
  }

  function showTab(tab) {
    currentTab = tab;
    var panes = {
      windows: byId('debloat-windows'),
      apps: byId('debloat-apps-tab'),
      android: byId('debloat-android-tab')
    };
    var buttons = {
      windows: byId('debloat-tab-windows'),
      apps: byId('debloat-tab-apps'),
      android: byId('debloat-tab-android')
    };
    Object.keys(panes).forEach(function (key) {
      var active = key === currentTab;
      panes[key].hidden = !active;
      buttons[key].setAttribute('aria-pressed', active ? 'true' : 'false');
    });
    if (typeof S.androidSetVisible === 'function') {
      S.androidSetVisible(currentTab === 'android');
    }
  }

  function render(p) {
    rendering = true;
    lastPayload = p;
    loaded = true;
    var subtitle = p.osText || '';
    if (p.catalogStatus) { subtitle += ' · ' + p.catalogStatus; }
    setText('debloat-subtitle', subtitle);
    setText('debloat-status', p.statusMessage || '');

    var windows = p.windowsAvailable === true;
    var android = p.androidAvailable === true;
    byId('debloat-tab-windows').hidden = !windows;
    byId('debloat-tab-apps').hidden = !windows;
    byId('debloat-tab-android').hidden = !android;

    if (p.featureOff === true) {
      byId('debloat-off').hidden = false;
      setText('debloat-off-detail', p.offDetail || p.disabledMessage || '');
      byId('debloat-windows').hidden = true;
      byId('debloat-apps-tab').hidden = true;
      byId('debloat-android-tab').hidden = true;
      if (typeof S.androidSetVisible === 'function') { S.androidSetVisible(false); }
      rendering = false;
      return;
    }
    byId('debloat-off').hidden = true;
    if (currentTab === 'windows' && !windows) { currentTab = android ? 'android' : 'windows'; }
    if (currentTab === 'apps' && !windows) { currentTab = 'windows'; }
    if (currentTab === 'android' && !android) { currentTab = 'windows'; }
    showTab(currentTab);
    if (windows) { renderWindows(p); }
    if (typeof S.debloatAppsRender === 'function') { S.debloatAppsRender(p); }
    rendering = false;
  }

  function parseResult(result) {
    render(JSON.parse(result));
  }

  function loadState() {
    invoke('debloat_state')
      .then(parseResult)
      .catch(function (err) {
        setText('debloat-status', 'Debloat page could not be loaded: ' + err);
      });
  }

  function act(command, args, waitingText) {
    if (busy) { return; }
    busy = true;
    if (waitingText) { setText('debloat-status', waitingText); }
    invoke(command, args)
      .then(function (result) {
        busy = false;
        parseResult(result);
      })
      .catch(function (err) {
        busy = false;
        setText('debloat-status', String(err));
      });
  }

  function setFilter(category, search) {
    if (busy) { return; }
    selectedCategory = category || 'All tweaks';
    invoke('debloat_set_filter', { category: selectedCategory, search: search || '' })
      .then(parseResult)
      .catch(function (err) {
        setText('debloat-status', 'Debloat filter failed: ' + err);
      });
  }

  function showCard() {
    var onPage = S.state.currentKey === 'debloat';
    byId('debloat-card').hidden = !onPage;
    if (!onPage) {
      if (typeof S.androidSetVisible === 'function') { S.androidSetVisible(false); }
      return;
    }
    if (!loaded) {
      loadState();
    } else if (lastPayload) {
      render(lastPayload);
    }
  }

  byId('debloat-tab-windows').addEventListener('click', function () { showTab('windows'); });
  byId('debloat-tab-apps').addEventListener('click', function () { showTab('apps'); });
  byId('debloat-tab-android').addEventListener('click', function () { showTab('android'); });
  byId('debloat-refresh-targets').addEventListener('click', function () {
    act('debloat_refresh_targets');
  });
  byId('debloat-target').addEventListener('change', function () {
    act('debloat_set_target', { token: byId('debloat-target').value });
  });
  byId('debloat-export-preset').addEventListener('click', function () {
    act('debloat_export_preset', { path: byId('debloat-preset-path').value });
  });
  byId('debloat-import-preset').addEventListener('click', function () {
    act('debloat_import_preset', { path: byId('debloat-preset-path').value });
  });
  byId('debloat-drift').addEventListener('click', function () {
    act('debloat_check_drift', null, 'Checking journaled tweaks report-only…');
  });
  byId('debloat-preset').addEventListener('change', function () {
    act('debloat_set_preset', { presetId: byId('debloat-preset').value });
  });
  byId('debloat-restore-point').addEventListener('change', function () {
    if (rendering) { return; }
    act('debloat_set_restore_point', { enabled: byId('debloat-restore-point').checked });
  });
  byId('debloat-search').addEventListener('input', function () {
    if (searchTimer) { window.clearTimeout(searchTimer); }
    var value = byId('debloat-search').value;
    searchTimer = window.setTimeout(function () {
      setFilter(selectedCategory, value);
    }, 150);
  });
  byId('debloat-select-all').addEventListener('click', function () { act('debloat_select_all'); });
  byId('debloat-clear').addEventListener('click', function () { act('debloat_clear_selection'); });
  byId('debloat-review').addEventListener('click', function () { act('debloat_review'); });
  byId('debloat-detect').addEventListener('click', function () {
    act('debloat_detect', null, 'Detecting selected tweaks…');
  });
  byId('debloat-apply').addEventListener('click', function () {
    act('debloat_apply', { createRestorePoint: byId('debloat-restore-point').checked },
      'Applying selected tweaks. Approve the Windows administrator prompt if shown…');
  });
  byId('debloat-cancel-review').addEventListener('click', function () {
    act('debloat_close_review');
  });
  byId('debloat-undo-run').addEventListener('click', function () {
    act('debloat_undo', null, 'Undoing the last debloat run…');
  });
  byId('debloat-undo').addEventListener('click', function () {
    act('debloat_undo', null, 'Undoing the last debloat run…');
  });

  S.debloatApi = { invoke: invoke, render: render, setStatus: function (text) {
    setText('debloat-status', text);
  } };
  S.showDebloatCard = showCard;
})();
