// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Pack a `contrast` + RGB `u32` color into an `nscolor`-style `u32`. Clean-room equivalent of `accent(r,g,b,contrast)` in `ZenPGOTraining.sys.mjs`
/// details: FUNCTIONS.md (accent).
#[must_use]
pub const fn accent(r: u32, g: u32, b: u32, contrast: u32) -> u32 {
    (contrast << 24) | (b << 16) | (g << 8) | r
}

/// PGO `BOOST_ACCENTS`, packed by [`accent`].
pub const BOOST_ACCENTS: [u32; 3] = [
    accent(80, 120, 200, 200),
    accent(200, 90, 60, 180),
    accent(60, 180, 120, 220),
];

/// The observed log prefix literal (`ZenPGOTraining.sys.mjs:11`).
pub const PGO_LOG_PREFIX: &str = "[ZenPGOTraining] ";

/// Clean-room port: Log a message to the `dump` global (`log`, `ZenPGOTraining.sys.mjs:10-12`, Q0741). Original observation: `function log(message) { dump(`[ZenPGOTraining] ${message}\n`); }`
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn log(message: &str, dump: impl FnOnce(String)) {
    dump(format!("{PGO_LOG_PREFIX}{message}\n"));
}

/// Clean-room `page(i)` of `ZenPGOTraining`. Original `src/zen/common/sys/ZenPGOTraining.sys.mjs:369-371` (Q0870)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn page(pages: &[String], i: i64) -> Option<&String> {
    if pages.is_empty() {
        return None;
    }
    let len = pages.len() as i64;
    let idx = i % len;
    if idx < 0 {
        return None;
    }
    Some(&pages[idx as usize])
}
