// SPDX-License-Identifier: GPL-3.0-or-later
// Smart Folder Organizer card module (v11 B1): builds its DOM with textContent only.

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
    if (!content || document.getElementById('organizer-card')) {
      return;
    }
    var section = el('section', {
      className: 'card',
      id: 'organizer-card',
      'aria-labelledby': 'organizer-heading',
      hidden: ''
    });
    var head = el('div', { className: 'card-head' });
    head.appendChild(el('h2', { id: 'organizer-heading' }, 'Smart folder organizer'));
    section.appendChild(head);
    section.appendChild(el('p', { className: 'subtitle' },
      'Sort loose files inside one folder into Documents, Images, Videos, Audio, Archives, Installers, Code, and Other. Preview first — every move can be undone.'));

    var controls = el('div', { className: 'inline-controls' });
    controls.appendChild(el('input', {
      id: 'organizer-folder',
      className: 'organizer-folder',
      type: 'text',
      placeholder: 'Folder path (e.g. C:\\Users\\You\\Downloads)',
      'aria-label': 'Folder path to organize'
    }));
    controls.appendChild(el('button', { id: 'organizer-preview', type: 'button' }, 'Preview'));
    controls.appendChild(el('button', { id: 'organizer-apply', type: 'button', disabled: '' }, 'Organize'));
    controls.appendChild(el('button', { id: 'organizer-undo', type: 'button', disabled: '' }, 'Undo last'));
    section.appendChild(controls);
    section.appendChild(el('p', { id: 'organizer-status', className: 'status', role: 'status' },
      'Choose a folder and click Preview.'));
    section.appendChild(el('ul', { id: 'organizer-preview-list', className: 'cleanup-rows' }));

    var anchor = document.getElementById('cleanup-card');
    content.insertBefore(section, anchor || null);
  }

  build();
})();
