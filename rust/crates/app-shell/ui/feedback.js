// SPDX-License-Identifier: GPL-3.0-or-later
// Feedback page (card V10-R3-11): local form, redacted diagnostic preview and bundle/issue
// buttons. All text and checks come from the Rust shell; nothing is uploaded.

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var problem = byId('feedback-problem');
  var summary = byId('feedback-summary');
  var description = byId('feedback-description');
  var diagnostics = byId('feedback-diagnostics');
  var screenshot = byId('feedback-screenshot');
  var saveButton = byId('feedback-save');
  var issueButton = byId('feedback-issue');
  var statusEl = byId('feedback-status');
  var bundleEl = byId('feedback-bundle');

  function call(command, args) {
    return S.tauriInvoke(command, args || {});
  }

  function refreshButtons() {
    var ready = problem.value.length > 0 && summary.value.trim().length > 0 &&
      description.value.trim().length > 0;
    saveButton.disabled = !ready;
    issueButton.disabled = !ready;
  }

  function request() {
    return JSON.stringify({
      problemType: problem.value,
      summary: summary.value,
      description: description.value,
      includeDiagnostics: diagnostics.checked,
      screenshotPath: screenshot.value.trim().length > 0 ? screenshot.value.trim() : null
    });
  }

  function applyResult(result) {
    if (result.status) {
      statusEl.textContent = result.status;
    }
    if (result.bundleText) {
      bundleEl.textContent = result.bundleText;
    }
    if (result.screenshotText) {
      byId('feedback-screenshot-text').textContent = result.screenshotText;
    }
    refreshButtons();
  }

  function load() {
    call('feedback_state').then(function (json) {
      var data = JSON.parse(json);
      problem.innerHTML = '';
      data.problemTypes.forEach(function (name) {
        var option = document.createElement('option');
        option.value = name;
        option.textContent = name;
        problem.appendChild(option);
      });
      byId('feedback-report-hint').textContent = data.reportIssueHint;
      byId('feedback-screenshot-hint').textContent = data.screenshotHint;
      byId('feedback-preview').textContent = data.diagnosticPreview;
      byId('feedback-screenshot-text').textContent = data.screenshotText;
      bundleEl.textContent = data.bundleText;
      refreshButtons();
    }).catch(function (err) { statusEl.textContent = String(err); });
  }

  problem.addEventListener('change', refreshButtons);
  summary.addEventListener('input', refreshButtons);
  description.addEventListener('input', refreshButtons);

  saveButton.addEventListener('click', function () {
    call('feedback_save', { request: request() })
      .then(function (json) { applyResult(JSON.parse(json)); })
      .catch(function (err) { statusEl.textContent = String(err); refreshButtons(); });
  });
  issueButton.addEventListener('click', function () {
    call('feedback_open_issue', { request: request() })
      .then(function (json) { applyResult(JSON.parse(json)); })
      .catch(function (err) { statusEl.textContent = String(err); refreshButtons(); });
  });

  load();
})();
