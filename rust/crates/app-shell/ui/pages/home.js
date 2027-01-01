// SPDX-License-Identifier: GPL-3.0-or-later
// Home page cards module (v11 B1): PC boost, quick capture and tips. textContent only.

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

  function row(children) {
    var wrap = el('div', { className: 'row' });
    children.forEach(function (child) { wrap.appendChild(child); });
    return wrap;
  }

  function button(id, text, disabled) {
    var attrs = { id: id, type: 'button' };
    if (disabled) { attrs.disabled = ''; }
    return el('button', attrs, text);
  }

  function card(id, headingId, heading) {
    var section = el('section', {
      className: 'card',
      id: id,
      'aria-labelledby': headingId,
      hidden: ''
    });
    var head = el('div', { className: 'card-head' });
    head.appendChild(el('h2', { id: headingId }, heading));
    section.appendChild(head);
    return section;
  }

  function buildBoost() {
    var section = el('section', {
      className: 'card',
      id: 'boost-card',
      'aria-labelledby': 'boost-heading',
      hidden: ''
    });
    var top = el('div', { className: 'row' });
    top.appendChild(el('h2', { id: 'boost-heading' }, 'PC boost'));
    top.appendChild(el('label', { for: 'boost-smart', id: 'boost-smart-label' }, 'Smart boost'));
    top.appendChild(el('input', { id: 'boost-smart', type: 'checkbox' }));
    section.appendChild(top);
    section.appendChild(el('p', { id: 'boost-status', className: 'status', role: 'status' },
      '0 KB of temporary files released so far.'));
    section.appendChild(el('p', { id: 'boost-smart-message', className: 'note' }));

    var tiles = el('div', { className: 'boost-tiles' });
    var memory = el('div', { className: 'boost-tile' });
    memory.appendChild(el('strong', { id: 'boost-memory-value' }, 'Unavailable'));
    memory.appendChild(el('span', { id: 'boost-memory-label', className: 'cleanup-meta' }, 'Memory usage'));
    memory.appendChild(el('progress', {
      id: 'boost-memory-bar',
      max: '100',
      value: '0',
      'aria-label': 'Memory load'
    }));
    tiles.appendChild(memory);
    var temp = el('div', { className: 'boost-tile' });
    temp.appendChild(el('strong', { id: 'boost-temp-value' }, '0 B'));
    temp.appendChild(el('span', { id: 'boost-temp-label', className: 'cleanup-meta' }, 'Temporary files'));
    tiles.appendChild(temp);
    section.appendChild(tiles);

    var consent = el('div', { id: 'boost-consent', className: 'cleanup-approval', hidden: '' });
    consent.appendChild(el('h3', { id: 'boost-consent-title' }, 'Temporary-file consent'));
    consent.appendChild(el('p', { id: 'boost-consent-text', className: 'status', role: 'status' }));
    var remember = el('div', { className: 'row' });
    remember.appendChild(el('label', { for: 'boost-remember', id: 'boost-remember-label' },
      "Don't ask again for safe temp files"));
    remember.appendChild(el('input', { id: 'boost-remember', type: 'checkbox' }));
    consent.appendChild(remember);
    var consentActions = el('div', { className: 'inline-controls' });
    consentActions.appendChild(button('boost-allow', 'Release safe temp files'));
    consentActions.appendChild(button('boost-skip', 'Skip temp files this time'));
    consentActions.appendChild(button('boost-cancel', 'Cancel Boost consent'));
    consent.appendChild(consentActions);
    section.appendChild(consent);

    var actions = el('div', { className: 'inline-controls' });
    actions.appendChild(button('boost-button', 'Boost'));
    section.appendChild(actions);
    section.appendChild(el('p', { id: 'boost-result-line', className: 'note' },
      'Nothing has been optimised yet.'));
    section.appendChild(el('p', { id: 'boost-result-detail', className: 'note', hidden: '' }));
    section.appendChild(el('p', { id: 'boost-notice', className: 'status', role: 'status' }));
    section.appendChild(el('p', { id: 'boost-choice', className: 'note' }));
    return section;
  }

  function buildCapture() {
    var section = card('home-capture-card', 'home-capture-heading', 'Capture & Act');
    section.appendChild(el('p', { className: 'subtitle' },
      'Capture a region, clean text, convert units, pick colors and more.'));
    section.appendChild(el('p', { id: 'home-capture-shortcut', className: 'note' }));
    var actions = el('div', { className: 'row' });
    actions.appendChild(button('home-capture-open', 'Open Capture & Act'));
    section.appendChild(actions);
    return section;
  }

  function buildTips() {
    var section = card('tips-card', 'tips-heading', 'Tip');
    var head = section.firstChild;
    head.appendChild(button('tips-close', 'Hide tips'));
    head.lastChild.setAttribute('aria-label', 'Hide tips on Home');
    section.appendChild(el('h3', { id: 'tips-title' }));
    section.appendChild(el('p', { id: 'tips-body', className: 'subtitle' }));
    var actions = el('div', { className: 'dialog-actions' });
    actions.appendChild(button('tips-link', ''));
    actions.appendChild(button('tips-next', 'Next tip'));
    section.appendChild(actions);
    return section;
  }

  function build() {
    var content = document.getElementById('content');
    if (!content || document.getElementById('boost-card')) {
      return;
    }
    var anchor = document.getElementById('sensors-card');
    content.insertBefore(buildBoost(), anchor || null);
    content.insertBefore(buildCapture(), anchor || null);
    content.insertBefore(buildTips(), anchor || null);
  }

  build();
})();
