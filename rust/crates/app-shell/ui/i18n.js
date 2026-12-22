// SPDX-License-Identifier: GPL-3.0-or-later
// Language application (card V10-R1-10): text lookup, plural forms, static translations,
// RTL direction and the draft-translation banner. All text comes from Rust shell state.

(function () {
  'use strict';

  var S = window.FpmShell;
  var state = S.state;

  function t(key, fallback) {
    var strings = state.i18n && state.i18n.strings;
    if (strings && Object.prototype.hasOwnProperty.call(strings, key)) {
      return strings[key];
    }
    return fallback !== undefined ? fallback : key;
  }

  function tPlural(key, count) {
    var pluralKey = key + (count === 1 ? '.one' : '.other');
    var text = t(pluralKey, '');
    if (!text) {
      text = key + ' ' + count;
    }
    return text.replace(/\{0\}|\{count\}/g, String(count));
  }

  function applyStatic() {
    var nodes = document.querySelectorAll('[data-i18n]');
    for (var i = 0; i < nodes.length; i++) {
      var key = nodes[i].getAttribute('data-i18n');
      nodes[i].textContent = t(key, nodes[i].textContent);
    }
    var ariaNodes = document.querySelectorAll('[data-i18n-aria]');
    for (var j = 0; j < ariaNodes.length; j++) {
      var ariaKey = ariaNodes[j].getAttribute('data-i18n-aria');
      var text = t(ariaKey, ariaNodes[j].getAttribute('aria-label') || '');
      ariaNodes[j].setAttribute('aria-label', text);
      if (ariaNodes[j].hasAttribute('title')) {
        ariaNodes[j].setAttribute('title', text);
      }
    }
  }

  function applyLanguage(i18n) {
    if (!i18n) {
      return;
    }
    state.i18n = i18n;
    var rtl = i18n.rtl === true;
    var language = i18n.language || 'en';
    S.el.root.lang = language;
    S.el.root.dir = rtl ? 'rtl' : 'ltr';
    applyStatic();
    var banner = document.getElementById('draft-banner');
    if (banner) {
      var show = i18n.needsReview === true;
      banner.hidden = !show;
      banner.textContent = show ? t('Shell_DraftNotice', 'Draft translation') : '';
    }
    if (typeof S.renderLanguages === 'function') {
      S.renderLanguages();
    }
  }

  S.t = t;
  S.tPlural = tPlural;
  S.applyLanguage = applyLanguage;
})();
