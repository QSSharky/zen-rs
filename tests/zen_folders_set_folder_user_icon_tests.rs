// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `setFolderUserIcon(group, icon)` —
// `src/zen/folders/ZenFolders.mjs:1201` (Q1161 — size 12): the
// user-icon setter with the nullish-coalescing + the STRICT
// get-vs-original comparison QUIRK. Pins from probe
// b149_probe.js P6–P8 (Node v24 host-language reimplementation;
// NOT original-code runs). Citation: ZenFolders.mjs:1201 — the
// queue row Q1161 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::icon_ops::set_folder_user_icon;

/// The scenario — the svgIcon presence + the get-back value.
#[derive(Debug)]
struct Scen {
    icon_element: u64,
    svg_icon: Option<u64>,
    get_back: Option<String>,
}

fn run(s: &Scen, icon: Option<&str>, log: &Rc<RefCell<Vec<String>>>) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let l5 = Rc::clone(log);
    set_folder_user_icon(
        7,
        icon,
        move |g| {
            l1.borrow_mut().push(format!("icon-elem:{g}"));
            s.icon_element
        },
        move |icon_elem, sel| {
            l2.borrow_mut().push(format!("query:{icon_elem}:{sel}"));
            s.svg_icon
        },
        move |h, name, value| {
            l3.borrow_mut().push(format!("set-href:{h}:{name}:{value}"));
        },
        move |h, name| {
            l4.borrow_mut().push(format!("get-attr:{h}:{name}"));
            s.get_back.clone()
        },
        move |h, value| {
            l5.borrow_mut().push(format!("opacity:{h}:{value}"));
        },
    );
}

/// Independent reference — a different shape (explicit Option
/// matching) producing the expected record.
fn reference(s: &Scen, icon: Option<&str>) -> Vec<String> {
    let mut log = vec![format!("icon-elem:7")];
    log.push(format!("query:{}:svg .icon image", s.icon_element));
    if s.svg_icon.is_none() {
        return log;
    }
    let svg_icon = s.svg_icon.expect("svg present");
    let href: &str = match icon {
        Some(i) => i,
        None => "",
    };
    log.push(format!("set-href:{svg_icon}:href:{href}"));
    log.push(format!("get-attr:{svg_icon}:href"));
    // QUIRK: the get-back string vs the ORIGINAL icon (Option).
    let opacity = if s.get_back.as_deref() != icon {
        "0"
    } else {
        "1"
    };
    log.push(format!("opacity:{svg_icon}:{opacity}"));
    log
}

#[test]
fn unit_no_svg_icon_early_return() {
    // P6: an absent svgIcon → the early return; ZERO further
    // effects (no href write, no opacity).
    let s = Scen {
        icon_element: 30,
        svg_icon: None,
        get_back: Some("x".to_string()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, Some("foo"), &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "icon-elem:7".to_string(),
            "query:30:svg .icon image".to_string(),
        ]
    );
}

#[test]
fn unit_query_selector_literal_and_icon_read() {
    // The selector literal «svg .icon image» travels to the seam
    // (pin through the seam argument); get_icon_element fires with
    // the group handle.
    let s = Scen {
        icon_element: 42,
        svg_icon: Some(9),
        get_back: Some(String::new()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, None, &log);
    assert!(log.borrow().contains(&"icon-elem:7".to_string()));
    assert!(log
        .borrow()
        .contains(&"query:42:svg .icon image".to_string()));
}

#[test]
fn unit_defined_icon_opacity_one() {
    // P7: a DEFINED icon → href = the icon; the get-back equals
    // it → opacity "1" (the VERBATIM literal).
    let s = Scen {
        icon_element: 30,
        svg_icon: Some(9),
        get_back: Some("foo".to_string()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, Some("foo"), &log);
    assert!(log.borrow().contains(&"set-href:9:href:foo".to_string()));
    assert!(log.borrow().contains(&"opacity:9:1".to_string()));
}

#[test]
fn unit_null_icon_quirk_opacity_zero() {
    // P8 (THE QUIRK): icon None → href "" is written, but the
    // comparison target is the ORIGINAL None: "" != None →
    // opacity "0" (NOT "1" — the coerced value is NOT compared).
    let s = Scen {
        icon_element: 30,
        svg_icon: Some(9),
        get_back: Some(String::new()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, None, &log);
    assert!(log.borrow().contains(&"set-href:9:href:".to_string()));
    assert!(log.borrow().contains(&"opacity:9:0".to_string()));
}

#[test]
fn unit_mismatched_get_back_opacity_zero() {
    // The QUIRK's general form: ANY mismatch between the get-back
    // string and the original icon → "0"; equality → "1".
    let s = Scen {
        icon_element: 30,
        svg_icon: Some(9),
        get_back: Some("bar".to_string()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, Some("foo"), &log);
    assert!(log.borrow().contains(&"opacity:9:0".to_string()));
    // A get-back of None (attribute removed) also mismatches.
    let s2 = Scen {
        icon_element: 30,
        svg_icon: Some(9),
        get_back: None,
    };
    let log2 = Rc::new(RefCell::new(Vec::new()));
    run(&s2, Some("foo"), &log2);
    assert!(log2.borrow().contains(&"opacity:9:0".to_string()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (svgIcon presence × icon Some/None × get-back)
    // against the independent reference.
    for svg_icon in [None, Some(9)] {
        for icon in [None, Some("foo"), Some("")] {
            for get_back in [None, Some(String::new()), Some("foo".to_string())] {
                let s = Scen {
                    icon_element: 30,
                    svg_icon,
                    get_back,
                };
                let log = Rc::new(RefCell::new(Vec::new()));
                run(&s, icon, &log);
                assert_eq!(
                    *log.borrow(),
                    reference(&s, icon),
                    "svg={svg_icon:?} icon={icon:?}"
                );
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical record each time.
    let s = Scen {
        icon_element: 30,
        svg_icon: Some(9),
        get_back: Some("foo".to_string()),
    };
    let want = reference(&s, Some("foo"));
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, Some("foo"), &log);
        assert_eq!(*log.borrow(), want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX group + svg travel
    // verbatim through the seams (identities, never arithmetic).
    let s = Scen {
        icon_element: u64::MAX - 1,
        svg_icon: Some(u64::MAX),
        get_back: Some(String::new()),
    };
    let l1 = Rc::new(RefCell::new(Vec::new()));
    let l2 = Rc::new(RefCell::new(Vec::new()));
    let l3 = Rc::new(RefCell::new(Vec::new()));
    let l3_keep = Rc::clone(&l3);
    let l4 = Rc::clone(&l1);
    let l5 = Rc::clone(&l2);
    set_folder_user_icon(
        u64::MAX,
        None,
        move |g| {
            l4.borrow_mut().push(format!("icon-elem:{g}"));
            s.icon_element
        },
        move |ie, sel| {
            l5.borrow_mut().push(format!("query:{ie}:{sel}"));
            s.svg_icon
        },
        move |h, name, value| {
            l3.borrow_mut().push(format!("set-href:{h}:{name}:{value}"));
        },
        move |_h, _name| s.get_back.clone(),
        move |_h, _value| {},
    );
    assert!(l1.borrow().contains(&format!("icon-elem:{}", u64::MAX)));
    assert!(l2
        .borrow()
        .contains(&format!("query:{}:svg .icon image", u64::MAX - 1)));
    assert!(l3_keep
        .borrow()
        .contains(&format!("set-href:{}:href:", u64::MAX)));
}
