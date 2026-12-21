// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase tooling; no original code copied.

// The canDropElement (Q1144) oracle probe — five legs: the
// inclusive-boundary block (level+1 == max), the allow side, the
// falsy element, the absent-target NaN quirk (P4e — recorded, NOT
// fixed) and the absent element. The max rides the shim pref
// fallback (5).
async page => {
  const errors = [];
  page.on("pageerror", e => errors.push(String(e)));
  await page.goto("http://127.0.0.1:8765/runner.html?mod=ZenFolders.mjs");
  await page.waitForFunction(() => !!window.gZenFolders, null, { timeout: 10000 });
  const result = await page.evaluate(() => {
    const mkFolder = h => ({ handle: h, isZenFolder: true });
    const mkTab = h => ({ handle: h, isZenFolder: false });
    const mkTarget = lvl => ({ handle: 90, group: { level: lvl } });
    return [
      ["folder_level4_block", window.gZenFolders.canDropElement(mkFolder(21), mkTarget(4))],
      ["folder_level3_allow", window.gZenFolders.canDropElement(mkFolder(22), mkTarget(3))],
      ["tab_allow", window.gZenFolders.canDropElement(mkTab(23), mkTarget(4))],
      ["folder_absent_target_quirk", window.gZenFolders.canDropElement(mkFolder(24), undefined)],
      ["absent_element", window.gZenFolders.canDropElement(undefined, mkTarget(4))],
    ];
  });
  return JSON.stringify({ probe: "can_drop_element", errors, result });
}
