// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase tooling; no original code copied.

// The spaces native-accent (Q2340/Q2498) oracle probe — the RUNNER
// route: the exported class nsZenThemePicker rides window.__mod.
// UNLIKE the compositing slice (Object.create(prototype) — the pure
// methods never touch constructor state), getNativeAccentColor
// reads the PRIVATE #nativeAccentColorCache field — an Object.create
// instance has NO private field installed (the TypeError domain), so
// the legs run on REAL constructions (new nsZenThemePicker()):
// super() is the empty nsZenMultiWindowFeature constructor, the
// #initNativeAccentColorInvalidation registration rides the shim
// observer plumbing (Services.obs + prefs.addObserver noops —
// INTEGRATION-32 shims.js extension), and the gZenWorkspaces shim
// takes the constructor's early-return path. The PLATFORM facts ride
// the probe side (the FACT-RESOLVER convention — the shims never
// feed traced values): the Services.prefs.getStringPref mock (the
// traced accent pref + the VERBATIM pref-name read log), the
// InspectorUtils.colorToRGBA stub (the traced answer + the seam-call
// log — the E1 hit witness: zero calls on the cache hit), the
// getBoolPref mock (the acrylic-sidebar allow-transparency leg —
// the class field reads it at CONSTRUCTION, so the mock precedes the
// construction). The isDarkMode getter (:346) SHADOWS with an
// instance data property (Object.defineProperty — the batch-30
// accessor-shadowing precedent; plain assignment is a sloppy-mode
// no-op on an accessor). The recorded legs ride the trace expected
// side VERBATIM (oracle discipline).
async page => {
  const errors = [];
  page.on("pageerror", e => errors.push(String(e)));
  await page.goto("http://127.0.0.1:8765/runner.html?mod=ZenGradientGenerator.mjs");
  await page.waitForFunction(() => !!window.__mod, null, { timeout: 10000 });
  const result = await page.evaluate(() => {
    const legs = [];
    // One cold leg: mock the platform facts, construct fresh,
    // shadow isDarkMode, call getNativeAccentColor once.
    const runLeg = (name, opts) => {
      const seamNames = [];
      const prefReads = [];
      window.Services.prefs.getStringPref = pname => {
        prefReads.push(pname);
        return opts.pref;
      };
      window.Services.prefs.getBoolPref = (pname, fb) =>
        pname === "zen.theme.acrylic-sidebar"
          ? opts.allow
          : fb === undefined
            ? false
            : fb;
      let seamCount = 0;
      Object.defineProperty(window, "InspectorUtils", {
        value: {
          colorToRGBA: (cname, _doc) => {
            seamNames.push(cname);
            seamCount += 1;
            return opts.rgba;
          },
        },
        writable: true,
        configurable: true,
      });
      const g = new window.__mod.nsZenThemePicker();
      Object.defineProperty(g, "isDarkMode", {
        value: opts.dark,
        writable: true,
        configurable: true,
      });
      const out = g.getNativeAccentColor();
      legs.push([name, out, seamNames, seamCount, prefReads]);
    };
    // E2: the AccentColor sentinel, DARK — p=80 blend with the dark
    // base slice + the dark output blend p=40 (the E2d quirk: the
    // cache takes the PRE-dark triple — witnessed by the hit leg).
    runLeg("dark_accentcolor_cold", {
      pref: "AccentColor",
      dark: true,
      allow: false,
      rgba: { r: 165, g: 85, b: 45, a: 1 },
    });
    // The AccentColor sentinel, LIGHT — p=50 blend + the spread copy.
    runLeg("light_accentcolor_cold", {
      pref: "AccentColor",
      dark: false,
      allow: false,
      rgba: { r: 165, g: 85, b: 45, a: 1 },
    });
    // E3: the hex branch — resolve NEVER fires (the seam log stays
    // empty; hex=1, resolve=0 — the E3 pin).
    runLeg("hex_cold_light", {
      pref: "#ff8800",
      dark: false,
      allow: false,
      rgba: null,
    });
    // E5: the resolve falsy seam (null = the B093 R2/R3 pins) →
    // [0,0,0] inside the AccentColor blend.
    runLeg("falsy_resolve_cold_dark", {
      pref: "AccentColor",
      dark: true,
      allow: false,
      rgba: null,
    });
    // E2a: allow_transparency_on_sidebar does NOT touch the accent —
    // the opacity element is sliced OFF before the blend (the result
    // is rgb-equal to the dark_accentcolor_cold leg).
    runLeg("allow_transparency_dark", {
      pref: "AccentColor",
      dark: true,
      allow: true,
      rgba: { r: 165, g: 85, b: 45, a: 1 },
    });
    // E1/W1: the cache HIT — two calls on ONE instance: call1 (dark,
    // AccentColor) warms the cache; the isDarkMode shadow flips to
    // light; call2 hits the cache (ZERO seam calls — the E1 witness)
    // and returns the FRESH equal spread copy of the CACHED pre-dark
    // triple (the E2d cache-content witness).
    {
      const seamNames = [];
      const prefReads = [];
      window.Services.prefs.getStringPref = pname => {
        prefReads.push(pname);
        return "AccentColor";
      };
      window.Services.prefs.getBoolPref = (pname, fb) =>
        pname === "zen.theme.acrylic-sidebar"
          ? false
          : fb === undefined
            ? false
            : fb;
      let seamCount = 0;
      Object.defineProperty(window, "InspectorUtils", {
        value: {
          colorToRGBA: (cname, _doc) => {
            seamNames.push(cname);
            seamCount += 1;
            return { r: 165, g: 85, b: 45, a: 1 };
          },
        },
        writable: true,
        configurable: true,
      });
      const g = new window.__mod.nsZenThemePicker();
      Object.defineProperty(g, "isDarkMode", {
        value: true,
        writable: true,
        configurable: true,
      });
      const out1 = g.getNativeAccentColor();
      const count1 = seamCount;
      Object.defineProperty(g, "isDarkMode", {
        value: false,
        writable: true,
        configurable: true,
      });
      seamCount = 0;
      const out2 = g.getNativeAccentColor();
      legs.push([
        "cache_hit_light",
        [out1, out2],
        seamNames,
        [count1, seamCount],
        prefReads,
      ]);
    }
    return legs;
  });
  return JSON.stringify({ probe: "spaces_native_accent", errors, result });
}