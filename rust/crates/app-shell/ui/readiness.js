// SPDX-License-Identifier: GPL-3.0-or-later
// Settings Help readiness report: runs the read-only Rust check and renders rows.

(function () {
  'use strict';

  var S = window.FpmShell;
  var button = document.getElementById('help-run-readiness');
  var summary = document.getElementById('help-readiness-summary');
  var list = document.getElementById('help-readiness-list');
  var status = document.getElementById('help-status');
  if (!button || !summary || !list) {
    return;
  }

  function render(result) {
    list.innerHTML = '';
    (result.checks || []).forEach(function (check) {
      var row = document.createElement('li');
      row.className = 'cleanup-row';
      var head = document.createElement('div');
      head.className = 'cleanup-row-head';
      var name = document.createElement('strong');
      name.textContent = check.name;
      var state = document.createElement('span');
      state.className = check.passed ? 'readiness-pass' : 'readiness-fail';
      state.textContent = check.passed ? 'Passed' : 'Needs attention';
      head.appendChild(name);
      head.appendChild(state);
      row.appendChild(head);
      var meta = document.createElement('p');
      meta.className = 'cleanup-meta';
      meta.textContent = check.category;
      row.appendChild(meta);
      var details = document.createElement('p');
      details.className = 'cleanup-detail';
      details.textContent = check.details;
      row.appendChild(details);
      list.appendChild(row);
    });
    list.hidden = !result.checks || result.checks.length === 0;
    summary.textContent = result.summary || '';
    if (status) {
      status.textContent = result.summary || '';
    }
  }

  button.addEventListener('click', function () {
    button.disabled = true;
    list.hidden = true;
    summary.textContent = 'Evaluating FPM subsystem readiness and storage headroom...';
    S.tauriInvoke('readiness_check')
      .then(function (json) {
        render(JSON.parse(json));
      })
      .catch(function (err) {
        summary.textContent = 'Readiness check failed: ' + String(err);
      })
      .finally(function () {
        button.disabled = false;
      });
  });
})();
