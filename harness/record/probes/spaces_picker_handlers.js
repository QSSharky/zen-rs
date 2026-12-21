// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase tooling; no original code copied.

// The spaces picker-HANDLER (Q2503/Q2510/Q2509/Q2506) oracle probe —
// the RUNNER route on the REAL constructor (the batch-32 precedent):
// the four handler methods are PUBLIC (:2396 recalculateDots, :2422
// openThemePickerForWorkspace, :2489 handlePanelClose, :2501
// handlePanelOpen) but read PRIVATE state (#editingWorkspaceId :2402)
// and touch the panel/DOM — the legs shadow the plain methods/
// properties with instance mocks (createDot, initThemePicker,
// uninitThemePicker, updateCurrentWorkspace, onWorkspaceChange,
// panel), fake the clock (window.setTimeout shadow + manual fire —
// the fake-timer pattern of the port tests), and mock
// window.PanelMultiView (the bare identifier :385/:2426 — a global,
// no ES import binding to fight). The gZenWorkspaces.getActiveWorkspace
// mock rides the AMBIENT CONTRACT (the active workspace EXISTS at
// panel-close — a null pass would TypeError at onWorkspaceChange).
// The P5 quirk witness: the "" editing-workspace id is JS-FALSY —
// the close block SKIPS and the field SURVIVES (the getter reads it
// back); the P10 whitespace pin: " " is TRUTHY — the block fires.
async page => {
  const errors = [];
  page.on("pageerror", e => errors.push(String(e)));
  await page.goto("http://127.0.0.1:8765/runner.html?mod=ZenGradientGenerator.mjs");
  await page.waitForFunction(() => !!window.__mod, null, { timeout: 10000 });
  const result = await page.evaluate(() => {
    const legs = [];
    const mkMatchMedia = matches => {
      Object.defineProperty(window, "matchMedia", {
        value: q => ({ matches }),
        writable: true,
        configurable: true,
      });
    };
    // The shared mock kit — a fresh recorder per leg.
    const kit = () => {
      const log = [];
      const g = new window.__mod.nsZenThemePicker();
      g.createDot = (color, fromWorkspace) =>
        log.push(["create_dot", color, fromWorkspace]);
      g.initThemePicker = () => log.push(["init_theme_picker"]);
      g.uninitThemePicker = () => log.push(["uninit_theme_picker"]);
      g.updateCurrentWorkspace = (...args) =>
        log.push(["update_current_workspace", ...args]);
      g.onWorkspaceChange = ws => log.push(["workspace_changed", ws]);
      g.panel = {
        setAttribute: (name, value) => log.push(["panel_set_attribute", name, value]),
        removeAttribute: name => log.push(["panel_remove_attribute", name]),
      };
      return { log, g };
    };
    // Leg RD1: recalculateDots([c1, c2]) — the call-count, the
    // ORDER, the VERBATIM true second argument.
    {
      mkMatchMedia(false);
      const { log, g } = kit();
      const c1 = { c: "red", isPrimary: true, isCustom: false, algorithm: "linear", lightness: 50 };
      const c2 = { c: [255, 0, 0], isPrimary: false, isCustom: true, algorithm: "sine", lightness: 33.5 };
      g.recalculateDots([c1, c2]);
      legs.push(["recalc_dots_two", log]);
    }
    // Leg RD2: the empty array — zero calls (no crash).
    {
      mkMatchMedia(false);
      const { log, g } = kit();
      g.recalculateDots([]);
      legs.push(["recalc_dots_empty", log]);
    }
    // Leg PO1: handlePanelOpen — init SYNCHRONOUSLY, the timer
    // registers 200, the update seam stays SILENT until the fire.
    {
      mkMatchMedia(false);
      const { log, g } = kit();
      const origSetTimeout = window.setTimeout;
      let fake = null;
      try {
        window.setTimeout = (cb, delay) => {
          fake = { cb, delay };
        };
        g.handlePanelOpen();
      } finally {
        window.setTimeout = origSetTimeout;
      }
      const syncLog = log.slice();
      const delay = fake ? fake.delay : null;
      if (fake) fake.cb(); // the deferred fire (caller-side).
      legs.push(["panel_open_sequence", syncLog, delay, log.slice(syncLog.length)]);
    }
    // Leg PC1: handlePanelClose — the defaults (updated undefined
    // + null field): uninit ONLY; the field stays null.
    {
      mkMatchMedia(false);
      const { log, g } = kit();
      g.handlePanelClose();
      legs.push(["panel_close_defaults", log, g.editingWorkspaceId]);
    }
    // Leg PC2: updated TRUE + a non-empty field — the full
    // sequence (update(false) → uninit → setAttribute →
    // workspaceChanged(active)); the field goes null.
    {
      mkMatchMedia(false);
      const { log, g } = kit();
      window.PanelMultiView = { openPopup: () => {} };
      window.gZenWorkspaces.getActiveWorkspace = () => ({
        uuid: "w-active",
        container_tab_id: 7,
      });
      g.openThemePickerForWorkspace(
        { uuid: "uuid-1", container_tab_id: 3 },
        {},
        {}
      );
      log.length = 0; // the setup sequence is NOT the leg.
      g.updated = true;
      g.handlePanelClose();
      legs.push(["panel_close_updated", log, g.editingWorkspaceId]);
    }
    // Leg PC3 (the P5 quirk): the "" field is JS-FALSY — the
    // block SKIPS, the field SURVIVES (a naive is_some() would
    // overwrite it).
    {
      mkMatchMedia(false);
      const { log, g } = kit();
      window.PanelMultiView = { openPopup: () => {} };
      g.openThemePickerForWorkspace({ uuid: "", container_tab_id: 3 }, {}, {});
      log.length = 0;
      g.handlePanelClose();
      legs.push(["panel_close_empty_field", log, g.editingWorkspaceId]);
    }
    // Leg PC4 (the P10 pin): the whitespace field is TRUTHY —
    // the block fires (the field goes null).
    {
      mkMatchMedia(false);
      const { log, g } = kit();
      window.PanelMultiView = { openPopup: () => {} };
      window.gZenWorkspaces.getActiveWorkspace = () => ({
        uuid: "w-active",
        container_tab_id: 7,
      });
      g.openThemePickerForWorkspace({ uuid: " ", container_tab_id: 3 }, {}, {});
      log.length = 0;
      g.handlePanelClose();
      legs.push(["panel_close_whitespace_field", log, g.editingWorkspaceId]);
    }
    // Leg PO2: openThemePickerForWorkspace — the call ORDER
    // (state → change → removeAttribute → openPopup) + the
    // VERBATIM literals + the field write.
    {
      mkMatchMedia(false);
      const { log, g } = kit();
      const popupLog = [];
      window.PanelMultiView = {
        openPopup: (panel, anchor, opts) =>
          popupLog.push([opts.position, opts.triggerEvent]),
      };
      const ws = { uuid: "w-1", container_tab_id: 3 };
      g.openThemePickerForWorkspace(ws, { anchor: true }, { event: true });
      legs.push([
        "open_picker_sequence",
        log,
        popupLog,
        log[0][1] === ws, // the P2 identity: the SAME workspace.
        g.editingWorkspaceId,
      ]);
    }
    // Leg PO3 (the P7 pin): the empty uuid is NOT filtered —
    // the write takes "" verbatim.
    {
      mkMatchMedia(false);
      const { log, g } = kit();
      window.PanelMultiView = { openPopup: () => {} };
      g.openThemePickerForWorkspace({ uuid: "", container_tab_id: 3 }, {}, {});
      legs.push(["open_picker_empty_uuid", log, g.editingWorkspaceId]);
    }
    return legs;
  });
  return JSON.stringify({ probe: "spaces_picker_handlers", errors, result });
}