// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onThemePickerClick(event)` —
// `src/zen/boosts/ZenBoostsEditor.mjs:880` (Q0491 — size 17, SYNC): the
// ELSE-IF branch machine with MUTUAL EXCLUSIVITY (the magic branch vs the
// dragTarget != dot-secondary branch); the TWO unconditional carrier
// writes (changeWasMade/enableColorBoost = true) RETURNED as the prefix
// pair; the autoTheme toggle rides Option<bool> (None = no write);
// preventDefault FIRST always, updateButtonToggleVisuals LAST always.
// Pins from probe b252_probe.js T1–T9 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::on_theme_picker_click;
use std::cell::RefCell;

const MAGIC_ID: &str = "zen-boost-magic-theme";
const DOT_SEC_ID: &str = "zen-boost-color-picker-dot-secondary";

#[test]
fn unit_magic_toggles_and_updates() {
    // T1: the magic target → autoTheme toggles + updateCurrentBoost runs
    // (the middle leg); the order: preventDefault → updateCurrentBoost →
    // updateButtonToggleVisuals.
    let order = RefCell::new(Vec::<&str>::new());
    let (a, b, next_auto) = on_theme_picker_click(
        MAGIC_ID,
        "",
        true,
        1.0,
        2.0,
        false,
        || order.borrow_mut().push("preventDefault"),
        || order.borrow_mut().push("updateCurrentBoost"),
        |_, _, _| order.borrow_mut().push("setDotPos"),
        || order.borrow_mut().push("updateButtonToggleVisuals"),
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "preventDefault",
            "updateCurrentBoost",
            "updateButtonToggleVisuals"
        ]
    );
    assert_eq!((a, b), (true, true));
    assert_eq!(next_auto, Some(false)); // !true = false
}

#[test]
fn unit_magic_false_toggles_to_true() {
    // T1b: the magic target with autoTheme=false → the toggle yields true.
    let (_, _, next_auto) = on_theme_picker_click(
        MAGIC_ID,
        "",
        false,
        0.0,
        0.0,
        false,
        || (),
        || (),
        |_, _, _| (),
        || (),
    );
    assert_eq!(next_auto, Some(true));
}

#[test]
fn unit_nonmagic_else_if_set_dot_pos() {
    // T2: the non-magic target with dragTarget != dot-secondary → the
    // setDotPos leg runs (the else-if branch).
    let order = RefCell::new(Vec::<String>::new());
    on_theme_picker_click(
        "other",
        "",
        true,
        3.0,
        4.0,
        false,
        || order.borrow_mut().push("preventDefault".to_string()),
        || order.borrow_mut().push("updateCurrentBoost".to_string()),
        |x, y, w| {
            order.borrow_mut().push(format!("setDotPos:{x}:{y}:{w}"));
        },
        || {
            order
                .borrow_mut()
                .push("updateButtonToggleVisuals".to_string())
        },
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "preventDefault",
            "setDotPos:3:4:true",
            "updateButtonToggleVisuals"
        ]
    );
}

#[test]
fn unit_drag_target_secondary_skips_set_dot_pos() {
    // T3: the non-magic target with dragTarget == dot-secondary → the
    // else-if condition FAILS → NO setDotPos leg (silent branch).
    let order = RefCell::new(Vec::<&str>::new());
    on_theme_picker_click(
        "other",
        DOT_SEC_ID,
        true,
        0.0,
        0.0,
        false,
        || order.borrow_mut().push("preventDefault"),
        || order.borrow_mut().push("updateCurrentBoost"),
        |_, _, _| order.borrow_mut().push("setDotPos"),
        || order.borrow_mut().push("updateButtonToggleVisuals"),
    );
    assert_eq!(
        *order.borrow(),
        vec!["preventDefault", "updateButtonToggleVisuals"]
    );
}

#[test]
fn unit_prevent_default_always_first() {
    // T4: preventDefault runs FIRST on EVERY path (magic or not).
    for target in [MAGIC_ID, "other"] {
        let order = RefCell::new(Vec::<&str>::new());
        on_theme_picker_click(
            target,
            "",
            true,
            0.0,
            0.0,
            false,
            || order.borrow_mut().push("preventDefault"),
            || (),
            |_, _, _| (),
            || (),
        );
        assert_eq!(order.borrow()[0], "preventDefault", "target {target}");
    }
}

#[test]
fn unit_visuals_always_last() {
    // T5: updateButtonToggleVisuals runs LAST on EVERY path.
    for target in [MAGIC_ID, "other"] {
        for drag in [DOT_SEC_ID, ""] {
            let order = RefCell::new(Vec::<&str>::new());
            on_theme_picker_click(
                target,
                drag,
                true,
                0.0,
                0.0,
                false,
                || (),
                || order.borrow_mut().push("updateCurrentBoost"),
                |_, _, _| order.borrow_mut().push("setDotPos"),
                || order.borrow_mut().push("updateButtonToggleVisuals"),
            );
            let last = order.borrow().last().copied();
            assert_eq!(last, Some("updateButtonToggleVisuals"), "{target}/{drag}");
        }
    }
}

#[test]
fn unit_branch_mutual_exclusivity() {
    // T6/T7: the magic branch NEVER runs setDotPos (the else-if chain is
    // exclusive — the NON-magic cases keep their own setDotPos decision,
    // probe T2/T3); the unconditional writes ride on EVERY path.
    for (target, drag) in [
        (MAGIC_ID, ""),
        (MAGIC_ID, DOT_SEC_ID),
        ("other", DOT_SEC_ID),
    ] {
        let order = RefCell::new(Vec::<&str>::new());
        let (a, b, _) = on_theme_picker_click(
            target,
            drag,
            true,
            0.0,
            0.0,
            false,
            || (),
            || (),
            |_, _, _| order.borrow_mut().push("setDotPos"),
            || (),
        );
        if target == MAGIC_ID {
            assert!(!order.borrow().contains(&"setDotPos"), "{target}/{drag}");
        }
        assert_eq!((a, b), (true, true), "{target}/{drag}");
    }
}

#[test]
fn unit_set_dot_pos_gets_not_was_dragging() {
    // T8: the setDotPos third argument is `!wasDragging` — the member is
    // CONSUMED, not written (the trailing reset is host-side state).
    for was in [true, false] {
        let seen = RefCell::new(String::new());
        on_theme_picker_click(
            "other",
            "",
            true,
            1.0,
            2.0,
            was,
            || (),
            || (),
            |x, y, w| *seen.borrow_mut() = format!("{x}:{y}:{w}"),
            || (),
        );
        assert_eq!(seen.borrow().as_str(), format!("1:2:{}", !was));
    }
}

#[test]
fn unit_branch_machine_reference_matrix() {
    // T9: the branch machine matches the independent reference — magic →
    // updateCurrentBoost (no setDotPos); non-magic → setDotPos IFF
    // dragTarget != dot-secondary (the default "" takes the path).
    for target in [MAGIC_ID, "zen-boost-color-picker-dot", ""] {
        for drag in [DOT_SEC_ID, "", "other"] {
            let order = RefCell::new(Vec::<&str>::new());
            let (_, _, next_auto) = on_theme_picker_click(
                target,
                drag,
                true,
                0.0,
                0.0,
                false,
                || (),
                || order.borrow_mut().push("updateCurrentBoost"),
                |_, _, _| order.borrow_mut().push("setDotPos"),
                || (),
            );
            let magic = target == MAGIC_ID;
            let has_update = order.borrow().contains(&"updateCurrentBoost");
            let has_dot = order.borrow().contains(&"setDotPos");
            assert_eq!(has_update, magic, "{target}/{drag}");
            assert_eq!(has_dot, !magic && drag != DOT_SEC_ID, "{target}/{drag}");
            assert_eq!(
                next_auto,
                if magic { Some(false) } else { None },
                "{target}/{drag}"
            );
        }
    }
}

#[test]
fn purity_1000_branch_matrix() {
    // Purity x1000: the branch decision + the toggle match the
    // independent reference over the spread — stable answers, no drift.
    for i in 0..1000 {
        let target = if i % 3 == 0 { MAGIC_ID } else { "x" };
        let drag = if i % 2 == 0 { DOT_SEC_ID } else { "" };
        let auto = i % 5 == 0;
        let order = RefCell::new(Vec::<&str>::new());
        let (_, _, next_auto) = on_theme_picker_click(
            target,
            drag,
            auto,
            i as f64,
            i as f64,
            i % 7 == 0,
            || (),
            || order.borrow_mut().push("updateCurrentBoost"),
            |_, _, _| order.borrow_mut().push("setDotPos"),
            || (),
        );
        let magic = target == MAGIC_ID;
        assert_eq!(
            order.borrow().contains(&"updateCurrentBoost"),
            magic,
            "case {i}"
        );
        assert_eq!(
            order.borrow().contains(&"setDotPos"),
            !magic && drag != DOT_SEC_ID,
            "case {i}"
        );
        assert_eq!(
            next_auto,
            if magic { Some(!auto) } else { None },
            "case {i}"
        );
    }
}
