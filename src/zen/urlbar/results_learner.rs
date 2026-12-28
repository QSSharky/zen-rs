// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the ZenUBResultsLearner priority-READ family
//! (batch B340): the `database` getter (queue Q3104, original
//! `src/zen/urlbar/ZenUBResultsLearner.sys.mjs:51-53`), `shouldPrioritize`
//! (Q3107, `:86-92`), `getDeprioritizeIndex` (Q3108, `:94-105`) and
//! `sortCommandsByPriority` (Q3109, `:112-117`) — the read side of the
//! urlbar suggestions-learner singleton (the
//! `zenUrlbarResultsLearner` export at `:120`).
//!
//! Original observations: the learner's state is the module-level
//! `lazyDatabaseData` (`:9` — starts as `{}`) written ONLY by
//! `addDataToLazy` (Q3103 DONE — `urlbar_providers.rs:95`; its doc names
//! the `database` getter as the state's consumer). The `{command id:
//! priority}` schema is a CONVENTION, not a guard in any of these four
//! members (the B165 `add_data_to_lazy` precedent — the port validates
//! nothing). All four ports are PURE: the state and the commands list
//! ride as host-extracted inputs; the `this.database` getter call inside
//! the three logic members is observationally identical to a direct
//! state read (the getter is a side-effect-free pass-through — probe
//! b340_probe.js SP7/GD-witnesses). The scores are modelled as `i64`
//! (the recordExecution arithmetic — the DEFERRED Q3106 — clamps them
//! to `DEPRIORITIZE_MAX = -5` / `PRIORITIZE_MAX = 5`, `:12-13`).
//!
//! DEFERRED from this family: `saveDatabase` (Q3105 — `ffi=yes` complex:
//! the `Services.prefs.setStringPref` write) and `recordExecution`
//! (Q3106 — size 23, above the medium ceiling; the write-side core with
//! the `Math.min`/`Math.max` clamp and the neutral-score delete).
//! Probe b340_probe.js DB1-DB4, SP1-SP9, GD1-GD7, SC1-SC10 (Node
//! host-language reimplementation; NOT original-code runs).
//!
//! B268 SUPERSEDE: `recordExecution` (Q3106) is NOW PORTED — the
//! write-side pair with `onSearchSessionEnd` (Q3096, urlbar_providers.rs
//! — the DIRECT call edge: the original `:553` is the repo's ONLY
//! recordExecution call site; the B340 doc nominated Q3106 «the next
//! batch candidate»). The DEFERRED note above is historical.
//! `saveDatabase` (Q3105 — ffi pref write) stays host-side: it rides
//! the `save_database` seam. Probe b268_probe.js R1-R15.

use std::collections::HashMap;

/// Clean-room port: the `database` getter (`database`,
/// `ZenUBResultsLearner.sys.mjs:51-53`, Q3104 — size 3). The getter
/// returns the module-level `lazyDatabaseData` state VERBATIM — no
/// parse, no clone-transform, no guard: the injected value rides back
/// unchanged (the sidebar-getter injected-value precedent). The state's
/// shape is the opaque JSON string `addDataToLazy` (Q3103) wrote — its
/// doc names THIS getter as the consumer. Probe b340_probe.js DB1-DB4.
#[must_use]
pub fn database(lazy_database_data: String) -> String {
    // JS: get database() { return lazyDatabaseData; }
    lazy_database_data
}

/// Clean-room port: `shouldPrioritize(commandId)`
/// (`ZenUBResultsLearner.sys.mjs:86-92`, Q3107 — size 7). The falsy
/// guard `!commandId` covers null, undefined AND the empty string (all
/// falsy in JS) — the port's `None` and `Some("")` arms both answer
/// `false` WITHOUT reading the db (probe SP1/SP2/SP7). The answer
/// `!!db[commandId] && db[commandId] > 0` collapses to `value > 0` for
/// the numeric schema: a MISSING key reads `undefined` (falsy — false),
/// `0` is falsy (false), a negative score is truthy but fails `> 0`
/// (false), a positive score wins (true). The original reads
/// `db[commandId]` TWICE — the plain object yields the same value both
/// times, so the single read is observationally identical (probe SP9).
/// Call site: `ZenUBActionsProvider.sys.mjs:399` (chained with the
/// prefix guard). Probe b340_probe.js SP1-SP9.
#[must_use]
pub fn should_prioritize(command_id: Option<&str>, db: &HashMap<String, i64>) -> bool {
    // JS: if (!commandId) { return false; }
    // (null/undefined = None; the empty string is ALSO falsy.)
    let id = match command_id {
        Some(id) if !id.is_empty() => id,
        _ => return false,
    };
    // JS: const db = this.database; — the getter is a pure pass-through
    // (the state rides as the host-extracted `db` input).
    // JS: return !!db[commandId] && db[commandId] > 0;
    // (missing -> undefined -> false; 0 -> false; negative -> false;
    //  positive -> true. The numeric schema is a CONVENTION — the
    //  add_data_to_lazy precedent: the port validates nothing.)
    db.get(id).is_some_and(|&value| value > 0)
}

/// Clean-room port: `getDeprioritizeIndex(commandId)`
/// (`ZenUBResultsLearner.sys.mjs:94-105`, Q3108 — size 12). The falsy
/// guard answers `1` WITHOUT reading the db (probe GD1/GD1b). A
/// MISSING key compares `undefined < 0` — false in JS — so it also
/// answers `1`; a `0` score fails `< 0` (false — probe GD2/GD3). Only a
/// NEGATIVE score takes the `Math.abs` leg (the de-prioritisation depth
/// — the `DEPRIORITIZE_MAX = -5` clamp context, `:12`). The positive
/// leg returns `1` with the original's own comment: "This will most
/// likely never run, since positive commands are prioritized." The
/// `i64::abs` edge (`i64::MIN`) is UNREACHABLE under the schema
/// convention — the recordExecution arithmetic (the deferred Q3106)
/// clamps the scores to `-5`/`5`. Call site:
/// `ZenUBActionsProvider.sys.mjs:410` (the `suggestedIndex` ternary).
/// Probe b340_probe.js GD1-GD7.
#[must_use]
pub fn get_deprioritize_index(command_id: Option<&str>, db: &HashMap<String, i64>) -> i64 {
    // JS: if (!commandId) { return 1; }
    // (null/undefined = None; the empty string is ALSO falsy.)
    let id = match command_id {
        Some(id) if !id.is_empty() => id,
        _ => return 1,
    };
    // JS: const db = this.database; — the getter is a pure pass-through.
    // JS: if (db[commandId] < 0) { return Math.abs(db[commandId]); }
    //     return 1;
    // (undefined < 0 -> false; 0 < 0 -> false; positive -> 1 — the
    //  original comment: "most likely never run".)
    match db.get(id) {
        Some(&value) if value < 0 => value.abs(),
        _ => 1,
    }
}

/// Clean-room port: `sortCommandsByPriority(commands)`
/// (`ZenUBResultsLearner.sys.mjs:112-117`, Q3109 — size 6). The
/// comparator `(db[b.commandId] || 0) - (db[a.commandId] || 0)` orders
/// DESCENDING by the priority score; the `||` maps every falsy read
/// (`undefined` — a missing key — AND `0`) to `0`, while a negative
/// score stays (probe SC5/SC6). The carrier is the commandId LIST: the
/// comparator reads ONLY the `.commandId` field of each element (the
/// space_element principle — the carrier holds the READ fields; the
/// host maps the result objects to ids and permutes them back). The
/// score lookup mirrors the `||` with `unwrap_or(0)` (an `i64` map
/// carries no NaN — the schema convention). Ordering semantics: the JS
/// sort consumes only the SIGN of the difference, so the port compares
/// the scores directly (overflow-free for any host-supplied values);
/// `Array.prototype.sort` is STABLE (ES2019) and Rust `sort_by` is
/// stable — equal scores keep the input order (probe SC4/SC7/SC10).
/// Written-state convention (the B338 `on_download_added` precedent):
/// the port CONSUMES the input list and returns the NEW sorted state —
/// the JS in-place mutation of the caller's array is host-applied.
/// Call site: `ZenUBActionsProvider.sys.mjs:424` (the final-results
/// ordering before the display loop). Probe b340_probe.js SC1-SC10.
#[must_use]
pub fn sort_commands_by_priority(commands: Vec<String>, db: &HashMap<String, i64>) -> Vec<String> {
    // JS: const db = this.database; — the getter is a pure pass-through.
    // JS: return commands.sort((a, b) => (db[b.commandId] || 0) - (db[a.commandId] || 0));
    // (the || falsy -> 0 maps undefined AND 0 to 0; negative stays.)
    let mut sorted = commands;
    sorted.sort_by(|a, b| {
        // JS: (db[b.commandId] || 0) - (db[a.commandId] || 0) — the sign
        // is all the sort consumes; the direct comparison is
        // overflow-free (the JS difference would overflow on extreme
        // host-supplied i64 values).
        let score_a = db.get(a).copied().unwrap_or(0);
        let score_b = db.get(b).copied().unwrap_or(0);
        score_b.cmp(&score_a)
    });
    sorted
}

// --- B268: the write-side pair (recordExecution + onSearchSessionEnd) ---

/// The de-prioritisation clamp floor — `DEPRIORITIZE_MAX = -5`
/// (`ZenUBResultsLearner.sys.mjs:12`, VERBATIM — the B227 precedent;
/// probe R16). The `i64` score schema is the B340 convention (the
/// recordExecution arithmetic bounds it to `-5`/`5`).
pub const DEPRIORITIZE_MAX: i64 = -5;

/// The prioritisation clamp ceiling — `PRIORITIZE_MAX = 5`
/// (`ZenUBResultsLearner.sys.mjs:13`, VERBATIM; probe R16).
pub const PRIORITIZE_MAX: i64 = 5;

/// Clean-room port: `recordExecution(commandId, seenCommands = [])`
/// (`ZenUBResultsLearner.sys.mjs:62-84`, Q3106 — size 23): the learner
/// WRITE-side core. The increment leg (`if (commandId)` — the falsy guard
/// covers null, undefined AND the empty string, the B340
/// should_prioritize convention) adds 1 to the truthy current score (a
/// MISSING key and `0` are falsy — `|| 0`) and clamps with
/// `Math.min(..., PRIORITIZE_MAX)` — the increment has NO lower clamp
/// (a negative score climbs back — probe R10 OBSERVATION). The seen
/// loop de-prioritises every command STRICTLY DIFFERENT from
/// `commandId` (`cmd !== commandId` — `None` never equals a string, so
/// a falsy commandId processes ALL seen): a falsy current (`!db[cmd]` —
/// missing AND `0`) becomes `-1`, otherwise `Math.max(db[cmd] - 1,
/// DEPRIORITIZE_MAX)` — and a `newIndex === 0` DELETES the key (the
/// original comment: "Save some space by deleting commands that are not
/// used and have a neutral score"). `this.saveDatabase(db)` (Q3105 —
/// the `Services.prefs.setStringPref` write) rides UNCONDITIONALLY as
/// the `save_database` seam. Call site: `ZenUBActionsProvider.sys.mjs:553`
/// (the `onSearchSessionEnd` leg — the DIRECT call edge of the B268
/// pair; the repo's ONLY recordExecution call site). Probe b268_probe.js
/// R1-R15 (Node host-language reimplementation).
///
/// QUIRKS (recorded, NOT fixed): (1) the JS default parameter
/// `seenCommands = []` — the port takes a slice; the EMPTY slice IS the
/// default (the host passes `[]` when the argument is omitted — probe
/// R12); (2) the `i64` schema — non-integer/NaN scores (a tampered pref)
/// are unrepresentable (the B165/B340 convention: the port validates
/// nothing); (3) `-0` is falsy in JS but unrepresentable as `i64` (the
/// JSON schema never produces it); (4) `null` vs `undefined` commandId
/// are indistinguishable (both falsy at every use site — the guard and
/// the strict `!==`); (5) the arithmetic is SATURATING (the B340
/// sort-overflow-free precedent): JS `f64` `+1`/`-1` beyond the clamp
/// are unrepresentable — `saturating` gives the identical clamped
/// result for EVERY host-supplied `i64`; (6) the db mutation is IN
/// PLACE (the `database` getter returns the SAME `lazyDatabaseData`
/// object — the `&mut` input mirrors it; the B338 written-state
/// convention contrasts the sort's new-state return); (7) the
/// `db || DEFAULT_DB_DATA` double-encoding leg lives INSIDE Q3105
/// (the seam side — host's business; the port's db is always the
/// materialised map).
pub fn record_execution(
    db: &mut HashMap<String, i64>,
    command_id: Option<&str>,
    seen_commands: &[String],
    save_database: impl FnOnce(&HashMap<String, i64>),
) {
    // JS: if (commandId) { ... } — falsy: None AND Some("") (B340
    // should_prioritize convention; probe R4/R13/R15).
    if let Some(id) = command_id.filter(|s| !s.is_empty()) {
        // JS: const numberOfUsages = Math.min((db[commandId] || 0) + 1,
        //     PRIORITIZE_MAX); — the || maps the falsy reads (missing
        // AND 0) to 0; a negative score stays (truthy).
        let current = db.get(id).copied().filter(|v| *v != 0).unwrap_or(0);
        // JS: Math.min(..., PRIORITIZE_MAX) — saturating add (quirk 5).
        let number_of_usages = (current.saturating_add(1)).min(PRIORITIZE_MAX);
        db.insert(id.to_string(), number_of_usages);
    }
    // JS: for (const cmd of seenCommands) { if (cmd !== commandId) { ... } }
    for cmd in seen_commands {
        // JS: cmd !== commandId — STRICT inequality; None never equals
        // a string (a falsy commandId processes ALL seen — probe R15);
        // Some("") compares as a string (probe R13).
        if command_id.is_none_or(|c| c != cmd.as_str()) {
            let current = db.get(cmd.as_str()).copied();
            match current {
                // JS: if (!db[cmd]) { db[cmd] = -1; } — falsy: missing
                // (undefined) AND 0 (probe R6/R7).
                None | Some(0) => {
                    db.insert(cmd.clone(), -1);
                }
                Some(value) => {
                    // JS: const newIndex = Math.max(db[cmd] - 1,
                    //     DEPRIORITIZE_MAX); — saturating sub (quirk 5).
                    let new_index = (value.saturating_sub(1)).max(DEPRIORITIZE_MAX);
                    db.insert(cmd.clone(), new_index);
                    // JS: if (newIndex === 0) { delete db[cmd]; } — the
                    // neutral-score cleanup (probe R9/R14).
                    if new_index == 0 {
                        db.remove(cmd.as_str());
                    }
                }
            }
        }
    }
    // JS: this.saveDatabase(db); — UNCONDITIONAL, even when nothing
    // changed (probe R11); the Q3105 seam (host pref write; quirk 7).
    save_database(db);
}
