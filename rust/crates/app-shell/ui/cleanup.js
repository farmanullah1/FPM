// SPDX-License-Identifier: GPL-3.0-or-later
// Storage page cleanup scan (card V10-R2-02): read-only scan of cleanable files. Rows show
// what was found and how safe it is to remove. Deletion is not built in the Rust app yet, so
// the page never offers a delete button.

(function () {
  'use strict';

  var S = window.FpmShell;
  var state = S.state;
  var card = document.getElementById('cleanup-card');
  var scanButton = document.getElementById('cleanup-scan');
  var statusEl = document.getElementById('cleanup-status');
  var notesEl = document.getElementById('cleanup-notes');
  var rowsEl = document.getElementById('cleanup-rows');
  var busy = false;

  function setStatus(message) {
    statusEl.textContent = message;
  }

  function addLine(parent, className, text) {
    var line = document.createElement('p');
    line.className = className;
    line.textContent = text;
    parent.appendChild(line);
  }

  function renderRow(row) {
    var item = document.createElement('li');
    item.className = 'cleanup-row';
    var head = document.createElement('div');
    head.className = 'cleanup-row-head';
    var title = document.createElement('strong');
    title.textContent = row.title;
    head.appendChild(title);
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
    rowsEl.appendChild(item);
  }

  function renderResult(result) {
    rowsEl.innerHTML = '';
    if (result.itemCount === 0) {
      setStatus('Scan complete: no cleanable files found.');
    } else {
      var noun = result.itemCount === 1 ? 'row' : 'rows';
      setStatus('Scan complete: ' + result.itemCount + ' ' + noun + ' · ' +
        result.totalText + '.');
    }
    var notes = result.notes || [];
    if (notes.length > 0) {
      notesEl.textContent = 'Notes: ' + notes.join(' ');
      notesEl.hidden = false;
    } else {
      notesEl.hidden = true;
    }
    (result.rows || []).forEach(renderRow);
  }

  function scan() {
    if (busy) {
      return;
    }
    busy = true;
    scanButton.disabled = true;
    setStatus('Scanning…');
    S.tauriInvoke('cleanup_scan')
      .then(function (payload) {
        busy = false;
        scanButton.disabled = false;
        renderResult(JSON.parse(payload));
      })
      .catch(function (err) {
        busy = false;
        scanButton.disabled = false;
        rowsEl.innerHTML = '';
        setStatus(String(err));
      });
  }

  function showCleanupCard() {
    card.hidden = state.currentKey !== 'storage';
  }

  scanButton.addEventListener('click', scan);
  S.showCleanupCard = showCleanupCard;
})();
