// SPDX-License-Identifier: GPL-3.0-or-later
// First-run onboarding (port of .NET OnboardingWindow): draft theme, toolbar and schedule
// choices, Skip or Show me around. Nothing is applied until Show me around.

(function () {
  'use strict';

  var S = window.FpmShell;
  var overlay = null;
  var themeSelect = null;
  var toolbarBox = null;
  var cadenceSelect = null;
  var skipBtn = null;
  var finishBtn = null;
  var needed = false;
  var open = false;
  var busy = false;
  var texts = {};

  function make(tag, className, id, text) {
    var node = document.createElement(tag);
    if (className) { node.className = className; }
    if (id) { node.id = id; }
    if (text !== undefined) { node.textContent = text; }
    return node;
  }

  function section(title, caption) {
    var box = make('div', 'onboarding-section');
    box.appendChild(make('h3', '', '', title));
    if (caption) {
      box.appendChild(make('p', 'onboarding-caption', '', caption));
    }
    return box;
  }

  function addOptions(select, options) {
    (options || []).forEach(function (option) {
      var node = document.createElement('option');
      node.value = String(option.value);
      node.textContent = option.name;
      select.appendChild(node);
    });
  }

  function ensureOverlay() {
    if (overlay) {
      return;
    }
    overlay = make('div', 'overlay onboarding-overlay');
    overlay.id = 'onboarding-overlay';
    overlay.hidden = true;
    overlay.setAttribute('role', 'dialog');
    overlay.setAttribute('aria-modal', 'true');
    overlay.setAttribute('aria-labelledby', 'onboarding-title');

    var panel = make('section', 'panel onboarding-panel');
    var head = make('div', 'onboarding-head');
    var logo = document.createElement('img');
    logo.className = 'onboarding-logo';
    logo.src = 'icons/light/brand.logo.svg';
    logo.alt = '';
    logo.setAttribute('aria-hidden', 'true');
    head.appendChild(logo);
    var heading = make('div');
    heading.appendChild(make('h2', '', 'onboarding-title', 'Welcome to FPM'));
    heading.appendChild(make('p', 'subtitle', '', 'A few quick choices before you start.'));
    head.appendChild(heading);
    panel.appendChild(head);

    var themeBox = section('Theme', 'Choose how FPM looks. You can change this later in Settings.');
    themeSelect = make('select', '', 'onboarding-theme');
    themeSelect.setAttribute('aria-label', 'Onboarding theme');
    themeBox.appendChild(themeSelect);
    panel.appendChild(themeBox);

    var coexist = section('Works beside Microsoft PC Manager');
    coexist.appendChild(make('p', 'onboarding-caption', 'onboarding-coexistence', ''));
    panel.appendChild(coexist);

    var toolbarBoxSection = section('Desktop toolbar');
    var row = make('label', 'onboarding-check', '');
    toolbarBox = document.createElement('input');
    toolbarBox.type = 'checkbox';
    toolbarBox.id = 'onboarding-toolbar';
    row.appendChild(toolbarBox);
    row.appendChild(make('span', '', '', 'Show the floating toolbar'));
    toolbarBoxSection.appendChild(row);
    toolbarBoxSection.appendChild(make('p', 'onboarding-caption', '',
      'The toolbar stays on top of your windows with live memory, Boost and Open buttons.'));
    panel.appendChild(toolbarBoxSection);

    var scheduleBox = section('Cleanup schedule preview');
    scheduleBox.appendChild(make('p', 'onboarding-caption', 'onboarding-schedule-text', ''));
    cadenceSelect = make('select', '', 'onboarding-cadence');
    cadenceSelect.setAttribute('aria-label', 'Cleanup schedule cadence');
    scheduleBox.appendChild(cadenceSelect);
    scheduleBox.appendChild(make('p', 'onboarding-caption', '',
      'Preview only: no Windows task is created and no scan is approved automatically.'));
    panel.appendChild(scheduleBox);

    var privacyBox = section('Privacy and data');
    privacyBox.appendChild(make('p', 'onboarding-caption', 'onboarding-privacy', ''));
    panel.appendChild(privacyBox);

    var actions = make('div', 'onboarding-actions');
    skipBtn = make('button', '', 'onboarding-skip', 'Skip');
    skipBtn.type = 'button';
    finishBtn = make('button', 'onboarding-primary', 'onboarding-finish', 'Show me around');
    finishBtn.type = 'button';
    actions.appendChild(skipBtn);
    actions.appendChild(finishBtn);
    panel.appendChild(actions);

    overlay.appendChild(panel);
    document.body.appendChild(overlay);

    skipBtn.addEventListener('click', function () { complete(false); });
    finishBtn.addEventListener('click', function () { complete(true); });
  }

  function setBusy(active) {
    busy = active;
    skipBtn.disabled = active;
    finishBtn.disabled = active;
    themeSelect.disabled = active;
    toolbarBox.disabled = active;
    cadenceSelect.disabled = active;
  }

  function render(data) {
    themeSelect.innerHTML = '';
    addOptions(themeSelect, data.themeOptions);
    themeSelect.value = String(data.selectedTheme);
    toolbarBox.checked = data.showFloatingToolbar === true;
    cadenceSelect.innerHTML = '';
    addOptions(cadenceSelect, data.scheduleCadences);
    cadenceSelect.value = String(data.selectedCadence);
    texts.coexistence = data.coexistenceText || '';
    texts.privacy = data.privacyText || '';
    texts.schedule = data.scheduleText || '';
    document.getElementById('onboarding-coexistence').textContent = texts.coexistence;
    document.getElementById('onboarding-privacy').textContent = texts.privacy;
    document.getElementById('onboarding-schedule-text').textContent = texts.schedule;
  }

  function complete(applyChoices) {
    if (busy) {
      return;
    }
    setBusy(true);
    var request = applyChoices
      ? {
        finish: true,
        theme: Number(themeSelect.value),
        showFloatingToolbar: toolbarBox.checked,
        scheduleCadence: Number(cadenceSelect.value)
      }
      : { finish: false };
    S.tauriInvoke('onboarding_finish', { request: JSON.stringify(request) })
      .then(function (json) {
        var data = JSON.parse(json);
        setBusy(false);
        needed = false;
        open = false;
        overlay.hidden = true;
        S.applyShellData(data);
        if (!applyChoices) {
          return;
        }
        S.tauriInvoke(toolbarBox.checked ? 'toolbar_show' : 'toolbar_hide')
          .catch(function () { /* toolbar window can open on next launch */ });
        if (data.chooserNeeded) {
          S.onChooserDone = function () {
            if (typeof S.startTour === 'function') { S.startTour(); }
          };
        } else if (typeof S.startTour === 'function') {
          S.startTour();
        }
      })
      .catch(function (err) {
        setBusy(false);
        if (typeof S.showToast === 'function') {
          S.showToast('Onboarding could not be saved: ' + err, { kind: 'info' });
        }
      });
  }

  document.addEventListener('keydown', function (event) {
    if (open && event.key === 'Escape') {
      event.preventDefault();
      event.stopImmediatePropagation();
      complete(false);
    }
  }, true);

  function prepare(data) {
    needed = data && data.onboardingNeeded === true;
    return needed;
  }

  function show() {
    if (open || !needed) {
      return;
    }
    S.tauriInvoke('onboarding_state')
      .then(function (json) {
        var data = JSON.parse(json);
        if (!data || data.needed !== true) {
          needed = false;
          if (typeof S.renderFeatures === 'function') { S.renderFeatures(); }
          return;
        }
        ensureOverlay();
        render(data);
        open = true;
        overlay.hidden = false;
        finishBtn.focus();
      })
      .catch(function (err) {
        needed = false;
        if (typeof S.renderFeatures === 'function') { S.renderFeatures(); }
        if (typeof S.showToast === 'function') {
          S.showToast('Onboarding could not load: ' + err, { kind: 'info' });
        }
      });
  }

  S.prepareOnboarding = prepare;
  S.showOnboarding = show;
  S.onboardingOpen = function () { return needed || open; };
})();
