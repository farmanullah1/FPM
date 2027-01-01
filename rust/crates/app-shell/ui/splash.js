// SPDX-License-Identifier: GPL-3.0-or-later
// Launch splash overlay (port of .NET SplashWindow and SplashTiming): visible at least 600 ms,
// capped at 3 s, optional first-run welcome badge, click or Esc skips.

(function () {
  'use strict';

  var S = window.FpmShell;
  var MIN_VISIBLE_MS = 600;
  var MAX_VISIBLE_MS = 3000;
  var FADE_MS = 220;
  var overlay = null;
  var open = false;
  var closing = false;
  var timer = null;
  var limitTimer = null;

  function make(tag, className, id, text) {
    var node = document.createElement(tag);
    if (className) { node.className = className; }
    if (id) { node.id = id; }
    if (text !== undefined) { node.textContent = text; }
    return node;
  }

  function ensureOverlay() {
    if (overlay) {
      return;
    }
    overlay = make('div', 'splash-overlay');
    overlay.id = 'splash-overlay';
    overlay.hidden = true;
    overlay.tabIndex = -1;
    overlay.setAttribute('role', 'status');
    overlay.setAttribute('aria-label', 'FPM is starting');

    var card = make('div', 'splash-card');
    var accent = make('div', 'splash-accent');
    accent.setAttribute('aria-hidden', 'true');
    card.appendChild(accent);

    var logo = document.createElement('img');
    logo.className = 'splash-logo';
    logo.src = 'icons/light/brand.logo.svg';
    logo.alt = '';
    logo.setAttribute('aria-hidden', 'true');
    card.appendChild(logo);

    card.appendChild(make('h1', 'splash-title', 'splash-title', 'FPM'));
    card.appendChild(make('p', 'splash-version', 'splash-version', ''));
    var welcome = make('p', 'splash-welcome', 'splash-welcome', 'Welcome — setting things up.');
    welcome.hidden = true;
    card.appendChild(welcome);
    card.appendChild(make('p', 'splash-status', 'splash-status', 'Ready'));
    overlay.appendChild(card);
    document.body.appendChild(overlay);

    overlay.addEventListener('click', skip);
  }

  function finishClose() {
    if (!open) {
      return;
    }
    open = false;
    closing = false;
    if (timer) {
      window.clearTimeout(timer);
      timer = null;
    }
    if (limitTimer) {
      window.clearTimeout(limitTimer);
      limitTimer = null;
    }
    if (overlay) {
      overlay.hidden = true;
      overlay.classList.remove('splash-closing');
    }
  }

  function close() {
    if (!open || closing) {
      return;
    }
    closing = true;
    if (timer) {
      window.clearTimeout(timer);
      timer = null;
    }
    if (limitTimer) {
      window.clearTimeout(limitTimer);
      limitTimer = null;
    }
    var reduced = document.documentElement.classList.contains('reduced');
    if (reduced || typeof overlay.animate !== 'function') {
      finishClose();
      return;
    }
    overlay.classList.add('splash-closing');
    timer = window.setTimeout(finishClose, FADE_MS);
  }

  function skip() {
    close();
  }

  document.addEventListener('keydown', function (event) {
    if (open && event.key === 'Escape') {
      event.preventDefault();
      event.stopImmediatePropagation();
      close();
    }
  }, true);

  function show(splash) {
    if (open || closing) {
      return;
    }
    if (!splash || splash.show !== true) {
      return;
    }
    ensureOverlay();
    document.getElementById('splash-version').textContent = 'Version ' + (splash.version || '');
    document.getElementById('splash-welcome').hidden = splash.firstRun !== true;
    overlay.hidden = false;
    overlay.focus({ preventScroll: true });
    open = true;

    var elapsed = typeof performance.now === 'function' ? performance.now() : MIN_VISIBLE_MS;
    var wait = Math.max(0, MIN_VISIBLE_MS - elapsed);
    timer = window.setTimeout(close, wait);
    limitTimer = window.setTimeout(close, MAX_VISIBLE_MS);
  }

  S.showSplash = show;
  S.splashOpen = function () { return open; };
  S.closeSplash = close;
})();
