// SPDX-License-Identifier: GPL-3.0-or-later
// Notification centre (card V10-R3-12): header bell, unread badge and the persisted history list.

(function () {
  'use strict';

  var S = window.FpmShell;
  var byId = function (id) { return document.getElementById(id); };
  var button = byId('notifications-button');
  var panel = byId('notifications-panel');
  var badge = byId('notifications-badge');
  var list = byId('notifications-list');
  var empty = byId('notifications-empty');
  var statusEl = byId('notifications-status');
  var open = false;

  function call(command, args) {
    return S.tauriInvoke(command, args || {});
  }

  function errorText(err) {
    return err && err.message ? err.message : String(err);
  }

  function render(data) {
    badge.hidden = data.unreadCount <= 0;
    badge.textContent = data.unreadCount > 99 ? '99+' : String(data.unreadCount);
    button.setAttribute('aria-label', data.unreadCount > 0
      ? 'Notifications, ' + data.unreadCount + ' unread'
      : 'Notifications');
    empty.hidden = !data.isEmpty;
    list.innerHTML = '';
    data.entries.forEach(function (entry) {
      var li = document.createElement('li');
      li.className = 'notification-row' + (entry.isRead ? '' : ' unread');
      li.dataset.notificationId = entry.id;
      var head = document.createElement('strong');
      head.textContent = entry.kindLabel + ' — ' + entry.title;
      var message = document.createElement('p');
      message.className = 'note';
      message.textContent = entry.message;
      var meta = document.createElement('p');
      meta.className = 'note';
      meta.textContent = entry.timeText + (entry.automationName ? ' — ' + entry.automationName : '');
      li.appendChild(head);
      li.appendChild(message);
      li.appendChild(meta);
      list.appendChild(li);
    });
    if (data.status) {
      statusEl.textContent = data.status;
    }
  }

  function refresh() {
    return call('notifications_state')
      .then(function (json) { render(JSON.parse(json)); })
      .catch(function (err) { statusEl.textContent = errorText(err); });
  }

  function setOpen(next) {
    open = next;
    panel.hidden = !open;
    button.setAttribute('aria-expanded', open ? 'true' : 'false');
    if (open) {
      refresh();
    }
  }

  button.addEventListener('click', function () { setOpen(!open); });
  byId('notifications-close').addEventListener('click', function () { setOpen(false); });

  byId('notifications-mark-read').addEventListener('click', function () {
    call('notifications_mark_all_read')
      .then(function (json) { render(JSON.parse(json)); })
      .catch(function (err) { statusEl.textContent = errorText(err); });
  });

  byId('notifications-clear').addEventListener('click', function () {
    call('notifications_clear')
      .then(function (json) { render(JSON.parse(json)); })
      .catch(function (err) { statusEl.textContent = errorText(err); });
  });

  S.refreshNotifications = refresh;
  refresh();
})();
