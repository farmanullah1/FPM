// SPDX-License-Identifier: GPL-3.0-or-later
// Language selector (card V10-R1-10): wave-1 languages with review badges, live switch and
// coverage status. Draft text stays labelled until a native speaker approves it.

(function () {
  'use strict';

  var S = window.FpmShell;
  var state = S.state;
  var card = document.getElementById('language-card');
  var optionsEl = document.getElementById('language-options');
  var statusEl = document.getElementById('language-status');
  var busy = false;

  function setStatus(message) {
    statusEl.textContent = message;
  }

  function choose(tag) {
    if (busy || !state.i18n || tag === state.i18n.language) {
      return;
    }
    busy = true;
    S.tauriInvoke('set_language', { request: JSON.stringify({ language: tag }) })
      .then(function (result) {
        busy = false;
        S.applyShellData(JSON.parse(result));
      })
      .catch(function (err) {
        busy = false;
        setStatus(String(err));
      });
  }

  function renderLanguages() {
    var i18n = state.i18n;
    if (!i18n || !optionsEl) {
      return;
    }
    optionsEl.innerHTML = '';
    (i18n.languages || []).forEach(function (info) {
      var button = document.createElement('button');
      button.type = 'button';
      button.dataset.lang = info.tag;
      button.setAttribute('lang', info.tag);
      button.setAttribute('aria-label', info.englishName);
      button.setAttribute('aria-pressed', info.tag === i18n.language ? 'true' : 'false');
      button.title = info.englishName + ' — ' +
        (info.needsReview ? S.t('Shell_DraftTranslation') : S.t('Shell_Approved'));
      var name = document.createElement('span');
      name.textContent = info.nativeName;
      button.appendChild(name);
      if (info.needsReview) {
        var badge = document.createElement('span');
        badge.className = 'draft-badge';
        badge.textContent = S.t('Shell_DraftTranslation');
        button.appendChild(badge);
      }
      button.addEventListener('click', function () {
        choose(info.tag);
      });
      optionsEl.appendChild(button);
    });
    var active = (i18n.languages || []).filter(function (info) {
      return info.tag === i18n.language;
    })[0];
    if (active) {
      var label = active.nativeName + ' (' +
        (active.needsReview ? S.t('Shell_DraftTranslation') : S.t('Shell_Approved')) + ')';
      var line = S.t('Shell_LanguageStatus').replace('{0}', label) +
        ' — ' + active.percent + '% (' + active.approved + ' + ' + active.draft + '/' +
        active.total + ')';
      setStatus(line);
      statusEl.setAttribute('aria-label', line);
    }
  }

  function showLanguageCard() {
    card.hidden = state.currentKey !== 'settings';
  }

  card.classList.add('appearance-card');
  S.renderLanguages = renderLanguages;
  S.showLanguageCard = showLanguageCard;
})();
