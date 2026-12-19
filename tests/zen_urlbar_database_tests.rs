// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get database()` —
// `src/zen/urlbar/ZenUBResultsLearner.sys.mjs:51` (Q3104 — size 3):
// the VERBATIM state pass-through (the `lazyDatabaseData` module state
// written by `addDataToLazy`, Q3103). Citation:
// ZenUBResultsLearner.sys.mjs:51 — the queue row Q3104 (own line, exact,
// no range). Pins from probe b340_probe.js DB1-DB4 (Node
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::urlbar::results_learner::database;

/// The IN-TEST reference — the identity model (the getter returns the
/// injected value unchanged).
fn ref_database(state: &str) -> String {
    state.to_string()
}

#[test]
fn unit_main_behavior() {
    // DB1: the JSON-ish state rides back VERBATIM.
    assert_eq!(database("{\"cmd\":3}".to_string()), "{\"cmd\":3}");
}

#[test]
fn unit_empty_state() {
    // DB2: the empty state — still verbatim.
    assert_eq!(database(String::new()), "");
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the witness domain.
    let cases = [
        "{\"cmd\":3}",
        "",
        "  {\"ключ\": \"значение ünicode\"}  ",
        "null",
        "123",
        "[1,2]",
        "{}",
    ];
    for case in cases {
        assert_eq!(
            database(case.to_string()),
            ref_database(case),
            "case {:?}",
            case
        );
    }
}

#[test]
fn edge_no_trim_no_transform() {
    // DB3: surrounding whitespace, unicode and inner quotes survive —
    // the getter performs NO trim and NO transform.
    let state = "  {\"a\": 1}  ";
    assert_eq!(database(state.to_string()), state);
    let spaced = "  spaced  ";
    assert_eq!(database(spaced.to_string()), spaced);
}

#[test]
fn edge_state_shapes() {
    // The B165 schema-convention shapes: the port validates NOTHING —
    // any string is a valid state (the add_data_to_lazy precedent).
    assert_eq!(database("null".to_string()), "null");
    assert_eq!(database("123".to_string()), "123");
    assert_eq!(database("[1,2]".to_string()), "[1,2]");
    assert_eq!(database("\"str\"".to_string()), "\"str\"");
}

#[test]
fn family_contrast_with_add_data_to_lazy() {
    // The family contrast: `add_data_to_lazy` (Q3103, DONE —
    // urlbar_providers.rs) WRITES the state through a seam after a
    // successful parse; THIS getter READS it back unchanged. The write
    // side transforms (parse), the read side does not.
    assert_eq!(database("{\"x\":1}".to_string()), "{\"x\":1}");
    // A parse-failure state would never have been written — but the
    // getter would still pass any injected string through.
    assert_eq!(database("broken{{".to_string()), "broken{{");
}

#[test]
fn purity_1000_calls() {
    // DB4: x1000 — the identical answer every call (pure pass-through).
    let state = "{\"cmd\":3}".to_string();
    for _ in 0..1000 {
        assert_eq!(database(state.clone()), state);
    }
}
