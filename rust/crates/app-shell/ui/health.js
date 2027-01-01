// SPDX-License-Identifier: GPL-3.0-or-later
// Home health check and health score cards (card V10-R3-05). The check runs only on the user's
// button press; the score card refreshes from live readings. Network and Default settings report
// Unavailable honestly; Space hands its ticked selection to Storage cleanup for approval.

(function () {
  'use strict';

  var S = window.FpmShell;
  var state = S.state;
  var byId = function (id) { return document.getElementById(id); };
  var loaded = false;
  var scoreLoaded = false;
  var payload = null;
  var busy = false;
  var pollTimer = null;

  function featureOn() {
    var match = (state.features || []).filter(function (f) {
      return f.id === 'protect.health-check';
    })[0];
    return !match || match.enabled !== false;
  }

  function factorRow(factor) {
    var li = document.createElement('li');
    li.className = 'cleanup-row';
    var title = document.createElement('strong');
    title.textContent = factor.label + ' · ' + factor.deductionText;
    var detail = document.createElement('span');
    detail.className = 'cleanup-meta';
    detail.textContent = ' ' + factor.explanation;
    li.appendChild(title);
    li.appendChild(detail);
    return li;
  }

  function renderScore(score) {
    if (!score) {
      byId('health-score-value').textContent = '--';
      byId('health-score-band').textContent = 'Health score unavailable';
      byId('health-score-summary').textContent = '';
      byId('health-score-message').textContent = '';
      byId('health-score-factors').innerHTML = '';
      byId('health-score-status').textContent = '';
      return;
    }
    byId('health-score-value').textContent = score.scoreText;
    byId('health-score-band').textContent = score.isScored
      ? 'Score band: ' + score.bandWord
      : 'Not enough readings to score';
    byId('health-score-summary').textContent = score.summaryText;
    byId('health-score-message').textContent = score.message;
    var list = byId('health-score-factors');
    list.innerHTML = '';
    (score.factors || []).forEach(function (factor) {
      list.appendChild(factorRow(factor));
    });
    byId('health-score-status').textContent = score.statusMessage || '';
  }

  function stageRow(stage) {
    var li = document.createElement('li');
    var cls = 'cleanup-row health-stage-' + String(stage.outcome || '').toLowerCase();
    if (stage.isAnswered) { cls = 'cleanup-row health-stage-' + (stage.isDone ? 'done' : 'unavailable'); }
    if (stage.isStopped || stage.isPending) { cls = 'cleanup-row health-stage-stopped'; }
    li.className = cls;
    var title = document.createElement('strong');
    title.textContent = stage.title + ' · ' + stage.statusWord;
    var check = document.createElement('span');
    check.className = 'cleanup-meta';
    check.textContent = ' — ' + stage.checkText;
    var detail = document.createElement('p');
    detail.className = 'note';
    detail.textContent = stage.detail;
    li.appendChild(title);
    li.appendChild(check);
    li.appendChild(detail);
    return li;
  }

  function cardRow(card) {
    var li = document.createElement('li');
    li.className = 'cleanup-row';
    if (card.actionable) {
      var label = document.createElement('label');
      var box = document.createElement('input');
      box.type = 'checkbox';
      box.className = 'health-card-check';
      box.checked = Boolean(card.ticked);
      box.setAttribute('aria-label', 'Include Space cleanup in Optimize now');
      box.addEventListener('change', function () {
        S.tauriInvoke('health_toggle_card', {
          request: JSON.stringify({ stage: 'Space', ticked: box.checked })
        }).then(function (result) {
          var data = JSON.parse(result);
          if (payload) {
            payload.request = data.request;
            payload.cards.forEach(function (item) {
              if (item.actionable) { item.ticked = data.ticked; }
            });
            render(payload);
          }
        }).catch(function (err) {
          box.checked = !box.checked;
          byId('health-check-status').textContent = String(err);
        });
      });
      label.appendChild(box);
      label.appendChild(document.createTextNode(' ' + card.title));
      li.appendChild(label);
    } else {
      var title = document.createElement('strong');
      title.textContent = card.title;
      li.appendChild(title);
    }
    var subtitle = document.createElement('p');
    subtitle.className = 'note';
    subtitle.textContent = card.subtitle;
    li.appendChild(subtitle);
    return li;
  }

  function render(data) {
    payload = data;
    var running = data.running === true;
    byId('health-check-run').disabled = running;
    byId('health-check-cancel').hidden = !running;
    byId('health-check-status').textContent = data.statusMessage || 'Not checked yet.';
    byId('health-check-previous').textContent = data.previousCheckText || '';
    if (byId('home-health-last')) {
      byId('home-health-last').textContent = data.previousCheckText || 'Check now';
    }
    var list = byId('health-check-stages');
    list.innerHTML = '';
    if (running) {
      var runningRow = document.createElement('li');
      runningRow.className = 'cleanup-row';
      var runningTitle = document.createElement('strong');
      runningTitle.textContent = 'Checking your PC\u2026';
      runningRow.appendChild(runningTitle);
      list.appendChild(runningRow);
      byId('health-check-verdict').hidden = true;
      byId('health-check-cards').innerHTML = '';
      byId('health-check-report').hidden = true;
      byId('health-check-optimize').disabled = true;
      byId('health-check-export').disabled = true;
      return;
    }
    if (data.report && data.report.stages) {
      data.report.stages.forEach(function (stage) { list.appendChild(stageRow(stage)); });
      byId('health-check-verdict').hidden = !data.verdict;
      if (data.verdict) {
        byId('health-check-verdict-title').textContent = data.verdict.title;
        byId('health-check-verdict-subtitle').textContent = data.verdict.subtitle;
        byId('health-check-verdict-badge').textContent = 'Verdict: ' + data.verdict.badgeWord;
      }
      var cards = byId('health-check-cards');
      cards.innerHTML = '';
      (data.cards || []).forEach(function (card) { cards.appendChild(cardRow(card)); });
      byId('health-check-report').hidden = false;
      byId('health-check-report-summary').textContent = data.report.summaryText + ' ' +
        (data.checkedAt ? 'Checked ' + data.checkedAt + '.' : '');
      byId('health-check-run').textContent = 'Check again';
      byId('health-check-optimize').disabled = false;
      byId('health-check-export').disabled = false;
      byId('health-check-optimize').textContent = (data.request && data.request.buttonText) ||
        'Optimize now';
    } else {
      byId('health-check-verdict').hidden = true;
      byId('health-check-cards').innerHTML = '';
      byId('health-check-report').hidden = true;
      byId('health-check-optimize').disabled = true;
      byId('health-check-export').disabled = true;
    }
    if (data.exportPath) {
      byId('health-check-export-status').textContent = 'Saved to ' + data.exportPath;
    }
    if (data.score) {
      renderScore(data.score);
    }
  }

  function fail(prefix) {
    return function (err) {
      busy = false;
      byId('health-check-run').disabled = false;
      byId('health-check-cancel').hidden = true;
      byId('health-check-status').textContent = prefix + ' ' + String(err);
    };
  }

  function stopPoll() {
    if (pollTimer) {
      clearTimeout(pollTimer);
      pollTimer = null;
    }
  }

  function pollState() {
    stopPoll();
    S.tauriInvoke('health_state')
      .then(function (result) {
        var data = JSON.parse(result);
        loaded = true;
        render(data);
        if (data.running === true) {
          pollTimer = setTimeout(pollState, 250);
        } else {
          busy = false;
          byId('health-check-run').disabled = false;
        }
      })
      .catch(fail('Could not read health check state:'));
  }

  function refreshScore() {
    var button = byId('health-score-refresh');
    button.disabled = true;
    S.tauriInvoke('health_score_refresh')
      .then(function (result) {
        button.disabled = false;
        scoreLoaded = true;
        renderScore(JSON.parse(result));
      })
      .catch(function (err) {
        button.disabled = false;
        byId('health-score-status').textContent = 'Health score failed: ' + String(err);
      });
  }

  function loadCheck() {
    S.tauriInvoke('health_state')
      .then(function (result) {
        var data = JSON.parse(result);
        loaded = true;
        render(data);
        if (data.running === true) {
          busy = true;
          pollState();
        }
      })
      .catch(function (err) {
        byId('health-check-status').textContent = 'Could not read health check state: ' + String(err);
      });
  }

  function runCheck() {
    if (busy) { return; }
    busy = true;
    byId('health-check-run').disabled = true;
    byId('health-check-status').textContent = 'Checking your PC…';
    S.tauriInvoke('health_run')
      .then(function (result) {
        var data = JSON.parse(result);
        loaded = true;
        render(data);
        pollState();
      })
      .catch(fail('Health check failed:'));
  }

  function cancelCheck() {
    S.tauriInvoke('health_cancel')
      .then(function (result) {
        render(JSON.parse(result));
        pollState();
      })
      .catch(fail('Could not cancel the health check:'));
  }

  function exportReport() {
    S.tauriInvoke('health_export_markdown')
      .then(function (result) {
        var data = JSON.parse(result);
        byId('health-check-export-status').textContent = data.statusMessage;
        if (payload) { payload.exportPath = data.savedPath; }
      })
      .catch(function (err) {
        byId('health-check-export-status').textContent = String(err);
      });
  }

  function optimize() {
    S.tauriInvoke('health_optimize')
      .then(function (result) {
        var data = JSON.parse(result);
        S.healthCleanupRequest = data.requestJson;
        byId('health-check-status').textContent = data.statusMessage;
        if (state.currentKey === 'storage') {
          if (typeof S.showCleanupCard === 'function') { S.showCleanupCard(); }
        } else {
          S.navigate(data.navigateTo);
        }
      })
      .catch(function (err) {
        byId('health-check-status').textContent = String(err);
      });
  }

  function showCards() {
    var onPage = state.currentKey === 'home' && featureOn();
    byId('health-score-card').hidden = !onPage;
    byId('health-check-card').hidden = !onPage;
    if (onPage && !loaded) {
      loadCheck();
    }
    if (onPage && !scoreLoaded) {
      refreshScore();
    }
  }

  byId('health-check-run').addEventListener('click', runCheck);
  byId('health-check-cancel').addEventListener('click', cancelCheck);
  byId('health-check-export').addEventListener('click', exportReport);
  byId('health-check-optimize').addEventListener('click', optimize);
  byId('health-score-refresh').addEventListener('click', refreshScore);

  S.showHealthCards = showCards;
  S.runHealthCheck = runCheck;

  if (!window.__FPM_POPOUT_PAGE__ && window.__TAURI__ && window.__TAURI__.event &&
      window.__TAURI__.event.listen) {
    window.__TAURI__.event.listen('fpm-open-health', function () {
      if (!featureOn()) {
        if (typeof S.showToast === 'function') {
          S.showToast('Health check is turned off in Features.', { kind: 'info' });
        }
        return;
      }
      if (typeof S.navigate === 'function') { S.navigate('home'); }
      runCheck();
    });
  }
})();
