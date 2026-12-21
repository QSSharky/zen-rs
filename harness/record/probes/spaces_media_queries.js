// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase tooling; no original code copied.

// The spaces media-query (Q2448/Q2449) oracle probe — the RUNNER
// route on the REAL constructor (the batch-32 precedent): the
// isMica getter (:1497) reads the PRIVATE #mediaQueries class
// field (:192 — an Object.create instance has NO private field
// installed, the TypeError domain), so the legs run on
// new nsZenThemePicker() (super() empty + shim observer-plumbing
// + gZenWorkspaces early return). The PLATFORM fact rides the
// probe side: window.matchMedia mock (the per-leg matches answer
// + the VERBATIM query log + the call counter — the E1 HIT
// witness: the second isMica call on a warm instance fires ZERO
// matchMedia calls). The private #mediaQuery route (:1488) is
// NOT probe-reachable — the custom-query legs are B089
// fixtures (the trace side).
async page => {
  const errors = [];
  page.on("pageerror", e => errors.push(String(e)));
  await page.goto("http://127.0.0.1:8765/runner.html?mod=ZenGradientGenerator.mjs");
  await page.waitForFunction(() => !!window.__mod, null, { timeout: 10000 });
  const result = await page.evaluate(() => {
    const legs = [];
    // The matchMedia mock: query log + call counter + matches.
    const mockMatchMedia = matches => {
      const queries = [];
      let count = 0;
      Object.defineProperty(window, "matchMedia", {
        value: q => {
          queries.push(q);
          count += 1;
          return { matches };
        },
        writable: true,
        configurable: true,
      });
      return { queries, count: () => count };
    };
    // Leg 1: cold TRUE — matchMedia fires exactly once, the query
    // is VERBATIM "(-moz-windows-mica)".
    {
      const mm = mockMatchMedia(true);
      const g = new window.__mod.nsZenThemePicker();
      const out = g.isMica;
      legs.push(["mica_true_cold", out, mm.queries, mm.count()]);
    }
    // Leg 2: cold FALSE.
    {
      const mm = mockMatchMedia(false);
      const g = new window.__mod.nsZenThemePicker();
      const out = g.isMica;
      legs.push(["mica_false_cold", out, mm.queries, mm.count()]);
    }
    // Leg 3: the HIT sequence — ONE instance, TWO isMica calls:
    // call1 (matches true) warms the #mediaQueries cache; call2 =
    // HIT (ZERO matchMedia calls — the E1 witness) returning the
    // cached snapshot (the trace records the SECOND call — the
    // warmup is setup, not a recorded leg).
    {
      const mm = mockMatchMedia(true);
      const g = new window.__mod.nsZenThemePicker();
      const out1 = g.isMica;
      const count1 = mm.count();
      const out2 = g.isMica;
      const count2 = mm.count();
      legs.push(["mica_hit_sequence", [out1, out2], mm.queries, [count1, count2]]);
    }
    return legs;
  });
  return JSON.stringify({ probe: "spaces_media_queries", errors, result });
}