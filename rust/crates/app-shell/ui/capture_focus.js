// SPDX-License-Identifier: GPL-3.0-or-later
// Focus timer for the Capture & Act page (card V10-R3-12). It lives on the page and stops when
// the app closes; the status texts come from the Rust shell.

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var texts = null;
  var texts = null;
  var focusTotal = 25 * 60;
  var focusRemaining = focusTotal;
  var focusTimer = null;
  var focusRunning = false;

  function formatFocus(seconds) {
    var minutes = Math.floor(seconds / 60);
    var rest = seconds % 60;
    return (minutes < 10 ? '0' : '') + minutes + ':' + (rest < 10 ? '0' : '') + rest;
  }

  function renderFocus() {
    byId('capture-focus-display').textContent = formatFocus(focusRemaining);
  }

  function stopFocus() {
    if (focusTimer !== null) {
      clearInterval(focusTimer);
      focusTimer = null;
    }
    focusRunning = false;
  }

  function focusMinutes() {
    var value = parseInt(byId('capture-focus-minutes').value, 10);
    if (isNaN(value) || value < 1 || value > 180) {
      return 25;
    }
    return value;
  }

  function startFocus() {
    if (focusRunning) {
      return;
    }
    if (focusRemaining <= 0) {
      focusRemaining = focusMinutes() * 60;
    }
    focusRunning = true;
    byId('capture-focus-status').textContent = texts.focusRunning;
    renderFocus();
    focusTimer = setInterval(function () {
      focusRemaining -= 1;
      if (focusRemaining <= 0) {
        focusRemaining = 0;
        stopFocus();
        byId('capture-focus-status').textContent = texts.focusComplete;
      }
      renderFocus();
    }, 1000);
  }

  function pauseFocus() {
    if (!focusRunning) {
      return;
    }
    stopFocus();
    byId('capture-focus-status').textContent = texts.focusRunning.replace('is running', 'is paused');
  }

  function resetFocus() {
    stopFocus();
    focusTotal = focusMinutes() * 60;
    focusRemaining = focusTotal;
    renderFocus();
    byId('capture-focus-status').textContent = texts.focusReady;
  }


  function init(next) {
    texts = next;
    resetFocus();
  }

  byId('capture-focus-start').addEventListener('click', function () {
    if (texts) { startFocus(); }
  });
  byId('capture-focus-pause').addEventListener('click', function () {
    if (texts) { pauseFocus(); }
  });
  byId('capture-focus-reset').addEventListener('click', function () {
    if (texts) { resetFocus(); }
  });
  byId('capture-focus-minutes').addEventListener('change', function () {
    if (texts && !focusRunning) { resetFocus(); }
  });

  S.captureFocus = { init: init };
})();
