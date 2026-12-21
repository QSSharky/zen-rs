// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase tooling; no original code copied.

// The spaces colour-conversions (Q2389-Q2394) oracle probe —
// EXTRACTION recording (the format_relative_time precedent): the
// six conversion functions are TOP-LEVEL (not exported, not class
// methods), so the probe fetches the module text VERBATIM, appends
// ONE export line (binding-reachability — the code runs UNCHANGED)
// and re-imports it as a blob module (the specifiers go ABSOLUTE —
// the blob base has no path). The legs are pure f64 math; the
// transcendental legs (powf 2.4 / cbrt) ride the trace expected
// side VERBATIM (oracle discipline) — any Rust-vs-JS ulp dust is
// recorded as a host divergence, NOT fixed. The NaN/Infinity legs
// are NOT trace-representable (the JSON format carries no NaN).
async page => {
  const errors = [];
  page.on("pageerror", e => errors.push(String(e)));
  await page.goto("http://127.0.0.1:8765/runner.html?mod=ZenGradientGenerator.mjs");
  await page.waitForFunction(() => !!window.__mod, null, { timeout: 10000 });
  const result = await page.evaluate(async () => {
    const src = await (await fetch("/zen-mod/ZenGradientGenerator.mjs")).text();
    const abs = src.replaceAll("/zen-mod/", "http://127.0.0.1:8765/zen-mod/");
    const blob = new Blob(
      [
        abs +
          "\nexport { toLinear, toGamma, srgbToLinear, linearToSrgb, rgbToOklab, oklabToRgb };\n",
      ],
      { type: "text/javascript" }
    );
    const mod = await import(URL.createObjectURL(blob));
    const legs = [];
    const push = (name, value) => legs.push([name, value]);
    // toLinear — single light channel (Q2389).
    push("to_linear_zero", mod.toLinear(0));
    push("to_linear_one", mod.toLinear(1));
    push("to_linear_low_boundary", mod.toLinear(0.04));
    push("to_linear_half", mod.toLinear(0.5));
    push("to_linear_negative", mod.toLinear(-0.3));
    // toGamma — inverse transfer (Q2390); the a=1 tail is 0.9999999999999999.
    push("to_gamma_zero", mod.toGamma(0));
    push("to_gamma_one", mod.toGamma(1));
    push("to_gamma_linear_seg", mod.toGamma(0.001));
    push("to_gamma_half", mod.toGamma(0.5));
    // srgbToLinear — 0-255 channel scale (Q2391).
    push("srgb_to_linear_zero", mod.srgbToLinear(0));
    push("srgb_to_linear_128", mod.srgbToLinear(128));
    push("srgb_to_linear_255", mod.srgbToLinear(255));
    // linearToSrgb — clamped back to 0-255 (Q2392).
    push("linear_to_srgb_zero", mod.linearToSrgb(0));
    push("linear_to_srgb_half", mod.linearToSrgb(0.5));
    push("linear_to_srgb_one", mod.linearToSrgb(1));
    // rgbToOklab — 0-255 colour into Oklab (Q2393).
    push("rgb_to_oklab_black", mod.rgbToOklab([0, 0, 0]));
    push("rgb_to_oklab_white", mod.rgbToOklab([255, 255, 255]));
    push("rgb_to_oklab_red", mod.rgbToOklab([255, 0, 0]));
    // oklabToRgb — Oklab back to 0-255 (Q2394).
    push("oklab_to_rgb_black", mod.oklabToRgb([0, 0, 0]));
    push("oklab_to_rgb_pure_l", mod.oklabToRgb([0.5, 0, 0]));
    push("oklab_to_rgb_white", mod.oklabToRgb([1, 0, 0]));
    // round-trip rgb -> oklab -> rgb (red).
    push("round_trip_red", mod.oklabToRgb(mod.rgbToOklab([255, 0, 0])));
    return legs;
  });
  return JSON.stringify({ probe: "spaces_color_conversions", errors, result });
}