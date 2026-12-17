// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `whenFilterGroup(titleL10nId)` —
// `src/zen/library/sections/ZenLibrarySearchSection.mjs:19` (Q1655
// — size 19): the exclusive «when» filter-group builder. Citation:
// ZenLibrarySearchSection.mjs:19 — the queue row Q1655 (exact line,
// no range). Pins from probe b166_probe.js W1–W7, P-W (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::search::{
    when_filter_group, WhenFilterGroup, WhenFilterOption,
};
use rewritten_rust::zen::library::target_for_drop::target_for_drop;
use rewritten_rust::zen::tabs::update_pinned_height;

/// The IN-TEST reference — the builder as an INDEPENDENT literal
/// construction: the expected shape is written out from the pinned
/// literals (the reference does NOT read the `WHEN_DAYS` const —
/// the matrix pins the const's CONTENT through the port's output;
/// the `is_moving_tab` test template precedent).
fn ref_group(title: &str) -> WhenFilterGroup {
    WhenFilterGroup {
        id: "when".to_string(),
        title_l10n_id: title.to_string(),
        exclusive: true,
        options: vec![
            WhenFilterOption {
                id: "today".to_string(),
                l10n_id: "library-filter-today".to_string(),
            },
            WhenFilterOption {
                id: "week".to_string(),
                l10n_id: "library-filter-week".to_string(),
            },
            WhenFilterOption {
                id: "month".to_string(),
                l10n_id: "library-filter-month".to_string(),
            },
        ],
    }
}

#[test]
fn unit_port_owned_literals() {
    // W1: the port-owned literals — the group `id` «when» and
    // `exclusive` TRUE (the builder answers them for ANY title).
    let g = when_filter_group("any-title");
    assert_eq!(g.id, "when");
    assert!(g.exclusive);
}

#[test]
fn unit_title_forwarded_verbatim() {
    // W2: the `titleL10nId` argument stores VERBATIM — a normal
    // id, the EMPTY string, and a unicode escape all survive
    // untouched (the builder stores, never evaluates).
    assert_eq!(
        when_filter_group("library-when-title").title_l10n_id,
        "library-when-title"
    );
    assert_eq!(when_filter_group("").title_l10n_id, "");
    assert_eq!(
        when_filter_group("Zen\u{0435}ssentials").title_l10n_id,
        "Zen\u{0435}ssentials"
    );
}

#[test]
fn unit_option_ids_insertion_order() {
    // W3: THREE options in the `WHEN_DAYS` insertion order —
    // today, week, month (the `Object.keys` order pin).
    let g = when_filter_group("t");
    let ids: Vec<&str> = g.options.iter().map(|o| o.id.as_str()).collect();
    assert_eq!(ids, vec!["today", "week", "month"]);
}

#[test]
fn unit_template_literal_per_option() {
    // W4: the `library-filter-${id}` template — the port-owned
    // prefix + the id interpolated verbatim, per option.
    let g = when_filter_group("t");
    let l10n: Vec<&str> = g.options.iter().map(|o| o.l10n_id.as_str()).collect();
    assert_eq!(
        l10n,
        vec![
            "library-filter-today",
            "library-filter-week",
            "library-filter-month"
        ]
    );
}

#[test]
fn unit_option_shape_exactly_two_fields() {
    // W5: the option shape — exactly TWO fields (id, l10nId); the
    // days NUMBER (1/7/30) is NOT part of the option (the compile-
    // time struct shape + the literal equality pin).
    let g = when_filter_group("t");
    assert_eq!(g.options[0], ref_group("t").options[0]);
    assert_eq!(g.options.len(), 3);
}

#[test]
fn unit_group_shape_exactly_four_fields() {
    // W6: the group shape — exactly FOUR fields in the literal
    // order (id, titleL10nId, exclusive, options — the struct
    // definition pins the order; the equality pins the values).
    let g = when_filter_group("library-when-title");
    assert_eq!(g, ref_group("library-when-title"));
}

#[test]
fn unit_matrix_title_variants() {
    // The MATRIX — 4 title variants: the port equals the
    // independent reference on EVERY cell (the structure is
    // title-invariant; only the title field follows).
    let titles: [&str; 4] = [
        "library-when-title",
        "",
        "Zen\u{0435}ssentials",
        "a-title-with-dashes-and_underscore",
    ];
    for title in &titles {
        assert_eq!(
            when_filter_group(title),
            ref_group(title),
            "title={title:?}"
        );
    }
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 constructions INTERLEAVED with two title
    // shapes — every result deep-equals its first; the builder
    // holds no state and the `WHEN_DAYS` const stays intact (the
    // reference re-check after the loop).
    let a = ref_group("x");
    let b = ref_group("");
    for i in 0..1000 {
        let ga = when_filter_group("x");
        let gb = when_filter_group("");
        if i == 0 {
            assert_eq!(ga, a);
            assert_eq!(gb, b);
        } else {
            assert_eq!(&ga, &a);
            assert_eq!(&gb, &b);
        }
    }
    // the const's mirror survives the storm:
    assert_eq!(when_filter_group("x"), a);
}

#[test]
fn unit_security_inert_payloads() {
    // Inert payloads labeled: `<script>alert(1)</script>`,
    // `javascript:alert(1)`, `; rm -rf /` as the TITLE — the
    // builder stores them VERBATIM and never evaluates (the
    // `is_moving_tab` inert-payload precedent).
    let payloads: [&str; 3] = [
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "; rm -rf /",
    ];
    for p in &payloads {
        assert_eq!(when_filter_group(p).title_l10n_id, *p);
    }
}

#[test]
fn unit_family_independence_from_sibling_ports() {
    // The trio siblings `updatePinnedHeight`
    // (`ZenEssentialsPromo.mjs:9` — imported BY NAME ONLY; the queue
    // row Q2982 citation lives in its own test binary) and
    // `target_for_drop` (`ZenLibraryDragAndDrop.mjs:19` — Q1394 in
    // its own binary): the three units share NO state — an
    // adversarial interleaving never cross-wires (probe P-T2).
    use std::cell::RefCell;
    use std::rc::Rc;
    let calls = Rc::new(RefCell::new(0usize));
    let seq: Vec<u64> = (0..10)
        .map(|i| {
            let c = calls.clone();
            update_pinned_height(move || {
                *c.borrow_mut() += 1;
            });
            target_for_drop(i, |_| Some(i))
        })
        .collect();
    assert_eq!(*calls.borrow(), 10);
    assert_eq!(seq, (0..10).collect::<Vec<u64>>());
    assert_eq!(when_filter_group("t"), ref_group("t"));
}
