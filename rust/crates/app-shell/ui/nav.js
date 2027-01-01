// SPDX-License-Identifier: GPL-3.0-or-later
// Shell navigation: 7-item grouped rail, section sub-nav, compact bar and page surface.

(function () {
  'use strict';

  var S = window.FpmShell;
  var state = S.state;
  var el = S.el;

  // Rail groups follow the v11 look specification. Every old page stays reachable from its
  // group sub-nav or the command palette.
  var GROUPS = [
    { key: 'home', page: 'home', title: 'Home', subtitle: 'Boost and health', children: ['home'] },
    { key: 'memory', page: 'process', title: 'Memory', subtitle: 'RAM and process relief', children: ['process'] },
    { key: 'protection', page: 'protection', title: 'Protection', subtitle: 'Security and updates', children: ['protection', 'troubleshoot', 'restore'] },
    { key: 'storage', page: 'storage', title: 'Storage', subtitle: 'Cleanup and disks', children: ['storage', 'files', 'downloads'] },
    { key: 'apps', page: 'apps', title: 'Apps', subtitle: 'Processes and startup', children: ['apps', 'startup', 'deep-uninstall', 'app-updates'] },
    { key: 'toolbox', page: 'toolbox', title: 'Toolbox', subtitle: 'Everyday utilities', children: ['toolbox', 'capture', 'audio-guard', 'agents'] },
    { key: 'debloat', page: 'debloat', title: 'Windows extras', subtitle: 'Windows tweaks and apps', children: ['debloat'] }
  ];
  var PINNED = ['settings', 'feedback'];

  function visiblePages() {
    return state.pages.filter(function (page) {
      return page.visible;
    });
  }

  function pageFor(key) {
    return visiblePages().filter(function (page) {
      return page.key === key;
    })[0] || null;
  }

  function normalizeKey(key) {
    return key === 'memory' ? 'process' : key;
  }

  function t(key, fallback) {
    return typeof S.t === 'function' ? S.t(key, fallback) : fallback;
  }

  function pageTitle(page) {
    return t('Page_' + page.key, page.title);
  }

  function pageSubtitle(page) {
    return t('Page_' + page.key + '_Sub', page.subtitle);
  }

  function groupFor(key) {
    var current = normalizeKey(key);
    for (var i = 0; i < GROUPS.length; i++) {
      if (GROUPS[i].children.indexOf(current) >= 0) {
        return GROUPS[i];
      }
    }
    return null;
  }

  function makeRailButton(group) {
    var page = pageFor(group.page);
    if (!page) {
      return null;
    }
    var button = document.createElement('button');
    button.type = 'button';
    button.className = 'rail-item';
    button.dataset.groupKey = group.key;
    button.dataset.pageKey = group.page;
    if (typeof S.makeIcon === 'function') {
      button.appendChild(S.makeIcon(group.key, false));
    }
    var text = document.createElement('span');
    text.className = 'rail-text';
    var label = document.createElement('span');
    label.className = 'rail-label';
    label.textContent = group.key === 'memory' ? group.title : pageTitle(page);
    var sub = document.createElement('span');
    sub.className = 'rail-sub';
    sub.textContent = group.key === 'memory' ? group.subtitle : pageSubtitle(page);
    text.appendChild(label);
    text.appendChild(sub);
    button.appendChild(text);
    button.title = sub.textContent;
    button.addEventListener('click', function () {
      S.navigate(group.page);
    });
    return button;
  }

  function makeNavButton(page, useGroup) {
    var button = document.createElement('button');
    button.type = 'button';
    if (typeof S.makeIcon === 'function') {
      button.appendChild(S.makeIcon(page.key, false));
    }
    var label = document.createElement('span');
    label.textContent = pageTitle(page);
    button.appendChild(label);
    button.title = pageSubtitle(page);
    button.dataset.pageKey = page.key;
    if (useGroup) {
      button.dataset.groupKey = page.key;
    }
    button.addEventListener('click', function () {
      S.navigate(page.key);
    });
    return button;
  }

  function renderSubnav() {
    var host = document.getElementById('page-subnav');
    if (!host) {
      return;
    }
    host.innerHTML = '';
    var group = groupFor(state.currentKey);
    var keys = group ? group.children : [state.currentKey];
    var shown = 0;
    keys.forEach(function (key) {
      var page = pageFor(key);
      if (!page) {
        return;
      }
      var button = document.createElement('button');
      button.type = 'button';
      button.textContent = pageTitle(page);
      button.dataset.pageKey = key;
      button.addEventListener('click', function () {
        S.navigate(key);
      });
      host.appendChild(button);
      shown += 1;
    });
    host.hidden = shown < 2;
  }

  function renderNavigation() {
    el.rail.innerHTML = '';
    var visible = visiblePages();
    var shownGroups = 0;
    GROUPS.forEach(function (group) {
      var button = makeRailButton(group);
      if (button) {
        el.rail.appendChild(button);
        shownGroups += 1;
      }
    });
    if (shownGroups === 0) {
      visible.filter(function (page) { return !page.pinned; }).forEach(function (page) {
        el.rail.appendChild(makeNavButton(page, false));
      });
    }
    var separator = document.createElement('div');
    separator.className = 'rail-separator';
    separator.setAttribute('aria-hidden', 'true');
    el.rail.appendChild(separator);
    PINNED.forEach(function (key) {
      var page = pageFor(key);
      if (page) {
        el.rail.appendChild(makeNavButton(page, false));
      }
    });

    el.compactBar.innerHTML = '';
    ['home', 'protection', 'storage', 'apps', 'toolbox'].forEach(function (key) {
      var page = pageFor(key);
      if (page) {
        el.compactBar.appendChild(makeNavButton(page, false));
      }
    });
    var allPages = document.createElement('button');
    allPages.type = 'button';
    allPages.textContent = t('Shell_AllPages', 'All pages (Ctrl+K)');
    allPages.title = t('Shell_OpenPalette', 'Open the command palette');
    allPages.addEventListener('click', function () {
      S.openPalette();
    });
    el.compactBar.appendChild(allPages);
  }

  function updateSelection() {
    var group = groupFor(state.currentKey);
    var railButtons = document.querySelectorAll('.rail-item');
    for (var r = 0; r < railButtons.length; r++) {
      if (group && railButtons[r].dataset.groupKey === group.key) {
        railButtons[r].setAttribute('aria-current', 'page');
      } else {
        railButtons[r].removeAttribute('aria-current');
      }
    }
    var buttons = document.querySelectorAll('.page-subnav [data-page-key], #rail button[data-page-key]:not(.rail-item)');
    for (var i = 0; i < buttons.length; i++) {
      if (buttons[i].dataset.pageKey === state.currentKey) {
        buttons[i].setAttribute('aria-current', 'page');
      } else {
        buttons[i].removeAttribute('aria-current');
      }
    }
    el.back.disabled = state.historyBack.length === 0;
    el.forward.disabled = state.historyForward.length === 0;
  }

  function renderPage() {
    var page = pageFor(state.currentKey);
    if (!page) {
      return;
    }
    el.pageTitle.textContent = pageTitle(page);
    el.pageSubtitle.textContent = pageSubtitle(page);
    el.pageStatus.textContent = state.refreshLabels[state.currentKey] ||
      t('Shell_NotRefreshed', 'Not refreshed yet');
    document.getElementById('content').dataset.page = state.currentKey;
    var popoutBtn = document.getElementById('page-popout');
    if (popoutBtn) {
      var poppable = ['process', 'startup', 'troubleshoot', 'files', 'downloads',
        'audio-guard', 'deep-uninstall', 'app-updates', 'storage'];
      popoutBtn.hidden = document.body.classList.contains('popout-mode') ||
        poppable.indexOf(state.currentKey) < 0;
    }
    renderSubnav();
    updateSelection();
    if (typeof S.showFeaturesCard === 'function') {
      S.showFeaturesCard();
    }
    if (typeof S.showAppearanceCard === 'function') {
      S.showAppearanceCard();
    }
    if (typeof S.showLanguageCard === 'function') {
      S.showLanguageCard();
    }
    if (typeof S.showSettingsCards === 'function') {
      S.showSettingsCards();
    }
    if (typeof S.showCleanupCard === 'function') {
      S.showCleanupCard();
    }
    if (typeof S.showOrganizerCard === 'function') {
      S.showOrganizerCard();
    }
    if (typeof S.showUndoCard === 'function') {
      S.showUndoCard();
    }
    if (typeof S.showProcessCard === 'function') {
      S.showProcessCard();
    }
    if (typeof S.showStartupCard === 'function') {
      S.showStartupCard();
    }
    if (typeof S.showDebloatCard === 'function') {
      S.showDebloatCard();
    }
    if (typeof S.showBoostCard === 'function') {
      S.showBoostCard();
    }
    if (window.FpmHome && typeof window.FpmHome.show === 'function') {
      window.FpmHome.show();
    }
    if (typeof S.showAudioGuardCard === 'function') {
      S.showAudioGuardCard();
    }
    if (typeof S.showSensorsCard === 'function') {
      S.showSensorsCard();
    }
    if (typeof S.showHealthCards === 'function') {
      S.showHealthCards();
    }
    if (typeof S.showProtectionCards === 'function') {
      S.showProtectionCards();
    }
    if (typeof S.showRestoreCards === 'function') {
      S.showRestoreCards();
    }
    if (typeof S.showTroubleshootCards === 'function') {
      S.showTroubleshootCards();
    }
    if (typeof S.showAgentsCards === 'function') {
      S.showAgentsCards();
    }
    if (typeof S.showDiskCard === 'function') {
      S.showDiskCard();
    }
    if (typeof S.showFilesCard === 'function') {
      S.showFilesCard();
    }
    if (typeof S.showDownloadsCard === 'function') {
      S.showDownloadsCard();
    }
    if (typeof S.showAppsCards === 'function') {
      S.showAppsCards();
    }
    if (typeof S.showToolboxCards === 'function') {
      S.showToolboxCards();
    }
    if (typeof S.showCaptureCards === 'function') {
      S.showCaptureCards();
    }
    if (typeof S.refreshNotifications === 'function') {
      S.refreshNotifications();
    }
  }

  function navigate(rawKey, fromHistory) {
    var key = normalizeKey(rawKey);
    var page = pageFor(key);
    if (!page) {
      return false;
    }
    if (key === state.currentKey) {
      return true;
    }
    if (!fromHistory) {
      state.historyBack.push(state.currentKey);
      state.historyForward = [];
    }
    state.currentKey = key;
    renderPage();
    return true;
  }

  function goBack() {
    if (state.historyBack.length === 0) {
      return;
    }
    state.historyForward.push(state.currentKey);
    state.currentKey = state.historyBack.pop();
    renderPage();
  }

  function goForward() {
    if (state.historyForward.length === 0) {
      return;
    }
    state.historyBack.push(state.currentKey);
    state.currentKey = state.historyForward.pop();
    renderPage();
  }

  function refreshCurrent() {
    state.refreshLabels[state.currentKey] = 'Last refresh: ' + new Date().toLocaleTimeString();
    renderPage();
  }

  S.visiblePages = visiblePages;
  S.pageFor = pageFor;
  S.normalizeKey = normalizeKey;
  S.renderNavigation = renderNavigation;
  S.renderPage = renderPage;
  S.navigate = navigate;
  S.goBack = goBack;
  S.goForward = goForward;
  S.refreshCurrent = refreshCurrent;
})();
