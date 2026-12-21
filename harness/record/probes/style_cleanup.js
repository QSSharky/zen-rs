// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase tooling; no original code copied.

// The styleCleanup (Q1202) oracle probe — a playwright-cli run-code
// file: `playwright-cli run-code --filename=./probes/style_cleanup.js`.
// The probe mocks the DOM-shaped items (the handles ride the mocks),
// calls the ORIGINAL method on the loaded instance, and returns the
// recorded (handle, property) sequence as JSON.
async page => {
  const errors = [];
  page.on("pageerror", e => errors.push(String(e)));
  await page.goto("http://127.0.0.1:8765/runner.html?mod=ZenFolders.mjs");
  await page.waitForFunction(() => !!window.gZenFolders, null, { timeout: 10000 });
  const result = await page.evaluate(() => {
    const log = [];
    const mkItem = h => ({
      style: {
        removeProperty: name => log.push([h, name]),
      },
    });
    window.gZenFolders.styleCleanup([mkItem(11), mkItem(12)]);
    return log;
  });
  return JSON.stringify({ probe: "style_cleanup", errors, result });
}
