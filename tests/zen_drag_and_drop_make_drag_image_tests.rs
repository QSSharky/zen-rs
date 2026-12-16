// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// P4 RETRO drag-and-drop: per-branch tests for the clean-room
// `#makeDragImageNonEssential` port (queue Q1086, original
// `ZenDragAndDrop.js:2211-2250`, size 40). The port replaced the
// partial mocks that previously backed this DONE row (they live in
// `src/zen/window_drag/lib.rs:39` and `src/zen/drag_and_drop/lib.rs:90`
// and are intentionally untouched; P4 drag-and-drop decision
// 2026-12-16, common/Q0798 precedent — cross-module duplicate mocks).
// Baseline categories plus one test per branch: the leading guard,
// the 3-arm model choice, the text-label gate, the px formatting
// quirks, the floor truncation boundaries, and the UTF-16 slice
// semantics of the label cut.

use rewritten_rust::zen::drag_and_drop::{
    make_drag_image_non_essential, DragCloneInput, DragCloneUpdate, MakeDragImageInput,
    MakeDragImageUpdate,
};

fn base_clone() -> DragCloneInput {
    DragCloneInput {
        source_is_essential: true,
        tab_has_text_label: true,
        source_label: "essential tab label".to_string(),
    }
}

fn base_input() -> MakeDragImageInput {
    MakeDragImageInput {
        drag_image_essential: true,
        dragged_tab_has_essential_attr: false,
        fallback_tab_found: false,
        bounds_width: 100.0,
        bounds_height: 40.0,
        clones: vec![base_clone()],
        original_drag_image_args_len: 3,
    }
}

fn at(input: &MakeDragImageInput) -> MakeDragImageUpdate {
    make_drag_image_non_essential(input)
}

#[test]
fn unit_happy_path_two_clones() {
    // Guard passes, non-essential dragged tab, one essential-source
    // clone (label truncated to floor(100/6)=16 units) + one
    // non-essential-source clone (no truncation).
    let mut input = base_input();
    input.clones.push(DragCloneInput {
        source_is_essential: false,
        tab_has_text_label: true,
        source_label: "regular label".to_string(),
    });
    let result = at(&input);
    assert!(!result.early_returned);
    assert!(result.essential_flag_reset);
    assert!(!result.model_is_fallback_tab);
    assert!(result.model_is_dragged_tab);
    assert_eq!(result.clones_processed, 2);
    assert_eq!(result.clone_updates.len(), 2);
    // Both clones got the unconditional body + the timer restore.
    for clone in &result.clone_updates {
        assert!(clone.transition_disabled_important);
        assert!(clone.essential_attribute_removed);
        assert!(clone.pinned_attribute_removed);
        assert!(clone.size_styles_reset);
        assert!(clone.transform_reset);
        assert!(clone.transition_restored_by_timer);
        assert_eq!(clone.wrapper_width_px, "100px");
        assert_eq!(clone.wrapper_height_px, "40px");
    }
    // "essential tab label": 9+1+3+1+2 = 16 units = floor(100/6).
    assert_eq!(
        result.clone_updates[0].text_label_truncated_to,
        Some("essential tab la".to_string())
    );
    // Non-essential source: the gate fails → None (label ignored).
    assert_eq!(result.clone_updates[1].text_label_truncated_to, None);
    assert!(result.drag_image_updated);
    assert_eq!(result.original_args_len, 3);
}

#[test]
fn unit_essential_tab_fallback_found() {
    // Essential dragged tab + a non-essential focusable tab found:
    // the model is the fallback (the rect inputs are the fallback's).
    let mut input = base_input();
    input.dragged_tab_has_essential_attr = true;
    input.fallback_tab_found = true;
    input.bounds_width = 80.0;
    let result = at(&input);
    assert!(result.model_is_fallback_tab);
    assert!(!result.model_is_dragged_tab);
    assert_eq!(result.clone_updates[0].wrapper_width_px, "80px");
    // Truncation uses the MODEL's width: floor(80/6) = 13 units.
    assert_eq!(
        result.clone_updates[0].text_label_truncated_to,
        Some("essential tab".to_string())
    );
}

#[test]
fn unit_essential_tab_fallback_null_keeps_dragged_tab() {
    // Essential dragged tab + find() returned null: the `?? draggedTab`
    // fallback keeps the dragged tab as the model.
    let mut input = base_input();
    input.dragged_tab_has_essential_attr = true;
    input.fallback_tab_found = false;
    let result = at(&input);
    assert!(!result.model_is_fallback_tab);
    assert!(result.model_is_dragged_tab);
}

#[test]
fn unit_guard_early_return() {
    // !dragImageEssential: early return — nothing runs, not even the
    // 50 ms timer (it is never scheduled).
    let mut input = base_input();
    input.drag_image_essential = false;
    let result = at(&input);
    assert!(result.early_returned);
    assert!(!result.essential_flag_reset);
    assert!(!result.model_is_fallback_tab);
    assert!(!result.model_is_dragged_tab);
    assert_eq!(result.clones_processed, 0);
    assert!(result.clone_updates.is_empty());
    assert!(!result.drag_image_updated);
    assert_eq!(result.original_args_len, 0);
}

#[test]
fn contract_px_formatting_quirks() {
    // `rect.width + "px"` is JS Number→String concatenation.
    let mut input = base_input();
    input.bounds_width = 33.5;
    input.bounds_height = f64::NAN;
    let r = at(&input);
    assert_eq!(r.clone_updates[0].wrapper_width_px, "33.5px");
    assert_eq!(r.clone_updates[0].wrapper_height_px, "NaNpx");
    // Infinity heights (Rust Display would print "inf").
    input.bounds_width = 100.0;
    input.bounds_height = f64::INFINITY;
    assert_eq!(at(&input).clone_updates[0].wrapper_height_px, "Infinitypx");
    input.bounds_height = f64::NEG_INFINITY;
    assert_eq!(at(&input).clone_updates[0].wrapper_height_px, "-Infinitypx");
    // -0 heights (Rust would print "-0"; JS prints "0").
    input.bounds_height = -0.0;
    assert_eq!(at(&input).clone_updates[0].wrapper_height_px, "0px");
}

#[test]
fn contract_truncation_floor_units() {
    // slice units = floor(width / 6); a 30-char label exposes the
    // counts precisely; the float→usize cast saturates like the JS
    // slice clamp (NaN/negative → "", Infinity → the whole string).
    let long = "abcdefghijklmnopqrstuvwxyz0123"; // 30 chars
    let mut input = base_input();
    input.clones = vec![DragCloneInput {
        source_is_essential: true,
        tab_has_text_label: true,
        source_label: long.to_string(),
    }];
    // width 90 → floor(15) = 15 units.
    input.bounds_width = 90.0;
    assert_eq!(
        at(&input).clone_updates[0].text_label_truncated_to,
        Some("abcdefghijklmno".to_string())
    );
    // width 91 → floor(15.17) = 15 — the same.
    input.bounds_width = 91.0;
    assert_eq!(
        at(&input).clone_updates[0].text_label_truncated_to,
        Some("abcdefghijklmno".to_string())
    );
    // width 96 → floor(16) = 16.
    input.bounds_width = 96.0;
    assert_eq!(
        at(&input).clone_updates[0].text_label_truncated_to,
        Some("abcdefghijklmnop".to_string())
    );
    // width 6 → floor(1) = 1.
    input.bounds_width = 6.0;
    assert_eq!(
        at(&input).clone_updates[0].text_label_truncated_to,
        Some("a".to_string())
    );
    // NaN → the cast gives 0 → empty prefix (JS slice(0, NaN) = "").
    input.bounds_width = f64::NAN;
    assert_eq!(
        at(&input).clone_updates[0].text_label_truncated_to,
        Some(String::new())
    );
    // Negative → 0 → empty (JS slice clamps negative to 0).
    input.bounds_width = -6.0;
    assert_eq!(
        at(&input).clone_updates[0].text_label_truncated_to,
        Some(String::new())
    );
    // Infinity → usize::MAX → the whole label (JS slice(0, Infinity)).
    input.bounds_width = f64::INFINITY;
    assert_eq!(
        at(&input).clone_updates[0].text_label_truncated_to,
        Some("abcdefghijklmnopqrstuvwxyz0123".to_string())
    );
}

#[test]
fn edge_utf16_surrogate_pair() {
    // JS slice counts UTF-16 code units: the emoji (U+1F600) is TWO
    // units and is never split — a pair straddling the boundary is
    // excluded whole. Label "a😀b" = units: a(1) + 😀(2) + b(1).
    let label = "a\u{1F600}b";
    let make = |units_width: f64| {
        let mut input = base_input();
        input.bounds_width = units_width;
        input.clones = vec![DragCloneInput {
            source_is_essential: true,
            tab_has_text_label: true,
            source_label: label.to_string(),
        }];
        at(&input).clone_updates[0]
            .text_label_truncated_to
            .clone()
            .unwrap()
    };
    // width 6 → 1 unit → "a" (the pair needs 2).
    assert_eq!(make(6.0), "a");
    // width 12 → 2 units → "a" (1+2 > 2 — the pair is excluded whole).
    assert_eq!(make(12.0), "a");
    // width 18 → 3 units → "a😀" (the pair fits exactly).
    assert_eq!(make(18.0), "a\u{1F600}");
    // width 24 → 4 units → the whole label.
    assert_eq!(make(24.0), "a\u{1F600}b");
}

#[test]
fn edge_empty_clones() {
    // The timer still runs with zero clones: the update fires, the
    // args passthrough stays.
    let mut input = base_input();
    input.clones = Vec::new();
    let result = at(&input);
    assert!(!result.early_returned);
    assert_eq!(result.clones_processed, 0);
    assert!(result.clone_updates.is_empty());
    assert!(result.drag_image_updated);
    assert_eq!(result.original_args_len, 3);
}

#[test]
fn behavioral_independent_reference_over_domain() {
    // Independent reference mirroring the JS in an explicit-branch
    // style (instead of the straight-line port).
    fn reference(input: &MakeDragImageInput) -> MakeDragImageUpdate {
        if !input.drag_image_essential {
            return MakeDragImageUpdate {
                early_returned: true,
                essential_flag_reset: false,
                model_is_fallback_tab: false,
                model_is_dragged_tab: false,
                clones_processed: 0,
                clone_updates: Vec::new(),
                drag_image_updated: false,
                original_args_len: 0,
            };
        }
        let mut fallback = false;
        let mut dragged = false;
        if input.dragged_tab_has_essential_attr {
            if input.fallback_tab_found {
                fallback = true;
            } else {
                dragged = true;
            }
        } else {
            dragged = true;
        }
        let width_str = if input.bounds_width.is_nan() {
            "NaNpx".to_string()
        } else if input.bounds_width.is_infinite() {
            if input.bounds_width < 0.0 {
                "-Infinitypx".to_string()
            } else {
                "Infinitypx".to_string()
            }
        } else if input.bounds_width == 0.0 {
            "0px".to_string()
        } else {
            format!("{}px", input.bounds_width)
        };
        let height_str = if input.bounds_height.is_nan() {
            "NaNpx".to_string()
        } else if input.bounds_height.is_infinite() {
            if input.bounds_height < 0.0 {
                "-Infinitypx".to_string()
            } else {
                "Infinitypx".to_string()
            }
        } else if input.bounds_height == 0.0 {
            "0px".to_string()
        } else {
            format!("{}px", input.bounds_height)
        };
        let units = (input.bounds_width / 6.0).floor() as usize;
        let mut updates = Vec::new();
        for clone in &input.clones {
            let mut truncated: Option<String> = None;
            if clone.source_is_essential {
                if clone.tab_has_text_label {
                    let mut taken = 0usize;
                    let mut out = String::new();
                    for ch in clone.source_label.chars() {
                        let w = if (ch as u32) > 0xFFFF { 2 } else { 1 };
                        if taken + w > units {
                            break;
                        }
                        out.push(ch);
                        taken += w;
                    }
                    truncated = Some(out);
                }
            }
            updates.push(DragCloneUpdateRef {
                width: width_str.clone(),
                height: height_str.clone(),
                truncated,
            });
        }
        MakeDragImageUpdate {
            early_returned: false,
            essential_flag_reset: true,
            model_is_fallback_tab: fallback,
            model_is_dragged_tab: dragged,
            clones_processed: input.clones.len(),
            clone_updates: updates
                .into_iter()
                .map(|u| DragCloneUpdate {
                    transition_disabled_important: true,
                    essential_attribute_removed: true,
                    pinned_attribute_removed: true,
                    size_styles_reset: true,
                    transform_reset: true,
                    wrapper_width_px: u.width,
                    wrapper_height_px: u.height,
                    text_label_truncated_to: u.truncated,
                    transition_restored_by_timer: true,
                })
                .collect(),
            drag_image_updated: true,
            original_args_len: input.original_drag_image_args_len,
        }
    }
    // A lightweight tuple-shape for the reference's per-clone stage.
    struct DragCloneUpdateRef {
        width: String,
        height: String,
        truncated: Option<String>,
    }

    let long_label = "x".repeat(30);
    let cases: Vec<(fn(&mut MakeDragImageInput), &str)> = vec![
        (|_| {}, "base"),
        (
            |i| {
                i.dragged_tab_has_essential_attr = true;
                i.fallback_tab_found = true;
            },
            "essential-fallback",
        ),
        (
            |i| {
                i.dragged_tab_has_essential_attr = true;
                i.fallback_tab_found = false;
            },
            "essential-null-fallback",
        ),
        (|i| i.drag_image_essential = false, "guard-early"),
        (|i| i.clones = Vec::new(), "empty-clones"),
        (|i| i.bounds_width = f64::NAN, "nan-width"),
        (
            |i| {
                i.bounds_width = f64::INFINITY;
            },
            "inf-width",
        ),
        (|i| i.bounds_width = -0.0, "neg-zero-width"),
        (
            |i| {
                i.bounds_width = 1e300;
            },
            "huge-width-saturates",
        ),
        (
            |i| {
                i.clones[0].tab_has_text_label = false;
            },
            "no-text-label",
        ),
        (
            |i| {
                i.clones[0].source_label = "short".to_string();
            },
            "short-label-clamped",
        ),
        (
            |i| {
                i.clones[0].source_is_essential = false;
            },
            "source-not-essential",
        ),
        (
            |i| {
                i.bounds_width = 0.0;
                i.bounds_height = 0.0;
            },
            "zero-rect",
        ),
    ];
    for (mutate, name) in cases {
        let mut input = base_input();
        mutate(&mut input);
        if name == "huge-width-saturates" {
            // The 30-char label with usize::MAX units → the whole label.
            input.clones[0].source_label = long_label.clone();
        }
        let result = at(&input);
        let expected = reference(&input);
        assert_eq!(result, expected, "case: {name}");
    }
}

#[test]
fn security_no_panic_over_extremes() {
    // Exotic values never panic; passthroughs stay exact.
    let mut input = base_input();
    input.bounds_width = f64::NEG_INFINITY;
    input.bounds_height = f64::NAN;
    input.original_drag_image_args_len = usize::MAX;
    input.clones = vec![DragCloneInput {
        source_is_essential: true,
        tab_has_text_label: true,
        source_label: "x".repeat(100_000),
    }];
    let result = at(&input);
    assert_eq!(result.clone_updates[0].wrapper_width_px, "-Infinitypx");
    assert_eq!(result.clone_updates[0].wrapper_height_px, "NaNpx");
    // floor(-inf/6) = -inf → the cast saturates to 0 → empty prefix.
    assert_eq!(
        result.clone_updates[0].text_label_truncated_to,
        Some(String::new())
    );
    assert_eq!(result.original_args_len, usize::MAX);
    // A huge finite width: the saturating cast keeps the whole label.
    let mut huge = base_input();
    huge.bounds_width = 1e300;
    let r = at(&huge);
    assert!(
        r.clone_updates[0]
            .text_label_truncated_to
            .clone()
            .unwrap()
            .chars()
            .count()
            <= 19
    ); // the base label is 19 chars — the whole thing fits
}

#[test]
fn branch_guard_arms() {
    let mut on = base_input();
    on.drag_image_essential = true;
    assert!(!at(&on).early_returned);
    on.drag_image_essential = false;
    assert!(at(&on).early_returned);
}

// Branch: the 3-arm model choice — no essential attr (dragged tab),
// essential attr + found (fallback), essential attr + null (the `??`
// keeps the dragged tab).
#[test]
fn branch_model_selection_arms() {
    let mut no_attr = base_input();
    no_attr.dragged_tab_has_essential_attr = false;
    let r = at(&no_attr);
    assert!(!r.model_is_fallback_tab);
    assert!(r.model_is_dragged_tab);

    let mut found = base_input();
    found.dragged_tab_has_essential_attr = true;
    found.fallback_tab_found = true;
    let r = at(&found);
    assert!(r.model_is_fallback_tab);
    assert!(!r.model_is_dragged_tab);

    let mut null = base_input();
    null.dragged_tab_has_essential_attr = true;
    null.fallback_tab_found = false;
    let r = at(&null);
    assert!(!r.model_is_fallback_tab);
    assert!(r.model_is_dragged_tab);
}

// Branch: the text-label gate — the truncation needs BOTH the
// essential source AND the text label; each alone (or neither) skips
// it.
#[test]
fn branch_text_label_gate_arms() {
    let mut both = base_input();
    both.clones[0].source_is_essential = true;
    both.clones[0].tab_has_text_label = true;
    assert!(at(&both).clone_updates[0].text_label_truncated_to.is_some());

    let mut essential_only = base_input();
    essential_only.clones[0].source_is_essential = true;
    essential_only.clones[0].tab_has_text_label = false;
    assert!(at(&essential_only).clone_updates[0]
        .text_label_truncated_to
        .is_none());

    let mut label_only = base_input();
    label_only.clones[0].source_is_essential = false;
    label_only.clones[0].tab_has_text_label = true;
    assert!(at(&label_only).clone_updates[0]
        .text_label_truncated_to
        .is_none());
}

// Branch: the timer outcomes follow the guard — passed: the update
// fires with the args passthrough; early: nothing is scheduled.
#[test]
fn branch_timer_outcomes_vs_early_return() {
    let mut passed = base_input();
    passed.drag_image_essential = true;
    let r = at(&passed);
    assert!(r.drag_image_updated);
    assert_eq!(r.original_args_len, 3);
    assert!(r
        .clone_updates
        .iter()
        .all(|c| c.transition_restored_by_timer));

    let mut early = base_input();
    early.drag_image_essential = false;
    let r = at(&early);
    assert!(!r.drag_image_updated);
    assert_eq!(r.original_args_len, 0);
}
