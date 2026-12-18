// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onShareBoostPressed()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:549` (Q0468 — size 17, SYNC): the
// THREE-state guard `Option<bool>` (None = the optional-chain undefined;
// Some(false) = the falsy flag; Some(true) = proceed) with the VERBATIM
// l10n id "zen-boost-share-nothing-toast" PORT-SIDE; the save/load/share
// legs host-wired (B250 save_boost Q0522 / Q0540 loadBoostFromStore /
// B245 share_boost Q0562); the `??` browser chain port-side (the fallback
// seam runs ONLY on None). Pins from probe b252_probe.js S1–S8 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::on_share_boost_pressed;
use std::cell::RefCell;

const NOTHING_TOAST: &str = "zen-boost-share-nothing-toast";

#[test]
fn unit_null_state_toast_and_silent() {
    // S1/S8: the data null/undefined — the `?.` chain yields undefined →
    // `!undefined` = true → the guard: the toast leg ONLY, NO save/load/share.
    let order = RefCell::new(Vec::<String>::new());
    on_share_boost_pressed(
        None,
        Some("d"),
        Some("i"),
        Some(5),
        |id| order.borrow_mut().push(format!("toast:{id}")),
        || order.borrow_mut().push("save".to_string()),
        |_, _| 9,
        || 8,
        |_, _| order.borrow_mut().push("share".to_string()),
    );
    assert_eq!(*order.borrow(), vec![format!("toast:{NOTHING_TOAST}")]);
}

#[test]
fn unit_false_state_toast_and_silent() {
    // S2: the falsy flag — the SAME guard (the three-state model).
    let order = RefCell::new(Vec::<String>::new());
    on_share_boost_pressed(
        Some(false),
        Some("d"),
        Some("i"),
        Some(5),
        |id| order.borrow_mut().push(format!("toast:{id}")),
        || order.borrow_mut().push("save".to_string()),
        |_, _| 9,
        || 8,
        |_, _| order.borrow_mut().push("share".to_string()),
    );
    assert_eq!(*order.borrow(), vec![format!("toast:{NOTHING_TOAST}")]);
}

#[test]
fn unit_toast_id_bytes_verbatim() {
    // S7: the l10n id rides VERBATIM port-side — the exact bytes.
    let seen = RefCell::new(String::new());
    on_share_boost_pressed(
        None,
        None,
        None,
        None,
        |id| *seen.borrow_mut() = id.to_string(),
        || (),
        |_, _| 0,
        || 0,
        |_, _| (),
    );
    assert_eq!(seen.borrow().as_str(), "zen-boost-share-nothing-toast");
}

#[test]
fn unit_truthy_saves_first() {
    // S3: the truthy state → the save leg runs BEFORE load/share.
    let order = RefCell::new(Vec::<String>::new());
    on_share_boost_pressed(
        Some(true),
        Some("d"),
        Some("i"),
        Some(5),
        |_| order.borrow_mut().push("toast".to_string()),
        || order.borrow_mut().push("save".to_string()),
        |_, _| {
            order.borrow_mut().push("load".to_string());
            11
        },
        || 8,
        |_, _| order.borrow_mut().push("share".to_string()),
    );
    assert_eq!(*order.borrow(), vec!["save", "load", "share"]);
}

#[test]
fn unit_leg_order_save_load_share() {
    // S4: the full happy-path order — save → load → share.
    let order = RefCell::new(Vec::<String>::new());
    on_share_boost_pressed(
        Some(true),
        Some("dom"),
        Some("id"),
        Some(5),
        |_| (),
        || order.borrow_mut().push("save".to_string()),
        |domain, id| {
            order.borrow_mut().push(format!("load:{domain:?}:{id:?}"));
            11
        },
        || 8,
        |boost, browser| {
            order.borrow_mut().push(format!("share:{boost}:{browser}"));
        },
    );
    assert_eq!(
        *order.borrow(),
        vec!["save", "load:Some(\"dom\"):Some(\"id\")", "share:11:5"]
    );
}

#[test]
fn unit_browser_some_no_fallback() {
    // S5: the resolved editorWindow.browser — the ?? SHORT-CIRCUITS; the
    // fallback seam NEVER runs.
    let order = RefCell::new(Vec::<String>::new());
    on_share_boost_pressed(
        Some(true),
        Some("d"),
        Some("i"),
        Some(5),
        |_| (),
        || (),
        |_, _| 11,
        || {
            order.borrow_mut().push("fallback".to_string());
            8
        },
        |_, browser| order.borrow_mut().push(format!("share:{browser}")),
    );
    assert!(!order.borrow().contains(&"fallback".to_string()));
    assert_eq!(*order.borrow(), vec!["share:5"]);
}

#[test]
fn unit_browser_none_fallback_handle_flows() {
    // S6: the nullish browser — the fallback seam runs; the SAME handle
    // flows (load returns the sentinel; share receives it + the fallback).
    let order = RefCell::new(Vec::<String>::new());
    on_share_boost_pressed(
        Some(true),
        Some("d"),
        Some("i"),
        None,
        |_| (),
        || (),
        |_, _| 11,
        || 77,
        |boost, browser| {
            order.borrow_mut().push(format!("share:{boost}:{browser}"));
        },
    );
    assert_eq!(*order.borrow(), vec!["share:11:77"]);
}

#[test]
fn unit_raw_carrier_members_reach_load() {
    // The load leg receives the RAW carrier members (the B249
    // load-position precedent) — None rides as None (the member shape).
    let seen = RefCell::new(String::new());
    on_share_boost_pressed(
        Some(true),
        Some("dom"),
        Some("uid"),
        Some(1),
        |_| (),
        || (),
        |domain, id| {
            *seen.borrow_mut() = format!("{domain:?}|{id:?}");
            0
        },
        || 0,
        |_, _| (),
    );
    assert_eq!(seen.borrow().as_str(), "Some(\"dom\")|Some(\"uid\")");
}

#[test]
fn purity_1000_guard_and_chain_matrix() {
    // Purity x1000: the guard decision + the ?? chain match the
    // independent reference over the spread — stable answers, no drift.
    for i in 0..1000 {
        let state = match i % 3 {
            0 => None,
            1 => Some(false),
            _ => Some(true),
        };
        let browser = if i % 2 == 0 { Some(5) } else { None };
        let order = RefCell::new(Vec::<String>::new());
        on_share_boost_pressed(
            state,
            Some("d"),
            Some("i"),
            browser,
            |id| order.borrow_mut().push(format!("toast:{id}")),
            || order.borrow_mut().push("save".to_string()),
            |_, _| 11,
            || 77,
            |boost, b| {
                order.borrow_mut().push(format!("share:{boost}:{b}"));
            },
        );
        let guard = !matches!(state, Some(true));
        let has_toast = order.borrow().iter().any(|e| e.starts_with("toast:"));
        let has_share = order.borrow().iter().any(|e| e.starts_with("share:"));
        assert_eq!(has_toast, guard, "case {i}");
        assert_eq!(has_share, !guard, "case {i}");
        if !guard {
            // the ?? chain: the fallback handle rides ONLY on None.
            let expect_browser = match browser {
                Some(b) => b.to_string(),
                None => "77".to_string(),
            };
            assert!(
                order
                    .borrow()
                    .contains(&format!("share:11:{expect_browser}")),
                "case {i}"
            );
        }
    }
}
