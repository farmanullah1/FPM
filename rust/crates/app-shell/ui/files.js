// SPDX-License-Identifier: GPL-3.0-or-later
// Files page (card V10-R3-04): Downloads, Large files and Duplicates tabs with filters, ordering,
// tick selection and the recycle review. Scans are read-only; the Recycle Bin move is deferred in
// the Rust build and the status says so.

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var loaded = false;
  var tab = 'downloads';
  var optionsBuilt = false;

  function tabButton(name) {
    return byId('files-tab-' + name);
  }

  function setTab(name, persist) {
    tab = name;
    ['downloads', 'large', 'duplicates'].forEach(function (key) {
      tabButton(key).setAttribute('aria-pressed', key === name ? 'true' : 'false');
      byId('files-panel-' + key).hidden = key !== name;
    });
    if (persist) {
      invoke('files_set_options', { tab: name });
    }
  }

  function fillSelect(id, options) {
    var select = byId(id);
    select.innerHTML = '';
    (options || []).forEach(function (entry) {
      var option = document.createElement('option');
      option.value = entry.value;
      option.textContent = entry.label;
      select.appendChild(option);
    });
  }

  function buildOptions(payload) {
    fillSelect('files-downloads-filter', payload.downloadFilterOptions);
    fillSelect('files-category', payload.categoryOptions);
    fillSelect('files-sort', payload.sortOptions);
    fillSelect('files-keep-rule', payload.keepRuleOptions);
    var chips = byId('files-threshold-chips');
    chips.innerHTML = '';
    (payload.thresholdChips || []).forEach(function (chip) {
      var button = document.createElement('button');
      button.type = 'button';
      button.textContent = '> ' + chip.megabytes + ' MB';
      button.setAttribute('data-mb', String(chip.megabytes));
      button.setAttribute('aria-label', 'Scan ' + button.textContent);
      button.addEventListener('click', function () {
        invoke('files_scan_large', {
          thresholdMb: chip.megabytes,
          scanPath: byId('files-scan-path').value
        });
      });
      chips.appendChild(button);
    });
    optionsBuilt = true;
  }

  function fileRow(item, list, index) {
    var li = document.createElement('li');
    li.className = 'cleanup-row';
    li.setAttribute('aria-label', item.automationName);
    var head = document.createElement('div');
    head.className = 'cleanup-row-head';
    var check = document.createElement('input');
    check.type = 'checkbox';
    check.checked = Boolean(item.selected);
    check.setAttribute('aria-label', item.automationName);
    check.addEventListener('change', function () {
      invoke('files_toggle_file', { tab: list, path: item.path });
    });
    head.appendChild(check);
    var name = document.createElement('strong');
    name.textContent = item.name;
    head.appendChild(name);
    var size = document.createElement('span');
    size.className = 'cleanup-meta';
    size.textContent = item.sizeText;
    head.appendChild(size);
    var category = document.createElement('span');
    category.className = 'cleanup-meta';
    category.textContent = item.categoryText;
    head.appendChild(category);
    li.appendChild(head);
    var detail = document.createElement('p');
    detail.className = 'cleanup-meta';
    detail.textContent = item.detailText;
    li.appendChild(detail);
    var open = document.createElement('button');
    open.type = 'button';
    open.textContent = 'Open file location';
    open.setAttribute('aria-label', 'Open file location for ' + item.name);
    open.addEventListener('click', function () {
      S.tauriInvoke('files_open_location', { request: JSON.stringify({ path: item.path }) })
        .catch(function (err) { byId('files-status').textContent = String(err); });
    });
    li.appendChild(open);
    return li;
  }

  function groupRow(group, index) {
    var li = document.createElement('li');
    li.className = 'cleanup-row';
    li.setAttribute('aria-label', group.automationName);
    var head = document.createElement('div');
    head.className = 'cleanup-row-head';
    var check = document.createElement('input');
    check.type = 'checkbox';
    check.checked = Boolean(group.selected);
    check.setAttribute('aria-label', group.automationName);
    check.addEventListener('change', function () {
      invoke('files_toggle_group', { index: index });
    });
    head.appendChild(check);
    var name = document.createElement('strong');
    name.textContent = group.displayName;
    head.appendChild(name);
    var meta = document.createElement('span');
    meta.className = 'cleanup-meta';
    meta.textContent = group.groupTotalText + ' · wasted ' + group.wasteText;
    head.appendChild(meta);
    li.appendChild(head);
    [group.keepText].forEach(function (line) {
      var detail = document.createElement('p');
      detail.className = 'cleanup-meta';
      detail.textContent = line;
      li.appendChild(detail);
    });
    (group.extraPaths || []).forEach(function (path) {
      var line = document.createElement('p');
      line.className = 'cleanup-meta';
      line.textContent = path;
      li.appendChild(line);
    });
    return li;
  }

  function render(payload) {
    if (!optionsBuilt) {
      buildOptions(payload);
    }
    setTab(payload.tab, false);
    var path = byId('files-scan-path');
    if (document.activeElement !== path) {
      path.value = payload.scanPath;
    }
    byId('files-category').value = payload.category;
    byId('files-sort').value = payload.sort;
    byId('files-downloads-filter').value = payload.downloadsFilter;
    byId('files-keep-rule').value = payload.keepRule;
    var folder = byId('files-preferred-folder');
    if (document.activeElement !== folder) {
      folder.value = payload.preferredFolder;
    }
    Array.prototype.forEach.call(
      byId('files-threshold-chips').querySelectorAll('button'),
      function (button) {
        var active = parseInt(button.getAttribute('data-mb'), 10) * 1024 * 1024 === payload.thresholdBytes;
        button.setAttribute('aria-pressed', active ? 'true' : 'false');
      }
    );
    byId('files-status').textContent = payload.statusMessage;
    byId('files-downloads-summary').textContent = payload.downloadsSummary;
    byId('files-large-summary').textContent = payload.largeSummary;
    byId('files-duplicates-summary').textContent = payload.duplicatesSummary;
    byId('files-selection').textContent = payload.selectionSummary;
    byId('files-clear').disabled = !payload.hasSelection;
    byId('files-review-button').disabled = !payload.hasSelection;
    byId('files-review-button').textContent = payload.recycleButtonText;

    var downloads = byId('files-downloads-list');
    downloads.innerHTML = '';
    (payload.visibleDownloads || []).forEach(function (item) {
      downloads.appendChild(fileRow(item, 'downloads'));
    });
    var large = byId('files-large-list');
    large.innerHTML = '';
    (payload.visibleLargeFiles || []).forEach(function (item) {
      large.appendChild(fileRow(item, 'large'));
    });
    var groups = byId('files-duplicates-list');
    groups.innerHTML = '';
    (payload.groups || []).forEach(function (group, index) {
      groups.appendChild(groupRow(group, index));
    });

    var review = byId('files-review');
    review.hidden = !payload.reviewOpen;
    byId('files-review-headline').textContent = payload.reviewHeadline;
    var lines = byId('files-review-lines');
    lines.innerHTML = '';
    (payload.reviewPreviewLines || []).forEach(function (line) {
      var li = document.createElement('li');
      li.className = 'cleanup-row';
      li.textContent = line;
      lines.appendChild(li);
    });
  }

  function invoke(command, request) {
    var call = request === undefined
      ? S.tauriInvoke(command)
      : S.tauriInvoke(command, { request: JSON.stringify(request) });
    call.then(function (result) { render(JSON.parse(result)); })
      .catch(function (err) { byId('files-status').textContent = String(err); });
  }

  ['downloads', 'large', 'duplicates'].forEach(function (key) {
    tabButton(key).addEventListener('click', function () { setTab(key, true); });
  });
  byId('files-scan').addEventListener('click', function () {
    invoke('files_scan', { tab: tab, scanPath: byId('files-scan-path').value });
  });
  byId('files-scan-path').addEventListener('change', function (event) {
    invoke('files_set_options', { scanPath: event.target.value });
  });
  byId('files-downloads-filter').addEventListener('change', function (event) {
    invoke('files_set_options', { downloadsFilter: event.target.value });
  });
  byId('files-category').addEventListener('change', function (event) {
    invoke('files_set_options', { category: event.target.value });
  });
  byId('files-sort').addEventListener('change', function (event) {
    invoke('files_set_options', { sort: event.target.value });
  });
  byId('files-keep-rule').addEventListener('change', function (event) {
    invoke('files_set_options', { keepRule: event.target.value });
  });
  byId('files-preferred-folder').addEventListener('change', function (event) {
    invoke('files_set_options', { preferredFolder: event.target.value });
  });
  byId('files-clear').addEventListener('click', function () { invoke('files_clear_selection'); });
  byId('files-review-button').addEventListener('click', function () { invoke('files_review'); });
  byId('files-review-cancel').addEventListener('click', function () {
    invoke('files_cancel_review');
  });
  byId('files-review-confirm').addEventListener('click', function () {
    invoke('files_recycle');
  });

  function showCard() {
    var onPage = S.state.currentKey === 'files';
    byId('files-card').hidden = !onPage;
    if (onPage && !loaded) {
      loaded = true;
      S.tauriInvoke('files_state')
        .then(function (result) { render(JSON.parse(result)); })
        .catch(function (err) { byId('files-status').textContent = String(err); });
    }
  }

  S.showFilesCard = showCard;
})();
