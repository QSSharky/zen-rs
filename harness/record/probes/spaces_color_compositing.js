// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase tooling; no original code copied.

// The spaces colour-compositing (Q2456/Q2472/Q2474/Q2475) oracle
// probe — the RUNNER route: the exported class nsZenThemePicker
// rides window.__mod; the legs run on Object.create(prototype)
// (the pure methods never touch constructor state). The
// compositeOverUnderlay leg SHADOWS the prototype accessors
// (get layerAlpha / get underlay — :1523/:1545) with instance
// data properties (Object.defineProperty) — the RESOLVED values
// ride the trace (the P6c precedent; the B082/B083 call-site
// resolution the port documents). The recorded legs ride the
// trace expected side VERBATIM (oracle discipline).
async page => {
  const errors = [];
  page.on("pageerror", e => errors.push(String(e)));
  await page.goto("http://127.0.0.1:8765/runner.html?mod=ZenGradientGenerator.mjs");
  await page.waitForFunction(() => !!window.__mod, null, { timeout: 10000 });
  const result = await page.evaluate(() => {
    const g = Object.create(window.__mod.nsZenThemePicker.prototype);
    const shadow = (name, value) => {
      Object.defineProperty(g, name, {
        value,
        writable: true,
        configurable: true,
      });
    };
    const legs = [];
    legs.push(["luminance_black", g.luminance([0, 0, 0])]);
    legs.push(["luminance_white", g.luminance([255, 255, 255])]);
    legs.push(["luminance_red", g.luminance([255, 0, 0])]);
    legs.push(["luminance_gray128", g.luminance([128, 128, 128])]);
    legs.push(["contrast_white_black", g.contrastRatio([255, 255, 255], [0, 0, 0])]);
    legs.push(["contrast_white_white", g.contrastRatio([255, 255, 255], [255, 255, 255])]);
    legs.push(["contrast_red_green", g.contrastRatio([255, 0, 0], [0, 255, 0])]);
    legs.push(["contrast_black_black", g.contrastRatio([0, 0, 0], [0, 0, 0])]);
    legs.push(["blend_zero", g.blendColors([0, 0, 0], [255, 255, 255], 0)]);
    legs.push(["blend_hundred", g.blendColors([0, 0, 0], [255, 255, 255], 100)]);
    legs.push(["blend_half", g.blendColors([0, 0, 0], [255, 255, 255], 50)]);
    legs.push(["blend_quarter", g.blendColors([10, 20, 30], [40, 50, 60], 25)]);
    shadow("underlay", [10, 20, 30]);
    shadow("layerAlpha", 0.5);
    legs.push(["composite_default_alpha", g.compositeOverUnderlay([73, 80, 90])]);
    shadow("layerAlpha", 0);
    legs.push(["composite_alpha_zero", g.compositeOverUnderlay([73, 80, 90])]);
    shadow("layerAlpha", 1);
    legs.push(["composite_alpha_one", g.compositeOverUnderlay([73, 80, 90])]);
    legs.push(["composite_explicit_alpha", g.compositeOverUnderlay([73, 80, 90], 0.25)]);
    return legs;
  });
  return JSON.stringify({ probe: "spaces_color_compositing", errors, result });
}