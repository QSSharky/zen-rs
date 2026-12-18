// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the private `async #writeBoostCSS(id, css)`
// — `src/zen/boosts/ZenBoostsManager.sys.mjs:642` (Q0558 — size 14): the
// DISJUNCTIVE guard `!css || css.trim() === ""` — null/undefined AND empty
// AND WHITESPACE-ONLY all take the DELETION path (conditional on exists);
// the write path runs makeDirectory → writeUTF8 with NO exists check.
// Pins from probe b251_probe.js W1–W7 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::boosts::write_boost_css;
use std::cell::RefCell;

/// The IN-TEST reference — the guard decision, independently modeled.
fn ref_guard(css: Option<&str>) -> bool {
    match css {
        None => true,
        Some(s) => s.trim().is_empty(),
    }
}

#[test]
fn unit_null_css_removal_path() {
    // W1: the null css → the guard → the exists check → the remove leg
    // (the file existed); NO makeDirectory, NO writeUTF8.
    let order = RefCell::new(Vec::<String>::new());
    write_boost_css(
        "u",
        None,
        "/c",
        |dir, name| {
            order.borrow_mut().push(format!("join:{dir}:{name}"));
            format!("{dir}/{name}")
        },
        |path| {
            order.borrow_mut().push(format!("exists:{path}"));
            true
        },
        |path| order.borrow_mut().push(format!("remove:{path}")),
        |_| order.borrow_mut().push("makeDir".to_string()),
        |_, _| order.borrow_mut().push("write".to_string()),
    );
    assert_eq!(
        *order.borrow(),
        vec!["join:/c:u.css", "exists:/c/u.css", "remove:/c/u.css"]
    );
}

#[test]
fn unit_empty_string_removal_path() {
    // W2: the EMPTY string takes the SAME guard (`!css` — "" is falsy).
    let order = RefCell::new(Vec::<String>::new());
    write_boost_css(
        "u",
        Some(""),
        "/c",
        |dir, name| format!("{dir}/{name}"),
        |_| true,
        |path| order.borrow_mut().push(format!("remove:{path}")),
        |_| (),
        |_, _| (),
    );
    assert_eq!(*order.borrow(), vec!["remove:/c/u.css"]);
}

#[test]
fn unit_whitespace_only_removal_path() {
    // W3 QUIRK: the WHITESPACE-ONLY string takes the guard via
    // `css.trim() === ""` — the trim disjunct (the reference matrix W7).
    let order = RefCell::new(Vec::<String>::new());
    write_boost_css(
        "u",
        Some("   \t\n "),
        "/c",
        |dir, name| format!("{dir}/{name}"),
        |_| true,
        |path| order.borrow_mut().push(format!("remove:{path}")),
        |_| (),
        |_, _| (),
    );
    assert_eq!(*order.borrow(), vec!["remove:/c/u.css"]);
}

#[test]
fn unit_nonempty_write_path() {
    // W4: the non-empty css → makeDirectory → writeUTF8; the exists/remove
    // legs do NOT run on the write path.
    let order = RefCell::new(Vec::<String>::new());
    let written = RefCell::new(String::new());
    write_boost_css(
        "u",
        Some("body{}"),
        "/c",
        |dir, name| format!("{dir}/{name}"),
        |_| {
            order.borrow_mut().push("exists".to_string());
            true
        },
        |_| order.borrow_mut().push("remove".to_string()),
        |dir| order.borrow_mut().push(format!("makeDir:{dir}")),
        |path, css| {
            order.borrow_mut().push(format!("write:{path}"));
            *written.borrow_mut() = css.to_string();
        },
    );
    assert_eq!(*order.borrow(), vec!["makeDir:/c", "write:/c/u.css"]);
    assert_eq!(written.borrow().as_str(), "body{}");
}

#[test]
fn unit_guard_with_absent_file_silent() {
    // W5: the guard path with the file ABSENT → the conditional exists
    // check fails → SILENT return (no remove, no write, no makeDirectory).
    let order = RefCell::new(Vec::<String>::new());
    write_boost_css(
        "u",
        Some("  "),
        "/c",
        |dir, name| format!("{dir}/{name}"),
        |_| {
            order.borrow_mut().push("exists".to_string());
            false
        },
        |_| order.borrow_mut().push("remove".to_string()),
        |_| order.borrow_mut().push("makeDir".to_string()),
        |_, _| order.borrow_mut().push("write".to_string()),
    );
    assert_eq!(*order.borrow(), vec!["exists"]);
}

#[test]
fn unit_template_bytes_verbatim() {
    // W6: the template `${id}.css` — the port-side format! produces the
    // EXACT file name (the reader sibling shares the template).
    let seen = RefCell::new(String::new());
    write_boost_css(
        "zz",
        Some("x"),
        "/p",
        |_, name| {
            *seen.borrow_mut() = name.to_string();
            String::new()
        },
        |_| false,
        |_| (),
        |_| (),
        |_, _| (),
    );
    assert_eq!(seen.borrow().as_str(), "zz.css");
}

#[test]
fn unit_guard_matrix_reference() {
    // W7: the guard decision matches the independent reference over the
    // spread (null/undefined/empty/whitespace/content) — the deletion path
    // fires IFF the reference says so.
    for &css in &[
        None,
        Some(""),
        Some(" "),
        Some("\t"),
        Some("x"),
        Some(" x "),
        Some("\n"),
    ] {
        let removed = RefCell::new(false);
        write_boost_css(
            "u",
            css,
            "/c",
            |dir, name| format!("{dir}/{name}"),
            |_| true,
            |_| *removed.borrow_mut() = true,
            |_| (),
            |_, _| (),
        );
        assert_eq!(*removed.borrow(), ref_guard(css), "css {css:?}");
    }
}

#[test]
fn purity_1000_guard_and_write_matrix() {
    // Purity x1000: the path decision + the write content match the
    // independent reference over the spread — stable answers, no drift.
    for i in 0..1000 {
        let css = match i % 5 {
            0 => None,
            1 => Some(""),
            2 => Some("   "),
            3 => Some("body"),
            _ => Some("body{}"),
        };
        let exists = i % 2 == 0;
        let order = RefCell::new(Vec::<String>::new());
        write_boost_css(
            &format!("u{i}"),
            css,
            "/c",
            |dir, name| format!("{dir}/{name}"),
            |_| exists,
            |path| order.borrow_mut().push(format!("remove:{path}")),
            |_| order.borrow_mut().push("makeDir".to_string()),
            |path, _| order.borrow_mut().push(format!("write:{path}")),
        );
        let guard = ref_guard(css);
        let has_remove = order.borrow().iter().any(|e| e.starts_with("remove:"));
        let has_write = order.borrow().iter().any(|e| e.starts_with("write:"));
        assert_eq!(has_remove, guard && exists, "case {i}");
        assert_eq!(has_write, !guard, "case {i}");
        if guard {
            assert!(!order.borrow().contains(&"makeDir".to_string()), "case {i}");
        }
    }
}
