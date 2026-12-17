// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#clearContainerStyles(container)` —
// `src/zen/glance/ZenGlanceManager.mjs:1054` (Q1252 — size 5): the
// read-inset → removeAttribute("style") → restore-inset sequence
// (leading-`#` convention dropped, B171). Citation:
// ZenGlanceManager.mjs:1054 — the queue row Q1252 (own line, exact,
// no range). Pins from probe b201_probe.js P3 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::clear_container_styles;
use std::cell::RefCell;

/// The IN-TEST reference — an independent read-remove-restore model.
fn ref_clear(
    read: impl FnOnce() -> String,
    seen: &mut Vec<&'static str>,
) -> (String, &'static str) {
    // JS: const inset = container.style.inset; — FIRST.
    seen.push("read");
    let read_inset = read();
    // JS: container.removeAttribute("style"); — SECOND.
    seen.push("remove");
    // JS: container.style.inset = inset; — THIRD.
    seen.push("write");
    (read_inset, "style")
}

#[test]
fn unit_order_read_remove_write() {
    // P3 order witness: the read runs FIRST, then the removeAttribute
    // leg, then the write (the JS statement sequence).
    let seen = RefCell::new(Vec::new());
    clear_container_styles(
        7,
        |_| {
            seen.borrow_mut().push("read");
            "10px".to_string()
        },
        |_, _| seen.borrow_mut().push("remove"),
        |_, _| seen.borrow_mut().push("write"),
    );
    assert_eq!(*seen.borrow(), vec!["read", "remove", "write"]);
}

#[test]
fn unit_remove_literal_style_verbatim() {
    // P3: the VERBATIM attribute name "style" reaches the
    // removeAttribute seam; the container handle flows through.
    let container_seen = std::cell::Cell::new(0u64);
    let name_seen = std::cell::RefCell::new(String::new());
    clear_container_styles(
        42,
        |_| String::new(),
        |container, name| {
            container_seen.set(container);
            *name_seen.borrow_mut() = name.to_string();
        },
        |_, _| (),
    );
    assert_eq!(container_seen.get(), 42);
    assert_eq!(*name_seen.borrow(), "style");
}

#[test]
fn unit_inset_restored_to_read_value() {
    // P3: the SAME inset string the read produced flows back to the
    // write seam (the restore semantics).
    let written = std::cell::RefCell::new(String::new());
    clear_container_styles(
        1,
        |_| "10px 20px".to_string(),
        |_, _| (),
        |_, inset| *written.borrow_mut() = inset,
    );
    assert_eq!(*written.borrow(), "10px 20px");
}

#[test]
fn unit_empty_inset_round_trips() {
    // The empty inset string (no inset set) round-trips unchanged
    // (the port performs no validation).
    let written = std::cell::RefCell::new(String::from("unset"));
    clear_container_styles(
        1,
        |_| String::new(),
        |_, _| (),
        |_, inset| *written.borrow_mut() = inset,
    );
    assert_eq!(*written.borrow(), "");
}

#[test]
fn unit_each_seam_exactly_once() {
    // One call in — one read + one remove + one write (no
    // duplication, no retry).
    let calls = std::cell::Cell::new(0);
    clear_container_styles(
        1,
        |_| {
            calls.set(calls.get() + 1);
            String::new()
        },
        |_, _| calls.set(calls.get() + 1),
        |_, _| calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 3);
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: extreme container handles (0 / u64::MAX) never
    // panic (the port forwards them verbatim).
    for container in [0u64, u64::MAX] {
        let seen = std::cell::Cell::new(0u64);
        clear_container_styles(container, |_| String::new(), |c, _| seen.set(c), |_, _| ());
        assert_eq!(seen.get(), container);
    }
}

#[test]
fn family_pair_attribute_seam_shape() {
    // Family pin: the attribute-seam family — the B200
    // handle_tab_before_remove port uses getElementById with a
    // VERBATIM id; this port uses removeAttribute with the VERBATIM
    // name "style" (distinct seams, shared literal-in-port shape).
    let name_seen = std::cell::RefCell::new(String::new());
    clear_container_styles(
        1,
        |_| String::new(),
        |_, name| *name_seen.borrow_mut() = name.to_string(),
        |_, _| (),
    );
    assert_eq!(*name_seen.borrow(), "style");
    assert_ne!(*name_seen.borrow(), "cmd_closeWindow");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every inset shape matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let inset = format!("{}px", i % 100);
        let mut expect_seen = Vec::new();
        let (expect_inset, expect_attr) = ref_clear(|| inset.clone(), &mut expect_seen);
        let seen = RefCell::new(Vec::new());
        let actual_attr = std::cell::RefCell::new(String::new());
        let actual_inset = std::cell::RefCell::new(String::new());
        clear_container_styles(
            1,
            |_| {
                seen.borrow_mut().push("read");
                inset.clone()
            },
            |_, name| {
                seen.borrow_mut().push("remove");
                *actual_attr.borrow_mut() = name.to_string();
            },
            |_, v| {
                seen.borrow_mut().push("write");
                *actual_inset.borrow_mut() = v;
            },
        );
        assert_eq!(*seen.borrow(), expect_seen, "case {i}");
        assert_eq!(actual_inset.borrow().clone(), expect_inset, "case {i}");
        assert_eq!(*actual_attr.borrow(), expect_attr, "case {i}");
    }
}
