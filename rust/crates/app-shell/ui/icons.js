// SPDX-License-Identifier: GPL-3.0-or-later
// Original minimalist 16x16 monochrome stroke icons for the Rust shell.
// Every icon is aria-hidden="true" so accessible button names stay unchanged.

(function () {
  'use strict';

  var S = window.FpmShell;
  var SVG_NS = 'http://www.w3.org/2000/svg';

  var PATHS = {
    home: 'M3 8.5 8 4l5 4.5M4.5 7.5V13h7V7.5',
    protection: 'M8 2.5 3.5 4.2v3.5c0 2.8 1.9 5.1 4.5 5.8 2.6-.7 4.5-3 4.5-5.8V4.2L8 2.5z',
    storage: 'M3 5.5A1.5 1.5 0 0 1 4.5 4h7A1.5 1.5 0 0 1 13 5.5v5a1.5 1.5 0 0 1-1.5 1.5h-7A1.5 1.5 0 0 1 3 10.5v-5zM5.5 9.5h2M10.5 9.5h.01',
    process: 'M2.5 8.5h2.2l1.6-3.8 2.4 6.6 1.6-2.8h3.2',
    memory: 'M2.5 8.5h2.2l1.6-3.8 2.4 6.6 1.6-2.8h3.2',
    startup: 'M8 2.5v4.5M5 4.6a4.5 4.5 0 1 0 6 0',
    apps: 'M3 3h4v4H3zM9 3h4v4H9zM3 9h4v4H3zM9 9h4v4H9z',
    toolbox: 'M3.5 6.5h9a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1h-9a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1zM6 6.5V5a1 1 0 0 1 1-1h2a1 1 0 0 1 1 1v1.5M2.5 9.5h11',
    capture: 'M3 5.5V4a1 1 0 0 1 1-1h1.5M10.5 3H12a1 1 0 0 1 1 1v1.5M13 10.5V12a1 1 0 0 1-1 1h-1.5M5.5 13H4a1 1 0 0 1-1-1v-1.5M6 8a2 2 0 1 0 4 0 2 2 0 0 0-4 0',
    agents: 'M8 3a1.5 1.5 0 0 1 1.5 1.5v.5H11a1.5 1.5 0 0 1 1.5 1.5v4A1.5 1.5 0 0 1 11 12H5a1.5 1.5 0 0 1-1.5-1.5v-4A1.5 1.5 0 0 1 5 5h1.5v-.5A1.5 1.5 0 0 1 8 3zM6.2 8.5h.01M9.8 8.5h.01',
    sensors: 'M8 10a2 2 0 1 0 0-4 2 2 0 0 0 0 4zM8 2.5v1.3M8 12.2v1.3M2.5 8h1.3M12.2 8h1.3M4.1 4.1l.9.9M11 11l.9.9M11.9 4.1l-.9.9M5 11l-.9.9',
    'audio-guard': 'M3.5 6.5h2.2l2.8-2.3v7.6L5.7 9.5H3.5zM10.8 6a3 3 0 0 1 0 4M12.5 4.5a5 5 0 0 1 0 7',
    debloat: 'M4 5h8M6.5 5V3.5h3V5M5 5l.6 7.5h4.8L11 5',
    downloads: 'M8 3v6.5M5.2 7l2.8 2.8L10.8 7M3.5 12h9',
    restore: 'M3.5 7.5a4.5 4.5 0 1 1 1.3 3.2M3.5 4v3.5H7',
    troubleshoot: 'M9.5 3.5a2.8 2.8 0 0 0-3.7 3.7L3 10l3 3 2.8-2.8a2.8 2.8 0 0 0 3.7-3.7l-1.9 1.9-1.9-.4-.4-1.9 1.2-2.6z',
    health: 'M8 13s-4.5-2.7-4.5-6A2.5 2.5 0 0 1 8 5.2 2.5 2.5 0 0 1 12.5 7c0 3.3-4.5 6-4.5 6z',
    features: 'M4.5 5.5h7M4.5 10.5h7M6 4v3M10 9v3',
    appearance: 'M8 3a5 5 0 1 0 0 10 1.4 1.4 0 0 0 1-2.4c-.3-.3-.1-.9.4-.9H11a2 2 0 0 0 2-2A4.8 4.8 0 0 0 8 3z',
    language: 'M8 2.5a5.5 5.5 0 1 0 0 11 5.5 5.5 0 0 0 0-11zM2.8 8h10.4M8 2.5c1.8 2 1.8 9 0 11M8 2.5c-1.8 2-1.8 9 0 11',
    settings: 'M8 10a2 2 0 1 0 0-4 2 2 0 0 0 0 4zM8 2.5l.8 1.5 1.7.3-.4 1.7 1.2 1.2-1.2 1.2.4 1.7-1.7.3L8 13.5l-.8-1.5-1.7-.3.4-1.7L4.7 8.8l1.2-1.2-.4-1.7 1.7-.3z',
    feedback: 'M3.5 4h9a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1H7l-3.5 2.5V5a1 1 0 0 1 1-1z',
    back: 'M9.8 3.8 5.6 8l4.2 4.2',
    forward: 'M6.2 3.8 10.4 8l-4.2 4.2',
    bell: 'M8 2.8a3.2 3.2 0 0 0-3.2 3.2v2.4L3.6 10h8.8l-1.2-1.6V6A3.2 3.2 0 0 0 8 2.8zM6.8 11.7a1.2 1.2 0 0 0 2.4 0',
    minimize: 'M3.5 8.5h9',
    maximize: 'M4 4h8v8H4z',
    close: 'M4.2 4.2 11.8 11.8M11.8 4.2 4.2 11.8',
    default: 'M4 8a4 4 0 1 0 8 0 4 4 0 0 0-8 0'
  };

  function makeIcon(name, small) {
    var svg = document.createElementNS(SVG_NS, 'svg');
    svg.setAttribute('viewBox', '0 0 16 16');
    svg.setAttribute('fill', 'none');
    svg.setAttribute('stroke', 'currentColor');
    svg.setAttribute('stroke-width', '1.45');
    svg.setAttribute('stroke-linecap', 'round');
    svg.setAttribute('stroke-linejoin', 'round');
    svg.setAttribute('aria-hidden', 'true');
    svg.classList.add('fpm-ico');
    if (small) {
      svg.classList.add('fpm-ico-sm');
    }
    var path = document.createElementNS(SVG_NS, 'path');
    path.setAttribute('d', PATHS[name] || PATHS.default);
    svg.appendChild(path);
    return svg;
  }

  function decorateHeader() {
    var title = document.querySelector('.app-title');
    if (title && !title.querySelector('.fpm-brand-dot')) {
      var dot = document.createElement('span');
      dot.className = 'fpm-brand-dot';
      dot.setAttribute('aria-hidden', 'true');
      dot.textContent = 'F';
      title.insertBefore(dot, title.firstChild);
    }
    var map = [
      ['back', 'back', true],
      ['forward', 'forward', true],
      ['notifications-button', 'bell', true],
      ['minimize', 'minimize', true],
      ['maximize', 'maximize', true],
      ['close', 'close', true]
    ];
    map.forEach(function (entry) {
      var btn = document.getElementById(entry[0]);
      if (!btn || btn.querySelector('.fpm-ico')) {
        return;
      }
      var badge = btn.querySelector('#notifications-badge');
      btn.textContent = '';
      btn.appendChild(makeIcon(entry[1], entry[2]));
      if (badge) {
        btn.appendChild(badge);
      }
    });
  }

  S.makeIcon = makeIcon;
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', decorateHeader);
  } else {
    decorateHeader();
  }
})();
