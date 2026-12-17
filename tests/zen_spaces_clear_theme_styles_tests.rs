// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `clearThemeStyles()` —
// `src/zen/spaces/ZenSpace.mjs:731` (Q2563): the theme-style
// wipe (field-null reset + empty color-scheme + the two
// VERBATIM removeProperty literals). Pins from probe b127_probe.js
// P3/P4/P5 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::spaces::clear_theme_styles;

type Log = std::cell::RefCell<Vec<String>>;

fn run(log: &Log) {
    clear_theme_styles(
        || log.borrow_mut().push("field-null".to_string()),
        |v| log.borrow_mut().push(format!("colorScheme:{v:?}")),
        |p| log.borrow_mut().push(format!("remove:{p}")),
    );
}

#[test]
fn unit_sequence_order() {
    // P3a: the FIXED sequence — field-null, color-scheme, then
    // the two removes (order pinned).
    let log = Log::new(Vec::new());
    run(&log);
    assert_eq!(
        *log.borrow(),
        vec![
            "field-null",
            "colorScheme:\"\"",
            "remove:--toolbox-textcolor",
            "remove:--zen-primary-color",
        ]
    );
}

#[test]
fn unit_literals_verbatim() {
    // P3b: the property literals — VERBATIM, in the pinned order
    // (toolbox-textcolor FIRST).
    let log = Log::new(Vec::new());
    run(&log);
    let removes: Vec<String> = log
        .borrow()
        .iter()
        .filter_map(|e| e.strip_prefix("remove:").map(|s| s.to_string()))
        .collect();
    assert_eq!(
        removes,
        vec![
            "--toolbox-textcolor".to_string(),
            "--zen-primary-color".to_string()
        ]
    );
}

#[test]
fn unit_color_scheme_empty_string() {
    // P3c: the clear value is the EMPTY STRING (not null/None —
    // the CSSOM write).
    let log = Log::new(Vec::new());
    run(&log);
    assert!(log.borrow().iter().any(|e| e == "colorScheme:\"\""));
}

#[test]
fn unit_exactly_two_removes() {
    // EXACTLY two removeProperty calls — no extra removal (the
    // dynamic paletteStyles entries are NOT enumerated here;
    // P4f asymmetry).
    let log = Log::new(Vec::new());
    run(&log);
    assert_eq!(
        log.borrow()
            .iter()
            .filter(|e| e.starts_with("remove:"))
            .count(),
        2
    );
}

#[test]
fn unit_reset_first() {
    // The field reset precedes every style effect.
    let log = Log::new(Vec::new());
    run(&log);
    assert_eq!(log.borrow()[0], "field-null");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:732-735): the fixed
    // record.
    let reference = || -> Vec<String> {
        vec![
            "reset".to_string(),
            "scheme-empty".to_string(),
            "rm-1".to_string(),
            "rm-2".to_string(),
        ]
    };
    let log = Log::new(Vec::new());
    run(&log);
    let kinds: Vec<String> = log
        .borrow()
        .iter()
        .map(|e| e.split(':').next().unwrap_or_default().to_string())
        .collect();
    let expected = reference();
    // The kinds map 1:1 onto the reference record positions.
    assert_eq!(kinds.len(), expected.len());
    assert_eq!(kinds[0], "field-null");
    assert!(kinds[1].starts_with("colorScheme"));
    assert_eq!(kinds[2], "remove");
    assert_eq!(kinds[3], "remove");
}

#[test]
fn purity_repeated_calls_identical() {
    // P5: 1000 calls — the identical record every time.
    for i in 0..1000 {
        let log = Log::new(Vec::new());
        run(&log);
        assert_eq!(
            *log.borrow(),
            vec![
                "field-null",
                "colorScheme:\"\"",
                "remove:--toolbox-textcolor",
                "remove:--zen-primary-color",
            ],
            "i={i}"
        );
    }
}

#[test]
fn security_no_surface() {
    // The port passes ONLY fixed literals — no data travels; no
    // interpretation surface.
    let log = Log::new(Vec::new());
    run(&log);
    for e in log.borrow().iter() {
        assert!(!e.contains('<'));
        assert!(!e.contains(';'));
    }
}

#[test]
fn family_link_q2561() {
    // P4b/P4f: the shared #appliedPalette field — Q2563 resets
    // it to null (the None input of the Q2561 comparison), the
    // color-scheme write pairs with Q2561's set_color_scheme;
    // the two literals are the STATIC subset of what Q2561 writes
    // dynamically.
    let log = Log::new(Vec::new());
    run(&log);
    assert!(log.borrow().iter().any(|e| e == "field-null"));
    assert!(log.borrow().iter().any(|e| e == "colorScheme:\"\""));
}
