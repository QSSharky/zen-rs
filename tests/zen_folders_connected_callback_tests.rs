// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `connectedCallback()` —
// `src/zen/folders/ZenFolder.mjs:69` (Q1087 — size 24): the
// lifecycle hook (super FIRST + the pinned write SECOND —
// unconditional; the #initialized guard; the init-once body).
// Pins from probe b157_probe.js C1–C11, P20–P21 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenFolder.mjs:69 — the queue row Q1087 (exact
// line, no ranges).
//
// MODULE-PATH import: the name collides with the spaces flat
// re-export (`src/zen/spaces/mod.rs:108`) through the zen-glob
// — the B151/B155-init precedent (the port is NOT folders-level
// flat re-exported).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::zen_folder::connected_callback;

/// The scenario — the folder's element chains.
#[derive(Debug)]
struct Scen {
    label: u64,
    parent: Option<u64>,
    icon: u64,
    group_container: u64,
    initialized: bool,
    collapsed: bool,
}

#[allow(clippy::too_many_arguments)]
fn run(s: &Scen, folder: u64, log: &Rc<RefCell<Vec<String>>>) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let l5 = Rc::clone(log);
    let l6 = Rc::clone(log);
    let l7 = Rc::clone(log);
    let l8 = Rc::clone(log);
    let l9 = Rc::clone(log);
    let l10 = Rc::clone(log);
    let l11 = Rc::clone(log);
    let l12 = Rc::clone(log);
    let l13 = Rc::clone(log);
    let l14 = Rc::clone(log);
    connected_callback(
        folder,
        move |f| {
            l1.borrow_mut().push(format!("super-connected:{f}"));
        },
        move |f| {
            l2.borrow_mut().push(format!("label-read:{f}"));
            s.label
        },
        move |label, pinned| {
            l3.borrow_mut().push(format!("pinned:{label}:{pinned}"));
        },
        move |f| {
            l4.borrow_mut().push(format!("init-guard:{f}"));
            s.initialized
        },
        move |f, initialized| {
            l5.borrow_mut()
                .push(format!("init-write:{f}:{initialized}"));
        },
        move |f, tabs| {
            l6.borrow_mut()
                .push(format!("active-tabs:{}:{}", f, tabs.len()));
        },
        move |f| {
            l7.borrow_mut().push(format!("icon-read:{f}"));
            s.icon
        },
        move |deep| {
            l8.borrow_mut().push(format!("clone-raw-icon:{deep}"));
            777 // (the clone handle — opaque.)
        },
        move |icon, clone| {
            l9.borrow_mut().push(format!("append:{icon}:{clone}"));
        },
        move |label| {
            l10.borrow_mut().push(format!("parent-read:{label}"));
            s.parent
        },
        move |el, name, value| {
            l11.borrow_mut()
                .push(format!("set-attr:{el}:{name}:{value}"));
        },
        move |label| {
            l12.borrow_mut()
                .push(format!("set-rename-finished:{label}"));
        },
        move |f| {
            l13.borrow_mut().push(format!("collapsed-read:{f}"));
            s.collapsed
        },
        move |f| {
            l14.borrow_mut().push(format!("group-container-read:{f}"));
            s.group_container
        },
    );
}

/// The effect-order reference — a different shape (the record
/// built up front).
fn reference(s: &Scen, folder: u64) -> Vec<String> {
    let mut log = Vec::new();
    log.push(format!("super-connected:{folder}"));
    // (the labelElement read — the harness seam logs it.)
    log.push(format!("label-read:{folder}"));
    log.push(format!("pinned:{}:true", s.label));
    log.push(format!("init-guard:{folder}"));
    if s.initialized {
        return log;
    }
    log.push(format!("init-write:{folder}:true"));
    log.push(format!("active-tabs:{}:0", folder));
    log.push(format!("icon-read:{folder}"));
    log.push("clone-raw-icon:true".to_string());
    log.push(format!("append:{}:777", s.icon));
    log.push(format!("parent-read:{}", s.label));
    if let Some(parent) = s.parent {
        log.push(format!("set-attr:{parent}:context:zenFolderActions"));
    }
    log.push(format!("set-rename-finished:{}", s.label));
    log.push(format!("collapsed-read:{folder}"));
    if s.collapsed {
        log.push(format!("group-container-read:{folder}"));
        log.push(format!("set-attr:{}:hidden:true", s.group_container));
    }
    log
}

#[test]
fn unit_super_and_pinned_unconditional() {
    // C1+C2: super FIRST + the pinned write SECOND —
    // UNCONDITIONAL (even when #initialized).
    let s = Scen {
        label: 40,
        parent: None,
        icon: 50,
        group_container: 60,
        initialized: true,
        collapsed: true,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    let rec = log.borrow().clone();
    assert_eq!(rec[0], "super-connected:5");
    assert_eq!(rec[1], "label-read:5");
    assert_eq!(rec[2], "pinned:40:true");
}

#[test]
fn unit_initialized_guard_returns() {
    // C3: the #initialized guard — ALREADY-INITIALIZED → RETURN
    // (the rest of the effects ZERO — only super + pinned +
    // guard-record).
    let s = Scen {
        label: 40,
        parent: Some(41),
        icon: 50,
        group_container: 60,
        initialized: true,
        collapsed: true,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    let rec = log.borrow().clone();
    assert_eq!(rec.len(), 4);
    assert_eq!(rec[3], "init-guard:5");
    assert!(
        !rec.iter().any(|e| e.starts_with("active-tabs:")),
        "rec={rec:?}"
    );
}

#[test]
fn unit_init_write_before_rest() {
    // C4: #initialized = true written BEFORE the rest.
    let s = Scen {
        label: 40,
        parent: None,
        icon: 50,
        group_container: 60,
        initialized: false,
        collapsed: false,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    let rec = log.borrow().clone();
    let init_idx = rec
        .iter()
        .position(|e| e.starts_with("init-write:"))
        .expect("init-write");
    let tabs_idx = rec
        .iter()
        .position(|e| e.starts_with("active-tabs:"))
        .expect("active-tabs");
    assert!(init_idx < tabs_idx, "rec={rec:?}");
}

#[test]
fn unit_empty_active_tabs_write() {
    // C5: _activeTabs = [] — the EMPTY array (len 0).
    let s = Scen {
        label: 40,
        parent: None,
        icon: 50,
        group_container: 60,
        initialized: false,
        collapsed: false,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    assert!(
        log.borrow().contains(&"active-tabs:5:0".to_string()),
        "log={:?}",
        log.borrow()
    );
}

#[test]
fn unit_deep_clone_flag_verbatim() {
    // C6: cloneNode(true) — the DEEP flag true VERBATIM.
    let s = Scen {
        label: 40,
        parent: None,
        icon: 50,
        group_container: 60,
        initialized: false,
        collapsed: false,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&"clone-raw-icon:true".to_string()),
        "rec={rec:?}"
    );
    assert!(rec.contains(&"append:50:777".to_string()), "rec={rec:?}");
}

#[test]
fn unit_context_attribute_verbatim() {
    // C7: the context attribute — literals VERBATIM.
    let s = Scen {
        label: 40,
        parent: Some(41),
        icon: 50,
        group_container: 60,
        initialized: false,
        collapsed: false,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    assert!(
        log.borrow()
            .contains(&"set-attr:41:context:zenFolderActions".to_string()),
        "log={:?}",
        log.borrow()
    );
}

#[test]
fn unit_collapsed_hidden_write() {
    // C9+C10: collapsed → the hidden write («true» string — the
    // B153 coercion convention); !collapsed → NO hidden write.
    let s_collapsed = Scen {
        label: 40,
        parent: None,
        icon: 50,
        group_container: 60,
        initialized: false,
        collapsed: true,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s_collapsed, 5, &log);
    assert!(
        log.borrow()
            .contains(&"set-attr:60:hidden:true".to_string()),
        "log={:?}",
        log.borrow()
    );
    let s_open = Scen {
        label: 40,
        parent: None,
        icon: 50,
        group_container: 60,
        initialized: false,
        collapsed: false,
    };
    let log2 = Rc::new(RefCell::new(Vec::new()));
    run(&s_open, 5, &log2);
    assert!(
        !log2.borrow().iter().any(|e| e.contains("hidden")),
        "log={:?}",
        log2.borrow()
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (initialized × collapsed × parent) against the
    // independent reference.
    for initialized in [false, true] {
        for collapsed in [false, true] {
            for parent in [None, Some(41)] {
                let s = Scen {
                    label: 40,
                    parent,
                    icon: 50,
                    group_container: 60,
                    initialized,
                    collapsed,
                };
                let log = Rc::new(RefCell::new(Vec::new()));
                run(&s, 5, &log);
                assert_eq!(
                    *log.borrow(),
                    reference(&s, 5),
                    "init={initialized} collapsed={collapsed} parent={parent:?}"
                );
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical record each time.
    let s = Scen {
        label: 40,
        parent: Some(41),
        icon: 50,
        group_container: 60,
        initialized: false,
        collapsed: true,
    };
    let want = reference(&s, 5);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, 5, &log);
        assert_eq!(*log.borrow(), want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // P21-style: the handles are OPAQUE — u64::MAX label/parent/
    // icon/container travel verbatim (identities, never
    // arithmetic).
    let s = Scen {
        label: u64::MAX,
        parent: Some(u64::MAX - 1),
        icon: u64::MAX - 2,
        group_container: u64::MAX - 3,
        initialized: false,
        collapsed: true,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, u64::MAX - 9, &log);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&format!("pinned:{}:true", u64::MAX)),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&format!(
            "set-attr:{}:context:zenFolderActions",
            u64::MAX - 1
        )),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&format!("set-attr:{}:hidden:true", u64::MAX - 3)),
        "rec={rec:?}"
    );
}
