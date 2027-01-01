// SPDX-License-Identifier: GPL-3.0-or-later
// Sensors tiles module (v11 B1/B2): battery and temperature inside the PC boost card.
// textContent only.

(function () {
  'use strict';

  function el(tag, attrs, text) {
    var node = document.createElement(tag);
    Object.keys(attrs || {}).forEach(function (key) {
      if (key === 'className') {
        node.className = attrs[key];
      } else {
        node.setAttribute(key, attrs[key]);
      }
    });
    if (text !== undefined) {
      node.textContent = text;
    }
    return node;
  }

  function build() {
    if (document.getElementById('sensors-card')) {
      return;
    }
    var slot = document.getElementById('boost-sensors-slot');
    var content = document.getElementById('content');
    var section = el('div', {
      className: 'boost-sensors',
      id: 'sensors-card',
      'aria-labelledby': 'sensors-heading',
      hidden: ''
    });
    var head = el('div', { className: 'row boost-sensors-head' });
    head.appendChild(el('h3', { id: 'sensors-heading' }, 'Battery and temperature'));
    head.appendChild(el('button', { id: 'sensors-refresh', type: 'button' }, 'Refresh'));
    section.appendChild(head);
    section.appendChild(el('p', { id: 'sensors-status', className: 'status', role: 'status' },
      'Not sampled yet.'));

    var tiles = el('div', { className: 'sensors-tiles' });
    var battery = el('div', {
      id: 'sensors-battery',
      className: 'sensor-tile',
      role: 'group',
      'aria-label': 'Battery',
      hidden: ''
    });
    battery.appendChild(el('span', { className: 'sensor-ico sensor-ico-battery', 'data-icon': 'battery', 'aria-hidden': 'true' }));
    var batteryBody = el('div', { className: 'sensor-body' });
    batteryBody.appendChild(el('strong', { id: 'sensors-battery-percent', className: 'sensor-value' }, 'Unavailable'));
    batteryBody.appendChild(el('span', { id: 'sensors-battery-detail', className: 'cleanup-meta' }, 'Unavailable'));
    batteryBody.appendChild(el('span', { id: 'sensors-battery-time', className: 'cleanup-meta' }, 'Unavailable'));
    batteryBody.appendChild(el('span', { id: 'sensors-battery-health', className: 'cleanup-meta' }, 'Health Unavailable'));
    batteryBody.appendChild(el('span', { id: 'sensors-battery-sampled', className: 'cleanup-meta' }));
    battery.appendChild(batteryBody);
    tiles.appendChild(battery);

    var temp = el('div', {
      id: 'sensors-temperature',
      className: 'sensor-tile',
      role: 'group',
      'aria-label': 'Temperature'
    });
    temp.appendChild(el('span', { className: 'sensor-ico sensor-ico-temp', 'data-icon': 'temperature', 'aria-hidden': 'true' }));
    var tempBody = el('div', { className: 'sensor-body' });
    tempBody.appendChild(el('strong', {
      id: 'sensors-temp-value',
      className: 'sensor-value',
      'data-severity': 'Normal'
    }, 'Unavailable'));
    tempBody.appendChild(el('span', { id: 'sensors-temp-label', className: 'cleanup-meta' }, 'System thermal zone'));
    tempBody.appendChild(el('span', { id: 'sensors-temp-status', className: 'cleanup-meta' }, 'Unavailable'));
    tempBody.appendChild(el('span', { id: 'sensors-temp-sampled', className: 'cleanup-meta' }));
    tempBody.appendChild(el('p', { id: 'sensors-temp-note', className: 'note' },
      'System thermal zone (ACPI) is not a CPU temperature'));
    tempBody.appendChild(el('p', { id: 'sensors-temp-hardware', className: 'note', hidden: '' }));
    temp.appendChild(tempBody);
    tiles.appendChild(temp);
    section.appendChild(tiles);

    if (slot) {
      slot.appendChild(section);
    } else if (content) {
      content.appendChild(section);
    }
  }

  build();
})();
