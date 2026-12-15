// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;

// Clean-room port of `#initVersion` (Q0400). Original
// `src/zen/about/zen-about.js:77-103`: args carrier version/firefoxVersion/
// arch (:78-82); default id "zen-about-version" (:83); rolling branch
// isRollingVersion(appinfo.version) -> args.isodate = buildDate(appBuildID)
// + id "zen-about-version-twilight" (:84-87); l10n setAttributes x2
// (:88-97); the click listener on "zen-about-version" copies only when the
// selection is collapsed (:98-103, family copy_build_info B069). The keydown
// listener (:104-109) is family add_event_listener (B067/Q0401) — host
// composition, out of this port's scope. Consumer: constructor :35.
use rewritten_rust::zen::about::init_version;

#[derive(Clone, Debug, PartialEq)]
struct AttrCall {
    element_id: String,
    l10n_id: String,
    version: String,
    firefox_version: String,
    arch: String,
    isodate: Option<String>,
}

struct Wiring {
    log: Rc<RefCell<Vec<String>>>,
    rolling_calls: Rc<Cell<usize>>,
    build_date_calls: Rc<Cell<usize>>,
    attr_calls: Rc<Cell<usize>>,
    listener_calls: Rc<Cell<usize>>,
    attrs: Rc<RefCell<Vec<AttrCall>>>,
    click_handler: Rc<RefCell<Option<Box<dyn FnMut() + 'static>>>>,
    collapsed: bool,
}

fn wiring(collapsed: bool) -> Wiring {
    Wiring {
        log: Rc::new(RefCell::new(Vec::<String>::new())),
        rolling_calls: Rc::new(Cell::new(0)),
        build_date_calls: Rc::new(Cell::new(0)),
        attr_calls: Rc::new(Cell::new(0)),
        listener_calls: Rc::new(Cell::new(0)),
        attrs: Rc::new(RefCell::new(Vec::<AttrCall>::new())),
        click_handler: Rc::new(RefCell::new(None)),
        collapsed,
    }
}

#[allow(clippy::too_many_arguments)]
fn run(
    version_display: &str,
    firefox_version: &str,
    arch: &str,
    app_version: &str,
    app_build_id: &str,
    rolling: bool,
    build_date_value: &str,
    collapsed: bool,
) -> Wiring {
    let w = wiring(collapsed);
    // Per-closure clones: Rc is not Copy (B069/B070/B075 lessons).
    let (log, rolling_calls, build_date_calls, attr_calls, listener_calls) = (
        w.log.clone(),
        w.rolling_calls.clone(),
        w.build_date_calls.clone(),
        w.attr_calls.clone(),
        w.listener_calls.clone(),
    );
    let attrs = w.attrs.clone();
    let click_handler = w.click_handler.clone();
    let rolling_log = log.clone();
    let build_log = log.clone();
    let attrs_log = log.clone();
    let listener_log = log.clone();
    let collapsed_log = log.clone();
    let copy_log = log.clone();
    init_version(
        version_display,
        firefox_version,
        arch,
        app_version,
        app_build_id,
        move |version: &str| {
            rolling_calls.set(rolling_calls.get() + 1);
            rolling_log
                .borrow_mut()
                .push(format!("is_rolling:{version}"));
            rolling
        },
        move |build_id: &str| {
            build_date_calls.set(build_date_calls.get() + 1);
            build_log
                .borrow_mut()
                .push(format!("build_date:{build_id}"));
            build_date_value.to_string()
        },
        move |element_id: &str, l10n_id: &str, args: &rewritten_rust::zen::about::VersionArgs| {
            attr_calls.set(attr_calls.get() + 1);
            attrs.borrow_mut().push(AttrCall {
                element_id: element_id.to_string(),
                l10n_id: l10n_id.to_string(),
                version: args.version.to_string(),
                firefox_version: args.firefox_version.to_string(),
                arch: args.arch.to_string(),
                isodate: args.isodate.map(str::to_string),
            });
            attrs_log
                .borrow_mut()
                .push(format!("attrs:{element_id}:{l10n_id}"));
        },
        move |element_id: &str, handler: Box<dyn FnMut() + 'static>| {
            listener_calls.set(listener_calls.get() + 1);
            listener_log
                .borrow_mut()
                .push(format!("listener:{element_id}"));
            *click_handler.borrow_mut() = Some(handler);
        },
        move || {
            collapsed_log.borrow_mut().push("collapsed".to_string());
            collapsed
        },
        move || {
            copy_log.borrow_mut().push("copy".to_string());
        },
    );
    w
}

fn fire_click(w: &Wiring) {
    // The B069 init_updater click pattern: fire the stored handler.
    if let Some(handler) = w.click_handler.borrow_mut().as_mut() {
        handler();
    }
}

fn reference_ids(rolling: bool) -> (&'static str, &'static str) {
    // Independent reference for the version-id switch (:83-87).
    if rolling {
        ("zen-about-version-twilight", "2026-10-29")
    } else {
        ("zen-about-version", "")
    }
}

#[test]
fn unit_default_branch_not_rolling() {
    // :83/:88-97: not rolling -> id "zen-about-version", isodate absent;
    // both setAttributes rows fire with the same args; the click listener
    // registers on "zen-about-version". build_date NEVER fires.
    let w = run(
        "1.25.0",
        "142.0.1",
        "x86-64",
        "1.25.0",
        "20261029120000",
        false,
        "",
        true,
    );
    assert_eq!(w.rolling_calls.get(), 1);
    assert_eq!(w.build_date_calls.get(), 0);
    assert_eq!(w.attr_calls.get(), 2);
    let attrs = w.attrs.borrow();
    assert_eq!(attrs[0].element_id, "zen-about-version-text");
    assert_eq!(attrs[0].l10n_id, "zen-about-version");
    assert_eq!(attrs[0].isodate, None);
    assert_eq!(attrs[1].element_id, "zen-about-firefox-version");
    assert_eq!(attrs[1].l10n_id, "zen-about-firefox-version");
    assert_eq!(attrs[1].isodate, None);
    assert_eq!(w.listener_calls.get(), 1);
    assert_eq!(
        *w.log.borrow(),
        vec![
            "is_rolling:1.25.0".to_string(),
            "attrs:zen-about-version-text:zen-about-version".to_string(),
            "attrs:zen-about-firefox-version:zen-about-firefox-version".to_string(),
            "listener:zen-about-version".to_string(),
        ]
    );
}

#[test]
fn unit_rolling_branch_twilight() {
    // :84-87: rolling -> the isodate from build_date(appBuildID) lands in
    // the args AND the id switches to "zen-about-version-twilight"; both
    // rows carry the isodate.
    let w = run(
        "1.25.0",
        "142",
        "aarch64",
        "1.25.0-pre",
        "20261029120000",
        true,
        "2026-10-29",
        true,
    );
    assert_eq!(w.rolling_calls.get(), 1);
    assert_eq!(w.build_date_calls.get(), 1);
    let attrs = w.attrs.borrow();
    assert_eq!(attrs[0].l10n_id, "zen-about-version-twilight");
    assert_eq!(attrs[0].isodate.as_deref(), Some("2026-10-29"));
    assert_eq!(attrs[1].l10n_id, "zen-about-firefox-version");
    assert_eq!(attrs[1].isodate.as_deref(), Some("2026-10-29"));
    assert!(w
        .log
        .borrow()
        .contains(&"build_date:20261029120000".to_string()));
}

#[test]
fn contract_pinned_literals_and_order() {
    // Pinned: every literal verbatim — the three element ids (:89/:94/:98),
    // both version ids (:83/:86), the static firefox id (:95); the order
    // is_rolling -> build_date -> attrs x2 -> listener; the args values
    // pass through positionally (version/firefoxVersion/arch).
    let w = run("V", "F", "A", "PV", "PB", true, "D", true);
    assert_eq!(
        *w.log.borrow(),
        vec![
            "is_rolling:PV".to_string(),
            "build_date:PB".to_string(),
            "attrs:zen-about-version-text:zen-about-version-twilight".to_string(),
            "attrs:zen-about-firefox-version:zen-about-firefox-version".to_string(),
            "listener:zen-about-version".to_string(),
        ]
    );
    let attrs = w.attrs.borrow();
    assert_eq!(attrs[0].version, "V");
    assert_eq!(attrs[0].firefox_version, "F");
    assert_eq!(attrs[0].arch, "A");
    assert_eq!(attrs[1].version, "V");
    assert_eq!(attrs[1].firefox_version, "F");
    assert_eq!(attrs[1].arch, "A");
}

#[test]
fn edge_case_domain_vs_reference() {
    // Domain: rolling x {values with empties, unicode, injection, huge}
    // vs the independent reference; the isodate passes through verbatim
    // and the id switch is exact.
    let values: Vec<String> = vec![
        "".to_string(),
        "1.25.0".to_string(),
        "0".to_string(),
        "привет-ünïcödé".to_string(),
        "\u{1F600}".to_string(),
        "<script>alert(1)</script>".to_string(),
        "x".repeat(10_000),
    ];
    for rolling in [false, true] {
        for value in &values {
            let w = run(value, value, value, value, value, rolling, value, true);
            let (expected_id, _) = reference_ids(rolling);
            let attrs = w.attrs.borrow();
            assert_eq!(attrs[0].l10n_id, expected_id, "value {value:?}");
            assert_eq!(attrs[0].version, *value);
            assert_eq!(attrs[0].firefox_version, *value);
            assert_eq!(attrs[0].arch, *value);
            if rolling {
                assert_eq!(attrs[0].isodate.as_deref(), Some(value.as_str()));
            } else {
                assert_eq!(attrs[0].isodate, None);
                assert_eq!(w.build_date_calls.get(), 0);
            }
        }
    }
}

#[test]
fn no_state_deterministic() {
    // The method keeps no state: 50 independent runs per branch give the
    // same sequence; the seams fire the expected counts every time.
    for _ in 0..50 {
        let w = run(
            "1.25.0",
            "142",
            "x86-64",
            "1.25.0",
            "20261029120000",
            false,
            "",
            true,
        );
        assert_eq!(w.attr_calls.get(), 2);
        assert_eq!(w.listener_calls.get(), 1);
        assert_eq!(w.build_date_calls.get(), 0);
        let w2 = run(
            "1.25.0",
            "142",
            "x86-64",
            "1.25.0",
            "20261029120000",
            true,
            "2026-10-29",
            true,
        );
        assert_eq!(w2.attr_calls.get(), 2);
        assert_eq!(w2.listener_calls.get(), 1);
        assert_eq!(w2.build_date_calls.get(), 1);
    }
}

#[test]
fn behavioral_family_witness() {
    // :99-103 (family copy_build_info B069): the click handler reads
    // getSelection().isCollapsed AT CLICK TIME — collapsed -> copy; not
    // collapsed -> no copy; repeated clicks re-read (never consumed).
    let w = run(
        "1.25.0",
        "142",
        "x86-64",
        "1.25.0",
        "20261029120000",
        false,
        "",
        true,
    );
    fire_click(&w);
    assert_eq!(
        *w.log.borrow(),
        vec![
            "is_rolling:1.25.0".to_string(),
            "attrs:zen-about-version-text:zen-about-version".to_string(),
            "attrs:zen-about-firefox-version:zen-about-firefox-version".to_string(),
            "listener:zen-about-version".to_string(),
            "collapsed".to_string(),
            "copy".to_string(),
        ]
    );
    // A second click repeats the read; the handler stays registered.
    fire_click(&w);
    assert_eq!(
        w.log
            .borrow()
            .iter()
            .filter(|entry| *entry == "copy")
            .count(),
        2
    );
}

#[test]
fn adversarial_panics_and_no_selection_copy() {
    // Injection payloads pass through verbatim into the args; a collapsed
    // selection NEVER copies; a PANICKING seam propagates — the original
    // has no try/catch (:77-103).
    let w = run(
        "<script>",
        "q\"'`\\",
        "java\nscript:x",
        "v",
        "b",
        false,
        "",
        false,
    );
    fire_click(&w);
    assert!(!w.log.borrow().iter().any(|entry| entry == "copy"));
    let attrs = w.attrs.borrow();
    assert_eq!(attrs[0].version, "<script>");
    assert_eq!(attrs[0].firefox_version, "q\"'`\\");
    assert_eq!(attrs[0].arch, "java\nscript:x");
    let throwing_rolling = |_: &str| -> bool {
        panic!("isRollingVersion threw");
    };
    let caught = catch_unwind(AssertUnwindSafe(move || {
        init_version(
            "v",
            "f",
            "a",
            "pv",
            "pb",
            throwing_rolling,
            |_| String::new(),
            |_, _, _| {},
            |_, _| {},
            || true,
            || {},
        )
    }));
    assert!(caught.is_err());
    let throwing_build_date = |_: &str| -> String {
        panic!("buildDate threw");
    };
    let caught2 = catch_unwind(AssertUnwindSafe(move || {
        init_version(
            "v",
            "f",
            "a",
            "pv",
            "pb",
            |_| true,
            throwing_build_date,
            |_, _, _| {},
            |_, _| {},
            || true,
            || {},
        )
    }));
    assert!(caught2.is_err());
}

// ---------------------------------------------------------------------------
// RETRO (P4, GOAL §3 step 3): per-branch unit tests — one `branch_<case>` per
// control-flow branch of `init_version` (:77-103): the rolling/default
// version-id switch and the click-listener collapsed/not-collapsed outcome.
// The broader unit_/behavioral_/adversarial_ tests above cover the same
// ground; these isolate each branch for failure-localisation and the
// branch_<case> naming convention.
// ---------------------------------------------------------------------------

#[test]
fn branch_rolling_version_twilight() {
    let w = run("V", "F", "A", "PV", "PB", true, "2026-10-29", true);
    let (id, isodate) = reference_ids(true);
    assert_eq!(w.build_date_calls.get(), 1, "build_date fires on rolling");
    let attrs = w.attrs.borrow();
    assert_eq!(attrs[0].l10n_id, id, "twilight version id");
    assert_eq!(
        attrs[0].isodate.as_deref(),
        Some(isodate),
        "isodate in args"
    );
    assert_eq!(
        attrs[1].isodate.as_deref(),
        Some(isodate),
        "firefox row too"
    );
}

#[test]
fn branch_default_version_plain() {
    let w = run("V", "F", "A", "PV", "PB", false, "", true);
    let (id, _) = reference_ids(false);
    assert_eq!(w.build_date_calls.get(), 0, "build_date never fires");
    let attrs = w.attrs.borrow();
    assert_eq!(attrs[0].l10n_id, id, "plain version id");
    assert_eq!(attrs[0].isodate, None, "no isodate");
    assert_eq!(attrs[1].isodate, None);
}

#[test]
fn branch_click_collapsed_copies() {
    let w = run("V", "F", "A", "PV", "PB", false, "", true);
    fire_click(&w);
    assert!(
        w.log.borrow().contains(&"copy".to_string()),
        "collapsed selection copies the build info"
    );
}

#[test]
fn branch_click_not_collapsed_no_copy() {
    let w = run("V", "F", "A", "PV", "PB", false, "", false);
    fire_click(&w);
    assert!(
        !w.log.borrow().contains(&"copy".to_string()),
        "non-collapsed selection does not copy"
    );
}
