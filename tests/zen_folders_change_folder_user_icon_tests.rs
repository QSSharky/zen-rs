// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `changeFolderUserIcon(group)` —
// `src/zen/folders/ZenFolders.mjs:1183` (Q1160 — size 17): the
// emoji-picker opener + the onSelect FAMILY composition (the
// sibling port setFolderUserIcon + the CustomEvent dispatch).
// Pins from probe b149_probe.js P9–P11 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenFolders.mjs:1183 — the queue row Q1160 (exact
// line, no ranges). The CustomEvent seam shape cross-references
// the sibling family (finishedAnimating Q1138: (String, bool) ->
// u64 construction + (u64, u64) dispatch).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::icon_ops::{change_folder_user_icon, FolderIconPickerOptions};

/// The scenario — the icon facts + the picker behaviour.
#[derive(Debug)]
struct Scen {
    icon_of: u64,
    icon_url: Option<u64>,
    svg_icon: Option<u64>,
    get_back: Option<String>,
}

/// `invoke`: Some(arg) → the picker INVOKES onSelect with arg
/// (Some/None icon); None → the picker never invokes it.
fn run(s: &Scen, group: Option<u64>, invoke: Option<Option<&str>>, log: &Rc<RefCell<Vec<String>>>) {
    // OWNED copy — the 'static-bound seams capture Rc<Scen>
    // clones (the E0521 fix: a borrowed &Scen cannot cross into
    // the boxed onSelect's 'static world).
    let s = Rc::new(Scen {
        icon_of: s.icon_of,
        icon_url: s.icon_url,
        svg_icon: s.svg_icon,
        get_back: s.get_back.clone(),
    });
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let l5 = Rc::clone(log);
    let l6 = Rc::clone(log);
    let l7 = Rc::clone(log);
    let l8 = Rc::clone(log);
    let l9 = Rc::clone(log);
    let s1 = Rc::clone(&s);
    let s2 = Rc::clone(&s);
    let s3 = Rc::clone(&s);
    let s5 = Rc::clone(&s);
    change_folder_user_icon(
        group,
        move |g| {
            l1.borrow_mut().push(format!("icon:{g}"));
            s1.icon_of
        },
        move |g| {
            l2.borrow_mut().push(format!("icon-url:{g}"));
            s2.icon_url
        },
        move |ie, sel| {
            l3.borrow_mut().push(format!("query:{ie}:{sel}"));
            s3.svg_icon
        },
        move |h, name, value| {
            l4.borrow_mut().push(format!("set-href:{h}:{name}:{value}"));
        },
        move |h, name| {
            l5.borrow_mut().push(format!("get-attr:{h}:{name}"));
            s5.get_back.clone()
        },
        move |h, value| {
            l6.borrow_mut().push(format!("opacity:{h}:{value}"));
        },
        move |name, bubbles| {
            l7.borrow_mut().push(format!("new-event:{name}:{bubbles}"));
            77 // the event handle
        },
        move |g, e| {
            l8.borrow_mut().push(format!("dispatch:{g}:{e}"));
        },
        move |target, opts, cb| {
            l9.borrow_mut().push(format!(
                "picker:{target}:onlySvgIcons:{}:allowNone:{}:closeOnSelect:{}",
                opts.only_svg_icons, opts.allow_none, opts.close_on_select
            ));
            if let Some(icon_arg) = invoke {
                cb(icon_arg);
            }
        },
    );
}

/// Independent reference — a different shape producing the
/// expected record (guard → reads → picker → callback body).
fn reference(s: &Scen, group: Option<u64>, invoke: Option<Option<&str>>) -> Vec<String> {
    let mut log = Vec::new();
    let g = match group {
        Some(g) => g,
        None => return log,
    };
    log.push(format!("icon:{g}"));
    log.push(format!("icon-url:{g}"));
    let allow_none = s.icon_url.is_some();
    log.push(format!(
        "picker:{}:onlySvgIcons:true:allowNone:{}:closeOnSelect:false",
        s.icon_of, allow_none
    ));
    if let Some(icon_arg) = invoke {
        // NO icon-elem entry: the port wires the sibling's
        // get_icon_element with its OWN closure (group.icon read
        // ONCE — the documented modeling note), so the query
        // seam fires directly with the resolved element.
        log.push(format!("query:{}:svg .icon image", s.icon_of));
        match s.svg_icon {
            Some(svg) => {
                let href = icon_arg.unwrap_or("");
                log.push(format!("set-href:{svg}:href:{href}"));
                log.push(format!("get-attr:{svg}:href"));
                let opacity = if s.get_back.as_deref() != icon_arg {
                    "0"
                } else {
                    "1"
                };
                log.push(format!("opacity:{svg}:{opacity}"));
            }
            None => {}
        }
        log.push("new-event:TabGroupUpdate:true".to_string());
        log.push(format!("dispatch:{g}:77"));
    }
    log
}

#[test]
fn unit_null_group_zero_effects() {
    // P9: an absent group → ZERO effects (no reads, no picker).
    let s = Scen {
        icon_of: 30,
        icon_url: Some(99),
        svg_icon: Some(9),
        get_back: None,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, None, Some(Some("bar")), &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_picker_target_and_options() {
    // P10: the picker opens on group.icon; the option flags —
    // onlySvgIcons TRUE, allowNone Boolean(iconURL) (Some →
    // true), closeOnSelect FALSE (all VERBATIM literals).
    let s = Scen {
        icon_of: 30,
        icon_url: Some(99),
        svg_icon: Some(9),
        get_back: None,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, Some(3), None, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "icon:3".to_string(),
            "icon-url:3".to_string(),
            "picker:30:onlySvgIcons:true:allowNone:true:closeOnSelect:false".to_string(),
        ]
    );
    // The struct shape itself is pinned too.
    let opts = FolderIconPickerOptions {
        only_svg_icons: true,
        allow_none: true,
        close_on_select: false,
    };
    assert!(opts.only_svg_icons && !opts.close_on_select);
}

#[test]
fn unit_allow_none_false_without_icon_url() {
    // P10b: Boolean(null) = false — a missing iconURL flips
    // allowNone to false (the OTHER fields stay verbatim).
    let s = Scen {
        icon_of: 30,
        icon_url: None,
        svg_icon: Some(9),
        get_back: None,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, Some(3), None, &log);
    assert!(log
        .borrow()
        .contains(&"picker:30:onlySvgIcons:true:allowNone:false:closeOnSelect:false".to_string()));
}

#[test]
fn unit_on_select_writes_href_and_opacity() {
    // P11a: the picker invoking onSelect("bar") runs the FAMILY
    // composition — the sibling port writes href "bar"; the
    // get-back matches → opacity "1".
    let s = Scen {
        icon_of: 30,
        icon_url: Some(99),
        svg_icon: Some(9),
        get_back: Some("bar".to_string()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, Some(3), Some(Some("bar")), &log);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&"set-href:9:href:bar".to_string()),
        "rec={rec:?}"
    );
    assert!(rec.contains(&"opacity:9:1".to_string()), "rec={rec:?}");
}

#[test]
fn unit_on_select_dispatches_custom_event() {
    // P11b: AFTER the icon write — the CustomEvent("TabGroupUpdate",
    // {bubbles: true}) construction + dispatch (the event type and
    // the bubbles flag are VERBATIM literals; the dispatch carries
    // the group + the constructed handle).
    let s = Scen {
        icon_of: 30,
        icon_url: Some(99),
        svg_icon: Some(9),
        get_back: Some("bar".to_string()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, Some(3), Some(Some("bar")), &log);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&"new-event:TabGroupUpdate:true".to_string()),
        "rec={rec:?}"
    );
    assert!(rec.contains(&"dispatch:3:77".to_string()), "rec={rec:?}");
}

#[test]
fn unit_on_select_icon_effects_before_dispatch() {
    // The JS statement order inside onSelect: the icon write
    // effects PRECEDE the event dispatch.
    let s = Scen {
        icon_of: 30,
        icon_url: Some(99),
        svg_icon: Some(9),
        get_back: Some("bar".to_string()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, Some(3), Some(Some("bar")), &log);
    let rec = log.borrow().clone();
    let opacity_pos = rec
        .iter()
        .position(|e| e.starts_with("opacity"))
        .expect("opacity");
    let dispatch_pos = rec
        .iter()
        .position(|e| e.starts_with("dispatch"))
        .expect("dispatch");
    assert!(opacity_pos < dispatch_pos, "rec={rec:?}");
}

#[test]
fn unit_on_select_null_icon_propagates_quirk() {
    // FAMILY pin: onSelect(None) → the sibling port's QUIRK
    // propagates — href "" written, the get-back "" != None →
    // opacity "0"; the dispatch STILL fires (separate statement).
    let s = Scen {
        icon_of: 30,
        icon_url: Some(99),
        svg_icon: Some(9),
        get_back: Some(String::new()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, Some(3), Some(None), &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"set-href:9:href:".to_string()), "rec={rec:?}");
    assert!(rec.contains(&"opacity:9:0".to_string()), "rec={rec:?}");
    assert!(rec.contains(&"dispatch:3:77".to_string()), "rec={rec:?}");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (group × iconURL × invoke shape) against the
    // independent reference.
    for group in [None, Some(3)] {
        for icon_url in [None, Some(99)] {
            for invoke in [None, Some(None), Some(Some("bar"))] {
                for svg_icon in [None, Some(9)] {
                    for get_back in [None, Some(String::new()), Some("bar".to_string())] {
                        let s = Scen {
                            icon_of: 30,
                            icon_url,
                            svg_icon,
                            get_back,
                        };
                        let log = Rc::new(RefCell::new(Vec::new()));
                        run(&s, group, invoke, &log);
                        assert_eq!(
                            *log.borrow(),
                            reference(&s, group, invoke),
                            "group={group:?} icon_url={icon_url:?} invoke={invoke:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 runs — the identical record each time.
    let s = Scen {
        icon_of: 30,
        icon_url: Some(99),
        svg_icon: Some(9),
        get_back: Some("bar".to_string()),
    };
    let want = reference(&s, Some(3), Some(Some("bar")));
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, Some(3), Some(Some("bar")), &log);
        assert_eq!(*log.borrow(), want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX group + icon travel
    // verbatim through the picker target and the dispatch (the
    // event handle 77 likewise; identities, never arithmetic).
    let s = Scen {
        icon_of: u64::MAX,
        icon_url: Some(u64::MAX - 1),
        svg_icon: Some(u64::MAX),
        get_back: Some("bar".to_string()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, Some(u64::MAX), Some(Some("bar")), &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&format!("icon:{}", u64::MAX)));
    assert!(
        rec.iter()
            .any(|e| e.starts_with(&format!("picker:{}:", u64::MAX))),
        "rec={rec:?}"
    );
    assert!(rec.contains(&format!("dispatch:{}:77", u64::MAX)));
}
