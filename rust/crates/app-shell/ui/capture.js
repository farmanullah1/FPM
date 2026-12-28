// SPDX-License-Identifier: GPL-3.0-or-later
// Capture & Act page (card V10-R3-12): tabs, text cleaner, unit converter, color picker, hash,
// image resize, focus timer and the region capture overlay. All logic lives in the Rust shell.

(function () {
  'use strict';

  var S = window.FpmShell;
  var state = S.state;
  var byId = function (id) { return document.getElementById(id); };
  var data = null;
  var activeTab = 'circle-to-act';
  var capture = null;

  function call(command, args) {
    return S.tauriInvoke(command, args || {});
  }

  function errorText(err) {
    return err && err.message ? err.message : String(err);
  }

  function activateTab(id) {
    if (!data || !data.tabs.some(function (tab) { return tab.id === id; })) {
      return;
    }
    activeTab = id;
    data.tabs.forEach(function (tab) {
      var button = byId('capture-tab-' + tab.id);
      if (button) {
        button.setAttribute('aria-pressed', tab.id === id ? 'true' : 'false');
        button.setAttribute('aria-selected', tab.id === id ? 'true' : 'false');
      }
      var panel = byId('capture-panel-' + tab.id);
      if (panel) {
        panel.hidden = tab.id !== id;
      }
    });
  }

  function renderTabs() {
    var container = byId('capture-tabs');
    container.innerHTML = '';
    data.tabs.forEach(function (tab) {
      var button = document.createElement('button');
      button.type = 'button';
      button.id = 'capture-tab-' + tab.id;
      button.setAttribute('role', 'tab');
      button.textContent = tab.title;
      button.addEventListener('click', function () { activateTab(tab.id); });
      container.appendChild(button);
    });
    activateTab(activeTab);
  }

  function fillUnits() {
    var categorySelect = byId('capture-unit-category');
    categorySelect.innerHTML = '';
    data.units.forEach(function (category) {
      var option = document.createElement('option');
      option.value = category.id;
      option.textContent = category.label;
      categorySelect.appendChild(option);
    });
    fillUnitOptions();
  }

  function fillUnitOptions() {
    var category = data.units.filter(function (item) {
      return item.id === byId('capture-unit-category').value;
    })[0] || data.units[0];
    ['capture-unit-from', 'capture-unit-to'].forEach(function (id, index) {
      var select = byId(id);
      select.innerHTML = '';
      category.units.forEach(function (unit, unitIndex) {
        var option = document.createElement('option');
        option.value = unit.id;
        option.textContent = unit.label;
        if (index === 1 && unitIndex === 1) {
          option.selected = true;
        }
        select.appendChild(option);
      });
    });
  }

  function cleanText() {
    var request = JSON.stringify({
      input: byId('capture-clean-input').value,
      removeLineBreaks: byId('capture-clean-breaks').checked,
      collapseSpaces: byId('capture-clean-spaces').checked,
      case: byId('capture-clean-case').value
    });
    call('capture_clean_text', { request: request })
      .then(function (json) {
        var result = JSON.parse(json);
        byId('capture-clean-output').value = result.output;
        byId('capture-clean-status').textContent = result.status;
      })
      .catch(function (err) { byId('capture-clean-status').textContent = errorText(err); });
  }

  function convertUnit() {
    var request = JSON.stringify({
      category: byId('capture-unit-category').value,
      from: byId('capture-unit-from').value,
      to: byId('capture-unit-to').value,
      input: byId('capture-unit-input').value
    });
    call('capture_convert_unit', { request: request })
      .then(function (json) {
        var result = JSON.parse(json);
        byId('capture-unit-result').textContent = result.result;
        byId('capture-unit-status').textContent = result.status;
      })
      .catch(function (err) { byId('capture-unit-status').textContent = errorText(err); });
  }

  function computeHash() {
    var request = JSON.stringify({
      path: byId('capture-hash-path').value,
      expected: byId('capture-hash-expected').value
    });
    call('capture_hash', { request: request })
      .then(function (json) {
        var result = JSON.parse(json);
        byId('capture-hash-sha256').textContent = result.sha256;
        byId('capture-hash-sha1').textContent = result.sha1;
        byId('capture-hash-md5').textContent = result.md5;
        byId('capture-hash-status').textContent = result.status;
      })
      .catch(function (err) { byId('capture-hash-status').textContent = errorText(err); });
  }

  function resizeImage() {
    var request = JSON.stringify({
      input: byId('capture-resize-input').value,
      output: byId('capture-resize-output').value,
      maxSide: parseInt(byId('capture-resize-max').value, 10) || 0,
      quality: parseInt(byId('capture-resize-quality').value, 10) || 0
    });
    call('capture_resize', { request: request })
      .then(function (json) {
        var result = JSON.parse(json);
        byId('capture-resize-status').textContent = result.status;
      })
      .catch(function (err) { byId('capture-resize-status').textContent = errorText(err); });
  }

  // --- Region / color capture overlay ---
  function hideOverlay() {
    byId('capture-overlay').hidden = true;
    byId('capture-overlay-selection').hidden = true;
    byId('capture-overlay-image').removeAttribute('src');
    capture = null;
  }

  function openCapture(colorMode) {
    call('capture_screen', { request: JSON.stringify({ colorMode: colorMode }) })
      .then(function (json) {
        var result = JSON.parse(json);
        capture = {
          colorMode: result.colorMode === true,
          width: result.width,
          height: result.height,
          start: null,
          dragging: false
        };
        byId('capture-region-status').textContent = 'Screen captured.';
        byId('capture-overlay-image').src = result.dataUrl;
        byId('capture-overlay-hint').textContent = result.hint;
        byId('capture-overlay-selection').hidden = true;
        byId('capture-overlay').hidden = false;
        if (capture.colorMode) {
          activateTab('color-picker');
        }
      })
      .catch(function (err) {
        byId('capture-region-status').textContent = errorText(err);
        byId('capture-color-status').textContent = errorText(err);
      });
  }

  function pointInImage(event) {
    var image = byId('capture-overlay-image');
    var rect = image.getBoundingClientRect();
    return {
      x: Math.min(Math.max(event.clientX - rect.left, 0), rect.width),
      y: Math.min(Math.max(event.clientY - rect.top, 0), rect.height),
      rect: rect
    };
  }

  function onOverlayMouseDown(event) {
    if (!capture || event.button !== 0) {
      return;
    }
    event.preventDefault();
    capture.start = pointInImage(event);
    capture.dragging = true;
    byId('capture-overlay-selection').hidden = true;
  }

  function onOverlayMouseMove(event) {
    if (!capture || !capture.dragging) {
      return;
    }
    var now = pointInImage(event);
    var selection = byId('capture-overlay-selection');
    selection.hidden = false;
    selection.style.left = Math.min(capture.start.x, now.x) + 'px';
    selection.style.top = Math.min(capture.start.y, now.y) + 'px';
    selection.style.width = Math.abs(now.x - capture.start.x) + 'px';
    selection.style.height = Math.abs(now.y - capture.start.y) + 'px';
  }

  function onOverlayMouseUp(event) {
    if (!capture || !capture.dragging) {
      return;
    }
    capture.dragging = false;
    var now = pointInImage(event);
    var start = capture.start;
    var current = capture;
    if (current.colorMode) {
      var scaleX = current.width / now.rect.width;
      var scaleY = current.height / now.rect.height;
      var x = Math.floor(Math.min(now.x, now.rect.width - 1) * scaleX);
      var y = Math.floor(Math.min(now.y, now.rect.height - 1) * scaleY);
      hideOverlay();
      call('capture_color_at', { request: JSON.stringify({ x: x, y: y }) })
        .then(function (json) {
          var result = JSON.parse(json);
          byId('capture-color-hex').textContent = result.hex;
          byId('capture-color-rgb').textContent = result.rgb;
          byId('capture-color-hsl').textContent = result.hsl;
          byId('capture-color-status').textContent = result.status;
        })
        .catch(function (err) { byId('capture-color-status').textContent = errorText(err); });
      return;
    }
    hideOverlay();
    var request = JSON.stringify({
      startX: start.x,
      startY: start.y,
      endX: now.x,
      endY: now.y,
      actualWidth: now.rect.width,
      actualHeight: now.rect.height
    });
    call('capture_save_region', { request: request })
      .then(function (json) {
        var result = JSON.parse(json);
        byId('capture-region-status').textContent = result.message;
      })
      .catch(function (err) { byId('capture-region-status').textContent = errorText(err); });
  }

  function cancelCapture() {
    var wasOpen = capture !== null;
    hideOverlay();
    call('capture_cancel')
      .catch(function () { /* no capture session to drop */ });
    if (wasOpen) {
      byId('capture-region-status').textContent = 'Capture cancelled.';
    }
  }

  function toolToTab(toolId) {
    var mapping = {
      'circle-to-act': 'circle-to-act',
      'text-cleaner': 'text-cleaner',
      'unit-converter': 'unit-converter',
      'color-picker': 'color-picker',
      'file-hash': 'file-hash',
      'image-resize': 'image-resize',
      'focus-timer': 'focus-timer',
      'ocr': 'ocr'
    };
    return mapping[toolId] || 'circle-to-act';
  }

  function visibleCaptureActive() {
    return !byId('capture-card').hidden;
  }

  function showCaptureCards() {
    var onCapture = state.currentKey === 'capture';
    byId('capture-card').hidden = !onCapture;
    byId('home-capture-card').hidden = state.currentKey !== 'home';
    if (onCapture && !data) {
      load();
    }
    if (state.currentKey === 'home') {
      var strip = byId('home-capture-shortcut');
      if (strip && strip.textContent.length === 0) {
        call('toolbox_state').then(function (json) {
          var result = JSON.parse(json);
          strip.textContent = result.shortcut
            ? 'Shortcut: ' + result.shortcut
            : 'No shortcut recorded. Capture & Act still works from its tile.';
        }).catch(function () { /* the toolbox page shows the error */ });
      }
    }
  }

  function load() {
    call('capture_state')
      .then(function (json) {
        data = JSON.parse(json);
        renderTabs();
        fillUnits();
        byId('capture-region-hint').textContent = data.hints.region;
        byId('capture-color-hint').textContent = data.hints.color;
        byId('capture-clean-status').textContent = data.texts.textDefault;
        byId('capture-unit-status').textContent = data.texts.unitInputError;
        byId('capture-hash-status').textContent = data.texts.hashChooseFile;
        byId('capture-resize-hint').textContent = data.texts.resizeDefault;
        byId('capture-resize-status').textContent = data.texts.resizeDefault;
        byId('capture-color-status').textContent = data.texts.colorPick;
        byId('capture-ocr-status').textContent = data.texts.ocrUnavailable;
        if (S.captureFocus) {
          S.captureFocus.init(data.texts);
        }
      })
      .catch(function (err) { byId('capture-clean-status').textContent = errorText(err); });
  }

  byId('capture-clean-run').addEventListener('click', cleanText);
  byId('capture-unit-category').addEventListener('change', fillUnitOptions);
  byId('capture-unit-run').addEventListener('click', convertUnit);
  byId('capture-hash-run').addEventListener('click', computeHash);
  byId('capture-resize-run').addEventListener('click', resizeImage);
  byId('capture-region-start').addEventListener('click', function () { openCapture(false); });
  byId('capture-color-button').addEventListener('click', function () { openCapture(true); });
  byId('capture-region-cancel').addEventListener('click', cancelCapture);
  byId('capture-overlay-cancel').addEventListener('click', cancelCapture);
  byId('capture-overlay-image').addEventListener('mousedown', onOverlayMouseDown);
  byId('capture-overlay-image').addEventListener('mousemove', onOverlayMouseMove);
  byId('capture-overlay-image').addEventListener('mouseup', onOverlayMouseUp);

  window.addEventListener('fpm-capture-tool', function (event) {
    activateTab(toolToTab(event.detail && event.detail.tool));
  });

  S.showCaptureCards = showCaptureCards;
  S.visibleCaptureActive = visibleCaptureActive;
  S.activateCaptureTab = activateTab;
})();
