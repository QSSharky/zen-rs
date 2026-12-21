// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase tooling; no original code copied.

// The spaces colour-outputs (Q2424/Q2485) oracle probe — the
// RUNNER route: the exported class nsZenThemePicker rides
// window.__mod; the legs run on Object.create(prototype) (the
// compositing precedent — hsbToRgb :806 + hexToRgb :1932 are PURE
// methods: they read NO constructor state, NO `this`, no private
// fields). The QUIRK legs ride the record VERBATIM (oracle
// discipline): the negative-hue RAW-fmod disagreement (x uses the
// raw hue, sector the normalised one), the ties toward +∞
// (Math.round), the no-clamp overflow, the absorption of
// -1e-16 into 360.0, the IEEE-deterministic fmod at 1e308; the
// hex side: the 3-digit expansion, the case-insensitive digits,
// the odd-length tail parse, the longest-prefix parseInt. The
// NaN-producing legs (the B087 seam + the hex falsy components)
// stay OUT of the record — the trace format carries no NaN
// (the format_time precedent; the port pins them).
async page => {
  const errors = [];
  page.on("pageerror", e => errors.push(String(e)));
  await page.goto("http://127.0.0.1:8765/runner.html?mod=ZenGradientGenerator.mjs");
  await page.waitForFunction(() => !!window.__mod, null, { timeout: 10000 });
  const result = await page.evaluate(() => {
    const g = Object.create(window.__mod.nsZenThemePicker.prototype);
    const legs = [];
    // --- hsbToRgb (Q2424) ---
    legs.push(["hsb_red", g.hsbToRgb(0, 1, 1)]);
    legs.push(["hsb_negative_hue", g.hsbToRgb(-90, 1, 1)]);
    legs.push(["hsb_negative_tie", g.hsbToRgb(-30, 1, 1)]);
    legs.push(["hsb_wrap_360", g.hsbToRgb(360, 1, 1)]);
    legs.push(["hsb_wrap_450", g.hsbToRgb(450, 1, 1)]);
    legs.push(["hsb_round_tie", g.hsbToRgb(0, 0.5, 0.5)]);
    legs.push(["hsb_sector_one", g.hsbToRgb(1, 1, 1)]);
    legs.push(["hsb_overflow_saturation", g.hsbToRgb(0, 2, 1)]);
    legs.push(["hsb_overflow_brightness", g.hsbToRgb(0, 1, 2)]);
    legs.push(["hsb_tiny_negative", g.hsbToRgb(-1e-16, 1, 1)]);
    legs.push(["hsb_huge_fmod", g.hsbToRgb(1e308, 1, 1)]);
    // --- hexToRgb (Q2485) ---
    legs.push(["hex_six", g.hexToRgb("#ff8800")]);
    legs.push(["hex_three_upper", g.hexToRgb("#F80")]);
    legs.push(["hex_mixed_case", g.hexToRgb("#AbCdEf")]);
    legs.push(["hex_no_prefix", g.hexToRgb("ff8800")]);
    legs.push(["hex_odd_five", g.hexToRgb("#12345")]);
    legs.push(["hex_prefix_quirk", g.hexToRgb("#1g2345")]);
    return legs;
  });
  return JSON.stringify({ probe: "spaces_color_outputs", errors, result });
}