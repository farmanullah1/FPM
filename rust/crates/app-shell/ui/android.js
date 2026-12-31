// SPDX-License-Identifier: GPL-3.0-or-later
// Android extras tab (card V10-R4-08): ADB onboarding, devices, users, package list,
// package scan/review/apply/undo, snapshots and selection files.

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var loaded = false, busy = false, polling = false, rendering = false, visible = false;
  var requestSeq = 0, pollTimer = null, lastPayload = null, searchTimer = null;

  function on(id, event, handler) { byId(id).addEventListener(event, handler); }

  function hideConfirms() {
    ['android-apply-confirm', 'android-undo-confirm', 'android-restore-confirm']
      .forEach(function (id) { var card = byId(id); if (card) { card.hidden = true; } });
  }

  function setText(id, text) {
    var element = byId(id);
    if (element) { element.textContent = text || ''; }
  }

  function invoke(command, args) {
    return args === undefined ? S.tauriInvoke(command)
      : S.tauriInvoke(command, { request: JSON.stringify(args) });
  }

  function makeOption(value, text, selected) {
    var option = document.createElement('option');
    option.value = value; option.textContent = text; option.selected = selected === true;
    return option;
  }

  function optionsFromControls() {
    return {
      searchText: byId('android-search').value,
      selectedList: byId('android-filter-list').value,
      selectedRemoval: byId('android-filter-removal').value,
      selectedState: byId('android-filter-state').value,
      selectedOnly: byId('android-selected-only').checked,
      disableInsteadOfUninstall: byId('android-disable-instead').checked,
      expertMode: byId('android-expert').checked,
      expertConfirmation: byId('android-expert-confirm').value
    };
  }

  function renderDevices(p) {
    var device = byId('android-device');
    device.innerHTML = '';
    if (!p.devices || p.devices.length === 0) {
      device.appendChild(makeOption('', 'No device listed', true));
      device.disabled = true;
    } else {
      device.disabled = false;
      p.devices.forEach(function (item) {
        device.appendChild(makeOption(item.serial,
          item.displayName + ' · ' + item.stateText, item.selected));
      });
      if (p.selectedDevice) { device.value = p.selectedDevice; }
    }
    var profiles = byId('android-profiles');
    profiles.innerHTML = '';
    (p.userRows || []).forEach(function (user) {
      var item = document.createElement('li');
      item.className = 'cleanup-row';
      item.textContent = typeof user === 'string' ? user : (user.displayName || '');
      profiles.appendChild(item);
    });
  }

  function renderPackageList(p) {
    setText('android-list-status', p.packageListStatus);
    setText('android-list-info', p.packageListInfo);
    setText('android-list-diff', p.packageListDiff);
    setText('android-oem-note', p.chineseOemNote);
    var path = byId('android-list-path');
    if (document.activeElement !== path) { path.value = p.defaultListPath || ''; }
  }

  function renderPackages(p) {
    var rows = byId('android-packages');
    rows.innerHTML = '';
    (p.visiblePackages || []).forEach(function (row) {
      var item = document.createElement('li');
      item.className = 'cleanup-row';
      item.setAttribute('aria-label', row.automationName);
      var label = document.createElement('label');
      var box = document.createElement('input');
      box.type = 'checkbox';
      box.checked = row.selected === true;
      box.setAttribute('aria-label', row.automationName);
      box.addEventListener('change', function () {
        if (rendering) { return; }
        act('android_toggle_package', { id: row.id, selected: box.checked });
      });
      label.appendChild(box);
      var title = document.createElement('strong');
      title.textContent = row.id;
      label.appendChild(title);
      item.appendChild(label);
      var description = document.createElement('p');
      description.className = 'cleanup-meta';
      description.textContent = row.description || '';
      item.appendChild(description);
      var meta = document.createElement('p');
      meta.className = 'cleanup-meta';
      meta.textContent = row.listText + ' · ' + row.tierText + ' · ' + row.stateText +
        (row.denylisted ? ' · Protected / Unsafe' : '');
      item.appendChild(meta);
      rows.appendChild(item);
    });
    if ((p.visiblePackages || []).length === 0) {
      var empty = document.createElement('li');
      empty.className = 'cleanup-row';
      empty.textContent = p.selectedDeviceUsable === true
        ? 'No package matches the current filters or no scan is loaded.'
        : 'Authorize an Android device and acknowledge the safety notice to scan packages.';
      rows.appendChild(empty);
    }
    setText('android-selection-count', (p.selectedCount || 0) + ' package(s) selected.');
    setText('android-package-status', p.packageStatusText);
    setText('android-review-text', p.reviewText);
    setText('android-result-text', p.resultText);
  }

  function renderOptions(p) {
    byId('android-safety').checked = p.safetyAcknowledged === true;
    byId('android-disable-instead').checked = p.disableInsteadOfUninstall === true;
    byId('android-expert').checked = p.expertMode === true;
    var confirm = byId('android-expert-confirm');
    if (document.activeElement !== confirm && confirm.value !== (p.expertConfirmation || '')) {
      confirm.value = p.expertConfirmation || '';
    }
    var user = byId('android-user');
    user.innerHTML = '';
    if (!p.users || p.users.length === 0) {
      user.appendChild(makeOption('', 'No Android user', true));
      user.disabled = true;
    } else {
      user.disabled = false;
      p.users.forEach(function (item) {
        user.appendChild(makeOption(String(item.id), item.displayName, item.id === p.selectedUser));
      });
      if (p.selectedUser !== null && p.selectedUser !== undefined) {
        user.value = String(p.selectedUser);
      }
    }
    var search = byId('android-search');
    if (document.activeElement !== search && search.value !== (p.searchText || '')) {
      search.value = p.searchText || '';
    }
    byId('android-filter-list').value = p.selectedList || 'All';
    byId('android-filter-removal').value = p.selectedRemoval || 'All';
    byId('android-filter-state').value = p.selectedState || 'All';
    byId('android-selected-only').checked = p.selectedOnly === true;
  }

  function renderSnapshots(p) {
    var select = byId('android-snapshot');
    select.innerHTML = '';
    if (!p.snapshots || p.snapshots.length === 0) {
      select.appendChild(makeOption('', 'No snapshots', true));
      select.disabled = true;
    } else {
      select.disabled = false;
      p.snapshots.forEach(function (snapshot) {
        select.appendChild(makeOption(snapshot.id,
          snapshot.id + ' · ' + snapshot.userName + ' · ' + snapshot.packageCount + ' package(s)',
          snapshot.id === p.selectedSnapshot));
      });
      if (p.selectedSnapshot) { select.value = p.selectedSnapshot; }
    }
  }

  function render(p) {
    if (!p || p.featureOff === true || p.androidAvailable !== true) { return; }
    rendering = true;
    lastPayload = p;
    loaded = true;
    setText('android-download-note', p.downloadNote);
    setText('android-adb-status', p.adbStatusText);
    setText('android-adb-path', p.adbPathText);
    setText('android-device-count', p.deviceCountText);
    setText('android-onboarding', p.onboardingText);
    setText('android-version-text', p.versionText);
    setText('android-license-text', p.licenseText);
    setText('android-wireless-note', p.wirelessNote);
    setText('android-device-info', p.deviceInfoText);
    setText('android-profile-text', p.profileText);
    setText('android-health-text', p.deviceHealthText);
    var path = byId('android-path');
    if (document.activeElement !== path && path.value !== (p.adbPathOverride || '')) {
      path.value = p.adbPathOverride || '';
    }
    var selectionPath = byId('android-selection-path');
    if (document.activeElement !== selectionPath) {
      selectionPath.value = p.defaultSelectionPath || '';
    }
    renderDevices(p);
    renderPackageList(p);
    renderOptions(p);
    renderPackages(p);
    renderSnapshots(p);
    byId('android-refresh-packages').disabled = p.canRefresh !== true;
    byId('android-review').disabled = p.canReview !== true;
    byId('android-apply').disabled = p.canApply !== true;
    byId('android-undo').disabled = p.canUndo !== true;
    byId('android-clear').disabled = p.hasSelection !== true;
    byId('android-select-all').disabled = !(p.visiblePackages && p.visiblePackages.length > 0);
    byId('android-invert').disabled = !(p.visiblePackages && p.visiblePackages.length > 0);
    byId('android-recommended').disabled = !(p.packages && p.packages.length > 0);
    byId('android-create-snapshot').disabled = p.canCreateSnapshot !== true;
    byId('android-restore-snapshot').disabled = p.canRestoreSnapshot !== true;
    if (p.canApply !== true) { byId('android-apply-confirm').hidden = true; }
    if (p.canRestoreSnapshot !== true) { byId('android-restore-confirm').hidden = true; }
    if (p.canUndo !== true) { byId('android-undo-confirm').hidden = true; }
    setText('android-global-status', '');
    rendering = false;
  }

  function parseResult(result) { render(JSON.parse(result)); }

  function act(command, args, waiting) {
    if (busy) { return; }
    busy = true;
    var seq = ++requestSeq;
    if (waiting) { setText('android-global-status', waiting); }
    invoke(command, args)
      .then(function (result) {
        busy = false;
        if (seq === requestSeq) { parseResult(result); }
      })
      .catch(function (err) {
        busy = false;
        if (seq === requestSeq) {
          setText('android-global-status', 'Android action failed: ' + err);
        }
      });
  }

  function sendOptions() {
    if (rendering) { return; }
    act('android_set_options', optionsFromControls());
  }

  function currentSnapshotId() { return byId('android-snapshot').value; }

  on('android-refresh', 'click', function () {
    act('android_refresh', undefined, 'Checking ADB and devices…');
  });
  on('android-use-path', 'click', function () {
    act('android_use_path', { path: byId('android-path').value }, 'Checking the adb.exe path…');
  });
  on('android-device', 'change', function () {
    if (rendering) { return; }
    act('android_select_device', { serial: byId('android-device').value },
      'Reading device identity and profiles…');
  });
  on('android-user', 'change', function () {
    if (rendering) { return; }
    var value = Number(byId('android-user').value);
    if (!Number.isNaN(value)) { act('android_select_user', { id: value }); }
  });
  on('android-import-list', 'click', function () {
    act('android_import_list', { path: byId('android-list-path').value });
  });
  on('android-safety', 'change', function () {
    if (rendering) { return; }
    act('android_set_options', { safetyAcknowledged: byId('android-safety').checked });
  });
  on('android-refresh-packages', 'click', function () {
    act('android_refresh_packages', undefined, 'Scanning Android packages…');
  });
  on('android-search', 'input', function () {
    if (searchTimer) { window.clearTimeout(searchTimer); }
    searchTimer = window.setTimeout(sendOptions, 150);
  });
  ['android-filter-list', 'android-filter-removal', 'android-filter-state',
    'android-selected-only', 'android-disable-instead', 'android-expert'].forEach(function (id) {
    on(id, 'change', sendOptions);
  });
  on('android-expert-confirm', 'change', sendOptions);
  [['android-select-all', 'select-all'], ['android-clear', 'clear'],
    ['android-invert', 'invert'], ['android-recommended', 'recommended']].forEach(function (pair) {
    on(pair[0], 'click', function () {
      act('android_selection_action', { action: pair[1] });
    });
  });
  on('android-review', 'click', function () { act('android_review'); });
  on('android-cancel-review', 'click', function () {
    byId('android-apply-confirm').hidden = true;
    act('android_close_review');
  });
  on('android-apply', 'click', function () {
    if (lastPayload && lastPayload.canApply === true) { byId('android-apply-confirm').hidden = false; }
  });
  on('android-apply-cancel', 'click', function () {
    byId('android-apply-confirm').hidden = true;
    act('android_apply', { confirmed: false });
  });
  on('android-apply-confirm-button', 'click', function () {
    byId('android-apply-confirm').hidden = true;
    act('android_apply', { confirmed: true }, 'Applying Android package actions and verifying…');
  });
  on('android-undo', 'click', function () {
    if (lastPayload && lastPayload.canUndo === true) { byId('android-undo-confirm').hidden = false; }
  });
  on('android-undo-cancel', 'click', function () {
    byId('android-undo-confirm').hidden = true;
    act('android_undo', { confirmed: false });
  });
  on('android-undo-confirm-button', 'click', function () {
    byId('android-undo-confirm').hidden = true;
    act('android_undo', { confirmed: true }, 'Undoing the last Android package batch…');
  });
  on('android-export-text', 'click', function () {
    act('android_export_selection', { path: byId('android-selection-path').value, format: 'text' });
  });
  on('android-export-json', 'click', function () {
    act('android_export_selection', { path: byId('android-selection-path').value, format: 'json' });
  });
  on('android-import-selection', 'click', function () {
    act('android_import_selection', { path: byId('android-selection-path').value });
  });
  on('android-open-log', 'click', function () { act('android_open_log'); });
  on('android-snapshot', 'change', function () {
    if (rendering) { return; }
    act('android_set_options', { snapshotId: byId('android-snapshot').value });
  });
  on('android-create-snapshot', 'click', function () {
    act('android_create_snapshot', undefined, 'Saving package snapshot…');
  });
  on('android-restore-snapshot', 'click', function () {
    var id = currentSnapshotId();
    if (!id) { return; }
    setText('android-restore-confirm-text',
      'Restore snapshot ' + id + ' for this user? Missing packages are reported rather than assumed restored.');
    byId('android-restore-confirm').hidden = false;
  });
  on('android-restore-cancel', 'click', function () {
    var id = currentSnapshotId();
    byId('android-restore-confirm').hidden = true;
    act('android_restore_snapshot', { snapshotId: id, confirmed: false });
  });
  on('android-restore-confirm-button', 'click', function () {
    var id = currentSnapshotId();
    byId('android-restore-confirm').hidden = true;
    act('android_restore_snapshot', { snapshotId: id, confirmed: true }, 'Restoring snapshot and verifying…');
  });

  function refreshNow(showWaiting) {
    if (!visible || busy || polling) { return; }
    polling = true;
    var seq = ++requestSeq;
    if (showWaiting) { setText('android-global-status', 'Checking ADB and devices…'); }
    invoke('android_refresh')
      .then(function (result) {
        polling = false;
        if (seq === requestSeq && !busy) { parseResult(result); }
      })
      .catch(function (err) {
        polling = false;
        if (seq === requestSeq && visible && !busy) {
          setText('android-global-status', 'Android refresh failed: ' + err);
        }
      });
  }

  S.androidSetVisible = function (active) {
    if (visible === active) { return; }
    visible = active;
    hideConfirms();
    if (!visible) {
      if (pollTimer) { window.clearInterval(pollTimer); pollTimer = null; }
      return;
    }
    if (loaded && lastPayload) { render(lastPayload); }
    refreshNow(false);
    if (!pollTimer) {
      pollTimer = window.setInterval(function () { refreshNow(false); }, 2000);
    }
  };

  window.addEventListener('load', function () {
    var active = S.state && S.state.currentKey === 'debloat' &&
      byId('debloat-android-tab') && !byId('debloat-android-tab').hidden;
    if (active) { S.androidSetVisible(true); }
  });
})();
