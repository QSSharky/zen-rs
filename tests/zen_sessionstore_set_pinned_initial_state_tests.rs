// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `setPinnedInitialState(aTab, aEntry,
// aImage)` — `src/zen/sessionstore/ZenWindowSync.sys.mjs:1347`
// (Q2138 — size 9): the run-seam delegation (aWindow null →
// visit all) + the per-window getItemFromWindow leg + the
// conditional _zenPinnedInitialState write leg. Citation:
// ZenWindowSync.sys.mjs:1347 — the queue row Q2138 (own line,
// exact, no range). Pins from probe b237_probe.js P2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::sessionstore::{
    set_pinned_initial_state, PinnedEntry, PinnedInitialState,
};
use std::cell::RefCell;

struct StateEnv {
    tab_id: u64,
    entry: PinnedEntry,
    image: Option<u64>,
    windows: Vec<u64>,
    targets: Vec<(u64, Option<u64>)>,
}

fn state_leg(state: &PinnedInitialState) -> String {
    format!(
        "{}:{}:{}",
        state.entry.url,
        match &state.entry.title {
            Some(title) => title.clone(),
            None => "undef".to_string(),
        },
        match state.image {
            Some(image) => image.to_string(),
            None => "undef".to_string(),
        },
    )
}

fn run_spsi(order: &RefCell<Vec<String>>, env: &StateEnv) {
    set_pinned_initial_state(
        env.tab_id,
        &env.entry,
        env.image,
        |callback| {
            order.borrow_mut().push("run".to_string());
            // The host wiring mirrors the Q2104 filter: aWindow
            // null → EVERY window visits.
            for &window in &env.windows {
                callback(window);
            }
        },
        |window, tab_id| {
            order.borrow_mut().push(format!("item:{window}:{tab_id}"));
            env.targets
                .iter()
                .find(|(target, _)| *target == window)
                .map(|(_, found)| *found)
                .unwrap_or(None)
        },
        |target, state| {
            order
                .borrow_mut()
                .push(format!("set:{target}:{}", state_leg(state)));
        },
    );
}

fn reference_spsi(order: &RefCell<Vec<String>>, env: &StateEnv) {
    // Independent test reference for the original body
    // (ZenWindowSync.sys.mjs:1347-1355): the run leg + the
    // per-window item leg + the conditional set leg.
    order.borrow_mut().push("run".to_string());
    for &window in &env.windows {
        order
            .borrow_mut()
            .push(format!("item:{window}:{}", env.tab_id));
        let found = env
            .targets
            .iter()
            .find(|(target, _)| *target == window)
            .map(|(_, found)| *found)
            .unwrap_or(None);
        if let Some(target) = found {
            order.borrow_mut().push(format!(
                "set:{target}:{}",
                state_leg(&PinnedInitialState {
                    entry: PinnedEntry {
                        url: env.entry.url.clone(),
                        title: env.entry.title.clone(),
                    },
                    image: env.image,
                })
            ));
        }
    }
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (full / partial
    // / empty window matrices).
    let cases = [
        StateEnv {
            tab_id: 42,
            entry: PinnedEntry {
                url: "u".to_string(),
                title: Some("t".to_string()),
            },
            image: Some(3),
            windows: vec![5, 6],
            targets: vec![(5, Some(500)), (6, None)],
        },
        StateEnv {
            tab_id: 7,
            entry: PinnedEntry {
                url: "v".to_string(),
                title: None,
            },
            image: None,
            windows: vec![1],
            targets: vec![],
        },
        StateEnv {
            tab_id: 8,
            entry: PinnedEntry {
                url: String::new(),
                title: Some(String::new()),
            },
            image: Some(u64::MAX),
            windows: vec![],
            targets: vec![],
        },
    ];
    for env in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_spsi(&port, &env);
        reference_spsi(&reference, &env);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn run_leg_first() {
    // The run seam records FIRST (before any window leg — probe P2
    // run-first witness).
    let order = RefCell::new(Vec::new());
    run_spsi(
        &order,
        &StateEnv {
            tab_id: 42,
            entry: PinnedEntry {
                url: "u".to_string(),
                title: Some("t".to_string()),
            },
            image: Some(3),
            windows: vec![5, 6],
            targets: vec![(5, Some(500)), (6, Some(600))],
        },
    );
    assert_eq!(order.borrow()[0], "run");
}

#[test]
fn per_window_item_legs() {
    // The item leg fires PER WINDOW with (win, tab_id) — the id is
    // a plain read (probe P2 item5/item6 witnesses).
    let order = RefCell::new(Vec::new());
    run_spsi(
        &order,
        &StateEnv {
            tab_id: 42,
            entry: PinnedEntry {
                url: "u".to_string(),
                title: Some("t".to_string()),
            },
            image: Some(3),
            windows: vec![5, 6],
            targets: vec![(5, Some(500)), (6, Some(600))],
        },
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 5); // run + 2×(item+set)
    assert_eq!(legs[1], "item:5:42");
    assert_eq!(legs[3], "item:6:42");
}

#[test]
fn conditional_set_leg() {
    // The target None (JS null) → NO set leg for that window (the
    // TRUTHINESS guard; probe P2 item6-no-set witness).
    let env = StateEnv {
        tab_id: 42,
        entry: PinnedEntry {
            url: "u".to_string(),
            title: Some("t".to_string()),
        },
        image: Some(3),
        windows: vec![5, 6],
        targets: vec![(5, Some(500)), (6, None)],
    };
    let order = RefCell::new(Vec::new());
    run_spsi(&order, &env);
    assert_eq!(
        *order.borrow(),
        vec![
            "run".to_string(),
            "item:5:42".to_string(),
            "set:500:u:t:3".to_string(),
            "item:6:42".to_string(),
        ]
    );
}

#[test]
fn state_payload_pin() {
    // The set leg carries the initialState payload: entry url +
    // title + image handle (probe P2 set500 witness).
    let order = RefCell::new(Vec::new());
    run_spsi(
        &order,
        &StateEnv {
            tab_id: 42,
            entry: PinnedEntry {
                url: "u".to_string(),
                title: Some("t".to_string()),
            },
            image: Some(3),
            windows: vec![5],
            targets: vec![(5, Some(500))],
        },
    );
    assert_eq!(order.borrow()[2], "set:500:u:t:3");
}

#[test]
fn empty_windows_run_only() {
    // Zero windows → the run leg ONLY (1 leg; probe P2
    // empty-windows witness).
    let order = RefCell::new(Vec::new());
    run_spsi(
        &order,
        &StateEnv {
            tab_id: 42,
            entry: PinnedEntry {
                url: "u".to_string(),
                title: None,
            },
            image: None,
            windows: vec![],
            targets: vec![],
        },
    );
    assert_eq!(*order.borrow(), vec!["run".to_string()]);
}

#[test]
fn undefined_title_mirror() {
    // The entry title None (JS undefined zenStaticLabel) → the
    // payload shows «undef» (probe P2 model mirror).
    let order = RefCell::new(Vec::new());
    run_spsi(
        &order,
        &StateEnv {
            tab_id: 1,
            entry: PinnedEntry {
                url: "u".to_string(),
                title: None,
            },
            image: None,
            windows: vec![2],
            targets: vec![(2, Some(3))],
        },
    );
    assert_eq!(order.borrow()[2], "set:3:u:undef:undef");
}

#[test]
fn literal_leg_counts() {
    // The counts: run 1 + per window (item 1 + set 0/1).
    let full = RefCell::new(Vec::new());
    run_spsi(
        &full,
        &StateEnv {
            tab_id: 1,
            entry: PinnedEntry {
                url: "u".to_string(),
                title: None,
            },
            image: None,
            windows: vec![5, 6],
            targets: vec![(5, Some(5)), (6, Some(6))],
        },
    );
    assert_eq!(full.borrow().len(), 5); // run + 2×(item+set)
    let partial = RefCell::new(Vec::new());
    run_spsi(
        &partial,
        &StateEnv {
            tab_id: 1,
            entry: PinnedEntry {
                url: "u".to_string(),
                title: None,
            },
            image: None,
            windows: vec![5, 6],
            targets: vec![(5, Some(5)), (6, None)],
        },
    );
    assert_eq!(partial.borrow().len(), 4);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let env = StateEnv {
            tab_id: i,
            entry: PinnedEntry {
                url: format!("u{i}"),
                title: if i % 2 == 0 {
                    Some(format!("t{i}"))
                } else {
                    None
                },
            },
            image: if i % 3 == 0 { None } else { Some(i) },
            windows: vec![i, i + 1],
            targets: vec![
                (i, Some(1000)),
                (i + 1, if i % 2 == 0 { None } else { Some(2000) }),
            ],
        };
        let order = RefCell::new(Vec::new());
        run_spsi(&order, &env);
        let expected = if i % 2 == 0 { 4 } else { 5 };
        assert_eq!(order.borrow().len(), expected, "iteration {i}");
        assert_eq!(order.borrow()[0], "run", "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles flow verbatim through every leg.
    let order = RefCell::new(Vec::new());
    run_spsi(
        &order,
        &StateEnv {
            tab_id: u64::MAX,
            entry: PinnedEntry {
                url: "u".repeat(4096),
                title: Some("t".repeat(4096)),
            },
            image: Some(u64::MAX),
            windows: vec![u64::MAX],
            targets: vec![(u64::MAX, Some(u64::MAX))],
        },
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 3);
    assert_eq!(legs[1], format!("item:{}:{}", u64::MAX, u64::MAX));
    assert!(legs[2].starts_with(&format!("set:{}:", u64::MAX)));
}
