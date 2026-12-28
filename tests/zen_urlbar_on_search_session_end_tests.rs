// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onSearchSessionEnd(_queryContext,
// _controller, details)` — `src/zen/urlbar/ZenUBActionsProvider.sys.mjs:545-559`
// (Q3096 — size 14): the search-session-end handler — the `details?.result`
// guard (the original comment: "only record ... if a result was actually
// used"), the provider-identity check (`details?.provider === this.name` —
// the Q3082 constant getter, host-extracted input per the B340 getter
// convention), the `recordExecution(usedCommand, [...#seenCommands])` leg
// (the DIRECT call edge to Q3106 — the repo's ONLY recordExecution call
// site) and the UNCONDITIONAL `#seenCommands = new Set()` reset (OUTSIDE
// the guard). Pins from probe b268_probe.js S1-S9 (24/24 with the record
// pins — Node host-language reimplementation).
use rewritten_rust::zen::urlbar::urlbar_providers::{
    on_search_session_end, SearchSessionEndDetails,
};
use std::cell::RefCell;

/// The provider's own name — the Q3082 pure-constant literal
/// ("ZenUrlbarProviderGlobalActions"); the HOST extracts `this.name`
/// and passes it (the B340 getter convention).
const PROVIDER_NAME: &str = "ZenUrlbarProviderGlobalActions";

type Calls = Vec<(Option<String>, Vec<String>)>;

fn details(
    has_result: bool,
    provider: Option<&str>,
    command_id: Option<&str>,
) -> SearchSessionEndDetails {
    SearchSessionEndDetails {
        has_result,
        provider: provider.map(str::to_string),
        result_command_id: command_id.map(str::to_string),
    }
}

fn run(d: &SearchSessionEndDetails, seen: Vec<String>) -> (Calls, Vec<String>) {
    let calls = RefCell::new(Vec::<Calls>::new());
    let mut seen = seen;
    on_search_session_end(PROVIDER_NAME, d, &mut seen, |used, s| {
        calls
            .borrow_mut()
            .push(vec![(used.map(str::to_string), s.to_vec())])
    });
    (calls.into_inner().into_iter().flatten().collect(), seen)
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn behavioral_guard_falsy_no_record_reset_ran() {
    // S1/S6: `details?.result` falsy — the record leg is SKIPPED (the
    // original comment: recording an unused result would start
    // de-prioritising commands that were never used) — yet the reset runs.
    let (calls, seen) = run(
        &details(false, Some(PROVIDER_NAME), Some("cmd-a")),
        vec!["x".to_string(), "y".to_string()],
    );
    assert_eq!(calls.len(), 0);
    assert!(seen.is_empty());
}

#[test]
fn unit_provider_match_records_command_id() {
    // S2: guard truthy + provider === name — usedCommand = result.commandId
    // — record("cmd-a", seen) with the seen list BEFORE the reset.
    let (calls, seen) = run(
        &details(true, Some(PROVIDER_NAME), Some("cmd-a")),
        vec!["cmd-a".to_string(), "cmd-b".to_string()],
    );
    assert_eq!(
        calls,
        vec![(
            Some("cmd-a".to_string()),
            vec!["cmd-a".to_string(), "cmd-b".to_string()]
        )]
    );
    assert!(seen.is_empty());
}

#[test]
fn edge_provider_mismatch_records_null() {
    // S3: provider "other" !== name — usedCommand stays null — record is
    // STILL called (the guard passed) with None + the seen list.
    let (calls, seen) = run(
        &details(true, Some("other"), Some("cmd-a")),
        vec!["cmd-a".to_string()],
    );
    assert_eq!(calls, vec![(None, vec!["cmd-a".to_string()])]);
    assert!(seen.is_empty());
}

#[test]
fn edge_provider_missing_records_null() {
    // S4: `details?.provider` undefined — undefined === name is false —
    // usedCommand null — record(None, seen).
    let (calls, seen) = run(&details(true, None, Some("cmd-a")), vec![]);
    assert_eq!(calls, vec![(None, vec![])]);
    assert!(seen.is_empty());
}

#[test]
fn edge_command_id_missing_records_null() {
    // S5: provider match but `details.result?.commandId` undefined —
    // usedCommand undefined (null in the port) — record(None, seen) —
    // the learner then de-prioritises the seen commands.
    let (calls, seen) = run(
        &details(true, Some(PROVIDER_NAME), None),
        vec!["z".to_string()],
    );
    assert_eq!(calls, vec![(None, vec!["z".to_string()])]);
    assert!(seen.is_empty());
}

#[test]
fn behavioral_reset_unconditional_outside_guard() {
    // S6: the reset `#seenCommands = new Set()` lives OUTSIDE the guard —
    // a falsy-result session STILL clears the seen set.
    let (calls, seen) = run(
        &details(false, Some(PROVIDER_NAME), None),
        vec!["x".to_string()],
    );
    assert_eq!(calls.len(), 0);
    assert!(seen.is_empty());
}

#[test]
fn behavioral_seen_list_passes_verbatim() {
    // S7: `[...this.#seenCommands]` — the port takes the host-materialised
    // slice (the Set's insertion order + dedup are HOST-side); the seam
    // sees the list verbatim.
    let (calls, _) = run(
        &details(true, Some(PROVIDER_NAME), Some("a")),
        vec!["a".to_string(), "b".to_string()],
    );
    assert_eq!(
        calls,
        vec![(
            Some("a".to_string()),
            vec!["a".to_string(), "b".to_string()]
        )]
    );
}

#[test]
fn edge_empty_provider_strict_mismatch() {
    // S8: provider "" — strict `===` against the name literal — mismatch —
    // usedCommand null.
    let (calls, seen) = run(&details(true, Some(""), Some("q")), vec![]);
    assert_eq!(calls, vec![(None, vec![])]);
    assert!(seen.is_empty());
}

#[test]
fn edge_explicit_null_command_id() {
    // S9: commandId explicitly null — indistinguishable from undefined in
    // the port (both None — QUIRK: observationally identical at every use
    // site: the learner's falsy guard + the strict `!==`).
    let (calls, seen) = run(&details(true, Some(PROVIDER_NAME), None), vec![]);
    assert_eq!(calls, vec![(None, vec![])]);
    assert!(seen.is_empty());
}

#[test]
fn behavioral_record_before_reset_order() {
    // S10 (order pin): the record leg runs BEFORE the reset — the seam
    // receives the seen list as it was (the JS spread copies before the
    // field replacement).
    let mut seen = vec!["a".to_string(), "b".to_string()];
    let mut order = Vec::<String>::new();
    on_search_session_end(
        PROVIDER_NAME,
        &details(true, Some(PROVIDER_NAME), Some("a")),
        &mut seen,
        |used, s| {
            order.push(format!("record:{:?}:{:?}", used, s.len()));
        },
    );
    order.push(format!("reset:{}", seen.is_empty()));
    assert_eq!(order, vec!["record:Some(\"a\"):2", "reset:true"]);
}

#[test]
fn unit_carrier_fields_default_construction() {
    // S11: the carrier mirrors the JS access path — has_result (the
    // `details?.result` truthiness — the schema: an object, so presence),
    // provider (`details?.provider`), result_command_id
    // (`details.result?.commandId` — meaningful ONLY when has_result).
    let d = details(false, None, None);
    assert!(!d.has_result);
    assert!(d.provider.is_none());
    assert!(d.result_command_id.is_none());
    let d2 = details(true, Some("p"), Some("c"));
    assert!(d2.has_result);
    assert_eq!(d2.provider.as_deref(), Some("p"));
    assert_eq!(d2.result_command_id.as_deref(), Some("c"));
}
