// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B263: backs queue Q3112 isActive — original
// `ZenUBSidebarProvider.sys.mjs:37-44`, size 8, ASYNC (vestigial —
// no `await` inside; RECORDED). The &&-chain legs IN ORDER:
// !queryContext.isPrivate (:39) -> !!queryContext.tokens.length
// (:40) -> queryContext.sources.includes(UrlbarShared.RESULT_SOURCE
// .TABS) (:41 — the engine oracle value 4, UrlbarShared.mjs:255) ->
// lazy.UrlbarPrefs.get("suggest.openpage") (:42 — the pref-name
// literal rides VERBATIM port-side; the seam carries the
// UrlbarPrefs.get call). The port returns bool — every JS &&-chain
// leg is bool-shaped (false/true) and the isActive contract is
// truthiness. SHORT-CIRCUIT PINNED: the pref seam runs ONLY when
// the first three legs hold (the &&-chain evaluation order).
// Pins from probe b263_probe.js IA1-IA7 (Node v24 host-language
// reimplementation; NOT original-code runs).
// Citation: ZenUBSidebarProvider.sys.mjs:37-44 — the queue row
// Q3112 (own line, exact).
#![forbid(unsafe_code)]

use rewritten_rust::zen::urlbar::{is_active, SidebarQueryContext, SidebarQueryToken};

#[test]
fn unit_private_gates_first() {
    // IA1/IA7: isPrivate gates FIRST — the remaining legs (tokens,
    // sources, pref) do not matter; the result is false.
    let toks = [SidebarQueryToken {
        lower_case_value: "a",
    }];
    let sources = [4];
    let q = SidebarQueryContext {
        is_private: true,
        tokens: &toks,
        sources: &sources,
    };
    assert!(!is_active(&q, |_| true));
}

#[test]
fn unit_empty_tokens_pref_not_called() {
    // IA2: empty tokens -> false AND the pref seam is NOT called
    // (the &&-chain short-circuit at leg 2).
    let mut calls = 0usize;
    let sources = [4];
    let q = SidebarQueryContext {
        is_private: false,
        tokens: &[],
        sources: &sources,
    };
    let r = is_active(&q, |_| {
        calls += 1;
        true
    });
    assert!(!r);
    assert_eq!(calls, 0);
}

#[test]
fn unit_no_tabs_source_pref_not_called() {
    // IA3: sources WITHOUT the TABS value (4) -> false AND the pref
    // seam is NOT called (short-circuit at leg 3).
    let mut calls = 0usize;
    let toks = [SidebarQueryToken {
        lower_case_value: "a",
    }];
    let sources = [1, 2, 3];
    let q = SidebarQueryContext {
        is_private: false,
        tokens: &toks,
        sources: &sources,
    };
    let r = is_active(&q, |_| {
        calls += 1;
        true
    });
    assert!(!r);
    assert_eq!(calls, 0);
}

#[test]
fn unit_happy_path_pref_once_verbatim_name() {
    // IA4/IA6: all legs hold (TABS at a NON-first position — the
    // includes() semantics) -> true AND the pref seam fires EXACTLY
    // once with the VERBATIM pref name.
    let mut seen_name: Option<String> = None;
    let mut calls = 0usize;
    let toks = [SidebarQueryToken {
        lower_case_value: "a",
    }];
    let sources = [1, 4];
    let q = SidebarQueryContext {
        is_private: false,
        tokens: &toks,
        sources: &sources,
    };
    let r = is_active(&q, |name| {
        seen_name = Some(name.to_string());
        calls += 1;
        true
    });
    assert!(r);
    assert_eq!(calls, 1);
    assert_eq!(seen_name.as_deref(), Some("suggest.openpage"));
}

#[test]
fn unit_pref_false_answer() {
    // IA5: the pref answer false -> false (leg 4 rides through).
    let toks = [
        SidebarQueryToken {
            lower_case_value: "a",
        },
        SidebarQueryToken {
            lower_case_value: "b",
        },
    ];
    let sources = [4, 10];
    let q = SidebarQueryContext {
        is_private: false,
        tokens: &toks,
        sources: &sources,
    };
    assert!(!is_active(&q, |_| false));
}
