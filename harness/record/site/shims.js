// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase tooling; no original code copied.

// Ambient shims for the ORACLE recording (layer 4) — the HOST-side
// globals the original chrome modules read at LOAD time (the
// class-field Services.prefs reads, the ChromeUtils.defineESModuleGetters
// / defineLazyGetter calls, the gZenWorkspaces init guard). Loaded as
// a CLASSIC script before the module script (classic runs first;
// modules are deferred), so the shims are in place before the module
// graph evaluates.
//
// The shims NEVER feed traced values: the traced facts ride the
// probe side (the page.evaluate mocks); the shims only keep the
// module graph ALIVE. An unshimmed ES getter throws on ACCESS (a
// clean failure instead of a silent wrong value). Per-family
// extension — extend as new families need more globals (the README).
(function installZenOracleShims() {
  if (window.__zenOracleShims) {
    return;
  }
  window.__zenOracleShims = true;

  // The observer log (the batch-35 extension): the
  // #initNativeAccentColorInvalidation registrations RECORDED
  // here (instead of dropped) — the invalidate Q2497 closure
  // becomes probe-reachable (the legs grab it from the log and
  // fire it; the families that do not read the log keep the old
  // no-op domain — recording is a superset).
  window.__zenObsLog = [];

  window.gZenWorkspaces = { privateWindowOrDisabled: true, allTabGroups: [] };

  window.Services = {
    appinfo: { OS: "Linux" },
    prefs: {
      getIntPref: (name, fallback) => fallback,
      getBoolPref: (name, fallback) => (fallback === undefined ? false : fallback),
      getCharPref: (name, fallback) => (fallback === undefined ? "" : fallback),
      // The accent family (INTEGRATION-32): the traced pref value
      // rides the probe side; the default keeps an unmocked read
      // clean (the getCharPref domain — the empty string).
      getStringPref: (name) => "",
      // Observer plumbing (the #initNativeAccentColorInvalidation
      // registration — construction-time ambient, INTEGRATION-32;
      // the RECORDING extension — INTEGRATION-35, see above).
      addObserver: (name, cb) => {
        window.__zenObsLog.push({ kind: "prefs", name: name, cb: cb });
      },
      removeObserver: () => {},
    },
    obs: {
      addObserver: (cb, topic) => {
        window.__zenObsLog.push({ kind: "obs", topic: topic, cb: cb });
      },
      removeObserver: () => {},
      // The zen-theme-change notifier (:288) — kept alive for the
      // handler families (nothing reads it yet; the shims never
      // feed traced values).
      notifyObservers: () => {},
    },
    scriptSecurityManager: { getSystemPrincipal: () => null },
  };

  window.Ci = new Proxy({}, { get: (_target, key) => "stub-iface:" + String(key) });
  window.Cc = {
    createInstance: () => ({}),
    getService: () => ({}),
  };

  // The private-window probe (:342 — the isPrivateWindow getter
  // reads it; the batch-35 extension — the invalidate Q2497 leg
  // reaches isDarkMode through getNativeAccentColor :2357). The
  // false domain: the traced legs run non-private (the probe
  // mocks the matchMedia answer side; a future family can
  // replace the global before construction — the getter reads
  // it at access time).
  window.PrivateBrowsingUtils = { isWindowPrivate: () => false };

  window.ChromeUtils = {
    defineESModuleGetters: (obj, map) => {
      for (const [name, url] of Object.entries(map)) {
        Object.defineProperty(obj, name, {
          configurable: true,
          get() {
            throw new Error("oracle-shim: unshimmed ES getter " + name + " (" + url + ")");
          },
        });
      }
    },
    defineLazyGetter: (obj, name, getter) => {
      let defined = false;
      Object.defineProperty(obj, name, {
        configurable: true,
        get() {
          if (!defined) {
            const value = getter();
            defined = true;
            Object.defineProperty(obj, name, { value, configurable: true });
          }
          return obj[name];
        },
      });
    },
  };

  window.gBrowser = {
    isTabGroup: () => false,
    isTabGroupLabel: () => false,
  };
})();
