// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The UI-COMPONENT family wirings —
//! src/zen/common/sys/ui/ZenUIComponent.sys.mjs (85 lines): the
//! ZenUIComponent base class (the listener-registration home).
//! Slice 1 (INTEGRATION-178): TWO pub ports — the single-seam
//! pair (listenBrowserTabsProgress Q943 / listenBrowserProgress
//! Q944; JS :71-73/:75-77 — size 3 each). The FOUR NS rows stay
//! layer 5, UNTOUCHED: window Q0940 / document Q0941 /
//! addEventListener Q0942 / handleEvent Q945. The early-batch
//! Q0939 `create` row is the RECORDED name-collision
//! misattribution — the sync/model.rs:117
//! ContextualIdentityService domain (the sync family territory;
//! the slice does NOT touch it). The ports live in
//! src/toolkit/components/ui_component.rs (:46/:67 — 74 lines;
//! the scaffolding trait KEPT UNTOUCHED, the chrome.rs B178
//! precedent). The wire prefix ui_component_* is FREE (verified
//! against the registry — no collision).
//!
//! The leg conventions: BOTH ports are VOID — the JS methods
//! answer undefined, so the result compares against Value::Null
//! and the observable is the seam legs. The chain
//! `this.#window.gBrowser.addXListener(this)` is host plumbing
//! with no observable data — modelled as the ONE seam call (the
//! startup.rs:205 XPCOM-chain / base_window B185 precedent —
//! recorded, not modelled); each seam invocation records the leg
//! "seam:<window>|<component>" (ONE per port call — probes
//! L1/L5; the hop count tracks the invocations — the purity
//! leg); window + component forward VERBATIM — the port never
//! inspects them (W/C are `?Sized`, no member surface exists on
//! the port side — probe L4; the pair homogeneity L6: the
//! registration method name is the ONLY difference, host-side in
//! the seam choice).
//!
//! The RESULT conventions: BOTH ports = Value::Null (void — the
//! observable is the seam legs + the null result).
//!
//! The HOST-SIDE stands: the window (`#window` — the
//! constructor-injected field, host-side state) and the
//! component (`this` — the listener registration argument, the
//! nsIDOMEventListener pattern — cf. handleEvent /
//! addEventListener passing `this`) are OPAQUE data on the host
//! side (the wire carries them as strings); the gBrowser chain
//! (addTabsProgressListener / addProgressListener) is host
//! plumbing — NOT modelled; the external call sites
//! (ZenSpaceRoutingNavigation / ZenProgressBar — method
//! dispatch, multiplicity 1 by the B185 convention) are
//! recorded in the port docs.

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};

use crate::toolkit::components::ui_component::{
    listen_browser_progress, listen_browser_tabs_progress,
};
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

/// The Q943 listen_browser_tabs_progress wiring: the tabs-progress
/// listener registration (JS :71-73). The gBrowser chain is host
/// plumbing — the ONE seam call modelled (the base_window B185
/// precedent — recorded, not modelled); window + component ride
/// into the seam VERBATIM (the port never inspects them — ?Sized,
/// no member surface); each invocation runs the seam exactly once
/// (probe L1) and records the leg "seam:<window>|<component>";
/// the void result compares against Value::Null.
pub(in crate::host::equivalence) fn wire_ui_component_listen_browser_tabs_progress(
    spec: &TraceSpec,
) -> Verdict {
    let window = spec.call["window"]
        .as_str()
        .expect("the ui_component traces carry the window operand");
    let component = spec.call["component"]
        .as_str()
        .expect("the ui_component traces carry the component operand");
    let invocations: u64 = serde_json::from_value(spec.call["invocations"].clone())
        .expect("the ui_component traces carry the invocations count");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    for _ in 0..invocations {
        // JS: this.#window.gBrowser.addTabsProgressListener(this);
        // — the ONE seam call modelled; the closure is FnOnce, so
        // a FRESH one rides each invocation.
        let l = legs.clone();
        listen_browser_tabs_progress(window, component, move |w: &str, c: &str| {
            // the seam runs exactly once per invocation (probe L1);
            // window + component ride VERBATIM into the leg.
            l.borrow_mut().push(format!("seam:{}|{}", w, c));
        });
    }
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q944 listen_browser_progress wiring: the HOMOGENEOUS pair
/// member — identical shape to the tabs wiring (JS :75-77); the
/// ONLY difference the registration method name
/// (addProgressListener vs addTabsProgressListener — host-side in
/// the seam choice; the pair homogeneity probe L6). The legs and
/// the forwarding rules match the tabs port one-for-one (probes
/// L5/L6); the void result compares against Value::Null.
pub(in crate::host::equivalence) fn wire_ui_component_listen_browser_progress(
    spec: &TraceSpec,
) -> Verdict {
    let window = spec.call["window"]
        .as_str()
        .expect("the ui_component traces carry the window operand");
    let component = spec.call["component"]
        .as_str()
        .expect("the ui_component traces carry the component operand");
    let invocations: u64 = serde_json::from_value(spec.call["invocations"].clone())
        .expect("the ui_component traces carry the invocations count");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    for _ in 0..invocations {
        // JS: this.#window.gBrowser.addProgressListener(this); —
        // the ONE seam call modelled; a FRESH FnOnce closure per
        // invocation.
        let l = legs.clone();
        listen_browser_progress(window, component, move |w: &str, c: &str| {
            // the seam runs exactly once per invocation (probe L5);
            // window + component ride VERBATIM into the leg.
            l.borrow_mut().push(format!("seam:{}|{}", w, c));
        });
    }
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
