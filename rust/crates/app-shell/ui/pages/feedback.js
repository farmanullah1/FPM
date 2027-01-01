// SPDX-License-Identifier: GPL-3.0-or-later
// Feedback page module (v11 B1): builds its card DOM with textContent only.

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

  function row(labelText, forId, control) {
    var wrap = el('div', { className: 'row' });
    wrap.appendChild(el('label', { for: forId }, labelText));
    wrap.appendChild(control);
    return wrap;
  }

  function build() {
    var content = document.getElementById('content');
    if (!content || document.getElementById('feedback-card')) {
      return;
    }
    var section = el('section', {
      className: 'card',
      id: 'feedback-card',
      'aria-labelledby': 'feedback-heading',
      hidden: ''
    });
    section.appendChild(el('h2', { id: 'feedback-heading' }, 'Feedback'));
    section.appendChild(el('p', { className: 'subtitle' },
      'A local form and a redacted diagnostic preview. FPM writes a Markdown bundle under its data folder; nothing is uploaded.'));
    section.appendChild(el('p', { id: 'feedback-report-hint', className: 'note' }));

    section.appendChild(row('Problem type', 'feedback-problem',
      el('select', { id: 'feedback-problem', 'aria-label': 'Problem type' })));
    section.appendChild(row('Summary', 'feedback-summary',
      el('input', { id: 'feedback-summary', type: 'text', maxlength: '200', autocomplete: 'off' })));
    section.appendChild(row('What happened', 'feedback-description',
      el('textarea', { id: 'feedback-description', rows: '4' })));

    var diag = el('input', { id: 'feedback-diagnostics', type: 'checkbox', checked: '' });
    section.appendChild(row('Include redacted diagnostic summary', 'feedback-diagnostics', diag));
    section.appendChild(el('h3', {}, 'Redacted diagnostic preview'));
    section.appendChild(el('pre', {
      id: 'feedback-preview',
      className: 'feedback-preview',
      'aria-label': 'Redacted diagnostic preview'
    }));
    section.appendChild(row('Screenshot path (optional)', 'feedback-screenshot',
      el('input', {
        id: 'feedback-screenshot',
        type: 'text',
        autocomplete: 'off',
        spellcheck: 'false'
      })));
    section.appendChild(el('p', { id: 'feedback-screenshot-hint', className: 'note' }));
    section.appendChild(el('p', { id: 'feedback-screenshot-text', className: 'status', role: 'status' }));

    var actions = el('div', { className: 'dialog-actions' });
    actions.appendChild(el('button', { id: 'feedback-save', type: 'button', disabled: '' }, 'Save local bundle'));
    actions.appendChild(el('button', { id: 'feedback-issue', type: 'button', disabled: '' }, 'Open GitHub issue'));
    section.appendChild(actions);
    section.appendChild(el('p', { id: 'feedback-status', className: 'status', role: 'status' }));
    section.appendChild(el('p', { id: 'feedback-bundle', className: 'note' }));
    content.appendChild(section);
  }

  build();
})();
