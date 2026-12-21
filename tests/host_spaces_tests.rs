// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Integration-phase LAYER 2 tests — adapter family 3: the SPACES
// seams (src/host/spaces.rs). The adapters SERVE recorded oracle
// facts as the closures the ZenGradientGenerator-family ports take;
// these tests witness the wiring END-TO-END: adapter facts -> DONE
// port -> recorded/expected observable. Witness pins: the probe files
// (b089/b092/b093/b094/b096/b097) are gone from /tmp, but every pin
// they established is recorded in the port doc-comments (the mission
// canon — probes leave their numbers behind); the chain-witness tests
// recompute expectations through the DONE ports themselves.

use std::cell::Cell;
use std::collections::HashMap;

use rewritten_rust::host::spaces::{
    Action, ActionRecorder, ColorFacts, MediaFacts, NativeAccent, PanelTimer, WorkspaceFacts,
};
use rewritten_rust::zen::spaces::color_compositing::blend_colors;
use rewritten_rust::zen::spaces::theme_values::get_toolbar_modified_base_raw;
use rewritten_rust::zen::spaces::{
    color_to_rgb, get_most_dominant_color, handle_panel_close, handle_panel_open,
    invalidate_gradient_cache, is_mica, media_query, open_theme_picker_for_workspace,
    recalculate_dots, resolve_system_accent_color, workspace_being_edited, GradientColor,
    GradientColorValue, Workspace, K_MICA_QUERY,
};

fn ws(uuid: &str, tab: usize) -> Workspace {
    Workspace {
        uuid: uuid.to_string(),
        container_tab_id: tab,
    }
}

fn gc(css: &str) -> GradientColor {
    GradientColor {
        c: GradientColorValue::Css(css.to_string()),
        is_primary: false,
        is_custom: false,
        algorithm: String::new(),
        lightness: 50.0,
    }
}

fn gc_primary(css: &str) -> GradientColor {
    GradientColor {
        c: GradientColorValue::Css(css.to_string()),
        is_primary: true,
        ..gc(css)
    }
}

fn gc_rgb(rgb: [f64; 3], primary: bool) -> GradientColor {
    GradientColor {
        c: GradientColorValue::Rgb(rgb),
        is_primary: primary,
        ..gc("")
    }
}

// --- A. COLOR FACTS ----------------------------------------------------

#[test]
fn color_facts_serves_recorded_falsy_and_unknown() {
    let mut facts = ColorFacts::new();
    facts.record_rgba("#a85f3d", Some([168.0, 95.0, 61.0]));
    facts.record_rgba("AccentColor", None); // the recorded falsy leg
    let seam = facts.color_to_rgba_seam();
    assert_eq!(seam("#a85f3d"), Some([168.0, 95.0, 61.0]));
    assert_eq!(seam("AccentColor"), None, "recorded falsy ≡ None");
    assert_eq!(seam("unknown://x"), None, "unknown → None (trace gap)");
}

#[test]
fn color_to_rgb_wiring_css_hit_and_triple_passthrough() {
    // The theme_structure.rs:251 documented wiring pattern: DONE
    // color_to_rgb (Q2462) over the FFI facts. Probe C1/C4 pins: the
    // Css leg passes the c STRING verbatim (1 seam call); the Rgb
    // leg NEVER consults the seam (0 calls).
    let mut facts = ColorFacts::new();
    facts.record_rgba("#a85f3d", Some([168.0, 95.0, 61.0]));
    let calls = Cell::new(0u32);
    let base = facts.color_to_rgba_seam();
    let counting = |s: &str| {
        calls.set(calls.get() + 1);
        base(s)
    };
    let out = color_to_rgb(&gc("#a85f3d"), &counting);
    assert_eq!(out, [168.0, 95.0, 61.0]);
    assert_eq!(calls.get(), 1, "seam hit passes the c STRING verbatim (C4)");
    let out2 = color_to_rgb(&gc_rgb([7.0, 8.0, 9.0], false), &counting);
    assert_eq!(out2, [7.0, 8.0, 9.0], "Rgb passthrough");
    assert_eq!(calls.get(), 1, "seam NEVER called for triples (C1)");
}

#[test]
fn resolve_system_accent_end_to_end() {
    // b093 R1/R2/R3 pins (recorded in accent_color.rs:21-26): the
    // seam receives the NAME "AccentColor" verbatim; Some → the
    // triple passthrough; falsy → [0,0,0].
    let mut facts = ColorFacts::new();
    facts.record_rgba("AccentColor", Some([10.0, 20.0, 30.0]));
    assert_eq!(
        resolve_system_accent_color(&facts.color_to_rgba_seam()),
        [10.0, 20.0, 30.0],
        "R1 — NAME verbatim, triple passthrough"
    );
    let empty = ColorFacts::new();
    assert_eq!(
        resolve_system_accent_color(&empty.color_to_rgba_seam()),
        [0.0, 0.0, 0.0],
        "R2/R3 — falsy → [0,0,0]"
    );
}

// --- B. NATIVE ACCENT ---------------------------------------------------

#[test]
fn native_accent_hex_light_cache_and_invalidate() {
    // b097 E1/E3/W1 pins (accent_color.rs:58-75): the hex branch is
    // hex_to_rgb VERBATIM (B087); light path [...rgb]; a cache HIT
    // returns the equal value; invalidate → recompute (idempotent).
    let facts = ColorFacts::new();
    let accent = NativeAccent::new("#ff8000", false, false, facts);
    let first = accent.resolve();
    assert_eq!(first, [255.0, 128.0, 0.0], "hex branch verbatim");
    assert_eq!(
        accent.resolve(),
        first,
        "cache hit — fresh but equal (E1/W1)"
    );
    accent.invalidate();
    assert_eq!(
        accent.resolve(),
        first,
        "recompute after invalidate — equal (Q2497 idempotent)"
    );
}

#[test]
fn native_accent_accent_branch_dark_chain_witness() {
    // b097 E2/E2d pins (accent_color.rs:66-69): the AccentColor
    // sentinel — resolve seam + base-raw slice(0,3) + blend p=80
    // (dark), then the dark path blend p=40 of the CACHED value.
    // Chain-witness: the expectation recomputes through the DONE
    // ports (blend_colors B084, get_toolbar_modified_base_raw B083)
    // from the SAME inputs the adapter supplies.
    let mut facts = ColorFacts::new();
    facts.record_rgba("AccentColor", Some([10.0, 20.0, 30.0]));
    let accent = NativeAccent::new("AccentColor", true, false, facts);
    let base = get_toolbar_modified_base_raw(false, true);
    let inner = blend_colors([10.0, 20.0, 30.0], [base[0], base[1], base[2]], 80.0);
    let expected = blend_colors(inner, [0.0, 0.0, 0.0], 40.0);
    assert_eq!(accent.resolve(), expected, "E2/E2d — the dark-path wiring");
    assert_eq!(accent.resolve(), expected, "the cache hit leg (E1)");
}

// --- C. MEDIA FACTS ------------------------------------------------------

#[test]
fn media_facts_is_mica_true_and_false() {
    // b089 pins (media_queries.rs:26-28): the VERBATIM K_MICA_QUERY
    // domain; both matches variants.
    let mut facts = MediaFacts::new();
    facts.record_matches(K_MICA_QUERY, true);
    let mut cache = HashMap::new();
    assert!(
        is_mica(&mut cache, &facts.match_media_seam()),
        "true variant"
    );
    facts.record_matches(K_MICA_QUERY, false);
    let mut cache2 = HashMap::new();
    assert!(
        !is_mica(&mut cache2, &facts.match_media_seam()),
        "false variant"
    );
}

#[test]
fn media_facts_cache_hit_and_unknown_query() {
    // b089 pins: matchMedia fires ONCE per distinct query (the cache
    // hit); the unknown query yields matches=false (RECORDED
    // simplification — the trace defines the domain).
    let mut facts = MediaFacts::new();
    facts.record_matches(K_MICA_QUERY, true);
    let calls = Cell::new(0u32);
    let base = facts.match_media_seam();
    let counting = |q: &str| {
        calls.set(calls.get() + 1);
        base(q)
    };
    let mut cache = HashMap::new();
    assert!(is_mica(&mut cache, &counting));
    assert!(is_mica(&mut cache, &counting));
    assert_eq!(calls.get(), 1, "cache hit — once per distinct query");
    let mut cache2 = HashMap::new();
    let list = media_query(&mut cache2, &facts.match_media_seam(), "((unknown-query))");
    assert!(!list.matches, "unknown query → false");
}

// --- D. WORKSPACE FACTS --------------------------------------------------

#[test]
fn workspace_from_id_seam_hit_miss_null() {
    let mut facts = WorkspaceFacts::new();
    facts.record_workspace(ws("w-1", 3));
    let seam = facts.from_id_seam();
    assert_eq!(seam(Some("w-1")).map(|w| w.uuid), Some("w-1".to_string()));
    assert_eq!(seam(Some("ghost")), None, "miss → None");
    assert_eq!(seam(None), None, "null id → None");
}

#[test]
fn workspace_being_edited_laziness() {
    // b092 W1-W4 pins (picker_actions.rs:172-177): the from_id hit
    // NEVER calls the fallback (LAZINESS); a miss calls it exactly
    // once; both miss → None.
    let mut facts = WorkspaceFacts::new();
    facts.record_workspace(ws("w-1", 3));
    facts.set_active(ws("w-active", 9));
    let active_calls = Cell::new(0u32);
    let base = facts.active_seam();
    let counting = || {
        active_calls.set(active_calls.get() + 1);
        base()
    };
    let hit = workspace_being_edited(&Some("w-1".to_string()), &facts.from_id_seam(), &counting);
    assert_eq!(hit.map(|w| w.uuid), Some("w-1".to_string()));
    assert_eq!(active_calls.get(), 0, "LAZINESS — fallback never called");
    let miss = workspace_being_edited(&Some("ghost".to_string()), &facts.from_id_seam(), &counting);
    assert_eq!(miss.map(|w| w.uuid), Some("w-active".to_string()));
    assert_eq!(active_calls.get(), 1, "the fallback fired exactly once");
    // Both miss → None (W4): a fresh EMPTY table (the fallback there
    // yields None — the ?? chain exhausts).
    let empty_facts = WorkspaceFacts::new();
    let none = workspace_being_edited(
        &None,
        &empty_facts.from_id_seam(),
        &empty_facts.active_seam(),
    );
    assert_eq!(none, None, "both miss → None (W4)");
}

#[test]
#[should_panic(expected = "ambient contract")]
fn workspace_active_direct_seam_absent_panics() {
    // The AMBIENT CONTRACT (picker_actions.rs:119-122): a missing
    // active fact at panel-close mirrors the JS TypeError domain —
    // the harness records the failure (expect WITH msg, no bare unwrap).
    let facts = WorkspaceFacts::new();
    let seam = facts.active_direct_seam();
    let _ = seam();
}

// --- E. ACTION RECORDER ---------------------------------------------------

#[test]
fn recalculate_dots_order_and_verbatim_arg() {
    // b089 pins (picker_actions.rs:52-55): call-count = color count,
    // ORDER preserved, the second arg VERBATIM true; empty → zero.
    let rec = ActionRecorder::new();
    let colors = vec![gc("#c1"), gc("#c2"), gc("#c3")];
    recalculate_dots(&colors, &rec.create_dot_seam());
    let actions = rec.actions();
    assert_eq!(actions.len(), 3, "call-count = color count");
    for (i, action) in actions.iter().enumerate() {
        match action {
            Action::CreateDot {
                color,
                from_workspace,
            } => {
                assert_eq!(color, &colors[i], "ORDER preserved");
                assert!(*from_workspace, "VERBATIM true (Q2503)");
            }
            other => panic!("expected CreateDot, got {other:?}"),
        }
    }
    rec.clear();
    recalculate_dots(&[], &rec.create_dot_seam());
    assert!(rec.actions().is_empty(), "empty → zero calls (no crash)");
}

#[test]
fn handle_panel_open_records_sync_then_timer() {
    // b089 pins (picker_actions.rs:69-72): init fires SYNCHRONOUSLY
    // FIRST; the timer registers with the VERBATIM 200; the update
    // leg is deferred — the caller fires it (the port-test fake-timer
    // pattern, zen_spaces_handle_panel_open_tests.rs:28).
    let rec = ActionRecorder::new();
    let timer = PanelTimer::new();
    handle_panel_open(
        &rec.init_theme_picker_seam(),
        &rec.update_open_seam(),
        &timer.set_timeout_seam(),
    );
    assert_eq!(
        rec.actions(),
        vec![Action::InitThemePicker],
        "sync leg only"
    );
    assert_eq!(timer.scheduled(), vec![200], "delay VERBATIM 200");
    rec.update_open_seam()(); // the caller fires the deferred leg
    assert_eq!(
        rec.actions(),
        vec![Action::InitThemePicker, Action::UpdateCurrentWorkspaceOpen],
        "the deferred order"
    );
}

#[test]
fn handle_panel_close_truthy_full_sequence() {
    // b096 P3/P6/P7 pins (picker_actions.rs:92-107): truthy updated →
    // update(false) VERBATIM; the order null-write → setAttribute →
    // getActiveWorkspace → onWorkspaceChange; the editing id nulls.
    let rec = ActionRecorder::new();
    let mut facts = WorkspaceFacts::new();
    let active = ws("w-active", 7);
    facts.set_active(active.clone());
    let mut editing = Some("w-1".to_string());
    handle_panel_close(
        true,
        &mut editing,
        &rec.update_bool_seam(),
        &rec.uninit_theme_picker_seam(),
        &rec.panel_set_attribute_seam(),
        &facts.active_direct_seam(),
        &rec.on_workspace_change_seam(),
    );
    assert_eq!(
        rec.actions(),
        vec![
            Action::UpdateCurrentWorkspace { skip_save: false },
            Action::UninitThemePicker,
            Action::PanelSetAttribute {
                name: "hidepopovertail".to_string(),
                value: "true".to_string(),
            },
            Action::WorkspaceChanged { workspace: active },
        ],
        "the P6/P7 order with the VERBATIM literals"
    );
    assert_eq!(editing, None, "the null-write leg");
}

#[test]
fn handle_panel_close_falsy_updated_and_empty_id() {
    // b096 P1/P2/P4/P5/P10 pins (picker_actions.rs:93-107): falsy
    // updated → the update leg SKIPPED; uninit UNCONDITIONAL; the
    // "" editing id is JS-FALSY → the block SKIPPED, the field NOT
    // overwritten (a naive is_some() diverges — P5 QUIRK).
    let rec = ActionRecorder::new();
    let mut facts = WorkspaceFacts::new();
    facts.set_active(ws("w-active", 7));
    let mut editing = Some(String::new());
    handle_panel_close(
        false,
        &mut editing,
        &rec.update_bool_seam(),
        &rec.uninit_theme_picker_seam(),
        &rec.panel_set_attribute_seam(),
        &facts.active_direct_seam(),
        &rec.on_workspace_change_seam(),
    );
    assert_eq!(
        rec.actions(),
        vec![Action::UninitThemePicker],
        "update skipped; uninit unconditional"
    );
    assert_eq!(
        editing,
        Some(String::new()),
        "empty id falsy — field NOT overwritten (P5)"
    );
}

#[test]
fn open_theme_picker_records_state_change_remove_popup() {
    // b094 P1-P8 pins (picker_actions.rs:218-231): the uuid VERBATIM;
    // the order state → change → removeAttribute → openPopup; the
    // literals "hidepopovertail" / "bottomleft topleft" VERBATIM.
    let rec = ActionRecorder::new();
    let mut editing = None;
    let w = ws("w-1", 3);
    open_theme_picker_for_workspace(
        &mut editing,
        &w,
        &rec.on_workspace_change_seam(),
        &rec.panel_remove_attribute_seam(),
        &rec.open_popup_seam(),
    );
    assert_eq!(
        rec.actions(),
        vec![
            Action::WorkspaceChanged {
                workspace: w.clone()
            },
            Action::PanelRemoveAttribute {
                name: "hidepopovertail".to_string(),
            },
            Action::OpenPopup {
                position: "bottomleft topleft".to_string(),
            },
        ],
        "the P5 order with the VERBATIM literals"
    );
    assert_eq!(editing, Some("w-1".to_string()), "the uuid VERBATIM (P1)");
}

#[test]
fn invalidate_gradient_cache_removes_and_notifies() {
    // b092 I1-I3 pins (picker_actions.rs:193-198): an existing key is
    // REMOVED; the notify fires REGARDLESS of key presence (the
    // element-existence check lives at the seam boundary).
    let rec = ActionRecorder::new();
    let mut cache: HashMap<String, String> =
        [("u1".to_string(), "g1".to_string())].into_iter().collect();
    invalidate_gradient_cache(&mut cache, "u1", &rec.on_gradient_cache_changed_seam());
    assert!(cache.is_empty(), "existing key REMOVED (I1)");
    assert_eq!(
        rec.actions(),
        vec![Action::GradientCacheChanged {
            uuid: "u1".to_string()
        }]
    );
    rec.clear();
    invalidate_gradient_cache(&mut cache, "ghost", &rec.on_gradient_cache_changed_seam());
    assert_eq!(
        rec.actions(),
        vec![Action::GradientCacheChanged {
            uuid: "ghost".to_string()
        }],
        "notify fires REGARDLESS (I2/I3)"
    );
}

// --- wiring across families ----------------------------------------------

#[test]
fn get_most_dominant_color_with_native_accent_wiring() {
    // theme_structure.rs:163-185 pins: a Css primary → the NATIVE
    // accent resolver; an Rgb primary → the triple passthrough;
    // empty → None (the seam never fires). The native leg is a
    // chain-witness through the DONE ports (light path: blend p=50
    // over the base-raw slice).
    let mut facts = ColorFacts::new();
    facts.record_rgba("AccentColor", Some([10.0, 20.0, 30.0]));
    let accent = NativeAccent::new("AccentColor", false, false, facts);
    let base = get_toolbar_modified_base_raw(false, false);
    let expected = blend_colors([10.0, 20.0, 30.0], [base[0], base[1], base[2]], 50.0);
    let out = get_most_dominant_color(&[gc_primary("#a85f3d")], &accent.native_accent_seam());
    assert_eq!(out, Some(expected), "Css primary → the native triple");
    let rgb_out = get_most_dominant_color(
        &[gc_rgb([1.0, 2.0, 3.0], true)],
        &accent.native_accent_seam(),
    );
    assert_eq!(rgb_out, Some([1.0, 2.0, 3.0]), "Rgb primary → passthrough");
    let empty_out = get_most_dominant_color(&[], &accent.native_accent_seam());
    assert_eq!(empty_out, None, "empty → None (undefined passthrough)");
}
