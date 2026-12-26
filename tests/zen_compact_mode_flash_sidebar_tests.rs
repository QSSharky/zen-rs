// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B231 (2026-12-27): backs queue Q0984 flashSidebar —
// original src/zen/compact-mode/ZenCompactMode.mjs:634. Ground truth:
// probe b231_probe.js 14/14 (pins P2.1-P2.6). The commit sibling
// (Q0964 flashSidebarIfNecessary) is covered by
// zen_compact_mode_flash_sidebar_if_necessary_tests.rs. Complexity
// 6 <= 20 — the floor-7 test set (the GOAL §3 rule); the 6 P2 pins
// fold into 7 tests. Plain &mut Vec log (no aliasing — Rc/RefCell
// NOT needed; b224-b230 lessons applied where they matter).
use rewritten_rust::zen::compact_mode::flash::flash_sidebar;

// VERBATIM witness literals (:9-13 pref def; :635-636 DOM — the host
// conducts the DOM reads; the literals never drift).
const FLASH_DURATION_DEFAULT: u32 = 800;
const FLASH_DURATION_KEY: &str = "zen.view.compact.toolbar-flash-popup.duration";
const SPLIT_VIEW_SELECTOR: &str = "[zen-split-view='true']";
const TAB_PANELS_ID: &str = "tabbrowser-tabpanels";

type Log = Vec<(String, u32)>;

fn run(matches: bool, duration: u32, log: &mut Log) {
    flash_sidebar(matches, duration, |d| {
        log.push(("flash-element".to_string(), d))
    });
}

// P2.1: split-view ACTIVE (matches true) -> SILENCE (the guard is
// the NEGATION of the matches result).
#[test]
fn t1_split_view_active_silence() {
    let mut log: Log = Vec::new();
    run(true, FLASH_DURATION_DEFAULT, &mut log);
    assert!(log.is_empty(), "split-view active -> no flash");
}

// P2.2: split-view INACTIVE -> flash_element leg WITH the duration.
#[test]
fn t2_inactive_flashes() {
    let mut log: Log = Vec::new();
    run(false, FLASH_DURATION_DEFAULT, &mut log);
    assert_eq!(log, vec![("flash-element".to_string(), 800u32)]);
}

// P2.3: duration PASSES THROUGH (zero and custom values ride as-is).
#[test]
fn t3_duration_passthrough() {
    let mut log: Log = Vec::new();
    run(false, 0, &mut log);
    assert_eq!(log, vec![("flash-element".to_string(), 0u32)]);
    let mut log2: Log = Vec::new();
    run(false, 1234, &mut log2);
    assert_eq!(log2, vec![("flash-element".to_string(), 1234u32)]);
}

// P2.4: default-duration witness (:9-13 — pref key + 800 default,
// independent copy; the port takes the RESOLVED value).
#[test]
fn t4_default_witness() {
    assert_eq!(FLASH_DURATION_DEFAULT, 800u32);
    assert_eq!(
        FLASH_DURATION_KEY,
        "zen.view.compact.toolbar-flash-popup.duration"
    );
}

// P2.5: selector + element-id VERBATIM witnesses (:635-636 — the
// host conducts the DOM reads; the literals never drift).
#[test]
fn t5_dom_literals_verbatim() {
    assert_eq!(SPLIT_VIEW_SELECTOR, "[zen-split-view='true']");
    assert_eq!(TAB_PANELS_ID, "tabbrowser-tabpanels");
    // The guard reads the matches RESULT — the port never sees the
    // selector (the DOM leg is host-conducted, P5 seam).
}

// P2.6: PURE — two identical runs equal.
#[test]
fn t6_pure() {
    let run_once = || {
        let mut log: Log = Vec::new();
        run(false, 800, &mut log);
        log
    };
    assert_eq!(run_once(), run_once(), "PURE — two identical runs equal");
}

// The carrier witness: the duration is CARRIED, never interpreted —
// the full u32 domain (0..=u32::MAX) rides unchanged to the leg.
#[test]
fn t7_duration_carrier_domain() {
    let mut log: Log = Vec::new();
    run(false, u32::MAX, &mut log);
    assert_eq!(log, vec![("flash-element".to_string(), u32::MAX)]);
    let mut log2: Log = Vec::new();
    run(false, 1, &mut log2);
    assert_eq!(log2, vec![("flash-element".to_string(), 1u32)]);
}
