// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#prepareGlanceForClosing()` —
// `src/zen/glance/ZenGlanceManager.mjs:1208` (Q1258 — size 8):
// the «Critical: this line must not be touched» display leg FIRST
// + the «glance-closing»/«fade-out» attrs + the pointerEvents
// style + the quickCloseGlance delegation with the VERBATIM
// {justAnimateParent: true, clearID: false} — 5 legs. Citation:
// ZenGlanceManager.mjs:1208 — the queue row Q1258 (own line,
// exact, no range). Pins from probe b219_probe.js P3 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::prepare_glance_for_closing;
use std::cell::RefCell;

/// The IN-TEST reference — the 5-leg sequence.
fn ref_pcf(current_tab: u64, overlay: u64) -> Vec<String> {
    vec![
        format!("setStyle:{current_tab}:display:none"),
        format!("setAttribute:{current_tab}:glance-closing:true"),
        format!("setAttribute:{overlay}:fade-out:true"),
        format!("setStyle:{overlay}:pointerEvents:none"),
        "quickCloseGlance:true:false".to_string(),
    ]
}

fn run_pcf(order: &RefCell<Vec<String>>, current_tab: u64, overlay: u64) {
    prepare_glance_for_closing(
        current_tab,
        overlay,
        |owner, prop, value| {
            order
                .borrow_mut()
                .push(format!("setStyle:{owner}:{prop}:{value}"));
        },
        |owner, name, value| {
            order
                .borrow_mut()
                .push(format!("setAttribute:{owner}:{name}:{value}"));
        },
        |just_animate_parent, clear_id| {
            order
                .borrow_mut()
                .push(format!("quickCloseGlance:{just_animate_parent}:{clear_id}"));
        },
    );
}

#[test]
fn unit_reference_five_legs() {
    // P3: the reference 5-leg sequence matches the harness.
    let order = RefCell::new(Vec::new());
    run_pcf(&order, 66, 77);
    assert_eq!(*order.borrow(), ref_pcf(66, 77));
    assert_eq!(order.borrow().len(), 5);
}

#[test]
fn order_exact_sequence() {
    // P3: the EXACT order — display FIRST (the «Critical» line) →
    // glance-closing attr → fade-out attr → pointerEvents →
    // quickCloseGlance.
    let order = RefCell::new(Vec::new());
    run_pcf(&order, 66, 77);
    assert_eq!(
        *order.borrow(),
        vec![
            "setStyle:66:display:none",
            "setAttribute:66:glance-closing:true",
            "setAttribute:77:fade-out:true",
            "setStyle:77:pointerEvents:none",
            "quickCloseGlance:true:false",
        ]
    );
}

#[test]
fn verbatim_literals() {
    // P3: «display»/«none»/«glance-closing»/«fade-out»/
    // «pointerEvents» are VERBATIM; the option pair true/false
    // VERBATIM.
    let order = RefCell::new(Vec::new());
    run_pcf(&order, 1, 2);
    let legs = order.borrow();
    assert!(legs.contains(&"setStyle:1:display:none".to_string()));
    assert!(legs.contains(&"setAttribute:1:glance-closing:true".to_string()));
    assert!(legs.contains(&"setAttribute:2:fade-out:true".to_string()));
    assert!(legs.contains(&"setStyle:2:pointerEvents:none".to_string()));
    assert_eq!(legs[4], "quickCloseGlance:true:false");
}

#[test]
fn critical_display_line_first() {
    // P3: the «Critical: This line must not be touched» display
    // leg is the FIRST leg (the comment-line quirk — the order
    // pin).
    let order = RefCell::new(Vec::new());
    run_pcf(&order, 9, 8);
    let legs = order.borrow();
    assert_eq!(legs[0], "setStyle:9:display:none");
    // The display leg belongs to the CURRENT TAB (not the overlay).
    assert!(legs[0].starts_with("setStyle:9:"));
}

#[test]
fn owner_split_tab_vs_overlay() {
    // P3: the tab-owned legs (display + glance-closing) vs the
    // overlay-owned legs (fade-out + pointerEvents).
    let order = RefCell::new(Vec::new());
    run_pcf(&order, 11, 22);
    let legs = order.borrow();
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("setStyle:11:"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("setAttribute:11:"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("setAttribute:22:"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("setStyle:22:"))
            .count(),
        1
    );
}

#[test]
fn quick_close_options_pair() {
    // P3: the quickCloseGlance options — justAnimateParent TRUE +
    // clearID FALSE (the VERBATIM pair; the port owns the
    // literals).
    let order = RefCell::new(Vec::new());
    run_pcf(&order, 1, 2);
    assert_eq!(order.borrow()[4], "quickCloseGlance:true:false");
    // The pair NEVER varies (no parameters).
    for (tab, overlay) in [(0u64, 0), (u64::MAX, 1)] {
        let order = RefCell::new(Vec::new());
        run_pcf(&order, tab, overlay);
        assert_eq!(order.borrow()[4], "quickCloseGlance:true:false");
    }
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY 2 style legs + 2 attr legs + 1
    // quickClose leg per call.
    let order = RefCell::new(Vec::new());
    run_pcf(&order, 5, 6);
    let legs = order.borrow();
    assert_eq!(legs.iter().filter(|l| l.starts_with("setStyle")).count(), 2);
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("setAttribute"))
            .count(),
        2
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("quickCloseGlance"))
            .count(),
        1
    );
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 5 legs; the literals stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_pcf(&order, i, i + 1);
        let legs = order.borrow();
        assert_eq!(legs.len(), 5, "iteration {i}");
        assert_eq!(*legs, ref_pcf(i, i + 1), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles + zero handles.
    let order = RefCell::new(Vec::new());
    run_pcf(&order, u64::MAX, u64::MAX);
    let legs = order.borrow();
    assert_eq!(legs[0], format!("setStyle:{}:display:none", u64::MAX));
    assert_eq!(legs[3], format!("setStyle:{}:pointerEvents:none", u64::MAX));
    let zero = RefCell::new(Vec::new());
    run_pcf(&zero, 0, 0);
    assert_eq!(zero.borrow().len(), 5);
}
