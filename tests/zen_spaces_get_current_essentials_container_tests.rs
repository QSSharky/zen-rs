// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getCurrentEssentialsContainer()` —
// `src/zen/spaces/ZenSpaceManager.mjs:479` (Q2653): the delegation
// chain container-id → essentials section. Pins from probe
// b118_probe.js P6 (Node v24 host-language reimplementation with
// recording harness; NOT original-code runs).
use rewritten_rust::zen::spaces::get_current_essentials_container;

fn section_name(id: u64) -> String {
    format!("section-{id}")
}

#[test]
fn unit_chain_id_to_section() {
    // P6a: cached workspace → containerTabId 3 → the section for 3.
    let got = get_current_essentials_container(
        || Some(1_u64),
        |ws| if ws == 1 { Some(3) } else { None },
        section_name,
    );
    assert_eq!(got, "section-3");
}

#[test]
fn unit_null_cache_section_zero() {
    // P6b: null cache → id 0 → the section receives 0 (the
    // getEssentialsSection default `container = 0` coincides — the
    // fallback id feeds the default).
    let got = get_current_essentials_container(|| None, |ws| Some(ws), section_name);
    assert_eq!(got, "section-0");
}

#[test]
fn unit_workspace_without_id_section_zero() {
    // The workspace exists but the field is missing → id 0 →
    // section-0 (the guard path through the full chain).
    let got = get_current_essentials_container(|| Some(2_u64), |_| None, section_name);
    assert_eq!(got, "section-0");
}

#[test]
fn unit_section_result_is_plain_handle() {
    // P6c: getEssentialsSection CREATES a missing element (:382+) —
    // the result is NEVER null; the port's return is a plain value,
    // not an Option (the type witness).
    let got: u64 = get_current_essentials_container(
        || Some(4_u64),
        |ws| if ws == 4 { Some(8) } else { None },
        |id| id * 10,
    );
    assert_eq!(got, 80);
}

#[test]
fn unit_seam_order_id_before_section() {
    // The section lookup happens AFTER the id is computed (the
    // argument-order witness via the recording log).
    let log = std::cell::RefCell::new(Vec::new());
    get_current_essentials_container(
        || {
            log.borrow_mut().push("cache".to_string());
            Some(5_u64)
        },
        |ws| {
            log.borrow_mut().push(format!("field:{ws}"));
            Some(6)
        },
        |id| {
            log.borrow_mut().push(format!("section:{id}"));
            id
        },
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "cache".to_string(),
            "field:5".to_string(),
            "section:6".to_string()
        ]
    );
}

#[test]
fn family_three_deep_chain() {
    // P7c chain: Q2653 → Q2651 (get_current_space_container_id) →
    // Q2650 (space_container_id guard) — the null-cache path
    // terminates in the guard's 0, the cached path in the field
    // value.
    assert_eq!(
        get_current_essentials_container(|| None, |ws| Some(ws), section_name),
        section_name(0)
    );
    assert_eq!(
        get_current_essentials_container(|| Some(7_u64), |ws| Some(ws), section_name),
        section_name(7)
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results (pure chain).
    for _ in 0..1000 {
        assert_eq!(
            get_current_essentials_container(|| Some(2_u64), |ws| Some(ws), section_name),
            "section-2"
        );
        assert_eq!(
            get_current_essentials_container(|| None, |ws| Some(ws), section_name),
            "section-0"
        );
    }
}

#[test]
fn security_no_surface() {
    // The domain is Option/u64 seams + a String-returning section
    // fn: hostile handles are inert data; the chain is total.
    let got = get_current_essentials_container(
        || Some(u64::MAX),
        |ws| Some(ws),
        |id| format!("section-{}", id.wrapping_add(0)),
    );
    assert_eq!(got, format!("section-{}", u64::MAX));
}
