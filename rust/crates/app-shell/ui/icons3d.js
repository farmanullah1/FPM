// SPDX-License-Identifier: GPL-3.0-or-later
// Replaces the monochrome navigation glyphs with FPM's own 3D icons (exported
// from app/src/PCManager/Assets/Icons3D). Load after icons.js, before nav.js.
(function () {
  'use strict';
  var S = window.FpmShell;
  var base = S.makeIcon;
  var NAV = {
    home: 'nav.home', battery: 'sensors.battery', temperature: 'sensors.temperature',
    tips: 'home.tips', boost: 'home.boost', smartboost: 'home.smartboost',
    healthcheck: 'home.healthcheck', cleanup: 'home.deepcleanup', oneclick: 'home.oneclickcleanup',
    circletoact: 'home.circletoact', memory: 'memory.memory', process: 'home.process',
    protection: 'nav.protection', storage: 'nav.storage', apps: 'nav.apps',
    toolbox: 'nav.aitools', capture: 'ai.screenshot', agents: 'nav.agents',
    sensors: 'sensors.temperature', 'audio-guard': 'ai.captions',
    debloat: 'nav.debloat', downloads: 'storage.downloads', restore: 'nav.restore',
    troubleshoot: 'protection.network', health: 'home.healthcheck',
    startup: 'home.startup', 'deep-uninstall': 'apps.deepuninstall', deepuninstall: 'apps.deepuninstall',
    files: 'storage.largefiles', 'app-updates': 'apps.store', appupdates: 'apps.store', updates: 'apps.store', features: 'nav.more', appearance: 'window.pin',
    language: 'ai.translate', settings: 'nav.settings', feedback: 'nav.feedback'
  };
  S.makeIcon = function (key, small) {
    if (!NAV[key]) { return base(key, small); }
    var img = document.createElement('img');
    var dark = document.documentElement.dataset.theme === 'dark';
    img.src = 'icons/' + (dark ? 'dark' : 'light') + '/' + NAV[key] + '.svg';
    img.alt = '';
    img.setAttribute('aria-hidden', 'true');
    img.className = 'fpm-ico3d';
    return img;
  };
})();
