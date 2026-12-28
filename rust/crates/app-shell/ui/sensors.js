// SPDX-License-Identifier: GPL-3.0-or-later
// Shared battery and temperature tiles (card V10-R3-09). Texts come from fpm-sensors; this
// file only renders them. The C# service polls every 5 s while a surface is visible and every
// 30 s in the background; this shell polls every 5 s while Home is visible and stops otherwise.

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var loaded = false;
  var busy = false;
  var demand = false;
  var timer = null;

  function setText(id, text) {
    var el = byId(id);
    if (el) {
      el.textContent = text == null ? '' : String(text);
    }
  }

  function render(p) {
    var b = p.battery || {};
    var t = p.temperature || {};
    var batteryEl = byId('sensors-battery');
    batteryEl.hidden = !b.hasBattery;
    batteryEl.setAttribute('aria-label', b.automationName || 'Battery');
    batteryEl.title = b.tooltip || '';
    setText('sensors-battery-percent', b.percentText || 'Unavailable');
    setText('sensors-battery-detail', b.detailText || 'Unavailable');
    setText('sensors-battery-time', b.timeText || 'Unavailable');
    setText('sensors-battery-health', b.healthBadgeText || 'Health Unavailable');
    setText('sensors-battery-sampled', b.sampledText || '');

    var tempEl = byId('sensors-temperature');
    tempEl.setAttribute('aria-label', t.automationName || 'Temperature');
    tempEl.title = t.tooltip || '';
    var valueEl = byId('sensors-temp-value');
    valueEl.textContent = t.valueText || 'Unavailable';
    valueEl.dataset.severity = t.severity || 'Normal';
    setText('sensors-temp-label', t.label || 'System thermal zone');
    setText('sensors-temp-status', t.statusText || 'Unavailable');
    setText('sensors-temp-sampled', t.sampledText || '');
    setText('sensors-temp-note', t.cpuNotClaimed || '');
    var hardware = byId('sensors-temp-hardware');
    hardware.hidden = t.hardwareSensorEnabled === true;
    hardware.textContent = t.hardwareSensorEnabled === true
      ? ''
      : 'GPU temperature stays off until Temperatures is turned on in Settings → Features. ACPI system zones stay available.';
    byId('temperature-fahrenheit').checked = t.unit === 'Fahrenheit';
    setText('sensors-status', 'Sampled ' + (p.sampledAt || ''));
  }

  function call(command, args) {
    if (busy) {
      return;
    }
    busy = true;
    setText('sensors-status', 'Sampling sensors…');
    S.tauriInvoke(command, args || {})
      .then(function (result) {
        busy = false;
        loaded = true;
        render(JSON.parse(result));
      })
      .catch(function (err) {
        busy = false;
        setText('sensors-status', 'Sensor sample failed: ' + String(err));
      });
  }

  function schedule() {
    if (timer) {
      clearTimeout(timer);
      timer = null;
    }
    if (!demand) {
      return;
    }
    timer = setTimeout(function () {
      timer = null;
      if (demand) {
        call('sensors_refresh');
        schedule();
      }
    }, 5000);
  }

  function showCard() {
    var onPage = S.state.currentKey === 'home';
    byId('sensors-card').hidden = !onPage;
    demand = onPage;
    if (onPage) {
      if (!loaded && !busy) {
        call('sensors_state');
      }
      schedule();
    } else if (timer) {
      clearTimeout(timer);
      timer = null;
    }
  }

  byId('sensors-refresh').addEventListener('click', function () {
    call('sensors_refresh');
    schedule();
  });
  byId('temperature-fahrenheit').addEventListener('change', function () {
    call('sensors_set_unit', {
      request: JSON.stringify({ fahrenheit: byId('temperature-fahrenheit').checked })
    });
  });

  S.showSensorsCard = showCard;
})();
