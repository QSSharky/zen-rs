// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase tooling; no original code copied.

// The spaces picker-STATE (Q2497/Q2504/Q2505/Q2513) oracle probe —
// the RUNNER route on the REAL constructor (the batch-32 precedent):
// every leg reads/writes PRIVATE class fields (#nativeAccentColorCache
// :194, #editingWorkspaceId :2402, #gradientsCache :191 — an
// Object.create instance has NO private field installed, the
// TypeError domain), so the legs run on new nsZenThemePicker()
// (super() empty + shim observer-plumbing + gZenWorkspaces early
// return). The invalidate Q2497 closure (:2314 — an arrow-const
// inside #initNativeAccentColorInvalidation, NOT a method) rides the
// batch-35 shim extension: the constructor-time registrations
// RECORD into window.__zenObsLog — the leg grabs the closure and
// fires it (the refetch witness: getNativeAccentColor fires
// getStringPref AGAIN after the invalidation — the cache went null).
// The workspace_being_edited Q2505 getter legs route on the :2402
// field DEFAULT (null — the from_id miss fires the active fallback;
// the HIT-lazy leg is a fixture — the field writer :2423 rides the
// panel/popup path). The invalidate_gradient_cache Q2513 legs pin
// the notify log (the VERBATIM uuid) + the ?. element guard
// (caller-side domain — recorded probe-side) + the Map-bracket
// quirk (the port docs).
async page => {
  const errors = [];
  page.on("pageerror", e => errors.push(String(e)));
  await page.goto("http://127.0.0.1:8765/runner.html?mod=ZenGradientGenerator.mjs");
  await page.waitForFunction(() => !!window.__mod, null, { timeout: 10000 });
  const result = await page.evaluate(() => {
    const legs = [];
    // The matchMedia mock (the isDarkMode getter :357 reads it —
    // false = light mode, the batch-33/34 convention).
    const mkMatchMedia = matches => {
      Object.defineProperty(window, "matchMedia", {
        value: q => ({ matches }),
        writable: true,
        configurable: true,
      });
    };
    // Leg A: invalidate (Q2497) — the observer-log route.
    {
      mkMatchMedia(false);
      let prefCalls = 0;
      window.Services.prefs.getStringPref = pname => {
        if (pname === "zen.theme.accent-color") {
          prefCalls += 1;
          return "#ff0000";
        }
        return "";
      };
      window.__zenObsLog.length = 0;
      const g = new window.__mod.nsZenThemePicker();
      const obsEntries = window.__zenObsLog.slice();
      const warm = g.getNativeAccentColor();
      const count1 = prefCalls;
      // The invalidate closure — registered on BOTH observers
      // (:2316 obs + :2317 prefs — the same arrow-const).
      const entry = obsEntries.find(
        e => e.kind === "obs" && e.topic === "look-and-feel-changed"
      );
      entry.cb();
      const after = g.getNativeAccentColor();
      const count2 = prefCalls;
      entry.cb(); // DOUBLE invalidation — idempotent, no crash.
      const third = g.getNativeAccentColor();
      const count3 = prefCalls;
      legs.push([
        "invalidate_refetch",
        [warm, after, third],
        [count1, count2, count3],
        obsEntries.map(e => [e.kind, e.kind === "obs" ? e.topic : e.name]),
      ]);
    }
    // Leg B: editing_workspace_id (Q2504) — the :2402 field
    // default (null — the projection answers None).
    {
      mkMatchMedia(false);
      const g = new window.__mod.nsZenThemePicker();
      legs.push(["editing_workspace_id_default", g.editingWorkspaceId]);
    }
    // Leg C: workspace_being_edited (Q2505) — the null id + the
    // active fallback (the ??-chain: from_id(null) misses, the
    // active seam fires exactly once).
    {
      mkMatchMedia(false);
      const fromIdCalls = [];
      let activeCalls = 0;
      window.gZenWorkspaces.getWorkspaceFromId = id => {
        fromIdCalls.push(id);
        return null;
      };
      window.gZenWorkspaces.getActiveWorkspace = () => {
        activeCalls += 1;
        return { uuid: "w-active", container_tab_id: 7 };
      };
      const g = new window.__mod.nsZenThemePicker();
      const out = g.workspaceBeingEdited;
      legs.push(["wbe_fallback", out, fromIdCalls, activeCalls]);
    }
    // Leg D: workspace_being_edited — BOTH null (the ??-chain
    // answers null; the fallback still fired exactly once).
    {
      mkMatchMedia(false);
      const fromIdCalls = [];
      let activeCalls = 0;
      window.gZenWorkspaces.getWorkspaceFromId = id => {
        fromIdCalls.push(id);
        return null;
      };
      window.gZenWorkspaces.getActiveWorkspace = () => {
        activeCalls += 1;
        return null;
      };
      const g = new window.__mod.nsZenThemePicker();
      const out = g.workspaceBeingEdited;
      legs.push(["wbe_both_null", out, fromIdCalls, activeCalls]);
    }
    // Leg E: invalidate_gradient_cache (Q2513) — the notify log
    // (the VERBATIM uuid; the empty cache — no crash).
    {
      mkMatchMedia(false);
      const notified = [];
      window.gZenWorkspaces.workspaceElement = uuid => ({
        onGradientCacheChanged: () => notified.push(uuid),
      });
      const g = new window.__mod.nsZenThemePicker();
      g.invalidateGradientCache("w-1");
      legs.push(["igc_notify", notified]);
    }
    // Leg F: igc — the ?. element guard (no element — the
    // callback NEVER fires; the caller-side domain, recorded
    // probe-side: the port seam fires unconditionally).
    {
      mkMatchMedia(false);
      const notified = [];
      window.gZenWorkspaces.workspaceElement = uuid => undefined;
      const g = new window.__mod.nsZenThemePicker();
      g.invalidateGradientCache("w-2");
      legs.push(["igc_no_element", notified]);
    }
    // Leg G: igc — the double call (the notify ORDER: the VERBATIM
    // uuids in call order).
    {
      mkMatchMedia(false);
      const notified = [];
      window.gZenWorkspaces.workspaceElement = uuid => ({
        onGradientCacheChanged: () => notified.push(uuid),
      });
      const g = new window.__mod.nsZenThemePicker();
      g.invalidateGradientCache("w-1");
      g.invalidateGradientCache("w-2");
      legs.push(["igc_double", notified]);
    }
    return legs;
  });
  return JSON.stringify({ probe: "spaces_picker_state", errors, result });
}