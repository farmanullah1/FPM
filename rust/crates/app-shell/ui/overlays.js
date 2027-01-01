// SPDX-License-Identifier: GPL-3.0-or-later
// Overlays: command palette (Ctrl+K), keyboard shortcuts (Ctrl+/) and page help (F1), plus the
// global key router matching C# MainWindow.Window_PreviewKeyDown.

(function () {
  'use strict';

  var S = window.FpmShell;
  var state = S.state;
  var el = S.el;

  function rankEntry(entry, needle) {
    var title = entry.title.toLowerCase();
    var category = entry.category.toLowerCase();
    if (title.indexOf(needle) === 0) { return 0; }
    if (title.indexOf(needle) >= 0) { return 1; }
    if (category.indexOf(needle) === 0) { return 2; }
    if (category.indexOf(needle) >= 0) { return 3; }
    return -1;
  }

  function filterPalette(query) {
    var text = (query || '').trim();
    if (!text) {
      return state.paletteEntries.slice();
    }
    var needle = text.toLowerCase();
    var ranked = [];
    state.paletteEntries.forEach(function (entry, index) {
      var rank = rankEntry(entry, needle);
      if (rank >= 0) {
        ranked.push({ rank: rank, index: index, entry: entry });
      }
    });
    ranked.sort(function (a, b) {
      return a.rank - b.rank || a.index - b.index;
    });
    return ranked.map(function (item) { return item.entry; });
  }

  function setPaletteIndex(next) {
    var count = state.paletteResults.length;
    if (count === 0) {
      state.paletteIndex = -1;
    } else if (next < 0) {
      state.paletteIndex = 0;
    } else {
      state.paletteIndex = Math.min(Math.max(next, 0), count - 1);
    }
    var options = el.paletteList.children;
    for (var i = 0; i < options.length; i++) {
      options[i].setAttribute('aria-selected', i === state.paletteIndex ? 'true' : 'false');
      if (i === state.paletteIndex) {
        options[i].id = 'palette-option-' + i;
      } else {
        options[i].removeAttribute('id');
      }
    }
    if (state.paletteIndex >= 0) {
      var activeOpt = options[state.paletteIndex];
      el.paletteQuery.setAttribute('aria-activedescendant', 'palette-option-' + state.paletteIndex);
      if (activeOpt && typeof activeOpt.scrollIntoView === 'function') {
        activeOpt.scrollIntoView({ block: 'nearest' });
      }
    } else {
      el.paletteQuery.removeAttribute('aria-activedescendant');
    }
  }

  function executeEntry(entry) {
    closeOverlays();
    if (entry.action.kind === 'navigate') {
      S.navigate(entry.action.value);
    } else if (entry.action.kind === 'shortcuts') {
      openShortcuts();
    }
  }

  function renderPalette() {
    state.paletteResults = filterPalette(el.paletteQuery.value);
    el.paletteList.innerHTML = '';
    el.paletteEmpty.hidden = state.paletteResults.length !== 0;
    state.paletteResults.forEach(function (entry) {
      var item = document.createElement('li');
      item.setAttribute('role', 'option');
      item.setAttribute('aria-label', entry.title);
      item.setAttribute('aria-selected', 'false');
      var name = document.createElement('span');
      name.className = 'entry-title';
      name.textContent = entry.title;
      var meta = document.createElement('span');
      meta.className = 'entry-category';
      meta.textContent = entry.category + (entry.shortcut ? ' · ' + entry.shortcut : '');
      item.appendChild(name);
      item.appendChild(meta);
      item.addEventListener('click', function () {
        executeEntry(entry);
      });
      el.paletteList.appendChild(item);
    });
    var next = state.paletteIndex;
    if (next < 0 || next >= state.paletteResults.length) {
      next = 0;
    }
    setPaletteIndex(next);
  }

  function moveSelection(delta) {
    var count = state.paletteResults.length;
    if (count === 0) {
      return;
    }
    var base;
    if (state.paletteIndex < 0) {
      base = delta > 0 ? 0 : count - 1;
    } else {
      base = Math.min(Math.max(state.paletteIndex + delta, 0), count - 1);
    }
    setPaletteIndex(base);
  }

  function closePalette() {
    state.paletteOpen = false;
    el.paletteOverlay.hidden = true;
  }

  function openPalette() {
    state.lastFocus = document.activeElement;
    el.shortcutsOverlay.hidden = true;
    el.helpOverlay.hidden = true;
    state.paletteOpen = true;
    state.paletteIndex = -1;
    el.paletteQuery.value = '';
    renderPalette();
    el.paletteOverlay.hidden = false;
    el.paletteQuery.focus();
  }

  function openShortcuts() {
    state.lastFocus = document.activeElement;
    closePalette();
    el.helpOverlay.hidden = true;
    el.shortcutsOverlay.hidden = false;
    el.shortcutsClose.focus();
  }

  function openHelp() {
    state.lastFocus = document.activeElement;
    closePalette();
    el.shortcutsOverlay.hidden = true;
    var topic = state.helpByKey[S.normalizeKey(state.currentKey)];
    if (!topic) {
      topic = { title: 'FPM help', summary: '', points: [] };
    }
    el.helpTitle.textContent = topic.title;
    el.helpSummary.textContent = topic.summary;
    el.helpPoints.innerHTML = '';
    topic.points.forEach(function (point) {
      var li = document.createElement('li');
      li.textContent = point;
      el.helpPoints.appendChild(li);
    });
    el.helpOverlay.hidden = false;
    el.helpClose.focus();
  }

  function closeOverlays() {
    closePalette();
    el.shortcutsOverlay.hidden = true;
    el.helpOverlay.hidden = true;
    if (state.lastFocus && typeof state.lastFocus.focus === 'function' &&
        document.contains(state.lastFocus)) {
      try { state.lastFocus.focus(); } catch (err) { /* element cannot take focus */ }
    }
  }

  function overlayOpen() {
    return state.paletteOpen || !el.shortcutsOverlay.hidden || !el.helpOverlay.hidden ||
      (typeof S.exitPromptOpen === 'function' && S.exitPromptOpen()) ||
      (typeof S.crashDialogOpen === 'function' && S.crashDialogOpen()) ||
      (typeof S.tourOpen === 'function' && S.tourOpen()) ||
      (typeof S.chooserOpen === 'function' && S.chooserOpen()) ||
      (typeof S.confirmPending === 'function' && S.confirmPending());
  }

  var PRIMARY = { '1': 'home', '2': 'memory', '3': 'protection', '4': 'storage', '5': 'apps', '6': 'toolbox', '7': 'debloat' };

  function onKeyDown(event) {
    var key = event.key;
    var ctrl = event.ctrlKey && !event.altKey && !event.metaKey;

    if (key === 'Tab' && overlayOpen()) {
      var openPanel = document.querySelector('.overlay:not([hidden]) .panel');
      if (openPanel) {
        var focusable = openPanel.querySelectorAll(
          'button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex]:not([tabindex="-1"])'
        );
        if (focusable.length > 0) {
          var first = focusable[0];
          var last = focusable[focusable.length - 1];
          if (event.shiftKey && document.activeElement === first) {
            event.preventDefault();
            last.focus();
            return;
          }
          if (!event.shiftKey && document.activeElement === last) {
            event.preventDefault();
            first.focus();
            return;
          }
        }
      }
    }

    if (typeof S.exitPromptOpen === 'function' && S.exitPromptOpen()) {
      return;
    }
    if (typeof S.crashDialogOpen === 'function' && S.crashDialogOpen()) {
      return;
    }
    if (typeof S.chooserOpen === 'function' && S.chooserOpen()) {
      return;
    }
    if (typeof S.confirmPending === 'function' && S.confirmPending()) {
      if (key === 'Escape') {
        event.preventDefault();
        S.cancelConfirm();
      }
      return;
    }

    if (ctrl) {
      if (key.toLowerCase() === 'k') {
        event.preventDefault();
        if (state.paletteOpen) { closeOverlays(); } else { openPalette(); }
        return;
      }
      if (key === '/') {
        event.preventDefault();
        openShortcuts();
        return;
      }
      if (key === ',') {
        event.preventDefault();
        S.navigate('settings');
        return;
      }
      if (key >= '1' && key <= '7') {
        event.preventDefault();
        if (S.pageFor(S.normalizeKey(PRIMARY[key]))) {
          S.navigate(PRIMARY[key]);
        }
        return;
      }
    }

    if (event.altKey && !event.ctrlKey && !event.metaKey) {
      if (key === 'ArrowLeft') {
        event.preventDefault();
        S.goBack();
        return;
      }
      if (key === 'ArrowRight') {
        event.preventDefault();
        S.goForward();
        return;
      }
    }

    if (key === 'F1') {
      event.preventDefault();
      openHelp();
      return;
    }
    if (key === 'F5') {
      event.preventDefault();
      S.refreshCurrent();
      return;
    }
    if (key === 'Escape') {
      if (overlayOpen()) {
        event.preventDefault();
        closeOverlays();
      }
      return;
    }
    if (!state.paletteOpen) {
      return;
    }
    if (key === 'ArrowDown') {
      event.preventDefault();
      moveSelection(1);
    } else if (key === 'ArrowUp') {
      event.preventDefault();
      moveSelection(-1);
    } else if (key === 'Enter') {
      event.preventDefault();
      if (state.paletteIndex >= 0 && state.paletteResults[state.paletteIndex]) {
        executeEntry(state.paletteResults[state.paletteIndex]);
      }
    }
  }

  function initOverlays(data) {
    el.shortcutsList.innerHTML = '';
    data.shortcuts.forEach(function (item) {
      var li = document.createElement('li');
      li.setAttribute('aria-label', item.keys + ', ' + item.description);
      var keys = document.createElement('span');
      keys.className = 'shortcut-keys';
      keys.textContent = item.keys;
      var description = document.createElement('span');
      description.textContent = item.description;
      li.appendChild(keys);
      li.appendChild(description);
      el.shortcutsList.appendChild(li);
    });
  }

  S.openPalette = openPalette;
  S.openShortcuts = openShortcuts;
  S.openHelp = openHelp;
  S.closeOverlays = closeOverlays;
  S.onKeyDown = onKeyDown;
  S.renderPalette = renderPalette;
  S.initOverlays = initOverlays;
})();
