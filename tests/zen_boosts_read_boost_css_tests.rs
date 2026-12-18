// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the private `async #readBoostCSS(id)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:593` (Q0556 — size 14): the
// `${id}.css` template port-side; the ORDER quirk pinned — makeDirectory
// ALWAYS runs BEFORE the exists check; the exists branch returns the css,
// the absent branch returns None (the JS `return null`). Pins from probe
// b251_probe.js C1–C5 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::read_boost_css;
use std::cell::RefCell;

#[test]
fn unit_exists_returns_css() {
    // C1: the file exists → readUTF8 resolves → Some(css) (the JS `return css`).
    let got = RefCell::new(String::new());
    let out = read_boost_css(
        "uuid-1",
        "/css",
        |dir, name| format!("{dir}/{name}"),
        |_| (),
        |_| true,
        |path| {
            *got.borrow_mut() = format!("read:{path}");
            "body{}".to_string()
        },
    );
    assert_eq!(out, Some("body{}".to_string()));
    assert_eq!(got.borrow().as_str(), "read:/css/uuid-1.css");
}

#[test]
fn unit_absent_returns_none() {
    // C2: the file absent → the JS `return null` maps to None; readUTF8
    // must NOT run.
    let out = read_boost_css(
        "uuid-1",
        "/css",
        |dir, name| format!("{dir}/{name}"),
        |_| (),
        |_| false,
        |_| unreachable!("readUTF8 must not run on the absent path"),
    );
    assert_eq!(out, None);
}

#[test]
fn unit_order_join_makedir_exists_read() {
    // C3: the leg order — join → makeDirectory → exists → readUTF8 (the
    // JS statement order).
    let order = RefCell::new(Vec::<String>::new());
    read_boost_css(
        "uuid-1",
        "/css",
        |dir, name| {
            order.borrow_mut().push(format!("join:{dir}:{name}"));
            format!("{dir}/{name}")
        },
        |dir| order.borrow_mut().push(format!("makeDir:{dir}")),
        |path| {
            order.borrow_mut().push(format!("exists:{path}"));
            true
        },
        |path| {
            order.borrow_mut().push(format!("read:{path}"));
            "x".to_string()
        },
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "join:/css:uuid-1.css",
            "makeDir:/css",
            "exists:/css/uuid-1.css",
            "read:/css/uuid-1.css"
        ]
    );
}

#[test]
fn unit_template_bytes_verbatim() {
    // C4: the template `${id}.css` — the port-side format! produces the
    // EXACT file name (the B247 url / B248 cssSelector precedent).
    let seen = RefCell::new(String::new());
    read_boost_css(
        "abc",
        "/p",
        |_, name| {
            *seen.borrow_mut() = name.to_string();
            String::new()
        },
        |_| (),
        |_| false,
        |_| String::new(),
    );
    assert_eq!(seen.borrow().as_str(), "abc.css");
}

#[test]
fn unit_makedir_always_before_exists() {
    // C5 QUIRK: the makeDirectory leg ALWAYS runs — BEFORE the exists
    // check, even on the absent path (the JS awaits it unconditionally).
    let order = RefCell::new(Vec::<String>::new());
    read_boost_css(
        "a",
        "/d",
        |dir, name| format!("{dir}/{name}"),
        |dir| order.borrow_mut().push(format!("makeDir:{dir}")),
        |_| {
            order.borrow_mut().push("exists".to_string());
            false
        },
        |_| String::new(),
    );
    assert_eq!(*order.borrow(), vec!["makeDir:/d", "exists"]);
}

#[test]
fn unit_directory_flows_to_join_and_makedir() {
    // The caller-side css_directory member read (the Q0554 css_path getter
    // feeds it — the css_path doc note names these consumers) flows into
    // BOTH the join and the makeDirectory legs.
    let dirs = RefCell::new(Vec::<String>::new());
    read_boost_css(
        "u",
        "/profile/zen-boosts",
        |dir, name| {
            dirs.borrow_mut().push(dir.to_string());
            format!("{dir}/{name}")
        },
        |dir| dirs.borrow_mut().push(dir.to_string()),
        |_| false,
        |_| String::new(),
    );
    assert_eq!(
        *dirs.borrow(),
        vec!["/profile/zen-boosts", "/profile/zen-boosts"]
    );
}

#[test]
fn purity_1000_exists_matrix() {
    // Purity x1000: the Some/None outcome matches the exists witness over
    // the id/directory spread — stable answers, no drift.
    for i in 0..1000 {
        let exists = i % 2 == 0;
        let id = format!("uuid-{i}");
        let dir = if i % 3 == 0 { "/a" } else { "/b" };
        let reads = std::cell::Cell::new(0);
        let out = read_boost_css(
            &id,
            dir,
            |d, name| format!("{d}/{name}"),
            |_| (),
            |_| exists,
            |_| {
                reads.set(reads.get() + 1);
                "css".to_string()
            },
        );
        assert_eq!(out.is_some(), exists, "case {i}");
        assert_eq!(reads.get(), usize::from(exists), "case {i}: read leg count");
    }
}
