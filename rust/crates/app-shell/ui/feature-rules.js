// SPDX-License-Identifier: GPL-3.0-or-later
// Feature dependency rules for the UI (card V10-R1-08). The registry data comes from Rust;
// these helpers only compute which requirements or dependents a toggle affects.

(function () {
  'use strict';

  var S = window.FpmShell;
  var state = S.state;

  var GROUPS = ['clean', 'speed', 'protect', 'tools', 'media', 'advanced', 'app'];

  function featureById(id) {
    for (var i = 0; i < state.features.length; i++) {
      if (state.features[i].id === id) {
        return state.features[i];
      }
    }
    return null;
  }

  function titles(list) {
    return list.map(function (feature) { return feature.title; });
  }

  function buildDraft() {
    var draft = {};
    state.features.forEach(function (feature) {
      draft[feature.id] = feature.enabled === true;
    });
    return draft;
  }

  function requirementsToEnable(draft, id) {
    if (draft[id] === true) {
      return [];
    }
    var need = {};
    var queue = [id];
    while (queue.length > 0) {
      var feature = featureById(queue.pop());
      if (!feature) {
        continue;
      }
      feature.requires.forEach(function (required) {
        if (draft[required] !== true && !need[required]) {
          need[required] = true;
          queue.push(required);
        }
      });
    }
    return state.features.filter(function (item) { return need[item.id] === true; });
  }

  function dependentsToDisable(draft, id) {
    if (draft[id] !== true) {
      return [];
    }
    var hit = {};
    hit[id] = true;
    var changed = true;
    while (changed) {
      changed = false;
      state.features.forEach(function (feature) {
        if (draft[feature.id] === true && !hit[feature.id] && feature.requires.some(function (required) {
          return hit[required] === true;
        })) {
          hit[feature.id] = true;
          changed = true;
        }
      });
    }
    delete hit[id];
    return state.features.filter(function (item) { return hit[item.id] === true; });
  }

  function normalize(draft) {
    state.features.forEach(function (feature) {
      if (feature.core) {
        draft[feature.id] = true;
      }
    });
    var changed = true;
    while (changed) {
      changed = false;
      state.features.forEach(function (feature) {
        if (draft[feature.id] === true) {
          feature.requires.forEach(function (required) {
            if (draft[required] !== true) {
              draft[required] = true;
              changed = true;
            }
          });
        }
      });
    }
    changed = true;
    while (changed) {
      changed = false;
      state.features.forEach(function (feature) {
        if (draft[feature.id] !== true) {
          state.features.forEach(function (other) {
            if (draft[other.id] === true && other.requires.indexOf(feature.id) >= 0) {
              draft[other.id] = false;
              changed = true;
            }
          });
        }
      });
    }
    return draft;
  }

  function applyPreset(draft, name) {
    state.features.forEach(function (feature) {
      if (feature.core || name === 'everything') {
        draft[feature.id] = true;
      } else if (name === 'minimal') {
        draft[feature.id] = false;
      } else {
        draft[feature.id] = feature.default_on === true;
      }
    });
    return normalize(draft);
  }

  S.featureRules = {
    GROUPS: GROUPS,
    featureById: featureById,
    titles: titles,
    buildDraft: buildDraft,
    requirementsToEnable: requirementsToEnable,
    dependentsToDisable: dependentsToDisable,
    normalize: normalize,
    applyPreset: applyPreset
  };
})();
