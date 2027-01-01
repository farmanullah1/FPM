// SPDX-License-Identifier: GPL-3.0-or-later
// Home page cards module (v11 B2): tips, PC boost, quick actions, one-click cleanup,
// quick capture and the live overview values. textContent only.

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

  function button(id, text, disabled) {
    var attrs = { id: id, type: 'button' };
    if (disabled) { attrs.disabled = ''; }
    return el('button', attrs, text);
  }

  function icon(key) {
    return el('span', { className: 'home-ico', 'data-icon': key, 'aria-hidden': 'true' });
  }

  function buildBoost() {
    var section = el('section', {
      className: 'card home-boost',
      id: 'boost-card',
      'aria-labelledby': 'boost-heading',
      hidden: ''
    });
    var top = el('div', { className: 'home-card-head' });
    var titleWrap = el('div', { className: 'home-card-title' });
    titleWrap.appendChild(icon('boost'));
    titleWrap.appendChild(el('h2', { id: 'boost-heading' }, 'PC boost'));
    top.appendChild(titleWrap);
    var smart = el('label', { className: 'home-smart', for: 'boost-smart' });
    smart.appendChild(el('span', { id: 'boost-smart-label' }, 'Smart boost'));
    smart.appendChild(el('input', { id: 'boost-smart', type: 'checkbox' }));
    top.appendChild(smart);
    section.appendChild(top);
    section.appendChild(el('p', { id: 'boost-status', className: 'status', role: 'status' },
      '0 KB of temporary files released so far.'));
    section.appendChild(el('p', { id: 'boost-smart-message', className: 'note home-link-note' }));
    var smartLink = el('div', { className: 'home-link-row' });
    var setSmart = el('button', {
      id: 'boost-smart-settings',
      type: 'button',
      className: 'link-button'
    }, 'Set Smart boost \u203a');
    setSmart.addEventListener('click', function () {
      if (window.FpmShell) { window.FpmShell.navigate('settings'); }
    });
    smartLink.appendChild(setSmart);
    section.appendChild(smartLink);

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

    section.appendChild(el('div', { id: 'boost-sensors-slot' }));

    var metrics = el('div', { className: 'home-metrics' });
    var memory = el('div', { className: 'home-metric' });
    memory.appendChild(el('span', { className: 'home-metric-bar', 'aria-hidden': 'true' }));
    var memoryBody = el('div', { className: 'home-metric-body' });
    memoryBody.appendChild(el('strong', { id: 'boost-memory-value' }, 'Unavailable'));
    memoryBody.appendChild(el('span', { id: 'boost-memory-label', className: 'cleanup-meta' }, 'Memory usage'));
    memoryBody.appendChild(el('progress', {
      id: 'boost-memory-bar',
      max: '100',
      value: '0',
      'aria-label': 'Memory load'
    }));
    memory.appendChild(memoryBody);
    metrics.appendChild(memory);
    var temp = el('div', { className: 'home-metric' });
    temp.appendChild(el('span', { className: 'home-metric-bar', 'aria-hidden': 'true' }));
    var tempBody = el('div', { className: 'home-metric-body' });
    tempBody.appendChild(el('strong', { id: 'boost-temp-value' }, '0 B'));
    tempBody.appendChild(el('span', { id: 'boost-temp-label', className: 'cleanup-meta' }, 'Temporary files'));
    temp.appendChild(tempBody);
    metrics.appendChild(temp);
    section.appendChild(metrics);

    var actions = el('div', { className: 'home-boost-actions' });
    actions.appendChild(button('boost-button', 'Boost'));
    var cleanAll = button('home-clean-everything', 'Clean Everything');
    cleanAll.addEventListener('click', function () {
      if (window.FpmShell) { window.FpmShell.navigate('storage'); }
    });
    actions.appendChild(cleanAll);
    section.appendChild(actions);
    section.appendChild(el('p', { id: 'boost-result-line', className: 'note' },
      'Nothing has been optimised yet.'));
    section.appendChild(el('p', { id: 'boost-result-detail', className: 'note', hidden: '' }));
    section.appendChild(el('p', { id: 'boost-notice', className: 'status', role: 'status' }));
    section.appendChild(el('p', { id: 'boost-choice', className: 'note home-choice' }));
    return section;
  }

  function actionTile(id, iconKey, title, subtitleId, subtitleText, statusId, statusText) {
    var tile = el('button', { id: id, type: 'button', className: 'home-action' });
    var head = el('span', { className: 'home-action-head' });
    head.appendChild(el('strong', {}, title));
    var icoWrap = el('span', { className: 'home-action-ico' });
    icoWrap.appendChild(icon(iconKey));
    icoWrap.appendChild(el('span', { className: 'home-action-chevron', 'aria-hidden': 'true' }, '\u203a'));
    head.appendChild(icoWrap);
    tile.appendChild(head);
    var sub = el('span', { className: 'home-action-sub' });
    if (subtitleId) {
      sub.setAttribute('id', subtitleId);
    }
    sub.textContent = subtitleText;
    tile.appendChild(sub);
    if (statusId) {
      tile.appendChild(el('strong', { id: statusId, className: 'home-action-status' }, statusText));
    }
    return tile;
  }

  function buildQuick() {
    var grid = el('div', { id: 'home-quick-grid', className: 'home-quick' });
    var health = actionTile('home-health-tile', 'healthcheck', 'Health check', null, '', 'home-health-last', 'Check now');
    health.insertBefore(el('span', { className: 'home-action-cap' }, 'Protection & updates'), health.children[1]);
    health.addEventListener('click', function () {
      var card = document.getElementById('health-check-card');
      var run = document.getElementById('health-check-run');
      if (card) {
        card.scrollIntoView({ behavior: 'smooth', block: 'start' });
      }
      if (run) { run.focus(); }
    });
    grid.appendChild(health);

    var process = actionTile('home-process-tile', 'process', 'Process', null, 'Running now',
      'home-process-count', 'In progress \u00b7 -');
    process.addEventListener('click', function () {
      if (window.FpmShell) { window.FpmShell.navigate('process'); }
    });
    grid.appendChild(process);

    var cleanup = actionTile('home-cleanup-tile', 'cleanup', 'Deep cleanup', 'home-disk-label',
      'Local Disk (C:)', 'home-disk-usage', '-');
    cleanup.appendChild(el('progress', {
      id: 'home-disk-bar', className: 'home-action-progress', max: '100', value: '0',
      'aria-label': 'System drive used percent'
    }));
    cleanup.addEventListener('click', function () {
      if (window.FpmShell) { window.FpmShell.navigate('storage'); }
    });
    grid.appendChild(cleanup);

    var startup = actionTile('home-startup-tile', 'startup', 'Startup', null,
      'Manage startup apps in system settings');
    startup.addEventListener('click', function () {
      if (window.FpmShell) { window.FpmShell.navigate('startup'); }
    });
    grid.appendChild(startup);
    return grid;
  }

  function buildCleanup() {
    var section = el('section', {
      className: 'card home-cleanup',
      id: 'home-cleanup-card',
      'aria-labelledby': 'home-cleanup-heading'
    });
    var head = el('div', { className: 'home-cleanup-head' });
    var title = el('div', { className: 'home-card-title' });
    title.appendChild(icon('oneclick'));
    var text = el('div', {});
    text.appendChild(el('h2', { id: 'home-cleanup-heading' }, 'One-Click Cleanup'));
    text.appendChild(el('p', { className: 'note' }, 'Scan, review and clean supported junk'));
    title.appendChild(text);
    head.appendChild(title);
    var scan = button('home-cleanup-scan', 'Scan & review');
    scan.addEventListener('click', function () {
      if (!window.FpmShell) { return; }
      window.FpmShell.navigate('storage');
      var run = document.getElementById('cleanup-scan');
      if (run) { run.click(); }
    });
    head.appendChild(scan);
    section.appendChild(head);

    var chips = el('div', { className: 'home-chips' });
    var memory = button('home-memory-chip', 'Memory -');
    memory.className = 'home-chip';
    memory.addEventListener('click', function () {
      if (!window.FpmShell) { return; }
      window.FpmShell.navigate('process');
      var tab = document.getElementById('process-tab-memory');
      if (tab) { tab.click(); }
    });
    chips.appendChild(memory);
    var disk = button('home-disk-chip', 'Disk -');
    disk.className = 'home-chip';
    disk.addEventListener('click', function () {
      if (window.FpmShell) { window.FpmShell.navigate('storage'); }
    });
    chips.appendChild(disk);
    chips.appendChild(el('span', { className: 'note' }, 'Nothing is removed without review.'));
    section.appendChild(chips);
    return section;
  }

  function buildCapture() {
    var section = el('section', {
      className: 'card home-capture',
      id: 'home-capture-card',
      'aria-labelledby': 'home-capture-heading'
    });
    var left = el('div', { className: 'home-card-title' });
    left.appendChild(icon('circletoact'));
    var text = el('div', {});
    text.appendChild(el('h2', { id: 'home-capture-heading' }, 'Quick capture'));
    text.appendChild(el('p', { className: 'note' }, 'Screenshot every monitor to Pictures'));
    text.appendChild(el('p', { id: 'home-capture-shortcut', className: 'note' }));
    left.appendChild(text);
    section.appendChild(left);
    var capture = el('button', {
      id: 'home-capture-open',
      type: 'button',
      className: 'home-outline-gold'
    }, 'Capture');
    section.appendChild(capture);
    return section;
  }

  function buildTips() {
    var section = el('section', {
      className: 'card home-tips span-all',
      id: 'tips-card',
      'aria-labelledby': 'tips-heading'
    });
    var icoBox = el('span', { className: 'home-tips-ico' });
    icoBox.appendChild(icon('tips'));
    icoBox.appendChild(el('span', { className: 'home-tips-dot', 'aria-hidden': 'true' }));
    section.appendChild(icoBox);
    var body = el('div', { className: 'home-tips-body' });
    body.appendChild(el('h2', { id: 'tips-heading', className: 'visually-hidden' }, 'Tip'));
    body.appendChild(el('h3', { id: 'tips-title' }));
    body.appendChild(el('p', { id: 'tips-body', className: 'note' }));
    var actions = el('div', { className: 'home-tips-actions' });
    actions.appendChild(el('button', { id: 'tips-link', type: 'button', className: 'link-button' }, ''));
    var dots = el('span', { id: 'tips-dots', className: 'tips-dots', 'aria-hidden': 'true' });
    for (var i = 0; i < 3; i += 1) {
      dots.appendChild(el('span', { id: 'tips-dot-' + i, className: 'tips-dot' }));
    }
    actions.appendChild(dots);
    actions.appendChild(button('tips-prev', '\u2039'));
    actions.appendChild(button('tips-next', '\u203a'));
    body.appendChild(actions);
    section.appendChild(body);
    var close = button('tips-close', '\u2715');
    close.className = 'home-tips-close';
    close.setAttribute('aria-label', 'Hide tips on Home');
    section.appendChild(close);
    return section;
  }

  function enhanceIcons() {
    var S = window.FpmShell;
    if (!S || typeof S.makeIcon !== 'function') {
      return;
    }
    Array.prototype.slice.call(document.querySelectorAll('.home-ico, .sensor-ico[data-icon]')).forEach(function (slot) {
      if (!slot.dataset.icon) { return; }
      slot.appendChild(S.makeIcon(slot.dataset.icon, false));
    });
  }

  var overviewBusy = false;
  var overviewLoaded = false;

  function setText(id, text) {
    var node = document.getElementById(id);
    if (node) { node.textContent = text; }
  }

  function loadOverview() {
    var S = window.FpmShell;
    if (!S || overviewBusy || overviewLoaded) {
      return;
    }
    overviewBusy = true;
    S.tauriInvoke('storage_overview')
      .then(function (result) {
        var data = JSON.parse(result);
        if (!data.available) {
          setText('home-disk-usage', 'Unavailable');
          setText('home-disk-chip', 'Disk unavailable');
          return;
        }
        setText('home-disk-usage', data.usageText);
        setText('home-disk-chip', 'Disk ' + data.usageText);
        setText('home-disk-label', data.label);
        var bar = document.getElementById('home-disk-bar');
        if (bar) { bar.value = data.usedPercent; }
      })
      .catch(function () {
        setText('home-disk-usage', 'Unavailable');
        setText('home-disk-chip', 'Disk unavailable');
      })
      .then(function () {
        overviewBusy = false;
        overviewLoaded = true;
      });
    S.tauriInvoke('process_refresh')
      .then(function (result) {
        var data = JSON.parse(result);
        var count = (data.apps || []).length;
        setText('home-process-count', 'In progress \u00b7 ' + count + (count === 1 ? ' app' : ' apps'));
      })
      .catch(function () {
        setText('home-process-count', 'In progress \u00b7 unavailable');
      });
  }

  function showHomeOverview() {
    var S = window.FpmShell;
    if (!S) { return; }
    var onHome = S.state.currentKey === 'home';
    var quick = document.getElementById('home-quick-grid');
    var cleanup = document.getElementById('home-cleanup-card');
    if (quick) { quick.hidden = !onHome; }
    if (cleanup) { cleanup.hidden = !onHome; }
    if (onHome) {
      loadOverview();
    }
  }

  function build() {
    var content = document.getElementById('content');
    if (!content || document.getElementById('boost-card')) {
      return;
    }
    content.appendChild(buildTips());
    content.appendChild(buildBoost());
    content.appendChild(buildQuick());
    content.appendChild(buildCleanup());
    content.appendChild(buildCapture());
    if (document.readyState === 'loading') {
      document.addEventListener('DOMContentLoaded', enhanceIcons);
    } else {
      enhanceIcons();
    }
  }

  build();

  window.FpmHome = {
    loadOverview: loadOverview,
    setDisk: function (data) {
      if (!data || !data.available) {
        setText('home-disk-usage', 'Unavailable');
        setText('home-disk-chip', 'Disk unavailable');
        return;
      }
      setText('home-disk-usage', data.usageText);
      setText('home-disk-chip', 'Disk ' + data.usageText);
      setText('home-disk-label', data.label);
    },
    setMemory: function (text) {
      setText('home-memory-chip', 'Memory ' + text);
    },
    show: showHomeOverview
  };
})();
