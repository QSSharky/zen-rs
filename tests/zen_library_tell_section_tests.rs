// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#tellSection(hook)` —
// `src/zen/library/ZenLibrary.mjs:1089-1095` (Q1391 — size 7):
// the section-hook notifier. Citation: ZenLibrary.mjs:1089 —
// the queue row Q1391 (own line, exact, no range). Pins from
// probe b377_probe.js (38/38 — Node v24 host-language
// reimplementation). The children list + dataset read ride the
// host seams (the struct carries no `_content` field — B188).
use rewritten_rust::zen::library::library_ops::tell_section;
use std::cell::RefCell;

// --- >= 7 tests ---------------------------------------------------------

#[test]
fn unit_empty_no_legs() {
    // T1: empty children — NO legs.
    let fired = RefCell::new(0usize);
    {
        let fired = &fired;
        tell_section(
            "tab",
            "onLibraryOpening",
            &[],
            |_| None,
            |_, _| *fired.borrow_mut() += 1,
        );
    }
    assert_eq!(*fired.borrow(), 0);
}

#[test]
fn unit_match_calls() {
    // T2: match (id === activeTab) — call_hook(section, hook).
    let args: RefCell<Vec<(u64, String)>> = RefCell::new(Vec::new());
    {
        let args = &args;
        tell_section(
            "tab",
            "onLibraryOpening",
            &[1, 2],
            |s| {
                if s == 1 {
                    Some("tab".to_string())
                } else {
                    Some("other".to_string())
                }
            },
            |s, h| args.borrow_mut().push((s, h.to_string())),
        );
    }
    assert_eq!(*args.borrow(), vec![(1u64, "onLibraryOpening".to_string())]);
}

#[test]
fn unit_mismatch_silent() {
    // T3: mismatch — SILENT.
    let fired = RefCell::new(0usize);
    {
        let fired = &fired;
        tell_section(
            "tab",
            "h",
            &[1],
            |_| Some("other".to_string()),
            |_, _| *fired.borrow_mut() += 1,
        );
    }
    assert_eq!(*fired.borrow(), 0);
}

#[test]
fn unit_undefined_silent_empty_tab() {
    // T4: dataset undefined (None) — SILENT even for an EMPTY
    // activeTab (undefined === "" is FALSE — the === quirk).
    let fired = RefCell::new(0usize);
    {
        let fired = &fired;
        tell_section("", "h", &[1], |_| None, |_, _| *fired.borrow_mut() += 1);
    }
    assert_eq!(*fired.borrow(), 0);
}

#[test]
fn unit_hook_rides() {
    // T5: hook rides VERBATIM (the caller-side literal domain —
    // "onLibraryClosing").
    let seen = RefCell::new(String::new());
    {
        let seen = &seen;
        tell_section(
            "tab",
            "onLibraryClosing",
            &[1],
            |_| Some("tab".to_string()),
            |_, h| *seen.borrow_mut() = h.to_string(),
        );
    }
    assert_eq!(*seen.borrow(), "onLibraryClosing");
}

#[test]
fn unit_two_matches() {
    // T6: TWO matches — BOTH fire, in children order.
    let order: RefCell<Vec<u64>> = RefCell::new(Vec::new());
    {
        let order = &order;
        tell_section(
            "tab",
            "h",
            &[1, 2, 3],
            |s| {
                if s == 1 || s == 3 {
                    Some("tab".to_string())
                } else {
                    Some("x".to_string())
                }
            },
            |s, _| order.borrow_mut().push(s),
        );
    }
    assert_eq!(*order.borrow(), vec![1u64, 3]);
}

#[test]
fn unit_reads_all() {
    // T7: section_of reads EVERY child (the loop visits all —
    // the read order = children order).
    let reads: RefCell<Vec<u64>> = RefCell::new(Vec::new());
    {
        let reads = &reads;
        tell_section(
            "tab",
            "h",
            &[5, 6, 7],
            |s| {
                reads.borrow_mut().push(s);
                Some("x".to_string())
            },
            |_, _| {},
        );
    }
    assert_eq!(*reads.borrow(), vec![5u64, 6, 7]);
}

#[test]
fn unit_empty_match() {
    // T8: Some("") vs activeTab "" — the === MATCHES (the empty
    // string equals the empty string — NOT the falsy skip;
    // that skip is the Q1392 leg ONLY — the T8/T7 asymmetry).
    let fired = RefCell::new(0usize);
    {
        let fired = &fired;
        tell_section(
            "",
            "h",
            &[1],
            |_| Some(String::new()),
            |_, _| *fired.borrow_mut() += 1,
        );
    }
    assert_eq!(*fired.borrow(), 1);
}

#[test]
fn unit_leg_once_per_match() {
    // T6 chain: EXACTLY one call per matching child (no
    // double-fire — the loop shape).
    let fired = RefCell::new(0usize);
    {
        let fired = &fired;
        tell_section(
            "tab",
            "h",
            &[1, 1],
            |_| Some("tab".to_string()),
            |_, _| *fired.borrow_mut() += 1,
        );
    }
    assert_eq!(*fired.borrow(), 2);
}
