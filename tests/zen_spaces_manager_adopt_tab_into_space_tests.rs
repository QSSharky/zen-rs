// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `adoptTabIntoSpace(aTab, aSpaceId
// = null)` — `src/zen/spaces/ZenSpaceManager.mjs:1822` (Q2717 —
// the move-pair half of B222; the sibling `changeTabWorkspace`
// (Q2774, :3364) is covered by
// zen_spaces_manager_change_tab_workspace_tests.rs). Citation:
// ZenSpaceManager.mjs:1822 — the queue row Q2717 (own line,
// exact, no range). Pins from probe b222_probe.js P1 (Node
// host-language reimplementation; NOT original-code runs).
// Complexity 18 ≤ 20 — the floor-7 test set (the GOAL §3 rule);
// AD1-AD10 pins fold into 9 tests.
use rewritten_rust::zen::spaces::{adopt_tab_into_space, Workspace};
use std::cell::{Cell, RefCell};

// AD1: workspaceEnabled FALSE -> early return; the attribute is
// NOT read (short-circuit, :1823) — no push/set/move.
#[test]
fn ad1_disabled_short_circuits() {
    let has = Cell::new(0u32);
    let mut push = 0u32;
    let mut set = 0u32;
    let mut mv = 0u32;
    adopt_tab_into_space(
        1,
        None,
        false,
        2,
        "ws1",
        |_, _| {
            has.set(has.get() + 1);
            false
        },
        |_, _| push += 1,
        |_, _| String::new(),
        |_| Option::<Workspace>::None,
        |_, _, _| set += 1,
        |_, _| mv += 1,
    );
    assert_eq!(has.get(), 0);
    assert_eq!(push, 0);
    assert_eq!(set, 0);
    assert_eq!(mv, 0);
}

// AD2: essential TRUE -> return (no push/set/move, :1823-1824);
// the attribute name is VERBATIM.
#[test]
fn ad2_essential_blocks() {
    let name = RefCell::new(String::new());
    let mut push = 0u32;
    let mut set = 0u32;
    let mut mv = 0u32;
    adopt_tab_into_space(
        1,
        Some("ws2".to_string()),
        true,
        2,
        "ws1",
        |_, a| {
            name.replace(a.to_string());
            true
        },
        |_, _| push += 1,
        |_, _| String::new(),
        |_| Option::<Workspace>::None,
        |_, _, _| set += 1,
        |_, _| mv += 1,
    );
    assert_eq!(*name.borrow(), "zen-essential");
    assert_eq!(push, 0);
    assert_eq!(set, 0);
    assert_eq!(mv, 0);
}

// AD3: cache_len 0 -> push([tab, aSpaceId]) + return (:1826-1830);
// the attribute is NOT read (the gate precedes :1832).
#[test]
fn ad3_cache_zero_pushes_pair() {
    let reads = Cell::new(0u32);
    let mut pushed: Vec<(u64, Option<String>)> = Vec::new();
    adopt_tab_into_space(
        7,
        Some("ws3".to_string()),
        true,
        0,
        "ws1",
        |_, _| false,
        |t, s| pushed.push((t, s)),
        |_, _| {
            reads.set(reads.get() + 1);
            String::new()
        },
        |_| Option::<Workspace>::None,
        |_, _, _| {},
        |_, _| {},
    );
    assert_eq!(pushed, vec![(7, Some("ws3".to_string()))]);
    assert_eq!(reads.get(), 0);
}

// AD4: activeWorkspace "" -> push + return (the falsy gate,
// :1826); the pair carries the ORIGINAL space_id (None here).
#[test]
fn ad4_empty_active_pushes_pair() {
    let mut pushed: Vec<(u64, Option<String>)> = Vec::new();
    adopt_tab_into_space(
        7,
        None,
        true,
        2,
        "",
        |_, _| false,
        |t, s| pushed.push((t, s)),
        |_, _| String::new(),
        |_| Option::<Workspace>::None,
        |_, _, _| {},
        |_, _| {},
    );
    assert_eq!(pushed, vec![(7, None)]);
}

// AD5: ?? NULLISH-only — space_id None triggers the fallback
// attribute read (2 reads total: asked + same-guard); Some("")
// does NOT (1 read: same-guard only) — the read-count
// discriminator (:1832/:1834).
#[test]
fn ad5_nullish_only_fallback() {
    // Run A: None -> fallback read at :1832 + same-guard read at
    // :1834 (the attribute returns "wsA" both times; the lookup
    // is truthy -> space = "wsA" -> the same-guard equality
    // returns early).
    let reads_a = Cell::new(0u32);
    let mut set_a = 0u32;
    adopt_tab_into_space(
        1,
        None,
        true,
        2,
        "ws1",
        |_, _| false,
        |_, _| {},
        |_, _| {
            reads_a.set(reads_a.get() + 1);
            "wsA".to_string()
        },
        |_| {
            Some(Workspace {
                uuid: "wsA".to_string(),
                container_tab_id: 0,
            })
        },
        |_, _, _| set_a += 1,
        |_, _| {},
    );
    assert_eq!(reads_a.get(), 2);
    assert_eq!(set_a, 0);
    // Run B: Some("") -> NO fallback (?? is not ||); asked = "";
    // the lookup is falsy -> space = active "wsZ"; the same-guard
    // read returns "" -> the inequality proceeds to the write.
    let reads_b = Cell::new(0u32);
    let mut moved_b = String::new();
    adopt_tab_into_space(
        1,
        Some(String::new()),
        true,
        2,
        "wsZ",
        |_, _| false,
        |_, _| {},
        |_, _| {
            reads_b.set(reads_b.get() + 1);
            String::new()
        },
        |_| Option::<Workspace>::None,
        |_, _, _| {},
        |_, s| moved_b = s.to_string(),
    );
    assert_eq!(reads_b.get(), 1);
    assert_eq!(moved_b, "wsZ");
}

// AD6: ternary lookup (:1833) — getWorkspaceFromId truthy keeps
// asked; falsy falls back to activeWorkspace.
#[test]
fn ad6_lookup_ternary() {
    // Truthy: space = asked.
    let mut moved_a = String::new();
    adopt_tab_into_space(
        1,
        Some("wsX".to_string()),
        true,
        2,
        "ws1",
        |_, _| false,
        |_, _| {},
        |_, _| "old".to_string(),
        |_| {
            Some(Workspace {
                uuid: "wsX".to_string(),
                container_tab_id: 0,
            })
        },
        |_, _, _| {},
        |_, s| moved_a = s.to_string(),
    );
    assert_eq!(moved_a, "wsX");
    // Falsy: space = active.
    let mut moved_b = String::new();
    adopt_tab_into_space(
        1,
        Some("wsY".to_string()),
        true,
        2,
        "wsZ",
        |_, _| false,
        |_, _| {},
        |_, _| "old".to_string(),
        |_| Option::<Workspace>::None,
        |_, _, _| {},
        |_, s| moved_b = s.to_string(),
    );
    assert_eq!(moved_b, "wsZ");
}

// AD7: same-guard (:1834) — space === the (second) attribute read
// -> return; no set/move.
#[test]
fn ad7_same_guard_returns() {
    let mut set = 0u32;
    let mut mv = 0u32;
    adopt_tab_into_space(
        1,
        Some("ws1".to_string()),
        true,
        2,
        "ws1",
        |_, _| false,
        |_, _| {},
        |_, _| "ws1".to_string(),
        |_| {
            Some(Workspace {
                uuid: "ws1".to_string(),
                container_tab_id: 0,
            })
        },
        |_, _, _| set += 1,
        |_, _| mv += 1,
    );
    assert_eq!(set, 0);
    assert_eq!(mv, 0);
}

// AD8: happy path — setAttribute VERBATIM + moveTabToWorkspace
// (:1837-1838).
#[test]
fn ad8_happy_path_verbatim() {
    let set_name = RefCell::new(String::new());
    let set_value = RefCell::new(String::new());
    let mut moved = String::new();
    adopt_tab_into_space(
        7,
        Some("wsNew".to_string()),
        true,
        2,
        "ws1",
        |_, _| false,
        |_, _| {},
        |_, _| "old".to_string(),
        |_| {
            Some(Workspace {
                uuid: "wsNew".to_string(),
                container_tab_id: 0,
            })
        },
        |_, n, v| {
            set_name.replace(n.to_string());
            set_value.replace(v.to_string());
        },
        |_, s| moved = s.to_string(),
    );
    assert_eq!(*set_name.borrow(), "zen-workspace-id");
    assert_eq!(*set_value.borrow(), "wsNew");
    assert_eq!(moved, "wsNew");
}

// AD9+AD10: the attribute is read TWICE on the None path (asked +
// same-guard) and the port is PURE — two identical runs produce
// identical event logs (join-discipline, b208/b209).
#[test]
fn ad9_pure_and_read_count() {
    let p1 = RefCell::new(Vec::<String>::new());
    let p2 = RefCell::new(Vec::<String>::new());
    let run = |sink: &RefCell<Vec<String>>, reads: &Cell<u32>| {
        reads.set(0);
        adopt_tab_into_space(
            1,
            None,
            true,
            2,
            "ws1",
            |_, _| false,
            |_, _| {},
            |_, _| {
                reads.set(reads.get() + 1);
                "old".to_string()
            },
            |_| Option::<Workspace>::None,
            |_, n, v| sink.borrow_mut().push(format!("s{n}:{v}")),
            |_, s| sink.borrow_mut().push(format!("m{s}")),
        );
    };
    let r1 = Cell::new(0u32);
    let r2 = Cell::new(0u32);
    run(&p1, &r1);
    run(&p2, &r2);
    assert_eq!(r1.get(), 2); // None -> asked read + same-guard read
    assert_eq!(p1.borrow().join(","), p2.borrow().join(","));
    // The log is non-empty (the write pair ran: lookup falsy ->
    // space = active "ws1"; same-guard "old" != "ws1" -> write):
    assert_eq!(p1.borrow().join(","), "szen-workspace-id:ws1,mws1");
}
