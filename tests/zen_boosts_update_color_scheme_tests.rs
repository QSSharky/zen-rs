// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updateColorScheme()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:244` (Q0457 — size 11, SYNC): the
// ternary port-side («dark»/«light» VERBATIM); the colorScheme leg FIRST +
// unconditional; the editor block CONDITIONAL; the «theme-» concat
// VERBATIM. Pins from probe b256_probe.js C1–C6 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::update_color_scheme;
use std::cell::RefCell;

fn run(is_dark: bool, ready: bool, order: &RefCell<Vec<String>>) {
    update_color_scheme(
        is_dark,
        ready,
        |scheme| order.borrow_mut().push(format!("colorScheme:{scheme}")),
        |id| {
            order.borrow_mut().push(format!("container:{id}"));
            77
        },
        |_| {
            order.borrow_mut().push("iframe-chain".to_string());
            88
        },
        |handle, class| {
            order
                .borrow_mut()
                .push(format!("className:{handle}:{class}"))
        },
    );
}

#[test]
fn unit_dark_ternary() {
    // C1: the dark ternary — «dark».
    let order = RefCell::new(Vec::<String>::new());
    run(true, false, &order);
    assert_eq!(*order.borrow(), vec!["colorScheme:dark".to_string()]);
}

#[test]
fn unit_light_ternary_full_path() {
    // C2: the light ternary + the full editor path.
    let order = RefCell::new(Vec::<String>::new());
    run(false, true, &order);
    assert_eq!(
        *order.borrow(),
        vec![
            "colorScheme:light".to_string(),
            "container:zen-boost-code-editor".to_string(),
            "iframe-chain".to_string(),
            "className:88:theme-light".to_string(),
        ]
    );
}

#[test]
fn unit_theme_concat_verbatim() {
    // C3: the «theme-» + scheme concat VERBATIM port-side.
    let order = RefCell::new(Vec::<String>::new());
    run(true, true, &order);
    assert_eq!(order.borrow()[3], "className:88:theme-dark");
}

#[test]
fn unit_color_scheme_first_unconditional() {
    // C4: the colorScheme leg runs FIRST and UNCONDITIONALLY (the guard
    // only gates the editor block).
    let order = RefCell::new(Vec::<String>::new());
    run(false, false, &order);
    assert_eq!(order.borrow()[0], "colorScheme:light");
}

#[test]
fn unit_container_id_verbatim() {
    // C5: the container id «zen-boost-code-editor» VERBATIM.
    let order = RefCell::new(Vec::<String>::new());
    run(true, true, &order);
    assert_eq!(order.borrow()[1], "container:zen-boost-code-editor");
}

#[test]
fn unit_editor_block_gated() {
    // C3b: the editor block is skipped when not ready (the guard witness —
    // the container leg never runs).
    let order = RefCell::new(Vec::<String>::new());
    run(true, false, &order);
    assert!(!order.borrow().iter().any(|l| l.starts_with("container")));
}

#[test]
fn purity_1000_matrix() {
    // Purity x1000: the ternary + the legs match the independent reference
    // over the spread — stable answers, no drift.
    for i in 0..1000 {
        let dark = i % 2 == 0;
        let ready = i % 3 == 0;
        let order = RefCell::new(Vec::<String>::new());
        run(dark, ready, &order);
        let scheme = if dark { "dark" } else { "light" };
        let mut expect = vec![format!("colorScheme:{scheme}")];
        if ready {
            expect.push("container:zen-boost-code-editor".to_string());
            expect.push("iframe-chain".to_string());
            expect.push(format!("className:88:theme-{scheme}"));
        }
        assert_eq!(*order.borrow(), expect, "case {i}");
    }
}
