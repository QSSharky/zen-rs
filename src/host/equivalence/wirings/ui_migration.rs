// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The UI-MIGRATION family wirings —
//! src/zen/common/sys/ZenUIMigration.sys.mjs (237 lines): the UI
//! migration singleton. Slice 1 (INTEGRATION-172): TEN pub
//! free-function ports — the family DONE-tier CLOSER 10/10 (the
//! FIVE NS rows stay layer 5, UNTOUCHED: init Q0915 / _migrate
//! Q0918 / migrateLibraryButton Q0920 / _migrateV1 Q0921 /
//! _migrateV6 Q0926).
//!
//! The TWO accessor directions share the SAME canonical name
//! `migration_version` in TWO modules (the getter ui_migration.rs
//! :55 + the setter ui_migration_set.rs :32 — the B169
//! colliding-name precedent — the parent level re-exports NEITHER
//! direction; the wirings reach BOTH via the full module path).
//! The shared dotted key «zen.ui.migration.version» has ONE
//! literal source (the setter module IMPORTS PREF_NAME from the
//! getter module — the M4 pin).
//!
//! The leg conventions (the compact_mode pref-seam precedent —
//! colon-joined; EVERY seam call rides a leg):
//! get_int_pref:{name}:{default} / set_int_pref:{name}:{value}
//! (the PREF_NAME literal rides VERBATIM — dots NOT underscores);
//! get_string_pref:{name}:{default} (the EMPTY default rides as
//! the trailing-empty payload) / set_string_pref:{name}:{value} /
//! get_bool_pref:{name}:{default} (V4 — the false default; V9 —
//! the true default) / get_bool_pref:{name} (V7 — the seam takes
//! the KEY ONLY, no default argument) / set_bool_pref:
//! {name}:{value} / pref_has_user_value:{name} (the probe — no
//! value argument) / clear_user_pref:{name}. The clear_variables
//! port is SEAM-LESS (the typed i32 slot IS the surface — the
//! legs array is EMPTY and the result pins the written ceiling).
//!
//! The QUIRKS (RECORDED, not fixed): (1) the accessor pair answers
//! the value VERBATIM (no coercion, no clamping — the boundaries
//! 0 / -1 / -3 / i32::MAX all ride through); (2) V2 — the
//! platform comparison is EXACT (case-sensitive): «Linux» FIRES
//! the write; the empty platform fires too; (3) V3 — startsWith
//! is a PREFIX test, NOT equality: «systemAccent» FIRES; «xsystem»
//! / «System» / «SYSTEM» stay SILENT; the MISSING key reads "" ->
//! SILENT; the written VALUE is port-owned (the read value never
//! flows into it); (4) V4 — the read key carries the ORIGINAL
//! typo «sysyem» (y BEFORE the e — RECORDED, not fixed); the
//! write is UNCONDITIONAL (a MISSING read — the false default —
//! still WRITES false); the read happens FIRST, the write SECOND
//! (the leg order pins it); (5) V5 — the port is FULLY CLOSED (no
//! data parameter exists — the EMPTY call pins the absence of the
//! surface); (6) V7 — the platform comparison is EXACT («Macosx»
//! stays SILENT) + the && chain SHORT-CIRCUITS (the has miss
//! never reads; the get true answers SILENT after two reads);
//! (7) V8 — the TWO clears run IN ORDER (the base FIRST, the
//! «.failureid» companion SECOND) + the restart flag NEVER flips
//! to false (the pre-set true survives BOTH paths); (8) V9 — the
//! enabled-false gate OVERWRITES the «alt» seed on the SAME key
//! («alt» then «none»; last wins) + BOTH clears are UNCONDITIONAL
//! and ORDERED (glance.enabled FIRST, little-window.enabled
//! SECOND).
//!
//! The witness contract — the TEN port-phase bins
//! (zen_common_migration_version / migration_version_set /
//! clear_variables / migrate_v2 / migrate_v3 / migrate_v4 /
//! migrate_v5 / migrate_v7 / migrate_v8 / migrate_v9 _tests.rs —
//! 69 tests TOTAL; they ARE the contract table); the generator
//! pins the replica against the bins (39 pins) and the emitted
//! cells cross-check it (32 — the observables: result + leg
//! order).

use crate::zen::common::clear_variables;
use crate::zen::common::ui_migration;
use crate::zen::common::ui_migration_set;

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};

/// The Q0916 _migrationVersion getter wiring (:37-39): ONE hop —
/// get_int_pref(PREF_NAME, 0); the seam leg pins the dotted key +
/// the default 0 (the M1 pin); the answer passes back VERBATIM
/// (the M2 pin — the boundaries 0 / -1 / i32::MAX all ride; no
/// coercion, no clamping). The leading-underscore private
/// convention is DROPPED by the port (the `_isOwner` B171
/// precedent). The SETTER direction lives in the
/// `ui_migration_set` module — the SAME canonical name in a
/// DIFFERENT module (the B169 precedent); the round-trip set ->
/// get through a common host slot never diverges (the M5 pin —
/// bin-level).
pub(in crate::host::equivalence) fn wire_ui_migration_version_get(spec: &TraceSpec) -> Verdict {
    let answer: i32 = serde_json::from_value(spec.call["answer"].clone())
        .expect("the ui_migration_version_get traces carry the answer fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = ui_migration::migration_version(|name, def| {
        legs.borrow_mut().push(format!("get_int_pref:{name}:{def}"));
        answer
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0917 _migrationVersion setter wiring (:41-43): ONE hop —
/// set_int_pref(PREF_NAME, value); the seam leg pins the dotted
/// key + the value VERBATIM (the M3 pin — the polarities 0 / -3 /
/// i32::MAX all ride; no coercion, no clamping); NO return (the
/// JS undefined -> the port ()). The value flows to the SAME
/// shared pref slot the getter reads (the M4/M5 pins — bin-level
/// round-trip).
pub(in crate::host::equivalence) fn wire_ui_migration_version_set(spec: &TraceSpec) -> Verdict {
    let value: i32 = serde_json::from_value(spec.call["value"].clone())
        .expect("the ui_migration_version_set traces carry the value fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    ui_migration_set::migration_version(value, |name, v| {
        legs.borrow_mut().push(format!("set_int_pref:{name}:{v}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0919 clearVariables wiring (:53-55): the UNCONDITIONAL
/// write of the observed ceiling (MIGRATION_VERSION = 9 —
/// ZenUIMigration.sys.mjs:19) into the slot; the initial NEVER
/// matters (every side of the int domain collapses to it). The
/// port is SEAM-LESS (the typed i32 slot IS the surface — the
/// legs array is EMPTY and the RESULT pins the written ceiling).
pub(in crate::host::equivalence) fn wire_ui_migration_clear_variables(spec: &TraceSpec) -> Verdict {
    let initial: i32 = serde_json::from_value(spec.call["initial"].clone())
        .expect("the ui_migration_clear_variables traces carry the initial fact");
    let mut slot = initial;
    clear_variables(&mut slot);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(slot)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0922 _migrateV2 wiring (:128-132): the platform gate —
/// when AppConstants.platform is NOT «linux» (the EXACT
/// comparison — «Linux» FIRES — the G3 quirk, RECORDED not
/// fixed) the gradient-legacy pref resets to 0 (the port-owned
/// dotted key + the integer 0). The platform rides the trace as
/// DATA (the bare chrome global injected as the operand).
pub(in crate::host::equivalence) fn wire_ui_migration_migrate_v2(spec: &TraceSpec) -> Verdict {
    let platform: String = serde_json::from_value(spec.call["platform"].clone())
        .expect("the ui_migration_migrate_v2 traces carry the platform operand");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    ui_migration::migrate_v2(&platform, |name, v| {
        legs.borrow_mut().push(format!("set_int_pref:{name}:{v}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0923 _migrateV3 wiring (:134-142): the accent-color gate
/// — the read (the port-owned dotted key + the EMPTY-STRING
/// default) answers the stored value; the startsWith PREFIX test
/// (NOT equality — «systemAccent» FIRES — the S2 quirk, RECORDED
/// not fixed) gates the write: the SAME key is rewritten to the
/// port-owned «AccentColor» (the read value NEVER flows into it).
/// The MISSING key reads "" -> SILENT (the S4 domain).
pub(in crate::host::equivalence) fn wire_ui_migration_migrate_v3(spec: &TraceSpec) -> Verdict {
    let stored: Option<String> = serde_json::from_value(spec.call["stored"].clone())
        .expect("the ui_migration_migrate_v3 traces carry the stored fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    ui_migration::migrate_v3(
        |name, def| {
            legs.borrow_mut()
                .push(format!("get_string_pref:{name}:{def}"));
            stored.clone().unwrap_or_else(|| def.to_string())
        },
        |name, v| {
            legs.borrow_mut()
                .push(format!("set_string_pref:{name}:{v}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0924 _migrateV4 wiring (:144-150): the spelling fix —
/// the read of the MISSPELLED key («zen.theme.use-sysyem-colors»
/// — the typo is in the ORIGINAL, RECORDED not fixed) with the
/// false default, THEN the UNCONDITIONAL write to the CORRECTED
/// key («zen.theme.use-system-colors») carrying the stored value
/// (a MISSING read — the false default — still WRITES false —
/// the T3 quirk). The JS argument evaluation order holds: the
/// read FIRST, the write SECOND (the T2 pin — the leg order
/// witnesses it).
pub(in crate::host::equivalence) fn wire_ui_migration_migrate_v4(spec: &TraceSpec) -> Verdict {
    let stored: Option<bool> = serde_json::from_value(spec.call["stored"].clone())
        .expect("the ui_migration_migrate_v4 traces carry the stored fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    ui_migration::migrate_v4(
        |name, def| {
            legs.borrow_mut()
                .push(format!("get_bool_pref:{name}:{def}"));
            stored.unwrap_or(def)
        },
        |name, v| {
            legs.borrow_mut().push(format!("set_bool_pref:{name}:{v}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0925 _migrateV5 wiring (:152-154): the FULLY CLOSED
/// write — no data parameter exists (an injection-shaped value
/// is not even expressible — the C1/C2 domain); EXACTLY ONE
/// write with the port-owned literals (the dotted key + the
/// boolean true). The EMPTY call pins the absence of the surface.
pub(in crate::host::equivalence) fn wire_ui_migration_migrate_v5(spec: &TraceSpec) -> Verdict {
    let _ = &spec.call;
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    ui_migration::migrate_v5(|name, v| {
        legs.borrow_mut().push(format!("set_bool_pref:{name}:{v}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0927 _migrateV7 wiring (:194-206): the macOS vibrancy
/// gate — the && chain: the EXACT platform («macosx» — «Macosx»
/// stays SILENT — the W2 quirk), then the has probe (the miss
/// SHORT-CIRCUITS — the get leg NEVER fires — W3), then the
/// !get (the stored true answers SILENT after two reads — W4).
/// The full hit writes the window-vibrancy pref false (the
/// port-owned key + value). The read key is addressed TWICE
/// (has + get — ONE literal source).
pub(in crate::host::equivalence) fn wire_ui_migration_migrate_v7(spec: &TraceSpec) -> Verdict {
    let platform: String = serde_json::from_value(spec.call["platform"].clone())
        .expect("the ui_migration_migrate_v7 traces carry the platform operand");
    let has: bool = serde_json::from_value(spec.call["has"].clone())
        .expect("the ui_migration_migrate_v7 traces carry the has fact");
    let stored: bool = serde_json::from_value(spec.call["stored"].clone())
        .expect("the ui_migration_migrate_v7 traces carry the stored fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    ui_migration::migrate_v7(
        &platform,
        |name| {
            legs.borrow_mut()
                .push(format!("pref_has_user_value:{name}"));
            has
        },
        |name| {
            legs.borrow_mut().push(format!("get_bool_pref:{name}"));
            stored
        },
        |name, v| {
            legs.borrow_mut().push(format!("set_bool_pref:{name}:{v}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0928 _migrateV8 wiring (:208-218): the gfx blocklist
/// clear — the has probe; on the HIT the TWO clears run IN ORDER
/// (the base FIRST, the «.failureid» companion SECOND — the C1
/// pin) and the restart flag flips to true; the flag NEVER flips
/// to false (the pre-set true survives BOTH paths — the C3
/// quirk; the miss leaves it as passed). The flag is
/// CARRIER-STATE (the JS `this.shouldRestart` field — the B177
/// total-flip precedent); the RESULT pins its final value.
pub(in crate::host::equivalence) fn wire_ui_migration_migrate_v8(spec: &TraceSpec) -> Verdict {
    let has: bool = serde_json::from_value(spec.call["has"].clone())
        .expect("the ui_migration_migrate_v8 traces carry the has fact");
    let restart_initial: bool = serde_json::from_value(spec.call["restart_initial"].clone())
        .expect("the ui_migration_migrate_v8 traces carry the restart_initial fact");
    let mut restart = restart_initial;
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    ui_migration::migrate_v8(
        |name| {
            legs.borrow_mut()
                .push(format!("pref_has_user_value:{name}"));
            has
        },
        |name| {
            legs.borrow_mut().push(format!("clear_user_pref:{name}"));
        },
        &mut restart,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(restart)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0929 _migrateV9 wiring (:220-234): the glance migration
/// — (1) the kept-table loop (ONE entry — the has probe + the
/// «alt» seed when the entry is ABSENT); (2) the enabled-gate
/// (the getBool with the TRUE default — when FALSE it OVERWRITES
/// the SAME key «none»: the K3 interaction quirk, last wins);
/// (3) BOTH clears UNCONDITIONAL and ORDERED (glance.enabled
/// FIRST, little-window.enabled SECOND — the K4 pin). Every key
/// + value is port-owned (the only injected answers are bools).
pub(in crate::host::equivalence) fn wire_ui_migration_migrate_v9(spec: &TraceSpec) -> Verdict {
    let kept_present: bool = serde_json::from_value(spec.call["kept_present"].clone())
        .expect("the ui_migration_migrate_v9 traces carry the kept_present fact");
    let enabled: bool = serde_json::from_value(spec.call["enabled"].clone())
        .expect("the ui_migration_migrate_v9 traces carry the enabled fact");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    ui_migration::migrate_v9(
        |name| {
            legs.borrow_mut()
                .push(format!("pref_has_user_value:{name}"));
            kept_present
        },
        |name, v| {
            legs.borrow_mut()
                .push(format!("set_string_pref:{name}:{v}"));
        },
        |name, def| {
            legs.borrow_mut()
                .push(format!("get_bool_pref:{name}:{def}"));
            enabled
        },
        |name| {
            legs.borrow_mut().push(format!("clear_user_pref:{name}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(null)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
