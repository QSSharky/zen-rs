// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
use super::*;

#[test]
fn test_is_safe_shared_selector() {
    let manager = ZenBoostsManager::new();
    assert!(manager.is_safe_shared_selector(".class"));
    assert!(!manager.is_safe_shared_selector(""));
    assert!(!manager.is_safe_shared_selector("{selector}"));
}

#[test]
fn test_read_boost_data_success() {
    let data = serde_json::json!({
        "color_enabled": true,
        "auto_theme": false,
        "smart_invert": true,
        "hue_deg": 180.0,
        "saturation": 1.0,
        "brightness": 1.0,
        "contrast": 1.0,
        "complementary_rotation": 0.0,
        "style_sheet": "body { color: red; }"
    });
    let result = ZenBoostsManager::read_boost_data(&data);
    assert!(result.is_ok());
    let boost = result.unwrap();
    assert!(boost.color_enabled);
    assert_eq!(boost.hue_deg, 180.0);
}

#[test]
fn test_read_boost_data_failure() {
    let data = serde_json::json!({
        "color_enabled": "not_a_bool"
    });
    let result = ZenBoostsManager::read_boost_data(&data);
    assert!(result.is_err());
}

// B026 units: Q0577 `cancelSelect`, Q0643 `cancelZap`, Q0642 `forEach`
// (dissolve admission rule).

#[test]
fn test_cancel_select_dispatches_selecting_once() {
    let mut seen: Vec<String> = Vec::new();
    cancel_select(|state| seen.push(state.to_string()));
    assert_eq!(seen, vec!["selecting".to_string()]);
    // The pinned observation value itself (STATES.SELECTING, :24).
    assert_eq!(STATE_SELECTING, "selecting");
}

#[test]
fn test_cancel_zap_dispatches_selecting_once() {
    let mut seen: Vec<String> = Vec::new();
    cancel_zap(|state| seen.push(state.to_string()));
    assert_eq!(seen, vec!["selecting".to_string()]);
}

#[test]
fn test_for_each_admits_first_pool_in_document_order() {
    let mut admitted: Vec<usize> = Vec::new();
    for_each(10, 5, |index| admitted.push(index));
    assert_eq!(admitted, vec![0, 1, 2, 3, 4]);
}

#[test]
fn test_for_each_pool_larger_than_count_admits_all() {
    let mut admitted: Vec<usize> = Vec::new();
    for_each(3, 5, |index| admitted.push(index));
    assert_eq!(admitted, vec![0, 1, 2]);
}

#[test]
fn test_for_each_edges() {
    let mut admitted: Vec<usize> = Vec::new();
    // Empty NodeList: nothing admitted.
    for_each(0, 5, |index| admitted.push(index));
    assert!(admitted.is_empty());
    // Zero pool: nothing admitted (counter 0 >= 0 skips every element).
    for_each(7, 0, |index| admitted.push(index));
    assert!(admitted.is_empty());
    // Equal count and pool: all admitted, in order.
    for_each(4, 4, |index| admitted.push(index));
    assert_eq!(admitted, vec![0, 1, 2, 3]);
}

// B027 (Q0436): signatureMouseUp (ZenBoostShareDialog.mjs:416-419) —
// both observed fields reset: currentSignaturePath → null (None),
// points → [] (empty).

#[test]
fn test_signature_mouse_up_resets_both_fields() {
    let mut state = SignatureState {
        current_signature_path: Some(SignaturePath),
        points: vec![SignaturePoint, SignaturePoint],
    };
    signature_mouse_up(&mut state);
    assert!(state.current_signature_path.is_none());
    assert!(state.points.is_empty());
}

#[test]
fn test_signature_mouse_up_on_empty_state_stays_empty() {
    // Edge: already-clean state — no panic, observable contract holds.
    let mut state = SignatureState::default();
    signature_mouse_up(&mut state);
    assert!(state.current_signature_path.is_none());
    assert!(state.points.is_empty());
}

// B027 (Q0469): onPickerButtonPressed (ZenBoostsEditor.mjs:616-619) —
// exact query literal, query dispatched BEFORE focus, each once.

#[test]
fn test_on_picker_button_pressed_literal_and_order() {
    // RefCell: both injected closures capture the SAME log (see the
    // settings-side B027 test for the borrow rationale).
    let log = std::cell::RefCell::new(Vec::new());
    on_picker_button_pressed(
        |message| log.borrow_mut().push(message.to_string()),
        || log.borrow_mut().push("focus".to_string()),
    );
    assert_eq!(
        *log.borrow(),
        vec!["ZenBoost:TogglePickerMode".to_string(), "focus".to_string()]
    );
    // The pinned literal matches the observed string (:617).
    assert_eq!(PICKER_MODE_TOGGLE_QUERY, "ZenBoost:TogglePickerMode");
}

// B027 (Q0502): onFontButtonClick (ZenBoostsEditor.mjs:1403-1406) —
// the `?? ""` fallback: collapsed-None chain → "", Some(s) → s, and
// Some("") is PRESERVED (`??` does not fire on empty string).

#[test]
fn test_on_font_button_click_null_chain_falls_back_to_empty() {
    let event = FontClickEvent;
    let mut received = String::new();
    on_font_button_click(&event, |_| None, |font| received = font.to_string());
    assert_eq!(received, "");
}

#[test]
fn test_on_font_button_click_present_value_passes_through() {
    let event = FontClickEvent;
    let mut received = String::new();
    on_font_button_click(&event, |_| Some("Fira Sans".to_string()), |font| {
        received = font.to_string()
    });
    assert_eq!(received, "Fira Sans");
}

#[test]
fn test_on_font_button_click_empty_attribute_preserved() {
    // Boundary: an empty attribute value is Some("") — `??` must NOT
    // replace it; the dispatch receives the empty string unchanged.
    let event = FontClickEvent;
    let mut received = String::new();
    on_font_button_click(&event, |_| Some(String::new()), |font| {
        received = font.to_string()
    });
    assert_eq!(received, "");
}

// ---------------------------------------------------------------------------
// B033 — zap bar / dissolve / overlay / child positions
// ---------------------------------------------------------------------------

#[test]
fn test_unhover_message_literal_is_pinned() {
    // Observed constant `ZenZapBar.mjs:72` — pinned verbatim.
    assert_eq!(ZEN_BOOST_ZAP_BAR_UNHOVER_MESSAGE, "ZenBoost:ZapBarUnhover");
}

#[test]
fn test_on_unhover_resets_index_and_sends_once() {
    // Observed body `ZenZapBar.mjs:70-73`: `this._hoveredIndex = -1;
    // this.#send("ZenBoost:ZapBarUnhover");` — reset then one dispatch
    // (statement order is fixed in the model body; the observable effects
    // are the final state and the single dispatch).
    let mut state = ZapBarState { hovered_index: 7 };
    let log = std::cell::RefCell::new(Vec::<String>::new());
    on_unhover(&mut state, |message| {
        log.borrow_mut().push(message.to_string());
    });
    assert_eq!(*log.borrow(), vec!["ZenBoost:ZapBarUnhover".to_string()]);
    assert_eq!(state.hovered_index, -1);
}

#[test]
fn test_on_unhover_overwrites_any_hovered_index() {
    // Any non-`-1` observed index (set by `#onHover`, Q0604) is reset.
    let mut state = ZapBarState { hovered_index: 0 };
    on_unhover(&mut state, |_| {});
    assert_eq!(state.hovered_index, -1);
}

#[test]
fn test_on_unhover_already_reset_still_sends() {
    // Edge: no guard observed — even when the index is already `-1` the
    // message is dispatched exactly once (the body runs unconditionally).
    let mut state = ZapBarState { hovered_index: -1 };
    let count = std::cell::Cell::new(0usize);
    on_unhover(&mut state, |_| count.set(count.get() + 1));
    assert_eq!(count.get(), 1);
    assert_eq!(state.hovered_index, -1);
}

#[test]
fn test_set_uniform1f_order_and_passthrough() {
    // Observed body `ZenZapDissolve.sys.mjs:451-454`: location lookup
    // first, then one `uniform1f` dispatch with the located value,
    // unchanged; each injected call happens exactly once.
    let log = std::cell::RefCell::new(Vec::<String>::new());
    set_uniform1f(
        "u_AnimationDuration",
        0.25,
        |name| {
            log.borrow_mut().push(format!("get:{name}"));
            UniformLocation
        },
        |_, value| {
            log.borrow_mut().push(format!("uniform:{value}"));
        },
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "get:u_AnimationDuration".to_string(),
            "uniform:0.25".to_string()
        ]
    );
}

#[test]
fn test_set_uniform1f_extreme_values_bit_identical() {
    // Value forwarding is bit-exact, including the edge f64s (the WebGL
    // float32 conversion is deliberately NOT modeled — recorded divergence
    // risk, `mix1` precedent). NaN is forwarded bit-identically (its
    // equality would fail; the bits do not).
    let cases: &[f64] = &[
        f64::MAX,
        f64::MIN,
        -0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MIN_POSITIVE,
        f64::EPSILON,
        1.0 / 3.0,
        f64::NAN,
    ];
    for &value in cases {
        let log = std::cell::RefCell::new(Vec::<u64>::new());
        set_uniform1f("u_X", value, |_| UniformLocation, |_, received| {
            log.borrow_mut().push(received.to_bits());
        });
        assert_eq!(log.borrow()[0], value.to_bits(), "value {value:?}");
    }
}

#[test]
fn test_set_uniform1f_empty_name_forwarded() {
    // Boundary: no guard on `name` observed — an empty name is looked up
    // and dispatched unchanged (order: lookup before dispatch).
    let log = std::cell::RefCell::new(Vec::<String>::new());
    set_uniform1f(
        "",
        1.0,
        |name| {
            log.borrow_mut().push(format!("get[{name}]"));
            UniformLocation
        },
        |_, _| log.borrow_mut().push("uniform".to_string()),
    );
    assert_eq!(
        *log.borrow(),
        vec!["get[]".to_string(), "uniform".to_string()]
    );
}

#[test]
fn test_on_zap_update_order_and_topic() {
    // Observed body `ZenZapOverlayChild.sys.mjs:106-109`: list refresh
    // first, then one notification under the fixed topic `"zap-list-update"`.
    let log = std::cell::RefCell::new(Vec::<String>::new());
    on_zap_update(
        || log.borrow_mut().push("update".to_string()),
        |topic| log.borrow_mut().push(format!("notify:{topic}")),
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "update".to_string(),
            "notify:zap-list-update".to_string()
        ]
    );
}

#[test]
fn test_on_zap_update_dispatches_each_exactly_once() {
    let updates = std::cell::Cell::new(0usize);
    let notifies = std::cell::Cell::new(0usize);
    on_zap_update(
        || updates.set(updates.get() + 1),
        |_| notifies.set(notifies.get() + 1),
    );
    assert_eq!(updates.get(), 1);
    assert_eq!(notifies.get(), 1);
}

#[test]
fn test_end_zap_preview_order_and_once() {
    // Observed body `ZenZapOverlayChild.sys.mjs:211-214`: re-show first,
    // then highlight removal; no guard, each exactly once.
    let log = std::cell::RefCell::new(Vec::<String>::new());
    end_zap_preview(
        || log.borrow_mut().push("hide".to_string()),
        || log.borrow_mut().push("highlight".to_string()),
    );
    assert_eq!(
        *log.borrow(),
        vec!["hide".to_string(), "highlight".to_string()]
    );
}

#[test]
fn test_host_without_port_strips_port() {
    // `host?.split(":")[0]` — the substring before the FIRST colon.
    assert_eq!(
        host_without_port(Some("example.com:8080")),
        Some("example.com")
    );
    assert_eq!(host_without_port(Some("a:b:c")), Some("a"));
    assert_eq!(host_without_port(Some(":8080")), Some(""));
}

#[test]
fn test_host_without_port_no_colon_unchanged() {
    // No colon: `split(":")` yields `[host]`, so `[0]` is the whole host;
    // the empty host yields the empty string (not None).
    assert_eq!(host_without_port(Some("example.com")), Some("example.com"));
    assert_eq!(host_without_port(Some("")), Some(""));
}

#[test]
fn test_host_without_port_absent_host_is_none() {
    // `?.` short-circuit: absent topWindow/location/host yields undefined.
    assert_eq!(host_without_port(None), None);
}

#[test]
fn test_host_without_port_multibyte_char_boundary_safe() {
    // `":"` is ASCII — the split point is always a UTF-8 char boundary;
    // multibyte and punycode hosts before the colon pass through intact
    // (no panic, no slicing bug).
    assert_eq!(
        host_without_port(Some("日本語.example:8080")),
        Some("日本語.example")
    );
    assert_eq!(
        host_without_port(Some("xn--e1afmkfd.xn--p1ai:443")),
        Some("xn--e1afmkfd.xn--p1ai")
    );
}

#[test]
fn test_host_without_port_inert_strings_are_plain_substrings() {
    // Pure string function: scheme-like host values are plain substrings —
    // nothing is parsed, executed or interpreted.
    assert_eq!(
        host_without_port(Some("javascript:alert(1):x")),
        Some("javascript")
    );
    assert_eq!(
        host_without_port(Some("data:text/html;base64,PHN2Zz4=:1")),
        Some("data")
    );
}

