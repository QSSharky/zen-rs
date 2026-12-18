// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `appendCode(code)` —
// `src/zen/boosts/ZenBoostsEditor.mjs:315` (Q0460 — size 18, SYNC): the
// falsy normalization (the insert_code sibling precedent); the TWO reads
// in order (lineCount FIRST, getText SECOND); the `ch = 0` constant
// port-side; the strict `== ""` content branch; the `\n${code}` template
// VERBATIM; the focus leg last. Pins from probe b254_probe.js C1–C8
// (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::append_code;
use std::cell::RefCell;

fn run(code: Option<&str>, line: u64, content: &str, order: &RefCell<Vec<String>>) {
    append_code(
        code,
        || line,
        || content.to_string(),
        |text, l, ch| {
            order
                .borrow_mut()
                .push(format!("replace:{text:?}:{l}:{ch}"))
        },
        || order.borrow_mut().push("focus".to_string()),
    );
}

#[test]
fn unit_empty_content_no_prefix() {
    // C1: the empty content → replaceRange(code, ...) WITHOUT the newline
    // prefix.
    let order = RefCell::new(Vec::<String>::new());
    run(Some("body{}"), 12, "", &order);
    assert_eq!(order.borrow()[0], "replace:\"body{}\":12:0");
}

#[test]
fn unit_nonempty_content_newline_prefix() {
    // C2: the non-empty content → the `\n${code}` template (the exact
    // bytes — the leading newline).
    let order = RefCell::new(Vec::<String>::new());
    run(Some("body{}"), 12, "existing", &order);
    assert_eq!(order.borrow()[0], "replace:\"\\nbody{}\":12:0");
}

#[test]
fn unit_null_code_normalized() {
    // C3: the null code → the falsy normalization "" (the insert_code
    // sibling precedent).
    let order = RefCell::new(Vec::<String>::new());
    run(None, 5, "", &order);
    assert_eq!(order.borrow()[0], "replace:\"\":5:0");
}

#[test]
fn unit_empty_code_with_content_newline_only() {
    // C3b: the empty code + non-empty content → the template yields "\n"
    // ALONE (the falsy normalization + the prefix).
    let order = RefCell::new(Vec::<String>::new());
    run(Some(""), 5, "x", &order);
    assert_eq!(order.borrow()[0], "replace:\"\\n\":5:0");
}

#[test]
fn unit_line_value_flows() {
    // C4: the line value (lineCount()) flows into the position.
    let order = RefCell::new(Vec::<String>::new());
    run(Some("x"), 7, "", &order);
    assert!(order.borrow()[0].ends_with(":7:0"));
}

#[test]
fn unit_focus_last() {
    // C5: the focus leg runs LAST.
    let order = RefCell::new(Vec::<String>::new());
    run(Some("x"), 7, "", &order);
    assert_eq!(order.borrow().last().unwrap(), "focus");
}

#[test]
fn unit_undefined_code_normalized() {
    // C6: the undefined code (None rides) → the falsy normalization "".
    let order = RefCell::new(Vec::<String>::new());
    run(None, 3, "", &order);
    assert_eq!(order.borrow()[0], "replace:\"\":3:0");
}

#[test]
fn unit_whitespace_content_nonempty() {
    // C7: the whitespace content is NON-empty — the strict `== ""`
    // comparison takes the template branch.
    let order = RefCell::new(Vec::<String>::new());
    run(Some("x"), 9, "  ", &order);
    assert_eq!(order.borrow()[0], "replace:\"\\nx\":9:0");
}

#[test]
fn purity_1000_falsy_content_matrix() {
    // Purity x1000: the branch decision + the template match the
    // independent reference over the spread — stable answers, no drift.
    for i in 0..1000 {
        let code = match i % 4 {
            0 => None,
            1 => Some(""),
            2 => Some("a"),
            _ => Some("b c"),
        };
        let content = if i % 2 == 0 { "" } else { "z" };
        let order = RefCell::new(Vec::<String>::new());
        run(code, 4, content, &order);
        let effective = code.unwrap_or("");
        let expect_text = if content.is_empty() {
            effective.to_string()
        } else {
            format!("\n{effective}")
        };
        assert_eq!(
            order.borrow()[0],
            format!("replace:{expect_text:?}:4:0"),
            "case {i}"
        );
        assert_eq!(order.borrow()[1], "focus", "case {i}");
    }
}
