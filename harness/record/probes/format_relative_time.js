// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase tooling; no original code copied.

// The formatRelativeTime (Q1110) oracle probe — EXTRACTION
// recording: the top-level function is NOT exported, so the probe
// fetches the module text VERBATIM, appends ONE export line (the
// binding-reachability instrumentation — the code itself runs
// UNCHANGED) and re-imports it as a blob module (the specifiers go
// ABSOLUTE — the blob base has no path). Date.now is stubbed per
// leg; the recorded legs ride the trace expected side. The NaN/
// Infinity legs are NOT trace-representable (the JSON format
// carries no NaN) — the quirk stays pinned by the port tests.
async page => {
  const errors = [];
  page.on("pageerror", e => errors.push(String(e)));
  await page.goto("http://127.0.0.1:8765/runner.html?mod=ZenFolders.mjs");
  await page.waitForFunction(() => !!window.gZenFolders, null, { timeout: 10000 });
  const result = await page.evaluate(async () => {
    const src = await (await fetch("/zen-mod/ZenFolders.mjs")).text();
    const abs = src.replaceAll("/zen-mod/", "http://127.0.0.1:8765/zen-mod/");
    const blob = new Blob([abs + "\nexport { formatRelativeTime };\n"], {
      type: "text/javascript",
    });
    const mod = await import(URL.createObjectURL(blob));
    const realNow = Date.now;
    const NOW = 1700000000000;
    const legs = [];
    const probe = (nowMs, ts, name) => {
      Date.now = () => nowMs;
      legs.push([name, mod.formatRelativeTime(ts)]);
    };
    probe(NOW, NOW - 30000, "just_now_30s");
    probe(NOW, NOW - 59000, "boundary_sec_59");
    probe(NOW, NOW - 60000, "boundary_sec_60");
    probe(NOW, NOW - 300000, "minutes_5");
    probe(NOW, NOW - 3 * 3600000, "hours_3");
    probe(NOW, NOW - 24 * 3600000, "day_singular_24h");
    probe(NOW, NOW - 5 * 86400000, "days_5");
    probe(NOW, NOW - 60 * 86400000, "months_2");
    probe(NOW, NOW - 365 * 86400000, "months_no_bound");
    probe(NOW, NOW + 5000, "future_just_now");
    Date.now = realNow;
    return legs;
  });
  return JSON.stringify({ probe: "format_relative_time", errors, result });
}
