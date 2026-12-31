// SPDX-License-Identifier: GPL-3.0-or-later
// Shell navigation: rail, compact bar, page surface and back/forward history.

(function () {
  'use strict';

  var S = window.FpmShell;
  var state = S.state;
  var el = S.el;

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

  function makeNavButton(page) {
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
    button.addEventListener('click', function () {
      S.navigate(page.key);
    });
    return button;
  }

  function renderNavigation() {
    el.rail.innerHTML = '';
    var visible = visiblePages();
    visible.filter(function (page) { return !page.pinned; }).forEach(function (page) {
      el.rail.appendChild(makeNavButton(page));
    });
    var separator = document.createElement('div');
    separator.className = 'rail-separator';
    separator.setAttribute('aria-hidden', 'true');
    el.rail.appendChild(separator);
    visible.filter(function (page) { return page.pinned; }).forEach(function (page) {
      el.rail.appendChild(makeNavButton(page));
    });

    el.compactBar.innerHTML = '';
    ['home', 'protection', 'storage', 'apps'].forEach(function (key) {
      var page = pageFor(key);
      if (page) {
        el.compactBar.appendChild(makeNavButton(page));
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
    var buttons = document.querySelectorAll('[data-page-key]');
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
