// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#updatePaddingTopOnTabs()` —
// `src/zen/spaces/ZenSpaceManager.mjs:2133` (Q2734 — the
// padding/delete pair half of B224; the sibling `removeWorkspace()`
// (Q2700, :1502) is covered by
// zen_spaces_manager_remove_workspace_tests.rs).
// Citation: ZenSpaceManager.mjs:2133 — the queue row Q2734 (own
// line, exact, no range). Pins from probe b224_probe.js P1 (Node
// host-language reimplementation; NOT original-code runs). The
// READ-ORDER and bounds-vs-delete ORDER witnesses live in the probe
// (JS proxy traps U8/U9 — the Rust holder is a plain Option and the
// borrow checker keeps the legs away from it during the call; the
// order is observable ONLY at the probe level); the Rust side
// witnesses the consequences. The style-leg closures ride
// `Rc<RefCell<..>>` — the port bound `+ 'static` (folders_ops
// precedent) forbids borrowing locals.
// Complexity 19 ≤ 20 — the floor-7 test set (the GOAL §3 rule);
// U1-U12 pins fold into 8 tests.
use rewritten_rust::zen::spaces::update_padding_top_on_tabs;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

type Holder = Option<bool>;
type FrameBox = Box<dyn FnOnce()>;
type Log = Rc<RefCell<Vec<String>>>;

// U1: элемент None (undefined) -> гейт НЕ прошёл: ВСЕ леги НОЛЬ,
// holder НЕ тронут (:2138-2145).
#[test]
fn u1_none_element_all_legs_zero() {
    let b = Cell::new(0u32);
    let s = Cell::new(0u32);
    let w = Rc::new(Cell::new(0u32));
    let wc = w.clone();
    let mut holder: Holder = Some(true);
    update_padding_top_on_tabs(
        None,
        false,
        false,
        &mut holder,
        7,
        |_| {
            b.set(b.get() + 1);
            10.0
        },
        |_| {
            s.set(s.get() + 1);
        },
        move |_, _, _| {
            wc.set(wc.get() + 1);
        },
    );
    assert_eq!(b.get(), 0);
    assert_eq!(s.get(), 0);
    assert_eq!(w.get(), 0);
    assert_eq!(holder, Some(true));
}

// U2: нормальный путь (inChanging=false): гейт ПРОШЁЛ — delete,
// bounds, rAF, отложенная запись «10px» (:2146-2153).
#[test]
fn u2_normal_path_delete_bounds_deferred_write() {
    let seq: Log = Rc::new(RefCell::new(Vec::new()));
    let frame = RefCell::new(None::<FrameBox>);
    let mut holder: Holder = Some(true);
    let s = seq.clone();
    update_padding_top_on_tabs(
        Some(3),
        false,
        false,
        &mut holder,
        7,
        |c| {
            seq.borrow_mut().push(format!("bounds:{c}"));
            10.0
        },
        |b| {
            seq.borrow_mut().push("sched".to_string());
            *frame.borrow_mut() = Some(b);
        },
        move |e, p, v| s.borrow_mut().push(format!("write:{e}:{p}:{v}")),
    );
    assert_eq!(holder, None, "delete removes the field");
    assert_eq!(
        seq.borrow().join(","),
        "bounds:7,sched",
        "write deferred until the frame fires"
    );
    let f = frame.borrow_mut().take();
    if let Some(f) = f {
        f();
    }
    assert_eq!(
        seq.borrow().join(","),
        "bounds:7,sched,write:3:paddingTop:10px",
        "rAF callback writes the paddingTop value"
    );
}

// U3+U4: порог Math.max(2, ...) VERBATIM — 0.5 -> «2px»; граница
// max(2, 2) -> «2px» (:2148) + f64 Display-форма (10.5 -> «10.5px»).
#[test]
fn u3_u4_max_threshold_verbatim() {
    let run = |height: f64| -> String {
        let out: Log = Rc::new(RefCell::new(Vec::new()));
        let o = out.clone();
        update_padding_top_on_tabs(
            Some(1),
            false,
            false,
            &mut None,
            7,
            |_| height,
            |b| b(),
            move |_, _, v| o.borrow_mut().push(v.to_string()),
        );
        let joined = out.borrow().join(",");
        joined
    };
    assert_eq!(run(0.5), "2px", "max(2, 0.5) -> 2px");
    assert_eq!(run(2.0), "2px", "max(2, 2) -> 2px");
    assert_eq!(run(10.5), "10.5px", "f64 Display form");
}

// U5: конъюнкт блокирует — inChanging=true + forAnimation=false +
// поле falsy: гейт НЕ прошёл, holder НЕ тронут (:2141-2144).
#[test]
fn u5_conjunction_blocks_gate() {
    let b = Cell::new(0u32);
    let mut holder: Holder = Some(false);
    update_padding_top_on_tabs(
        Some(1),
        true,
        false,
        &mut holder,
        7,
        |_| {
            b.set(b.get() + 1);
            10.0
        },
        |_| {},
        |_, _, _| {},
    );
    assert_eq!(b.get(), 0);
    assert_eq!(holder, Some(false), "holder NOT deleted on blocked gate");
}

// U6+U7: short-circuit — inChanging=true + forAnimation=TRUE ->
// гейт ПРОШЁЛ; поле Some(true) + inChanging=true -> гейт ПРОШЁЛ +
// delete (:2142/:2143).
#[test]
fn u6_u7_short_circuit_passes() {
    // Case A: forAnimation=true останавливает конъюнкт.
    let b_a = Cell::new(0u32);
    let mut holder_a: Holder = None;
    update_padding_top_on_tabs(
        Some(1),
        true,
        true,
        &mut holder_a,
        7,
        |_| {
            b_a.set(b_a.get() + 1);
            10.0
        },
        |_| {},
        |_, _, _| {},
    );
    assert_eq!(b_a.get(), 1, "forAnimation=true passes the gate");
    // Case B: поле Some(true) -> !true=false -> конъюнкт false.
    let mut holder_b: Holder = Some(true);
    update_padding_top_on_tabs(
        Some(1),
        true,
        false,
        &mut holder_b,
        7,
        |_| 10.0,
        |_| {},
        |_, _, _| {},
    );
    assert_eq!(holder_b, None, "field truthy passes AND delete fires");
}

// U8+U9 (последствия): delete СИНОХРОННО до rAF — после вызова
// holder уже None; запись происходит ПОСЛЕ инвокация кадра
// (отложенный порядок). Порядок bounds-vs-delete — проба U9
// (proxy-ловушки; в Rust borrow-чекер не пускает леги к holder'у).
#[test]
fn u8_u9_delete_synchronous_write_deferred() {
    let seq: Log = Rc::new(RefCell::new(Vec::new()));
    let frame = RefCell::new(None::<FrameBox>);
    let mut holder: Holder = Some(true);
    let s = seq.clone();
    update_padding_top_on_tabs(
        Some(5),
        false,
        false,
        &mut holder,
        7,
        |_| 4.0,
        |b| *frame.borrow_mut() = Some(b),
        move |_, _, v| s.borrow_mut().push(format!("w:{v}")),
    );
    assert_eq!(holder, None, "delete done synchronously");
    assert_eq!(seq.borrow().join(","), "", "no write at schedule time");
    let f = frame.borrow_mut().take();
    if let Some(f) = f {
        f();
    }
    assert_eq!(seq.borrow().join(","), "w:4px", "write only after invoke");
}

// U11: PURE — два идентичных прогона (join-discipline).
#[test]
fn u11_pure() {
    let p1: Log = Rc::new(RefCell::new(Vec::new()));
    let p2: Log = Rc::new(RefCell::new(Vec::new()));
    let run = |sink: Log| {
        let frame = RefCell::new(None::<FrameBox>);
        let s1 = sink.clone();
        let s2 = sink.clone();
        update_padding_top_on_tabs(
            Some(3),
            false,
            false,
            &mut None,
            7,
            move |c| {
                s1.borrow_mut().push(format!("b{c}"));
                6.0
            },
            |b| *frame.borrow_mut() = Some(b),
            move |e, p, v| s2.borrow_mut().push(format!("w{e}|{p}|{v}")),
        );
        let f = frame.borrow_mut().take();
        if let Some(f) = f {
            f();
        }
    };
    run(p1.clone());
    run(p2.clone());
    assert_eq!(p1.borrow().join(","), p2.borrow().join(","));
}

// U12: VERBATIM-строки «paddingTop»/«px» + порядок конъюнкта
// (:2152) — property имя ПЕРЕД значением в логе style-лега.
#[test]
fn u12_verbatim_property_and_suffix() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let s = log.clone();
    update_padding_top_on_tabs(
        Some(1),
        false,
        false,
        &mut None,
        7,
        |_| 6.0,
        |b| b(),
        move |e, p, v| s.borrow_mut().push(format!("{e}|{p}|{v}")),
    );
    assert_eq!(log.borrow().join(","), "1|paddingTop|6px");
}
