// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::sessionstore::should_restore_only_pinned;
use std::cell::RefCell;
use std::rc::Rc;

/// Shared scenario driver: runs the port with recording seams and
/// returns (decision, event sequence, written (key, value) pair). The
/// sequence records the log-vs-write ORDER (the original logs BEFORE
/// writing).
fn scenario(
    build_id: &str,
    last_build_id: &str,
    startup_page: i64,
    ppb: bool,
) -> (bool, Vec<String>, Option<(String, String)>) {
    let seq = Rc::new(RefCell::new(Vec::new()));
    let written = Rc::new(RefCell::new(None));
    let seq_sink = Rc::clone(&seq);
    let written_sink = Rc::clone(&written);
    let seq_sink_2 = Rc::clone(&seq);
    let decision = should_restore_only_pinned(
        build_id,
        last_build_id,
        startup_page,
        ppb,
        move |msg, _| seq_sink.borrow_mut().push(format!("log:{msg}")),
        move |key, value| {
            *written_sink.borrow_mut() = Some((key.to_string(), value.to_string()));
            seq_sink_2.borrow_mut().push("write".to_string());
        },
    );
    let seq_out = seq.borrow().clone();
    let written_out = written.borrow().clone();
    (decision, seq_out, written_out)
}

#[test]
fn changed_build_id_returns_false() {
    // Observed contract (`ZenSessionManager.sys.mjs:318`): the
    // build-id compare (:322, STRICT !==) dominates — a changed id
    // answers false via the early return (:333) regardless of every
    // other input (probe `srop:changed-result`).
    let (decision, _, _) = scenario("B-new", "B-old", 1, false);
    assert!(!decision);
}

#[test]
fn changed_branch_logs_before_writing() {
    // The branch order (:325-333): log FIRST, then setStringPref —
    // the sequence witness pins it (probe `srop:changed-seq`).
    let (_, seq, _) = scenario("B-new", "B-old", 1, false);
    assert_eq!(seq.len(), 2);
    assert!(seq[0].starts_with("log:"));
    assert_eq!(seq[1], "write");
}

#[test]
fn changed_branch_message_is_verbatim() {
    // The log message (:326-329) is one VERBATIM string — the
    // seam carries it exactly (probe `srop:changed-msg`).
    let (_, seq, _) = scenario("B-new", "B-old", 1, false);
    assert_eq!(
        seq[0],
        "log:Build ID has changed since last session, not restoring only pinned tabs"
    );
}

#[test]
fn changed_branch_payload_carries_both_ids() {
    // The payload object (:328) carries the `buildId` and
    // `lastBuildId` keys with the port inputs as values — the seam
    // receives them as verbatim key-value pairs (probe
    // `srop:changed-kv`; the gShouldLog gate and the platform object
    // serialization are host-side at wiring).
    let pairs = Rc::new(RefCell::new(Vec::<(String, String)>::new()));
    let sink = Rc::clone(&pairs);
    should_restore_only_pinned(
        "B-new",
        "B-old",
        1,
        false,
        move |_, kv| {
            *sink.borrow_mut() = kv
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();
        },
        |_, _| {},
    );
    assert_eq!(
        *pairs.borrow(),
        vec![
            ("buildId".to_string(), "B-new".to_string()),
            ("lastBuildId".to_string(), "B-old".to_string())
        ]
    );
}

#[test]
fn changed_branch_writes_the_new_build_id() {
    // `setStringPref(LAST_BUILD_ID_PREF, buildId)` (:332) — the
    // NEW id is written under the VERBATIM pref key (:51), never the
    // old one (probe `srop:changed-write`).
    let (_, _, written) = scenario("B-new", "B-old", 1, false);
    let (key, value) = written.expect("the write fires on the changed branch");
    assert_eq!(key, "zen.session-store.last-build-id");
    assert_eq!(value, "B-new");
}

#[test]
fn changed_branch_ignores_startup_and_private_browsing() {
    // The early return (:333) fires BEFORE the startup-pref and
    // private-browsing reads (:336-339) — startup=3 + ppb=true
    // cannot change the outcome (probe
    // `srop:changed-startup-irrelevant`).
    let (decision, seq, written) = scenario("B-new", "B-old", 3, true);
    assert!(!decision);
    assert_eq!(seq.len(), 2);
    assert_eq!(written.map(|(_, v)| v).as_deref(), Some("B-new"));
}

#[test]
fn unchanged_startup_other_answers_true() {
    // Equal ids fall through: `startupPage !== 3` with startup=1 is
    // true, so the getter answers true — and NO side effect fires
    // (probe `srop:equal-startup-other` / `srop:equal-no-side-effects`).
    let (decision, seq, written) = scenario("X", "X", 1, false);
    assert!(decision);
    assert!(seq.is_empty());
    assert!(written.is_none());
}

#[test]
fn unchanged_resume_without_private_browsing_answers_false() {
    // startup=3 (the resume value, :54) and ppb=false: `false ||
    // false` answers false (probe `srop:equal-resume-nopPB`).
    let (decision, seq, _) = scenario("X", "X", 3, false);
    assert!(!decision);
    assert!(seq.is_empty());
}

#[test]
fn unchanged_resume_with_private_browsing_answers_true() {
    // startup=3 but ppb=true: `false || true` answers true — the
    // private-browsing leg rescues the permanent-pPB case (probe
    // `srop:equal-resume-ppb`).
    let (decision, _, _) = scenario("X", "X", 3, true);
    assert!(decision);
}

#[test]
fn unchanged_first_operand_true_makes_ppb_irrelevant() {
    // startup=7 !== 3 is true — the `||` short-circuit hides the
    // ppb read (both operands are pure host-extracted bools, so the
    // short-circuit is unobservable; probe `srop:equal-other-ppb`).
    let (decision, _, _) = scenario("X", "X", 7, true);
    assert!(decision);
}

#[test]
fn adversarial_empty_and_near_miss_build_ids() {
    // Boundaries (distinct witnesses): "" === "" is EQUAL (falls
    // through to the startup leg); "" vs "B" is CHANGED (writes the
    // empty id); a one-character difference changes; unicode ids
    // compare verbatim (probe `srop:empty-equal` /
    // `srop:empty-changed` family + adversarial near-misses).
    let (eq, seq, _) = scenario("", "", 1, false);
    assert!(eq); // equal branch → startup 1 !== 3 → true
    assert!(seq.is_empty());
    let (changed, _, written) = scenario("", "B", 1, false);
    assert!(!changed);
    assert_eq!(written.map(|(_, v)| v).as_deref(), Some(""));
    let (near, _, _) = scenario("B1", "B2", 1, false);
    assert!(!near); // one-char difference is a change
    let (uni, _, written_u) = scenario("ID-Тест", "ID-Тест ", 1, false);
    assert!(!uni);
    assert_eq!(written_u.map(|(_, v)| v).as_deref(), Some("ID-Тест"));
}
