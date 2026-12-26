// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `newTabButtonWantsClipboard(event)` —
// `src/zen/common/modules/ZenUIManager.mjs:603` (Q0810 — the
// «new-tab clipboard» pair half of B225; the sibling
// `clipboardForNewTab()` (Q0809, :587) is covered by
// zen_ui_manager_clipboard_for_new_tab_tests.rs).
// Citation: ZenUIManager.mjs:603 — the queue row Q0810 (own line,
// exact, no range). Pins from probe b225_probe.js N1-N13 (Node
// host-language reimplementation; NOT original-code runs). The
// NewTabEvent carrier is an opaque UNIT struct — the chain-walk
// leg cannot distinguish events by VALUE; the witnesses are the
// leg CALLS (input polarity, output usage, selectivity) — the
// host projects the members (documented in the port doc).
// Complexity 14 ≤ 20 — the floor-7 test set (the GOAL §3 rule);
// N1-N13 pins fold into 8 tests.
use rewritten_rust::zen::common::urlbar_delegates::{new_tab_button_wants_clipboard, NewTabEvent};
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

struct Cfg {
    log: Log,
    target_id: Option<String>,
    platform: String,
    meta_key: bool,
    ctrl_key: bool,
}

// Харнесс: лег-конструктор с общим логом.
fn make_legs(
    cfg: &Rc<Cfg>,
) -> (
    impl FnOnce(Option<&NewTabEvent>) -> Option<NewTabEvent>,
    impl FnOnce(&NewTabEvent) -> Option<String>,
    impl FnOnce() -> String,
    impl FnOnce(&NewTabEvent) -> bool,
    impl FnOnce(&NewTabEvent) -> bool,
) {
    let resolve = {
        let l = cfg.log.clone();
        move |inp: Option<&NewTabEvent>| {
            l.borrow_mut().push(format!("resolve:{}", inp.is_some()));
            inp.copied()
        }
    };
    let id = {
        let l = cfg.log.clone();
        let tid = cfg.target_id.clone();
        move |_ev: &NewTabEvent| {
            l.borrow_mut().push("id".to_string());
            tid.clone()
        }
    };
    let platform = {
        let l = cfg.log.clone();
        let p = cfg.platform.clone();
        move || {
            l.borrow_mut().push("platform".to_string());
            p.clone()
        }
    };
    let meta = {
        let l = cfg.log.clone();
        let m = cfg.meta_key;
        move |_ev: &NewTabEvent| {
            l.borrow_mut().push("meta".to_string());
            m
        }
    };
    let ctrl = {
        let l = cfg.log.clone();
        let c = cfg.ctrl_key;
        move |_ev: &NewTabEvent| {
            l.borrow_mut().push("ctrl".to_string());
            c
        }
    };
    (resolve, id, platform, meta, ctrl)
}

fn cfg(id: Option<&str>, platform: &str, meta: bool, ctrl: bool) -> Rc<Cfg> {
    Rc::new(Cfg {
        log: Rc::new(RefCell::new(Vec::new())),
        target_id: id.map(str::to_string),
        platform: platform.to_string(),
        meta_key: meta,
        ctrl_key: ctrl,
    })
}

// N1: event=None -> resolve(None) -> None -> id НЕ вызван -> false
// (falsy-цепочка: undefined входит как есть; optional-chaining
// завершение — host-зеркало).
#[test]
fn t1_undefined_event() {
    let c = cfg(Some("tabs-newtab-button"), "macosx", true, false);
    let (resolve, id, platform, meta, ctrl) = make_legs(&c);
    let result = new_tab_button_wants_clipboard(None, resolve, id, platform, meta, ctrl);
    assert!(!result, "undefined event -> false");
    assert_eq!(
        c.log.borrow().join(","),
        "resolve:false",
        "resolve called with None; id/platform/meta/ctrl NOT called"
    );
}

// N2+N8+N9: id совпал — тернарный ВЫБОР: macosx -> meta (ctrl НЕ
// вызван); linux -> ctrl (meta НЕ вызван).
#[test]
fn t2_t3_platform_selection() {
    let c_mac = cfg(Some("tabs-newtab-button"), "macosx", true, false);
    let (resolve, id, platform, meta, ctrl) = make_legs(&c_mac);
    let r_mac =
        new_tab_button_wants_clipboard(Some(NewTabEvent), resolve, id, platform, meta, ctrl);
    assert!(r_mac, "macosx + metaKey -> true");
    assert_eq!(
        c_mac.log.borrow().join(","),
        "resolve:true,id,platform,meta",
        "macosx picks meta; ctrl NOT called (selectivity)"
    );
    let c_lin = cfg(Some("tabs-newtab-button"), "linux", false, true);
    let (resolve, id, platform, meta, ctrl) = make_legs(&c_lin);
    let r_lin =
        new_tab_button_wants_clipboard(Some(NewTabEvent), resolve, id, platform, meta, ctrl);
    assert!(r_lin, "linux + ctrlKey -> true");
    assert_eq!(
        c_lin.log.borrow().join(","),
        "resolve:true,id,platform,ctrl",
        "linux picks ctrl; meta NOT called (selectivity)"
    );
}

// N10+N11: КВирк СЕЛЕКТИВНОСТИ — macosx + meta=false + ctrl=true
// -> FALSE (ctrl игнорируется); linux + meta=true + ctrl=false ->
// FALSE (meta игнорируется).
#[test]
fn t4_t5_selectivity_false_arms() {
    let c1 = cfg(Some("tabs-newtab-button"), "macosx", false, true);
    let (resolve, id, platform, meta, ctrl) = make_legs(&c1);
    let r1 = new_tab_button_wants_clipboard(Some(NewTabEvent), resolve, id, platform, meta, ctrl);
    assert!(!r1, "macosx + metaKey=false -> FALSE (ctrl ignored)");
    assert_eq!(c1.log.borrow().join(","), "resolve:true,id,platform,meta");
    let c2 = cfg(Some("tabs-newtab-button"), "linux", true, false);
    let (resolve, id, platform, meta, ctrl) = make_legs(&c2);
    let r2 = new_tab_button_wants_clipboard(Some(NewTabEvent), resolve, id, platform, meta, ctrl);
    assert!(!r2, "linux + ctrlKey=false -> FALSE (meta ignored)");
    assert_eq!(c2.log.borrow().join(","), "resolve:true,id,platform,ctrl");
}

// N5+N6: пропущенный хоп (target или id отсутствует) -> id-лег
// отдаёт None -> false; platform НЕ вызван (ранний выход).
#[test]
fn t6_t7_missing_hops_early_return() {
    let c1 = cfg(None, "macosx", true, false); // target/id пропущен
    let (resolve, id, platform, meta, ctrl) = make_legs(&c1);
    let r1 = new_tab_button_wants_clipboard(Some(NewTabEvent), resolve, id, platform, meta, ctrl);
    assert!(!r1, "missing hop -> false");
    assert_eq!(
        c1.log.borrow().join(","),
        "resolve:true,id",
        "platform/meta/ctrl NOT called (early return)"
    );
}

// N7: id не совпал -> false; platform НЕ вызван.
#[test]
fn t7_id_mismatch() {
    let c = cfg(Some("other-button"), "macosx", true, true);
    let (resolve, id, platform, meta, ctrl) = make_legs(&c);
    let result =
        new_tab_button_wants_clipboard(Some(NewTabEvent), resolve, id, platform, meta, ctrl);
    assert!(!result, "mismatched id -> false");
    assert_eq!(c.log.borrow().join(","), "resolve:true,id");
}

// N12: platform === 'macosx' СТРОГО — 'MacOS' (иной регистр) ->
// ветка ctrlKey.
#[test]
fn t8_platform_strict_case() {
    let c = cfg(Some("tabs-newtab-button"), "MacOS", false, true);
    let (resolve, id, platform, meta, ctrl) = make_legs(&c);
    let result =
        new_tab_button_wants_clipboard(Some(NewTabEvent), resolve, id, platform, meta, ctrl);
    assert!(result, "MacOS (case) takes the ctrlKey branch");
    assert_eq!(c.log.borrow().join(","), "resolve:true,id,platform,ctrl");
}

// N13: PURE — два идентичных прогона равны (join-дисциплина).
#[test]
fn t9_pure() {
    let run = || {
        let c = cfg(Some("tabs-newtab-button"), "macosx", true, false);
        let (resolve, id, platform, meta, ctrl) = make_legs(&c);
        let r =
            new_tab_button_wants_clipboard(Some(NewTabEvent), resolve, id, platform, meta, ctrl);
        let joined = c.log.borrow().join(",");
        (r, joined)
    };
    let (r1, l1) = run();
    let (r2, l2) = run();
    assert_eq!(r1, r2);
    assert_eq!(l1, l2);
    assert!(r1);
    assert_eq!(l1, "resolve:true,id,platform,meta");
}
