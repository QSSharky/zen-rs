// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase tooling; no original code copied.

// The updateFolderIcon (Q1158) oracle probe — the PUBLIC-method
// path: the mock group carries querySelector/collapsed/
// hasAttribute; the mock svg records the setAttribute triples in
// the VERBATIM call order. The default-parameter legs OMIT the
// state argument (the JS default "auto" — the trace carries the
// RESOLVED value; the default is the caller's concern).
async page => {
  const errors = [];
  page.on("pageerror", e => errors.push(String(e)));
  await page.goto("http://127.0.0.1:8765/runner.html?mod=ZenFolders.mjs");
  await page.waitForFunction(() => !!window.gZenFolders, null, { timeout: 10000 });
  const result = await page.evaluate(() => {
    const legs = [];
    const mkCase = (name, collapsed, hasActive, withSvg, stateArg) => {
      const sets = [];
      const svg = withSvg
        ? {
            setAttribute: (attrName, attrValue) => sets.push([41, attrName, attrValue]),
          }
        : null;
      const group = {
        collapsed,
        hasAttribute: attr => attr === "has-active" && hasActive,
        querySelector: sel => (sel === "svg" ? svg : null),
      };
      const result =
        stateArg === undefined
          ? window.gZenFolders.updateFolderIcon(group)
          : window.gZenFolders.updateFolderIcon(group, stateArg);
      legs.push([name, result, sets]);
    };
    mkCase("auto_collapsed", true, false, true);
    mkCase("auto_open", false, true, true);
    mkCase("collapsed_active", true, true, true);
    mkCase("explicit_state", true, true, true, "open");
    mkCase("no_svg", true, true, false);
    return legs;
  });
  return JSON.stringify({ probe: "update_folder_icon", errors, result });
}
