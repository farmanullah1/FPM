// SPDX-License-Identifier: GPL-3.0-or-later
// Storage cleanup card DOM builders (card V10-R2-05): steps, mode buttons, scan rows, review
// rows and report rows. Text comes from the shell payload, which uses `fpm-cleanup` helpers.

(function () {
  'use strict';

  function addLine(parent, className, text) {
    var line = document.createElement('p');
    line.className = className;
    line.textContent = text;
    parent.appendChild(line);
  }

  function addBox(parent, className, text) {
    var box = document.createElement('span');
    box.className = className;
    box.textContent = text;
    parent.appendChild(box);
  }

  function renderSteps(el, steps) {
    el.innerHTML = '';
    (steps || []).forEach(function (step) {
      var item = document.createElement('li');
      item.className = 'cleanup-step';
      item.textContent = step.label;
      el.appendChild(item);
    });
  }

  function renderModes(el, modes, onApply) {
    el.innerHTML = '';
    (modes || []).forEach(function (mode) {
      var button = document.createElement('button');
      button.type = 'button';
      button.dataset.mode = mode.id;
      button.textContent = mode.label;
      button.title = mode.hint;
      button.setAttribute('aria-pressed', 'false');
      button.addEventListener('click', function () {
        onApply(mode.id);
      });
      el.appendChild(button);
    });
  }

  function renderRow(listEl, row) {
    var item = document.createElement('li');
    item.className = 'cleanup-row';
    item.dataset.number = String(row.number);
    var head = document.createElement('div');
    head.className = 'cleanup-row-head';
    var label = document.createElement('label');
    label.className = 'cleanup-pick';
    var checkbox = document.createElement('input');
    checkbox.type = 'checkbox';
    checkbox.className = 'cleanup-check';
    checkbox.checked = Boolean(row.isSelected);
    checkbox.setAttribute('aria-label', 'Include row ' + row.number + ': ' + row.title);
    label.appendChild(checkbox);
    var title = document.createElement('strong');
    title.textContent = row.number + '. ' + row.title;
    label.appendChild(title);
    head.appendChild(label);
    var meta = document.createElement('span');
    meta.className = 'cleanup-meta';
    var tags = [row.tierText, row.confidenceText];
    if (row.isRunning) {
      tags.push('Running');
    }
    meta.textContent = row.sizeText + ' · ' + tags.join(' · ');
    head.appendChild(meta);
    item.appendChild(head);
    addLine(item, 'cleanup-detail', row.detailText);
    if (row.pathText) {
      addLine(item, 'cleanup-path', row.pathText);
    }
    addLine(item, 'cleanup-safety', row.safetyText + ' ' + row.rebuildText);
    listEl.appendChild(item);
  }

  function renderReviewList(listEl, items) {
    listEl.innerHTML = '';
    (items || []).forEach(function (item) {
      var li = document.createElement('li');
      li.className = 'cleanup-row';
      var title = document.createElement('strong');
      title.textContent = item.number + '. ' + item.title;
      li.appendChild(title);
      var meta = document.createElement('p');
      meta.className = 'cleanup-meta';
      meta.textContent = (item.category || 'Cleanup') + ' · ' + item.sizeText + ' · ' +
        item.tierText;
      li.appendChild(meta);
      var method = document.createElement('p');
      method.className = 'note cleanup-review-method';
      method.dataset.quarantine = item.methodQuarantine;
      method.dataset.delete = item.methodDelete;
      li.appendChild(method);
      addLine(li, 'cleanup-path', item.pathText);
      listEl.appendChild(li);
    });
  }

  function renderReportList(listEl, report) {
    listEl.innerHTML = '';
    (report.items || []).forEach(function (row) {
      var li = document.createElement('li');
      li.className = 'cleanup-row';
      var head = document.createElement('div');
      head.className = 'cleanup-row-head';
      var title = document.createElement('strong');
      title.textContent = row.number + '. ' + row.title;
      head.appendChild(title);
      addBox(head, 'cleanup-meta', row.outcomeText);
      li.appendChild(head);
      addLine(li, 'cleanup-detail', row.detailText || row.message);
      listEl.appendChild(li);
    });
    if ((report.driveChanges || []).length > 0) {
      var drives = document.createElement('p');
      drives.className = 'cleanup-detail';
      drives.textContent = 'Measured free space: ' + report.driveChanges.join('; ');
      listEl.appendChild(drives);
    }
    (report.quarantineEntries || []).forEach(function (entry) {
      var li = document.createElement('li');
      li.className = 'cleanup-row';
      var head = document.createElement('div');
      head.className = 'cleanup-row-head';
      var title = document.createElement('strong');
      title.textContent = 'Quarantined: ' + entry.name;
      head.appendChild(title);
      addBox(head, 'cleanup-meta', entry.sizeText);
      li.appendChild(head);
      addLine(li, 'cleanup-path', entry.originalPath);
      listEl.appendChild(li);
    });
  }

  window.FpmCleanupView = {
    addLine: addLine,
    renderSteps: renderSteps,
    renderModes: renderModes,
    renderRow: renderRow,
    renderReviewList: renderReviewList,
    renderReportList: renderReportList
  };
})();
