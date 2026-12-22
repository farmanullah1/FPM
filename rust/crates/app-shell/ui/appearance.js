// SPDX-License-Identifier: GPL-3.0-or-later
// Appearance page (card V10-R1-09): accent presets + custom colour with contrast gate,
// density, font scale, window defaults and reset. Values and rules come from Rust.

(function () {
  'use strict';

  var S = window.FpmShell;
  var state = S.state;

  var card = document.getElementById('appearance-card');
  var presetsEl = document.getElementById('accent-presets');
  var customInput = document.getElementById('accent-custom');
  var applyButton = document.getElementById('accent-apply');
  var contrastEl = document.getElementById('accent-contrast');
  var densityButtons = Array.prototype.slice.call(document.querySelectorAll('[data-density]'));
  var fontScale = document.getElementById('font-scale');
  var fontScaleValue = document.getElementById('font-scale-value');
  var widthInput = document.getElementById('window-width');
  var heightInput = document.getElementById('window-height');
  var xInput = document.getElementById('window-x');
  var yInput = document.getElementById('window-y');
  var rememberBox = document.getElementById('window-remember');
  var maximizedBox = document.getElementById('window-maximized');
  var saveWindowButton = document.getElementById('window-save');
  var resetButton = document.getElementById('appearance-reset');
  var statusEl = document.getElementById('appearance-status');
  var saving = false;

  function setStatus(message) {
    statusEl.textContent = message;
  }

  function setContrastPass(ratio) {
    contrastEl.textContent = 'Contrast ratio ' + Number(ratio).toFixed(1) + ':1 — passes WCAG AA.';
  }

  function render() {
    var appearance = state.appearance;
    if (!appearance) {
      return;
    }
    presetsEl.innerHTML = '';
    (appearance.presets || []).forEach(function (preset) {
      var button = document.createElement('button');
      button.type = 'button';
      button.className = 'accent-preset';
      button.setAttribute('aria-label', preset.name);
      button.setAttribute('aria-pressed',
        preset.hex.toUpperCase() === String(appearance.accent).toUpperCase() ? 'true' : 'false');
      button.title = preset.name + ' ' + preset.hex;
      var swatch = document.createElement('span');
      swatch.className = 'accent-swatch';
      swatch.style.background = preset.hex;
      swatch.setAttribute('aria-hidden', 'true');
      button.appendChild(swatch);
      var name = document.createElement('span');
      name.textContent = preset.name;
      button.appendChild(name);
      button.addEventListener('click', function () {
        if (!saving) {
          save({ accent: preset.hex });
        }
      });
      presetsEl.appendChild(button);
    });
    densityButtons.forEach(function (button) {
      button.setAttribute('aria-pressed',
        button.dataset.density === appearance.density ? 'true' : 'false');
    });
    fontScale.value = String(appearance.fontScalePercent);
    fontScaleValue.textContent = appearance.fontScalePercent + '%';
    customInput.value = '';
    customInput.placeholder = appearance.accent;
    setContrastPass(appearance.accentRatio);
    widthInput.value = String(Math.round(appearance.windowWidth));
    heightInput.value = String(Math.round(appearance.windowHeight));
    xInput.value = appearance.windowX === null || appearance.windowX === undefined
      ? '' : String(Math.round(appearance.windowX));
    yInput.value = appearance.windowY === null || appearance.windowY === undefined
      ? '' : String(Math.round(appearance.windowY));
    rememberBox.checked = appearance.windowRemember === true;
    maximizedBox.checked = appearance.windowMaximized === true;
  }

  function save(request) {
    if (saving) {
      return;
    }
    saving = true;
    S.tauriInvoke('save_appearance', { request: JSON.stringify(request) })
      .then(function (result) {
        saving = false;
        S.applyShellData(JSON.parse(result));
        setStatus('Appearance saved.');
      })
      .catch(function (err) {
        saving = false;
        render();
        setStatus(String(err));
      });
  }

  applyButton.addEventListener('click', function () {
    var text = customInput.value.trim();
    if (!text || saving) {
      return;
    }
    S.tauriInvoke('check_accent', { colour: text })
      .then(function (result) {
        var report = JSON.parse(result);
        if (!report.ok) {
          contrastEl.textContent = report.reason || 'Hard to read.';
          return;
        }
        setContrastPass(report.ratio);
        save({ accent: text });
      })
      .catch(function (err) {
        setStatus('Could not check the colour: ' + err);
      });
  });

  densityButtons.forEach(function (button) {
    button.addEventListener('click', function () {
      if (!saving) {
        save({ density: button.dataset.density });
      }
    });
  });

  fontScale.addEventListener('input', function () {
    fontScaleValue.textContent = fontScale.value + '%';
  });
  fontScale.addEventListener('change', function () {
    var value = parseInt(fontScale.value, 10);
    if (!isNaN(value) && !saving) {
      save({ fontScalePercent: value });
    }
  });

  function optionalNumber(input) {
    var text = input.value.trim();
    if (text === '') {
      return null;
    }
    var value = Number(text);
    return isFinite(value) ? value : NaN;
  }

  saveWindowButton.addEventListener('click', function () {
    var width = Number(widthInput.value);
    var height = Number(heightInput.value);
    var x = optionalNumber(xInput);
    var y = optionalNumber(yInput);
    if (!isFinite(width) || !isFinite(height) || isNaN(x) || isNaN(y)) {
      setStatus('Enter numbers for the window size and position.');
      return;
    }
    save({
      window: {
        width: width,
        height: height,
        x: x,
        y: y,
        remember: rememberBox.checked,
        maximized: maximizedBox.checked
      }
    });
  });

  resetButton.addEventListener('click', function () {
    if (!saving) {
      save({ reset: true });
    }
  });

  function renderAppearance() {
    setStatus('');
    render();
  }

  function showAppearanceCard() {
    card.hidden = state.currentKey !== 'settings';
  }

  S.renderAppearance = renderAppearance;
  S.showAppearanceCard = showAppearanceCard;
})();
