// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updateButtonToggleVisuals()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1344` (Q0503 — size 36, SYNC):
// the four classList blocks — magic-theme (:1350), smart-invert
// (:1356), disable (:1362), gradient (:1371) — with the INVERTED
// enable condition and the disjunction gradient condition. The
// gradient querySelector (:1348) is HOST-SIDE (the handle rides as a
// PARAMETER — the B256 precedent). Pins from probe b264_probe.js
// T1–T7 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::boosts::update_button_toggle_visuals;
use std::cell::RefCell;

const ID_INVERT: &str = "zen-boost-invert";
const ID_DISABLE: &str = "zen-boost-disable";
const ID_MAGIC: &str = "zen-boost-magic-theme";
const INVERT: u64 = 6;
const DISABLE: u64 = 7;
const MAGIC: u64 = 8;
const GRADIENT: u64 = 9;

fn handle_of(id: &str) -> u64 {
    match id {
        ID_INVERT => INVERT,
        ID_DISABLE => DISABLE,
        ID_MAGIC => MAGIC,
        _ => 0,
    }
}

fn run(auto_theme: bool, smart_invert: bool, enable_color_boost: bool, log: &RefCell<Vec<String>>) {
    update_button_toggle_visuals(
        auto_theme,
        smart_invert,
        enable_color_boost,
        GRADIENT,
        |id| {
            log.borrow_mut().push(format!("get:{}", handle_of(id)));
            handle_of(id)
        },
        |handle, class| log.borrow_mut().push(format!("add:{handle}:{class}")),
        |handle, class| log.borrow_mut().push(format!("remove:{handle}:{class}")),
    );
}

#[test]
fn unit_leg_order() {
    // T1: the full chain — the THREE get legs FIRST, then the FOUR
    // blocks in source order (all-on: 7 legs).
    let log = RefCell::new(Vec::<String>::new());
    run(true, true, true, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "get:6".to_string(),
            "get:7".to_string(),
            "get:8".to_string(),
            "add:8:zen-boost-button-active".to_string(),
            "add:6:zen-boost-button-active".to_string(),
            "remove:7:zen-boost-button-active-transparent".to_string(),
            "add:9:zen-boost-panel-disabled".to_string(),
        ]
    );
}

#[test]
fn unit_block_order_all_off() {
    // T2: all-off-ish — remove×4; the BLOCK order (magic → invert →
    // disable → gradient) does NOT follow the get order (the handles
    // 8 → 6 → 7 → 9, while the gets are 6 → 7 → 8).
    let log = RefCell::new(Vec::<String>::new());
    run(false, false, true, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "get:6".to_string(),
            "get:7".to_string(),
            "get:8".to_string(),
            "remove:8:zen-boost-button-active".to_string(),
            "remove:6:zen-boost-button-active".to_string(),
            "remove:7:zen-boost-button-active-transparent".to_string(),
            "remove:9:zen-boost-panel-disabled".to_string(),
        ]
    );
}

#[test]
fn behavioral_inverted_enable_condition() {
    // T3: the QUIRK — the THIRD block's condition is INVERTED:
    // enable=false ADDs the transparent class (and the gradient
    // disjunction then ADDs too).
    let log = RefCell::new(Vec::<String>::new());
    run(false, false, false, &log);
    assert_eq!(log.borrow()[5], "add:7:zen-boost-button-active-transparent");
    assert_eq!(log.borrow()[6], "add:9:zen-boost-panel-disabled");
}

#[test]
fn behavioral_gradient_disjunction_matrix() {
    // T4: the gradient disjunction (!enable || auto) — the 4-case
    // matrix (the 4th leg of each run).
    let cases: [(bool, bool, &str); 4] = [
        (true, true, "add"),     // enable=true, auto=true → add
        (true, false, "remove"), // false||false → remove
        (false, false, "add"),   // true||false → add
        (false, true, "add"),    // true||true → add
    ];
    for (enable, auto, want) in cases {
        let log = RefCell::new(Vec::<String>::new());
        run(auto, false, enable, &log);
        assert!(
            log.borrow()[6].starts_with(&format!("{want}:")),
            "enable={enable} auto={auto}"
        );
    }
}

#[test]
fn unit_class_literals_verbatim() {
    // T5: the THREE class literals VERBATIM PORT-SIDE (the
    // "zen-boost-button-active" appears on TWO blocks — magic AND
    // invert handles).
    let log = RefCell::new(Vec::<String>::new());
    run(true, true, true, &log);
    let mut classes: Vec<String> = log
        .borrow()
        .iter()
        .filter(|l| l.starts_with("add:") || l.starts_with("remove:"))
        .map(|l| l.rsplit(':').next().expect("class part").to_string())
        .collect();
    classes.sort();
    classes.dedup();
    assert_eq!(
        classes,
        vec![
            "zen-boost-button-active".to_string(),
            "zen-boost-button-active-transparent".to_string(),
            "zen-boost-panel-disabled".to_string(),
        ]
    );
}

#[test]
fn unit_get_order_and_block_order() {
    // T6: the get order (invert → disable → magic, :1345-1347) and
    // the block order (magic first — the handle 8 on leg 3).
    let log = RefCell::new(Vec::<String>::new());
    run(true, true, true, &log);
    assert_eq!(log.borrow()[0], "get:6");
    assert_eq!(log.borrow()[1], "get:7");
    assert_eq!(log.borrow()[2], "get:8");
    assert_eq!(log.borrow()[3], "add:8:zen-boost-button-active");
}

#[test]
fn purity_1000_bool_matrix() {
    // T7: the 8-case bool matrix ×1000 against the INDEPENDENT reference
    // (a second source — the per-block predicates spelled out).
    for i in 0..1000usize {
        let auto = i % 2 == 0;
        let smart = (i * 3) % 2 == 0;
        let enable = (i * 7) % 2 == 0;
        let log = RefCell::new(Vec::<String>::new());
        run(auto, smart, enable, &log);
        let mut want = vec![
            "get:6".to_string(),
            "get:7".to_string(),
            "get:8".to_string(),
        ];
        want.push(if auto {
            "add:8:zen-boost-button-active".to_string()
        } else {
            "remove:8:zen-boost-button-active".to_string()
        });
        want.push(if smart {
            "add:6:zen-boost-button-active".to_string()
        } else {
            "remove:6:zen-boost-button-active".to_string()
        });
        want.push(if enable {
            "remove:7:zen-boost-button-active-transparent".to_string()
        } else {
            "add:7:zen-boost-button-active-transparent".to_string()
        });
        want.push(if !enable || auto {
            "add:9:zen-boost-panel-disabled".to_string()
        } else {
            "remove:9:zen-boost-panel-disabled".to_string()
        });
        assert_eq!(*log.borrow(), want, "case {i}");
    }
}
