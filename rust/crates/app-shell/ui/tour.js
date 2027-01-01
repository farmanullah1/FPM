// SPDX-License-Identifier: GPL-3.0-or-later
// Guided coach-mark tour (port of .NET TourOverlay and MainWindow.Tour): dims the page,
// outlines one anchor and steps through the nine catalog entries from Rust.

(function () {
  'use strict';

  var S = window.FpmShell;
  var state = S.state;

  var overlay = null;
  var scrim = null;
  var ring = null;
  var card = null;
  var progress = null;
  var title = null;
  var body = null;
  var dots = null;
  var backBtn = null;
  var skipBtn = null;
  var nextBtn = null;

  var steps = [];
  var index = 0;
  var direction = 1;
  var open = false;
  var startPage = 'home';
  var unavailable = {};
  var lastFocus = null;
  var currentAnchor = null;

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
    overlay = make('div', 'tour-overlay');
    overlay.id = 'tour-overlay';
    overlay.hidden = true;
    overlay.setAttribute('role', 'dialog');
    overlay.setAttribute('aria-modal', 'true');
    overlay.setAttribute('aria-labelledby', 'tour-title');

    scrim = make('div', 'tour-scrim');
    scrim.setAttribute('aria-hidden', 'true');
    overlay.appendChild(scrim);

    ring = make('div', 'tour-ring');
    ring.hidden = true;
    ring.setAttribute('aria-hidden', 'true');
    overlay.appendChild(ring);

    card = make('section', 'tour-card panel');
    card.id = 'tour-card';
    card.tabIndex = -1;
    card.setAttribute('aria-labelledby', 'tour-title');
    card.setAttribute('aria-describedby', 'tour-body');
    progress = make('p', 'tour-progress', 'tour-progress');
    title = make('h2', 'tour-title', 'tour-title');
    body = make('p', 'tour-body', 'tour-body');
    dots = make('div', 'tour-dots', 'tour-dots');
    dots.setAttribute('aria-hidden', 'true');
    card.appendChild(progress);
    card.appendChild(title);
    card.appendChild(body);
    card.appendChild(dots);

    var actions = make('div', 'tour-actions');
    backBtn = make('button', '', 'tour-back', 'Back');
    backBtn.type = 'button';
    skipBtn = make('button', '', 'tour-skip', 'Skip');
    skipBtn.type = 'button';
    nextBtn = make('button', 'tour-primary', 'tour-next', 'Next');
    nextBtn.type = 'button';
    actions.appendChild(backBtn);
    actions.appendChild(make('span', 'tour-spacer'));
    actions.appendChild(skipBtn);
    actions.appendChild(nextBtn);
    card.appendChild(actions);
    overlay.appendChild(card);
    document.body.appendChild(overlay);

    backBtn.addEventListener('click', function () { move(-1); });
    skipBtn.addEventListener('click', function () { close(); });
    nextBtn.addEventListener('click', function () { move(1); });
  }

  function isVisible(node) {
    if (!node || node.closest('[hidden]')) {
      return false;
    }
    var rect = node.getBoundingClientRect();
    return rect.width > 0 && rect.height > 0;
  }

  function findNavAnchor(key) {
    var nodes = document.querySelectorAll(
      '#rail [data-page-key], #page-subnav [data-page-key], #compact-bar [data-page-key]'
    );
    for (var i = 0; i < nodes.length; i += 1) {
      if (nodes[i].dataset.pageKey === key && isVisible(nodes[i])) {
        return nodes[i];
      }
    }
    return null;
  }

  function findAnchor(key) {
    var fixed = {
      boost: 'boost-card',
      health: 'home-health-tile',
      'deep-cleanup': 'home-cleanup-tile',
      search: 'titlebar-search'
    };
    if (fixed[key]) {
      var node = document.getElementById(fixed[key]);
      return isVisible(node) ? node : null;
    }
    if (key === 'storage') {
      var cleanup = document.getElementById('cleanup-card');
      if (isVisible(cleanup)) { return cleanup; }
    }
    if (key === 'settings') {
      var navSettings = findNavAnchor('settings');
      if (navSettings) { return navSettings; }
    }
    var nav = findNavAnchor(key);
    if (nav) {
      return nav;
    }
    var cardNode = document.getElementById(key + '-card');
    return isVisible(cardNode) ? cardNode : null;
  }

  function nextAvailable(from, dir) {
    var i = from + dir;
    while (i >= 0 && i < steps.length) {
      if (!unavailable[steps[i].anchorKey]) {
        return i;
      }
      i += dir;
    }
    return -1;
  }

  function renderStep() {
    var step = steps[index];
    if (!step) {
      close();
      return;
    }
    progress.textContent = 'Step ' + (index + 1) + ' of ' + steps.length;
    title.dataset.stepId = step.id;
    title.textContent = step.title;
    body.textContent = step.body;
    backBtn.disabled = index === 0;
    nextBtn.textContent = index === steps.length - 1 ? 'Finish' : 'Next';

    while (dots.firstChild) {
      dots.removeChild(dots.firstChild);
    }
    for (var i = 0; i < steps.length; i += 1) {
      var dot = make('span', 'tour-dot' + (i === index ? ' tour-dot-active' : ''));
      dots.appendChild(dot);
    }

    currentAnchor = null;
    ring.hidden = true;
    scrim.hidden = false;
    card.style.left = '12px';
    card.style.top = '72px';

    if (step.pageKey && state.currentKey !== S.normalizeKey(step.pageKey)) {
      S.navigate(step.pageKey);
    }
    window.requestAnimationFrame(function () {
      window.requestAnimationFrame(placeStep);
    });
  }

  function placeStep() {
    if (!open || !steps[index] || steps[index].id !== title.dataset.stepId) {
      return;
    }
    var step = steps[index];
    var anchor = findAnchor(step.anchorKey);
    if (!anchor) {
      if (!unavailable[step.anchorKey]) {
        unavailable[step.anchorKey] = true;
        var next = nextAvailable(index, direction);
        if (next < 0) {
          close();
          return;
        }
        index = next;
        renderStep();
        return;
      }
      close();
      return;
    }

    currentAnchor = anchor;
    anchor.scrollIntoView({ block: 'center', inline: 'nearest' });
    var rect = anchor.getBoundingClientRect();
    var pad = 6;
    var left = Math.max(0, rect.left - pad);
    var top = Math.max(0, rect.top - pad);
    var width = Math.min(window.innerWidth, rect.width + pad * 2);
    var height = Math.min(window.innerHeight, rect.height + pad * 2);

    scrim.hidden = true;
    ring.hidden = false;
    ring.style.left = left + 'px';
    ring.style.top = top + 'px';
    ring.style.width = width + 'px';
    ring.style.height = height + 'px';

    var cardWidth = card.offsetWidth || 340;
    var cardHeight = card.offsetHeight || 190;
    var margin = 12;
    var cardLeft = left + (width - cardWidth) / 2;
    cardLeft = Math.min(Math.max(cardLeft, margin), Math.max(margin, window.innerWidth - cardWidth - margin));
    var cardTop = top + height + 14;
    if (cardTop + cardHeight > window.innerHeight - margin) {
      cardTop = top - cardHeight - 14;
    }
    cardTop = Math.min(Math.max(cardTop, margin), Math.max(margin, window.innerHeight - cardHeight - margin));
    card.style.left = cardLeft + 'px';
    card.style.top = cardTop + 'px';
    card.focus({ preventScroll: true });
  }

  function move(dir) {
    if (!open) {
      return;
    }
    direction = dir;
    if (dir > 0 && index >= steps.length - 1) {
      close();
      return;
    }
    var next = nextAvailable(index, dir);
    if (next < 0) {
      if (dir > 0) {
        close();
      }
      return;
    }
    index = next;
    renderStep();
  }

  function close() {
    if (!open) {
      return;
    }
    open = false;
    overlay.hidden = true;
    ring.hidden = true;
    currentAnchor = null;
    if (startPage && state.currentKey !== S.normalizeKey(startPage)) {
      S.navigate(startPage);
    }
    if (lastFocus && typeof lastFocus.focus === 'function' && document.contains(lastFocus)) {
      try { lastFocus.focus(); } catch (err) { /* focus target is gone */ }
    }
  }

  function start() {
    if (open) {
      return;
    }
    if (typeof S.closeOverlays === 'function') {
      S.closeOverlays();
    }
    S.tauriInvoke('tour_steps')
      .then(function (json) {
        var data = JSON.parse(json);
        if (!data || !data.steps || data.steps.length === 0) {
          throw new Error('The tour catalog is empty.');
        }
        ensureOverlay();
        steps = data.steps;
        index = 0;
        direction = 1;
        open = true;
        unavailable = {};
        startPage = state.currentKey;
        lastFocus = document.activeElement;
        overlay.hidden = false;
        renderStep();
      })
      .catch(function (err) {
        if (typeof S.showToast === 'function') {
          S.showToast('Guided tour unavailable: ' + err, { kind: 'info' });
        }
      });
  }

  document.addEventListener('keydown', function (event) {
    if (!open) {
      return;
    }
    var key = event.key;
    if (key === 'Escape') {
      event.preventDefault();
      event.stopImmediatePropagation();
      close();
    } else if (key === 'ArrowRight' || key === 'ArrowDown') {
      event.preventDefault();
      event.stopImmediatePropagation();
      move(1);
    } else if (key === 'ArrowLeft' || key === 'ArrowUp') {
      event.preventDefault();
      event.stopImmediatePropagation();
      move(-1);
    } else if (key === 'Enter' && event.target !== nextBtn && event.target !== backBtn && event.target !== skipBtn) {
      event.preventDefault();
      event.stopImmediatePropagation();
      move(1);
    } else if (key === 'Tab') {
      event.preventDefault();
      event.stopImmediatePropagation();
      var buttons = [backBtn, skipBtn, nextBtn].filter(function (b) { return !b.disabled; });
      var at = buttons.indexOf(document.activeElement);
      var step = event.shiftKey ? -1 : 1;
      var target = buttons[(at + step + buttons.length) % buttons.length] || card;
      target.focus();
    }
  }, true);

  S.startTour = start;
  S.tourOpen = function () { return open; };
  S.closeTour = close;
})();
