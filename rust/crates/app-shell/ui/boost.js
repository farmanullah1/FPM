// SPDX-License-Identifier: GPL-3.0-or-later
// Home PC boost card (card V10-R3-03): memory and temporary-file tiles, Smart boost toggle,
// one-click Boost with the inline temporary-file consent, and the oracle status texts.
// Boost trims process working sets; safe temp files are released only after a consent that
// allows it. The run is synchronous in this shell, so there is no cancel control.

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var loaded = false;
  var busy = false;

  function renderConsent(p) {
    byId('boost-consent').hidden = !p.consentOpen;
    byId('boost-consent-title').textContent = p.consentTitle;
    byId('boost-consent-text').textContent = p.consentText;
    byId('boost-remember-label').textContent = p.consentRememberLabel;
    byId('boost-allow').textContent = p.consentAllowLabel;
    byId('boost-skip').textContent = p.consentSkipLabel;
    byId('boost-cancel').textContent = p.consentCancelLabel;
  }

  function render(p) {
    byId('boost-heading').textContent = p.cardTitle;
    byId('boost-status').textContent = p.statusMessage;
    byId('boost-smart-message').textContent = p.smartMessage;
    byId('boost-notice').textContent = p.notice || '';
    byId('boost-smart-label').textContent = p.smartToggleLabel;
    byId('boost-smart').checked = p.smartBoostEnabled;
    byId('boost-smart').title = p.smartToggleTooltip;
    byId('boost-memory-value').textContent = p.memoryLoadText;
    byId('boost-memory-label').textContent = p.memoryUsageLabel;
    byId('boost-memory-bar').value = p.memoryLoadPercent;
    if (window.FpmHome && typeof window.FpmHome.setMemory === 'function') {
      window.FpmHome.setMemory(p.memoryLoadText);
    }
    byId('boost-temp-value').textContent = p.tempFilesText;
    byId('boost-temp-label').textContent = p.tempFilesLabel;
    var button = byId('boost-button');
    button.textContent = p.visual.label;
    button.title = p.buttonTooltip;
    button.disabled = p.busy === true;
    button.dataset.fill = p.visual.fill;
    button.dataset.phase = p.phase;
    byId('boost-result-line').textContent = p.resultLine;
    byId('boost-result-detail').textContent = p.resultDetail || '';
    byId('boost-result-detail').hidden = !p.resultDetail;
    byId('boost-choice').textContent = 'Temporary files on Boost: ' + p.consentChoiceLabel;
    renderConsent(p);
  }

  function fail(err) {
    byId('boost-status').textContent = 'Boost failed — nothing was trimmed.';
    byId('boost-notice').textContent = String(err);
  }

  function call(command, args) {
    if (busy) {
      return;
    }
    busy = true;
    S.tauriInvoke(command, args)
      .then(function (result) {
        loaded = true;
        render(JSON.parse(result));
      })
      .catch(fail)
      .then(function () {
        busy = false;
      });
  }

  function load() {
    S.tauriInvoke('boost_state')
      .then(function (result) {
        loaded = true;
        render(JSON.parse(result));
      })
      .catch(function (err) {
        byId('boost-status').textContent = 'Could not read memory: ' + err;
      });
  }

  function decide(allow) {
    var request = JSON.stringify({
      allow: allow,
      remember: byId('boost-remember').checked
    });
    call('boost_decide', { request: request });
  }

  byId('boost-button').addEventListener('click', function () {
    byId('boost-status').textContent = 'Measuring memory…';
    call('boost_press');
  });
  byId('boost-smart').addEventListener('change', function () {
    call('boost_set_smart', {
      request: JSON.stringify({ enabled: byId('boost-smart').checked })
    });
  });
  byId('boost-allow').addEventListener('click', function () { decide(true); });
  byId('boost-skip').addEventListener('click', function () { decide(false); });
  byId('boost-cancel').addEventListener('click', function () {
    call('boost_cancel_consent');
  });

  function showCard() {
    var onPage = S.state.currentKey === 'home';
    byId('boost-card').hidden = !onPage;
    if (onPage && !loaded) {
      load();
    }
  }

  S.showBoostCard = showCard;

  if (window.__TAURI__ && window.__TAURI__.event && window.__TAURI__.event.listen) {
    window.__TAURI__.event.listen('fpm-boost-state', function (event) {
      if (!event || !event.payload) { return; }
      try {
        loaded = true;
        render(JSON.parse(event.payload));
      } catch (err) {
        fail(err);
      }
    });
    window.__TAURI__.event.listen('fpm-boost-error', function (event) {
      byId('boost-notice').textContent = 'Tray Boost failed: ' + String(event && event.payload || 'Unknown error');
    });
  }
})();
