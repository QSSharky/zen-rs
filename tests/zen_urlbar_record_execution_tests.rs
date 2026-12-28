// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `recordExecution(commandId, seenCommands)` —
// `src/zen/urlbar/ZenUBResultsLearner.sys.mjs:62-84` (Q3106 — size 23):
// the learner WRITE-side core — the clamped increment (`Math.min(...,
// PRIORITIZE_MAX)`), the seen-commands de-prioritisation loop
// (`!db[cmd] -> -1`, else `Math.max(db[cmd]-1, DEPRIORITIZE_MAX)` with
// the neutral-score `delete`), and the UNCONDITIONAL `saveDatabase(db)`
// leg (Q3105 seam — the host pref write). Pins from probe b268_probe.js
// R1-R15 (24/24 — Node host-language reimplementation; NOT original-code
// runs). Per-branch suite (size > 20): increment branch / falsy-commandId
// branch / skip-equal / missing->-1 / zero->-1 / clamp legs / neutral
// delete / unconditional save / in-place mutation / default parameter.
use rewritten_rust::zen::urlbar::results_learner::{
    record_execution, DEPRIORITIZE_MAX, PRIORITIZE_MAX,
};
use std::collections::HashMap;

fn map(pairs: &[(&str, i64)]) -> HashMap<String, i64> {
    pairs.iter().map(|&(k, v)| (k.to_string(), v)).collect()
}

fn saves_log() -> Vec<HashMap<String, i64>> {
    Vec::new()
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_increment_from_missing_key() {
    // R1: empty db + commandId — the missing read is `undefined` (falsy —
    // `|| 0`), so the increment lands on 1.
    let mut db = map(&[]);
    let mut saves = saves_log();
    record_execution(&mut db, Some("cmd-a"), &[], |d| saves.push(d.clone()));
    assert_eq!(db, map(&[("cmd-a", 1)]));
    assert_eq!(saves.len(), 1);
}

#[test]
fn unit_increment_existing_score() {
    // R2: db {cmd-a: 3} — 3 is truthy — 3+1 = 4, under the clamp.
    let mut db = map(&[("cmd-a", 3)]);
    let mut saves = saves_log();
    record_execution(&mut db, Some("cmd-a"), &[], |d| saves.push(d.clone()));
    assert_eq!(db, map(&[("cmd-a", 4)]));
}

#[test]
fn edge_increment_clamps_at_prioritize_max() {
    // R3: db {cmd-a: 5} — min(5+1, PRIORITIZE_MAX) = 5 — the clamp holds.
    let mut db = map(&[("cmd-a", 5)]);
    let mut saves = saves_log();
    record_execution(&mut db, Some("cmd-a"), &[], |d| saves.push(d.clone()));
    assert_eq!(db, map(&[("cmd-a", 5)]));
}

#[test]
fn edge_empty_command_id_is_falsy_no_increment() {
    // R4: commandId "" — falsy — the increment branch is SKIPPED, but the
    // seen loop still runs (cmd-b: 2 -> 1).
    let mut db = map(&[("cmd-b", 2)]);
    let mut saves = saves_log();
    record_execution(&mut db, Some(""), &["cmd-b".to_string()], |d| {
        saves.push(d.clone())
    });
    assert_eq!(db, map(&[("cmd-b", 1)]));
}

#[test]
fn unit_seen_skips_command_id_and_increments_it() {
    // R5: db {cmd-b: 2, cmd-a: 7}, commandId cmd-a, seen [cmd-b, cmd-a] —
    // cmd-a increments (min(7+1, 5) = 5 — the CLAMP binds), cmd-b
    // de-prioritises (2 -> 1), the seen cmd-a is SKIPPED (`!==`).
    let mut db = map(&[("cmd-b", 2), ("cmd-a", 7)]);
    let mut saves = saves_log();
    record_execution(
        &mut db,
        Some("cmd-a"),
        &["cmd-b".to_string(), "cmd-a".to_string()],
        |d| saves.push(d.clone()),
    );
    assert_eq!(db, map(&[("cmd-b", 1), ("cmd-a", 5)]));
}

#[test]
fn unit_seen_missing_sets_minus_one() {
    // R6: seen cmd-c missing from the db — `!db[cmd]` (undefined — falsy)
    // sets -1; the executed cmd-a increments from missing to 1.
    let mut db = map(&[]);
    let mut saves = saves_log();
    record_execution(&mut db, Some("cmd-a"), &["cmd-c".to_string()], |d| {
        saves.push(d.clone())
    });
    assert_eq!(db, map(&[("cmd-a", 1), ("cmd-c", -1)]));
}

#[test]
fn edge_seen_zero_sets_minus_one() {
    // R7: db {cmd-c: 0} — 0 is falsy — the seen leg takes the -1 branch
    // (NOT the decrement leg).
    let mut db = map(&[("cmd-c", 0)]);
    let mut saves = saves_log();
    record_execution(&mut db, Some("cmd-a"), &["cmd-c".to_string()], |d| {
        saves.push(d.clone())
    });
    assert_eq!(db, map(&[("cmd-c", -1), ("cmd-a", 1)]));
}

#[test]
fn edge_decrement_clamps_at_deprioritize_max() {
    // R8: db {cmd-c: -5} — max(-5-1, DEPRIORITIZE_MAX) = -5 — the clamp
    // floor holds (the score stays -5).
    let mut db = map(&[("cmd-c", -5)]);
    let mut saves = saves_log();
    record_execution(&mut db, Some("cmd-a"), &["cmd-c".to_string()], |d| {
        saves.push(d.clone())
    });
    assert_eq!(db, map(&[("cmd-c", -5), ("cmd-a", 1)]));
}

#[test]
fn unit_neutral_score_deleted_from_db() {
    // R9: db {cmd-c: 1} — newIndex = max(1-1, -5) = 0 — the `newIndex === 0`
    // leg DELETES the key (the original comment: "Save some space...").
    let mut db = map(&[("cmd-c", 1)]);
    let mut saves = saves_log();
    record_execution(&mut db, Some("cmd-a"), &["cmd-c".to_string()], |d| {
        saves.push(d.clone())
    });
    assert_eq!(db, map(&[("cmd-a", 1)]));
    assert!(!db.contains_key("cmd-c"));
}

#[test]
fn unit_negative_command_id_increments_back() {
    // R10 (OBSERVATION — recorded, not fixed): a NEGATIVE score is truthy —
    // -3+1 = -2, min(-2, 5) = -2 — an executed de-prioritised command
    // climbs back. The increment leg has no lower clamp.
    let mut db = map(&[("cmd-c", -3)]);
    let mut saves = saves_log();
    record_execution(&mut db, Some("cmd-c"), &[], |d| saves.push(d.clone()));
    assert_eq!(db, map(&[("cmd-c", -2)]));
}

#[test]
fn behavioral_save_unconditional() {
    // R11: commandId None + empty seen — NOTHING changed, yet saveDatabase
    // is called UNCONDITIONALLY with the unchanged db.
    let mut db = map(&[("cmd-a", 2)]);
    let mut saves = saves_log();
    record_execution(&mut db, None, &[], |d| saves.push(d.clone()));
    assert_eq!(db, map(&[("cmd-a", 2)]));
    assert_eq!(saves.len(), 1);
    assert_eq!(saves[0], map(&[("cmd-a", 2)]));
}

#[test]
fn unit_default_seen_empty_slice() {
    // R12: the JS default parameter `seenCommands = []` — the port takes a
    // slice; an EMPTY slice is the default (the host passes [] when the
    // argument is omitted). Same outcome as R1.
    let mut db = map(&[]);
    let mut saves = saves_log();
    record_execution(&mut db, Some("cmd-a"), &[], |d| saves.push(d.clone()));
    assert_eq!(db, map(&[("cmd-a", 1)]));
}

#[test]
fn edge_empty_command_id_strict_inequality_loop() {
    // R13: commandId "" — falsy (no increment) BUT the loop comparison is
    // STRICT (`cmd !== commandId`): "cmd-b" !== "" — cmd-b IS processed
    // (4 -> 3).
    let mut db = map(&[("cmd-b", 4)]);
    let mut saves = saves_log();
    record_execution(&mut db, Some(""), &["cmd-b".to_string()], |d| {
        saves.push(d.clone())
    });
    assert_eq!(db, map(&[("cmd-b", 3)]));
}

#[test]
fn behavioral_multi_seen_deprioritisation_order() {
    // R14: seen [x, y, z] over db {x: 2, y: 3, z: 1} — x: 1, y: 2, z: 1 ->
    // newIndex 0 -> DELETED. Final: {x: 1, y: 2, cmd-a: 1}.
    let mut db = map(&[("x", 2), ("y", 3), ("z", 1)]);
    let mut saves = saves_log();
    record_execution(
        &mut db,
        Some("cmd-a"),
        &["x".to_string(), "y".to_string(), "z".to_string()],
        |d| saves.push(d.clone()),
    );
    assert_eq!(db, map(&[("x", 1), ("y", 2), ("cmd-a", 1)]));
    assert!(!db.contains_key("z"));
}

#[test]
fn edge_null_command_id_processes_all_seen() {
    // R15: commandId None (JS null — falsy, never === a string) — the loop
    // processes EVERY seen command.
    let mut db = map(&[("cmd-b", 2)]);
    let mut saves = saves_log();
    record_execution(&mut db, None, &["cmd-b".to_string()], |d| {
        saves.push(d.clone())
    });
    assert_eq!(db, map(&[("cmd-b", 1)]));
}

#[test]
fn unit_constants_verbatim() {
    // R16: the clamp constants ride VERBATIM (ZenUBResultsLearner.sys.mjs
    // :12-13): DEPRIORITIZE_MAX = -5, PRIORITIZE_MAX = 5.
    assert_eq!(DEPRIORITIZE_MAX, -5);
    assert_eq!(PRIORITIZE_MAX, 5);
}

#[test]
fn behavioral_in_place_mutation() {
    // R17: the JS mutates the state object IN PLACE (the `database` getter
    // returns the SAME `lazyDatabaseData` object) — the port takes the db
    // as `&mut`: after the call the caller's map IS the final state.
    let mut db = map(&[("cmd-a", 1), ("cmd-b", 2)]);
    let mut saves = saves_log();
    record_execution(&mut db, Some("cmd-a"), &["cmd-b".to_string()], |d| {
        saves.push(d.clone())
    });
    // cmd-a: min(1+1, 5) = 2; cmd-b: 2-1 = 1.
    assert_eq!(db, map(&[("cmd-a", 2), ("cmd-b", 1)]));
}

#[test]
fn behavioral_save_sees_final_state() {
    // R18: the save leg (Q3105 seam) receives the FINAL mutated state —
    // after every increment/decrement/delete has been applied.
    let mut db = map(&[("cmd-a", 1), ("cmd-c", 1)]);
    let mut saves = saves_log();
    record_execution(&mut db, Some("cmd-a"), &["cmd-c".to_string()], |d| {
        saves.push(d.clone())
    });
    assert_eq!(saves.len(), 1);
    // cmd-a: 2; cmd-c: deleted (neutral).
    assert_eq!(saves[0], map(&[("cmd-a", 2)]));
    assert_eq!(db, saves[0]);
}
