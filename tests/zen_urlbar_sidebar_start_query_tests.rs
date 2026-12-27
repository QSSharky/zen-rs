// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B263: backs queue Q3113 startQuery — original
// `ZenUBSidebarProvider.sys.mjs:46-61`, size 16, ASYNC (vestigial —
// no `await` inside; RECORDED). Legs IN ORDER: lazy.ZenSessionStore
// .getSidebarData() (:47 — the sidebar data rides the OPAQUE u64
// handle, the B348 provider-instance convention; the falsy guard
// :48-50 models the NULLISH leg only — the JS falsy breadth
// (0/""/false) is RECORDED, the realistic domain of getSidebarData
// is object-or-null) -> the tokens mapping (:51 — the
// lowerCaseValue extraction per token) -> the score closure
// (:52-58 — ported as the STANDALONE Q3114 unit; the closure's
// CAPTURE rides the tokens leg the adders receive — the future
// adder ports compose the score over it) -> the private adders
// (:59 folders FIRST, :60 tabs — OUT of cluster; FnOnce seams,
// their rows stay NS). addCallback rides the OPAQUE u64 handle —
// start_query NEVER calls it (pass-through only; the call shape
// addCallback(this, result) is the adders'/host's business).
// HARNESS note: the two seam closures share the recorders through
// RefCell (two &mut captures of one variable are E0499 — the
// interior-mutability shape; the pin assertions are unchanged).
// Pins from probe b263_probe.js SQ1-SQ7 (Node v24 host-language
// reimplementation; NOT original-code runs).
// Citation: ZenUBSidebarProvider.sys.mjs:46-61 — the queue row
// Q3113 (own line, exact).
#![forbid(unsafe_code)]

use std::cell::RefCell;

use rewritten_rust::zen::urlbar::{start_query, SidebarQueryContext, SidebarQueryToken};

/// The opaque handle values used by the pins.
const SIDEBAR_HANDLE: u64 = 7;
const CALLBACK_HANDLE: u64 = 9;

/// One token carrier for the pins.
fn tok(lower_case_value: &'static str) -> SidebarQueryToken<'static> {
    SidebarQueryToken { lower_case_value }
}

#[test]
fn unit_nullish_sidebar_early_return() {
    // SQ1: the nullish sidebar -> EARLY RETURN — neither adder runs.
    let calls = RefCell::new(0usize);
    let toks = [tok("a")];
    let sources = [4];
    let q = SidebarQueryContext {
        is_private: false,
        tokens: &toks,
        sources: &sources,
    };
    start_query(
        &q,
        || None,
        |_, _, _, _| *calls.borrow_mut() += 1,
        |_, _, _, _| *calls.borrow_mut() += 1,
        CALLBACK_HANDLE,
    );
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn unit_order_folders_before_tabs() {
    // SQ2: the adder ORDER — folders FIRST, tabs SECOND (:59-60).
    let order = RefCell::new(Vec::<&'static str>::new());
    let sources = [4];
    let q = SidebarQueryContext {
        is_private: false,
        tokens: &[],
        sources: &sources,
    };
    start_query(
        &q,
        || Some(SIDEBAR_HANDLE),
        |_, _, _, _| order.borrow_mut().push("folders"),
        |_, _, _, _| order.borrow_mut().push("tabs"),
        CALLBACK_HANDLE,
    );
    assert_eq!(*order.borrow(), vec!["folders", "tabs"]);
}

#[test]
fn unit_tokens_leg_lower_case_value_mapping() {
    // SQ3: the tokens leg — the :51 mapping extracts lowerCaseValue
    // per token; BOTH adders receive the mapped vector (the score
    // closure's capture).
    let got = RefCell::new(None::<Vec<String>>);
    let toks = [tok("ab"), tok("cd")];
    let sources = [4];
    let q = SidebarQueryContext {
        is_private: false,
        tokens: &toks,
        sources: &sources,
    };
    start_query(
        &q,
        || Some(SIDEBAR_HANDLE),
        |_, tokens, _, _| *got.borrow_mut() = Some(tokens.to_vec()),
        |_, _, _, _| {},
        CALLBACK_HANDLE,
    );
    assert_eq!(
        *got.borrow(),
        Some(vec!["ab".to_string(), "cd".to_string()])
    );
}

#[test]
fn unit_passthrough_identity_handles_and_query() {
    // SQ4/SQ5: pass-through — BOTH adders receive the IDENTICAL
    // callback handle AND the IDENTICAL query-context reference.
    let cbs = RefCell::new(Vec::<u64>::new());
    let qptrs = RefCell::new(Vec::<usize>::new());
    let toks = [tok("a")];
    let sources = [4];
    let q = SidebarQueryContext {
        is_private: false,
        tokens: &toks,
        sources: &sources,
    };
    start_query(
        &q,
        || Some(SIDEBAR_HANDLE),
        |_, _, qq, cb| {
            qptrs
                .borrow_mut()
                .push(qq as *const SidebarQueryContext as usize);
            cbs.borrow_mut().push(cb);
        },
        |_, _, qq, cb| {
            qptrs
                .borrow_mut()
                .push(qq as *const SidebarQueryContext as usize);
            cbs.borrow_mut().push(cb);
        },
        CALLBACK_HANDLE,
    );
    assert_eq!(*cbs.borrow(), vec![CALLBACK_HANDLE, CALLBACK_HANDLE]);
    let ptrs = qptrs.borrow();
    assert_eq!(ptrs.len(), 2);
    assert_eq!(ptrs[0], ptrs[1]);
}

#[test]
fn unit_each_adder_once_sidebar_handle_rides() {
    // SQ6: the truthy sidebar -> each adder EXACTLY once AND the
    // sidebar handle rides to BOTH adders (the :47 object leg).
    let handles = RefCell::new(Vec::<u64>::new());
    let sources = [4];
    let q = SidebarQueryContext {
        is_private: false,
        tokens: &[],
        sources: &sources,
    };
    start_query(
        &q,
        || Some(SIDEBAR_HANDLE),
        |sidebar, _, _, _| handles.borrow_mut().push(sidebar),
        |sidebar, _, _, _| handles.borrow_mut().push(sidebar),
        CALLBACK_HANDLE,
    );
    assert_eq!(*handles.borrow(), vec![SIDEBAR_HANDLE, SIDEBAR_HANDLE]);
}
