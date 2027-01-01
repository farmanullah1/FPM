// SPDX-License-Identifier: GPL-3.0-or-later
// Sensors card module (v11 B1): battery and temperature tiles. textContent only.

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
    var content = document.getElementById('content');
    if (!content || document.getElementById('sensors-card')) {
      return;
    }
    var section = el('section', {
      className: 'card',
      id: 'sensors-card',
      'aria-labelledby': 'sensors-heading',
      hidden: ''
    });
    var head = el('div', { className: 'row' });
    head.appendChild(el('h2', { id: 'sensors-heading' }, 'Battery and temperature'));
    head.appendChild(el('button', { id: 'sensors-refresh', type: 'button' }, 'Refresh sensors'));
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
    battery.appendChild(el('strong', { id: 'sensors-battery-percent', className: 'sensor-value' }, 'Unavailable'));
    battery.appendChild(el('span', { id: 'sensors-battery-detail', className: 'cleanup-meta' }, 'Unavailable'));
    battery.appendChild(el('span', { id: 'sensors-battery-time', className: 'cleanup-meta' }, 'Unavailable'));
    battery.appendChild(el('span', { id: 'sensors-battery-health', className: 'cleanup-meta' }, 'Health Unavailable'));
    battery.appendChild(el('span', { id: 'sensors-battery-sampled', className: 'cleanup-meta' }));
    tiles.appendChild(battery);

    var temp = el('div', {
      id: 'sensors-temperature',
      className: 'sensor-tile',
      role: 'group',
      'aria-label': 'Temperature'
    });
    temp.appendChild(el('strong', {
      id: 'sensors-temp-value',
      className: 'sensor-value',
      'data-severity': 'Normal'
    }, 'Unavailable'));
    temp.appendChild(el('span', { id: 'sensors-temp-label', className: 'cleanup-meta' }, 'System thermal zone'));
    temp.appendChild(el('span', { id: 'sensors-temp-status', className: 'cleanup-meta' }, 'Unavailable'));
    temp.appendChild(el('span', { id: 'sensors-temp-sampled', className: 'cleanup-meta' }));
    temp.appendChild(el('p', { id: 'sensors-temp-note', className: 'note' },
      'System thermal zone (ACPI) is not a CPU temperature'));
    temp.appendChild(el('p', { id: 'sensors-temp-hardware', className: 'note', hidden: '' }));
    tiles.appendChild(temp);
    section.appendChild(tiles);

    var anchor = document.getElementById('health-score-card');
    content.insertBefore(section, anchor || null);
  }

  build();
})();
