// SPDX-License-Identifier: GPL-3.0-or-later
// Feature choices (card V10-R1-08): first-run chooser, Settings -> Features checkboxes and the
// dependency confirmation dialog. All rules come from the registry that Rust sends in state.

(function () {
  'use strict';

  var S = window.FpmShell;
  var state = S.state;

  var card = document.getElementById('features-card');
  var countEl = document.getElementById('features-count');
  var settingsGroups = document.getElementById('features-groups');
  var settingsStatus = document.getElementById('features-status');
  var chooserOverlay = document.getElementById('chooser-overlay');
  var chooserGroups = document.getElementById('chooser-groups');
  var chooserSave = document.getElementById('chooser-save');
  var chooserSkip = document.getElementById('chooser-skip');
  var presetButtons = Array.prototype.slice.call(document.querySelectorAll('[data-preset]'));
  var confirmOverlay = document.getElementById('confirm-overlay');
  var confirmTitle = document.getElementById('confirm-title');
  var confirmBody = document.getElementById('confirm-body');
  var confirmList = document.getElementById('confirm-list');
  var confirmOk = document.getElementById('confirm-ok');
  var confirmCancel = document.getElementById('confirm-cancel');

  var R = S.featureRules;
  var GROUPS = R.GROUPS;
  var draft = {};
  var pending = null;
  var returnFocus = null;
  var chooserPreset = 'recommended';
  var busy = false;
  var preserveStatus = false;

  function renderGroups(container, prefix, onToggle) {
    container.innerHTML = '';
    GROUPS.forEach(function (groupKey) {
      var items = state.features.filter(function (feature) { return feature.group === groupKey; });
      if (items.length === 0) {
        return;
      }
      var section = document.createElement('div');
      section.className = 'feature-group';
      var heading = document.createElement('h3');
      heading.textContent = items[0].group_label;
      section.appendChild(heading);
      var list = document.createElement('ul');
      list.className = 'feature-list';
      items.forEach(function (feature) {
        var li = document.createElement('li');
        li.className = 'feature-item';
        var label = document.createElement('label');
        label.className = 'feature-label';
        var input = document.createElement('input');
        input.type = 'checkbox';
        input.id = prefix + '-' + feature.id;
        input.checked = draft[feature.id] === true;
        input.disabled = feature.core === true || busy;
        input.setAttribute('aria-label', feature.title);
        input.dataset.featureId = feature.id;
        input.addEventListener('change', function () {
          onToggle(feature, input);
        });
        label.appendChild(input);
        var name = document.createElement('span');
        name.className = 'feature-name';
        name.textContent = feature.title;
        label.appendChild(name);
        if (feature.core) {
          var badge = document.createElement('span');
          badge.className = 'feature-badge';
          badge.textContent = 'Always on';
          label.appendChild(badge);
        }
        li.appendChild(label);
        var description = document.createElement('p');
        description.className = 'feature-desc';
        description.textContent = feature.plain_description;
        li.appendChild(description);
        if (feature.requires.length > 0) {
          var needs = document.createElement('p');
          needs.className = 'feature-requires';
          var names = feature.requires.map(function (id) {
            var required = R.featureById(id);
            return required ? required.title : id;
          });
          needs.textContent = 'Requires: ' + names.join(', ');
          li.appendChild(needs);
        }
        list.appendChild(li);
      });
      section.appendChild(list);
      container.appendChild(section);
    });
  }

  function setStatus(message) {
    settingsStatus.textContent = message;
  }

  function onSettingsToggle(feature, input) {
    if (busy) {
      return;
    }
    if (input.checked) {
      var missing = R.requirementsToEnable(draft, feature.id);
      if (missing.length > 0) {
        input.checked = false;
        var onChanges = {};
        onChanges[feature.id] = true;
        missing.forEach(function (item) { onChanges[item.id] = true; });
        openConfirm('Turn on ' + feature.title + '?', 'These features are required and will turn on too:', R.titles(missing), 'Turn on', onChanges, input);
        return;
      }
    } else {
      var dependents = R.dependentsToDisable(draft, feature.id);
      if (dependents.length > 0) {
        input.checked = true;
        var offChanges = {};
        offChanges[feature.id] = false;
        dependents.forEach(function (item) { offChanges[item.id] = false; });
        openConfirm('Turn off ' + feature.title + '?', 'These features need it and will turn off too:', R.titles(dependents), 'Turn off', offChanges, input);
        return;
      }
    }
    var single = {};
    single[feature.id] = input.checked;
    commitChanges(single);
  }

  function onChooserToggle(feature, input) {
    draft[feature.id] = input.checked;
    chooserPreset = null;
    presetButtons.forEach(function (button) {
      button.setAttribute('aria-pressed', 'false');
    });
    input.checked = draft[feature.id] === true;
    renderChooser();
  }

  function renderSettings() {
    renderGroups(settingsGroups, 'feature', onSettingsToggle);
  }

  function renderChooser() {
    presetButtons.forEach(function (button) {
      button.setAttribute('aria-pressed', button.dataset.preset === chooserPreset ? 'true' : 'false');
    });
    renderGroups(chooserGroups, 'chooser', onChooserToggle);
    chooserSave.disabled = busy;
    chooserSkip.disabled = busy;
  }

  function openChooser() {
    chooserPreset = 'recommended';
    busy = false;
    draft = R.applyPreset(draft, 'recommended');
    renderChooser();
    chooserSave.disabled = false;
    chooserSkip.disabled = false;
    chooserOverlay.hidden = false;
    chooserSave.focus();
  }

  function closeChooser() {
    var wasOpen = !chooserOverlay.hidden;
    chooserOverlay.hidden = true;
    if (wasOpen && !state.chooserNeeded && typeof S.onChooserDone === 'function') {
      var done = S.onChooserDone;
      S.onChooserDone = null;
      done();
    }
  }

  function openConfirm(title, body, items, okLabel, changes, focusEl) {
    pending = { changes: changes };
    returnFocus = focusEl || null;
    confirmTitle.textContent = title;
    confirmBody.textContent = body;
    confirmList.innerHTML = '';
    items.forEach(function (text) {
      var li = document.createElement('li');
      li.textContent = text;
      confirmList.appendChild(li);
    });
    confirmOk.textContent = okLabel;
    confirmOverlay.hidden = false;
    confirmCancel.focus();
  }

  function cancelConfirm() {
    if (!pending) {
      return;
    }
    pending = null;
    confirmOverlay.hidden = true;
    if (returnFocus && document.contains(returnFocus)) {
      returnFocus.focus();
    }
  }

  function applyResult(text) {
    busy = false;
    preserveStatus = true;
    S.applyShellData(JSON.parse(text));
    setStatus('Feature choices saved.');
  }

  function save(request, onDone) {
    if (busy) {
      return;
    }
    busy = true;
    S.tauriInvoke('save_features', { request: JSON.stringify(request) })
      .then(function (result) {
        applyResult(result);
        if (onDone) {
          onDone(true);
        }
      })
      .catch(function (err) {
        busy = false;
        draft = R.buildDraft();
        renderSettings();
        renderChooser();
        setStatus('Could not save choices: ' + err);
        if (onDone) {
          onDone(false);
        }
      });
  }

  function commitChanges(changes) {
    save({ choices: changes });
  }

  confirmCancel.addEventListener('click', cancelConfirm);
  confirmOk.addEventListener('click', function () {
    if (!pending) {
      return;
    }
    var changes = pending.changes;
    pending = null;
    confirmOverlay.hidden = true;
    commitChanges(changes);
  });

  presetButtons.forEach(function (button) {
    button.addEventListener('click', function () {
      if (busy) {
        return;
      }
      chooserPreset = button.dataset.preset;
      draft = R.applyPreset(draft, chooserPreset);
      renderChooser();
    });
  });

  chooserSave.addEventListener('click', function () {
    if (busy) {
      return;
    }
    chooserSave.disabled = true;
    chooserSkip.disabled = true;
    renderChooser();
    var choices = {};
    state.features.forEach(function (feature) {
      choices[feature.id] = draft[feature.id] === true;
    });
    save({ choices: choices, markChooser: true });
  });

  chooserSkip.addEventListener('click', function () {
    if (busy) {
      return;
    }
    chooserSave.disabled = true;
    chooserSkip.disabled = true;
    save({ choices: {}, markChooser: true, preset: 'recommended' });
  });

  function renderFeatures() {
    draft = R.buildDraft();
    if (countEl) {
      var enabled = state.features.filter(function (feature) {
        return feature.enabled === true;
      }).length;
      countEl.textContent = typeof S.tPlural === 'function'
        ? S.tPlural('Shell_FeaturesCount', enabled)
        : enabled + ' features on';
    }
    if (!preserveStatus) {
      setStatus('');
    }
    preserveStatus = false;
    renderSettings();
    if (state.chooserNeeded && !window.__FPM_POPOUT_PAGE__) {
      if (chooserOverlay.hidden && !(typeof S.onboardingOpen === 'function' && S.onboardingOpen())) {
        openChooser();
      }
    } else {
      closeChooser();
    }
  }

  function showFeaturesCard() {
    card.hidden = state.currentKey !== 'settings';
    if (state.currentKey === 'settings' && !state.chooserNeeded) {
      setStatus('');
    }
  }

  S.renderFeatures = renderFeatures;
  S.showFeaturesCard = showFeaturesCard;
  S.chooserOpen = function () { return !chooserOverlay.hidden; };
  S.confirmPending = function () { return pending !== null; };
  S.cancelConfirm = cancelConfirm;
})();
