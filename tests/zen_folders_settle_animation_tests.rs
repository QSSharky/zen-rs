// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#settleAnimation(item, prop)` —
// `src/zen/folders/ZenFolders.mjs:1655` (Q1177 — size 13): the
// animation-settling helper (map lookup + the optional-chained
// playState guard + the computed/cancel/set order). Pins from
// probe b153_probe.js P1–P5, P27–P28 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenFolders.mjs:1655 — the queue row Q1177 (exact line, no
// ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::settle_animation;

/// The scenario — the map hit + the play state + the computed
/// value.
#[derive(Debug)]
struct Scen {
    animation: Option<u64>,
    play_state: String,
    computed: String,
}

fn run(s: &Scen, item: u64, prop: &str, log: &Rc<RefCell<Vec<String>>>) -> Option<String> {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let l5 = Rc::clone(log);
    settle_animation(
        item,
        prop,
        move |i| {
            l1.borrow_mut().push(format!("lookup:{i}"));
            s.animation
        },
        move |a| {
            l2.borrow_mut().push(format!("state:{}", s.play_state));
            let _ = a;
            s.play_state.clone()
        },
        move |i, p| {
            l3.borrow_mut().push(format!("computed:{}", s.computed));
            let _ = (i, p);
            s.computed.clone()
        },
        move |a| {
            l4.borrow_mut().push(format!("cancel:{a}"));
        },
        move |i, p, v| {
            l5.borrow_mut().push(format!("set:{p}:{v}"));
            let _ = i;
        },
    )
}

/// Independent reference — a different shape (explicit boolean
/// guard algebra).
fn reference(s: &Scen, item: u64) -> (Option<String>, Vec<String>) {
    let mut log = vec![format!("lookup:{item}")];
    let active = match s.animation {
        Some(_) => {
            log.push(format!("state:{}", s.play_state));
            s.play_state == "running" || s.play_state == "paused"
        }
        None => false,
    };
    if !active {
        return (None, log);
    }
    log.push(format!("computed:{}", s.computed));
    log.push(format!("cancel:{}", s.animation.expect("animation")));
    log.push(format!("set:opacity:{}", s.computed));
    (Some(s.computed.clone()), log)
}

#[test]
fn unit_map_miss_zero_effects() {
    // P1: the map MISS → the playState is NEVER read → None +
    // the lookup-only record (ZERO further effects).
    let s = Scen {
        animation: None,
        play_state: "running".to_string(),
        computed: "9".to_string(),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 5, "opacity", &log);
    assert_eq!(got, None);
    assert_eq!(*log.borrow(), vec!["lookup:5".to_string()]);
}

#[test]
fn unit_idle_state_rejected() {
    // P2: the state «idle» → the guard rejects → None (only the
    // two VERBATIM states pass).
    let s = Scen {
        animation: Some(77),
        play_state: "idle".to_string(),
        computed: "9".to_string(),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 5, "opacity", &log);
    assert_eq!(got, None);
    assert_eq!(
        *log.borrow(),
        vec!["lookup:5".to_string(), "state:idle".to_string()]
    );
}

#[test]
fn unit_running_full_sequence_order() {
    // P3: «running» → the FULL sequence in ORDER: lookup →
    // state → computed → cancel → set → the value returns.
    let s = Scen {
        animation: Some(77),
        play_state: "running".to_string(),
        computed: "0.42".to_string(),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 5, "opacity", &log);
    assert_eq!(got, Some("0.42".to_string()));
    assert_eq!(
        *log.borrow(),
        vec![
            "lookup:5".to_string(),
            "state:running".to_string(),
            "computed:0.42".to_string(),
            "cancel:77".to_string(),
            "set:opacity:0.42".to_string(),
        ]
    );
}

#[test]
fn unit_paused_also_allowed() {
    // P4: «paused» passes the guard TOO (the two-state union).
    let s = Scen {
        animation: Some(77),
        play_state: "paused".to_string(),
        computed: "13px".to_string(),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 5, "height", &log);
    assert_eq!(got, Some("13px".to_string()));
    assert!(log.borrow().contains(&"cancel:77".to_string()));
}

#[test]
fn unit_literals_verbatim() {
    // P5: the prop + the computed value travel VERBATIM through
    // the seams («min-height», «99px»).
    let s = Scen {
        animation: Some(1),
        play_state: "running".to_string(),
        computed: "99px".to_string(),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, "min-height", &log);
    assert!(log.borrow().contains(&"set:min-height:99px".to_string()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (presence × state) against the independent
    // reference.
    for animation in [None, Some(77)] {
        for state in ["running", "paused", "idle", "finished", ""] {
            let s = Scen {
                animation,
                play_state: state.to_string(),
                computed: "1".to_string(),
            };
            let log = Rc::new(RefCell::new(Vec::new()));
            let got = run(&s, 5, "opacity", &log);
            let (want, want_log) = reference(&s, 5);
            assert_eq!(got, want, "state={state}");
            assert_eq!(*log.borrow(), want_log, "state={state}");
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical result + record each time.
    let s = Scen {
        animation: Some(77),
        play_state: "running".to_string(),
        computed: "0.5".to_string(),
    };
    let (want, want_log) = reference(&s, 5);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        let got = run(&s, 5, "opacity", &log);
        assert_eq!(got, want, "i={i}");
        assert_eq!(*log.borrow(), want_log, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // P28: the handles are OPAQUE — u64::MAX item + animation
    // travel verbatim (identities, never arithmetic).
    let s = Scen {
        animation: Some(u64::MAX),
        play_state: "running".to_string(),
        computed: "1".to_string(),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, u64::MAX, "opacity", &log);
    assert_eq!(got, Some("1".to_string()));
    let rec = log.borrow().clone();
    assert!(rec.contains(&format!("lookup:{}", u64::MAX)));
    assert!(rec.contains(&format!("cancel:{}", u64::MAX)));
}
