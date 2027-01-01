// SPDX-License-Identifier: GPL-3.0-or-later
// Settings page, Home tips and Privacy report (card V10-R3-11). Values, keyword matching and
// texts come from the Rust shell; this file only wires the controls.

(function () {
  'use strict';

  var S = window.FpmShell;
  var state = S.state;
  var byId = function (id) { return document.getElementById(id); };
  var data = null;
  var privacy = null;
  var sectionCards = Array.prototype.slice.call(document.querySelectorAll('[data-section]'));
  var queryInput = byId('settings-search');
  var searchStatus = byId('settings-search-status');
  var tipIndex = 0;
  var GB = 1024 * 1024 * 1024;

  function call(command, args) {
    return S.tauriInvoke(command, args || {});
  }

  function setStatus(message) {
    searchStatus.textContent = message;
  }

  function tokens(text) {
    return text.toLowerCase().trim().split(/\s+/).filter(function (t) { return t.length > 0; });
  }

  function sectionMatches(section, query) {
    var wanted = tokens(query);
    if (wanted.length === 0) {
      return true;
    }
    var haystack = (section.title + ' ' + section.keywords).toLowerCase();
    return wanted.every(function (token) { return haystack.indexOf(token) >= 0; });
  }

  function renderSectionNav() {
    var host = byId('settings-section-nav');
    if (!host || !data) {
      return;
    }
    host.innerHTML = '';
    data.sections.forEach(function (section) {
      var button = document.createElement('button');
      button.type = 'button';
      button.textContent = section.title;
      button.dataset.sectionTarget = section.key;
      button.addEventListener('click', function () {
        queryInput.value = '';
        filterSections();
        var target = document.querySelector('[data-section="' + section.key + '"]');
        if (target) {
          target.scrollIntoView({ behavior: 'smooth', block: 'start' });
          target.setAttribute('tabindex', '-1');
          target.focus({ preventScroll: true });
        }
      });
      host.appendChild(button);
    });
  }

  function filterSections() {
    var onSettings = state.currentKey === 'settings';
    var query = queryInput ? queryInput.value : '';
    var matched = [];
    sectionCards.forEach(function (card) {
      if (!onSettings) {
        card.hidden = true;
        return;
      }
      var key = card.dataset.section;
      var section = data ? data.sections.filter(function (s) { return s.key === key; })[0] : null;
      var show = !section || sectionMatches(section, query);
      card.hidden = !show;
      if (show && section && matched.indexOf(section) < 0) {
        matched.push(section);
      }
    });
    var searchCard = byId('settings-search-card');
    if (searchCard) {
      searchCard.hidden = !onSettings;
    }
    var sectionNav = byId('settings-section-nav');
    if (sectionNav) {
      sectionNav.hidden = !onSettings || query.trim().length > 0;
    }
    if (onSettings && query.trim().length > 0) {
      var names = matched.map(function (s) { return s.title; });
      searchStatus.textContent = names.length === 0
        ? 'No section matches "' + query.trim() + '".'
        : names.length + ' section(s) match: ' + names.join(', ') + '.';
    }
  }

  function renderValues() {
    if (!data) {
      return;
    }
    var v = data.values;
    document.querySelectorAll('[data-setting][data-kind="bool"]').forEach(function (box) {
      box.checked = v[box.dataset.setting] === true;
    });
    document.querySelectorAll('[data-setting][data-kind="int"]').forEach(function (box) {
      box.value = v[box.dataset.setting];
    });
    byId('settings-smart-boost').checked = v.smartBoostEnabled === true;
    byId('settings-temp-consent').value = v.boostTempConsent || 'Ask';
    byId('settings-smart-threshold').value = v.smartBoostThreshold;
    byId('settings-threshold-text').textContent =
      'Trim memory automatically above ' + v.smartBoostThreshold + '%.';
    byId('settings-retention-days').value = v.quarantineRetentionDays;
    byId('settings-quarantine-gb').value = Math.round(v.quarantineMaxBytes / GB);
    byId('settings-quarantine-text').textContent =
      'Keeps quarantined files for ' + v.quarantineRetentionDays + ' day(s), at most ' +
      Math.round(v.quarantineMaxBytes / GB) + ' GB.';
    var startBox = byId('settings-start-windows');
    startBox.checked = v.startWithWindows === true;
    startBox.disabled = v.startWithWindowsEditable === false;
    byId('settings-start-windows-blocked').textContent =
      v.startWithWindowsEditable === false ? (v.startWithWindowsBlockedNote || '') : '';
    byId('settings-hotkey-status').textContent = v.hotkeyStatusText || '';
    renderAbout();
    renderTips();
  }

  function renderAbout() {
    var about = data.about;
    byId('about-version').textContent = about.version;
    byId('about-commit').textContent = about.commit;
    byId('about-build-date').textContent = 'Build date ' + about.buildDate;
    byId('about-channel').textContent = 'Channel ' + about.channel;
    byId('about-licence').textContent = 'Licence ' + about.licence;
    byId('about-email').textContent = 'Author ' + about.email;
    byId('about-repository').textContent = about.repository;
  }

  function renderTips() {
    if (!data || !data.tips || data.tips.length === 0) {
      return;
    }
    var tip = data.tips[tipIndex % data.tips.length];
    byId('tips-title').textContent = tip.title;
    byId('tips-body').textContent = tip.body;
    byId('tips-link').textContent = tip.linkText;
    byId('tips-link').dataset.action = tip.action;
    var dot = tipIndex % 3;
    for (var i = 0; i < 3; i += 1) {
      var marker = byId('tips-dot-' + i);
      if (marker) { marker.classList.toggle('active', i === dot); }
    }
  }

  function applySettings(status) {
    renderValues();
    filterSections();
    if (typeof status === 'string' && status.length > 0) {
      setStatus(status);
    }
  }

  function syncToolbar(show) {
    return call(show ? 'toolbar_show' : 'toolbar_hide')
      .then(function (message) {
        if (typeof message === 'string' && message.length > 0) {
          setStatus(message);
          if (typeof S.showToast === 'function') {
            S.showToast(message, { kind: 'info' });
          }
        }
      })
      .catch(function (err) { setStatus(String(err)); });
  }

  function update(changes) {
    return call('settings_update', { request: JSON.stringify({ changes: changes }) })
      .then(function (result) {
        data = JSON.parse(result);
        applySettings(data.status);
        updateVisibility();
        if (Object.prototype.hasOwnProperty.call(changes, 'showFloatingToolbar')) {
          return syncToolbar(changes.showFloatingToolbar === true);
        }
      })
      .catch(function (err) { setStatus(String(err)); });
  }

  function resetSection(key) {
    call('settings_reset_section', { request: JSON.stringify({ section: key }) })
      .then(function (result) {
        data = JSON.parse(result);
        byId('settings-search').value = '';
        applySettings(data.status);
        updateVisibility();
        if (key === 'desktop-toolbar') {
          syncToolbar(false);
        }
        if (key === 'appearance') {
          call('shell_data').then(function (shellJson) {
            S.applyShellData(JSON.parse(shellJson));
          }).catch(function () { /* next launch reads the saved values */ });
        }
      })
      .catch(function (err) { setStatus(String(err)); });
  }

  function renderPrivacy() {
    if (!privacy) {
      return;
    }
    byId('privacy-root').textContent = 'Data folder: ' + privacy.dataRoot;
    byId('privacy-mode').textContent = privacy.modeText + '. ' + privacy.modeReason;
    byId('privacy-count').textContent = privacy.locationCountText;
    byId('privacy-network').textContent = privacy.networkText;
    byId('privacy-not-stored').textContent = privacy.notStoredText;
    var list = byId('privacy-locations');
    list.innerHTML = '';
    privacy.locations.forEach(function (row) {
      var li = document.createElement('li');
      var title = document.createElement('strong');
      title.textContent = row.label + ' — ' + row.existsText + ' — ' + row.sizeText;
      var path = document.createElement('div');
      path.textContent = row.path;
      var retention = document.createElement('div');
      retention.textContent = row.retention + ' ' + row.detail;
      li.appendChild(title);
      li.appendChild(path);
      li.appendChild(retention);
      if (row.unavailableReason) {
        var reason = document.createElement('div');
        reason.textContent = 'Unavailable: ' + row.unavailableReason;
        li.appendChild(reason);
      }
      list.appendChild(li);
    });
  }

  function refreshPrivacy() {
    return call('privacy_report').then(function (result) {
      privacy = JSON.parse(result);
      renderPrivacy();
    }).catch(function (err) { byId('privacy-count').textContent = String(err); });
  }

  function updateVisibility() {
    filterSections();
    byId('feedback-card').hidden = state.currentKey !== 'feedback';
    var showTips = state.currentKey === 'home' && data && data.values.showHomeTips === true;
    byId('tips-card').hidden = !showTips;
  }

  function showSettingsCards() {
    updateVisibility();
  }

  document.querySelectorAll('[data-setting][data-kind="bool"]').forEach(function (box) {
    box.addEventListener('change', function () {
      var changes = {};
      changes[box.dataset.setting] = box.checked;
      update(changes);
    });
  });

  document.querySelectorAll('[data-setting][data-kind="int"]').forEach(function (box) {
    box.addEventListener('change', function () {
      var value = parseInt(box.value, 10);
      if (isNaN(value)) {
        renderValues();
        return;
      }
      var changes = {};
      changes[box.dataset.setting] = value;
      update(changes);
    });
  });

  byId('settings-temp-consent').addEventListener('change', function (event) {
    update({ boostTempConsent: event.target.value });
  });

  byId('settings-quarantine-gb').addEventListener('change', function (event) {
    var gb = parseInt(event.target.value, 10);
    if (isNaN(gb) || gb < 1 || gb > 100) {
      renderValues();
      setStatus('Enter a quarantine size from 1 to 100 GB.');
      return;
    }
    update({ quarantineMaxBytes: gb * GB });
  });

  document.querySelectorAll('[data-reset-section]').forEach(function (button) {
    button.addEventListener('click', function () {
      resetSection(button.dataset.resetSection);
    });
  });

  if (queryInput) {
    queryInput.addEventListener('input', filterSections);
  }

  byId('privacy-refresh').addEventListener('click', refreshPrivacy);
  byId('privacy-open-data').addEventListener('click', function () {
    call('open_data_target', { target: 'data' })
      .then(function (message) { byId('privacy-count').textContent = message; })
      .catch(function (err) { byId('privacy-count').textContent = String(err); });
  });

  byId('help-open-current').addEventListener('click', function () { S.openHelp(); });
  byId('help-open-shortcuts').addEventListener('click', function () { S.openShortcuts(); });
  byId('help-replay-tour').addEventListener('click', function () {
    if (typeof S.startTour === 'function') {
      S.startTour();
    } else {
      byId('help-status').textContent = 'The guided tour is unavailable on this page.';
    }
  });
  byId('help-open-data').addEventListener('click', function () {
    call('open_data_target', { target: 'data' })
      .then(function (message) { byId('help-status').textContent = message; })
      .catch(function (err) { byId('help-status').textContent = String(err); });
  });
  byId('help-open-logs').addEventListener('click', function () {
    call('open_data_target', { target: 'logs' })
      .then(function (message) { byId('help-status').textContent = message; })
      .catch(function (err) { byId('help-status').textContent = String(err); });
  });

  document.querySelectorAll('[data-about-link]').forEach(function (button) {
    button.addEventListener('click', function () {
      call('open_about_link', { link: button.dataset.aboutLink })
        .then(function (message) { byId('about-status').textContent = message; })
        .catch(function (err) { byId('about-status').textContent = String(err); });
    });
  });
  byId('about-feedback').addEventListener('click', function () { S.navigate('feedback'); });

  byId('tips-next').addEventListener('click', function () {
    if (!data || !data.tips.length) { return; }
    tipIndex = (tipIndex + 1) % data.tips.length;
    renderTips();
  });
  byId('tips-prev').addEventListener('click', function () {
    if (!data || !data.tips.length) { return; }
    tipIndex = (tipIndex - 1 + data.tips.length) % data.tips.length;
    renderTips();
  });
  byId('tips-link').addEventListener('click', function () {
    var action = byId('tips-link').dataset.action;
    if (action === 'tips') {
      tipIndex = (tipIndex + 1) % data.tips.length;
      renderTips();
    } else if (action === 'shortcuts') {
      S.openShortcuts();
    } else if (action && S.navigate(action)) {
      /* navigated */
    }
  });
  byId('tips-close').addEventListener('click', function () {
    update({ showHomeTips: false });
  });

  Promise.all([call('settings_state'), call('privacy_report')])
    .then(function (results) {
      data = JSON.parse(results[0]);
      privacy = JSON.parse(results[1]);
      renderValues();
      renderPrivacy();
      renderSectionNav();
      updateVisibility();
    })
    .catch(function (err) { setStatus(String(err)); });

  S.showSettingsCards = showSettingsCards;
})();
