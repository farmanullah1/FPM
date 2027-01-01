// SPDX-License-Identifier: GPL-3.0-or-later
// v11 B1 page module runtime: builds DOM from compact specs with textContent only.

(function () {
  'use strict';

  function create(spec) {
    var tag = spec[0];
    var attrs = spec[1] || {};
    var node = document.createElement(tag);
    Object.keys(attrs).forEach(function (key) {
      node.setAttribute(key, attrs[key]);
    });
    var children = spec[2];
    if (typeof children === 'string') {
      node.textContent = children;
    } else if (Array.isArray(children)) {
      children.forEach(function (child) {
        if (typeof child === 'string') {
          node.appendChild(document.createTextNode(child));
        } else {
          node.appendChild(create(child));
        }
      });
    }
    return node;
  }

  function mount(specs) {
    var content = document.getElementById('content');
    if (!content) {
      return;
    }
    specs.forEach(function (spec) {
      content.appendChild(create(spec));
    });
  }

  window.FpmPages = { mount: mount, create: create };
})();
