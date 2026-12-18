// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `init_fonts` —
// `src/zen/boosts/ZenBoostsEditor.mjs:453` (Q0465 — size 49, SYNC,
// dom-flag NO): the font-selection UI initializer — the BUTTON loop
// (the 20-slot cap) + the PREFS gate (the early return) + the option
// loop + the change listener. Pins from probe b293_probe.js H2-H9
// (22/22; Node v24 host-language reimplementation with deterministic
// mocks — the listener CALLBACKS register but NEVER fire). Citation:
// ZenBoostsEditor.mjs:453 — the queue row Q0465.
//
// The CHAIN-WITNESS is STRUCTURAL: the harness wires the REAL
// common_fonts (Q0463, the B293 sibling data port) + the REAL
// resolve_font_slot (Q0464 DONE) into the seams — the B285
// callee-seam convention. The element handles: the FIXED doc ids
// (grid=100, select=101, toolbar=102, separator=103) + the CREATED
// counter (2000+n: button1=2001 ... button20=2020, option21=2021,
// hr22=2022, option23=2023...). The log is a plain RefCell (all the
// seams are NON-'static Fn/FnOnce — the B290 pattern).

use std::cell::RefCell;

use rewritten_rust::zen::boosts::editor_ops::{common_fonts, init_fonts, resolve_font_slot};

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{new_leg_log, purity_x1000};

/// The scenario — the host-side state (the prefs value + the optional
/// stub data + the installed fonts list — OWNED, no lifetimes).
struct InitFontsScen {
    custom_fonts_pref: bool,
    fonts_data: Option<Vec<Vec<&'static str>>>,
    installed: Vec<String>,
}

impl InitFontsScen {
    /// The default: the REAL data + the TWO installed fonts.
    fn happy() -> Self {
        InitFontsScen {
            custom_fonts_pref: true,
            fonts_data: None,
            installed: vec!["Helvetica Neue".to_string(), "Roboto".to_string()],
        }
    }
}

/// The run — the logging harness (the FIXED doc ids + the CREATED
/// counter; createElement is SILENT — the probe mirror: only the
/// append legs reference the child ids).
fn run_init_fonts(log: &RefCell<Vec<String>>, counter: &RefCell<u64>, sc: &InitFontsScen) {
    init_fonts(
        move || match &sc.fonts_data {
            Some(data) => data.clone(),
            None => common_fonts(),
        },
        move || {
            log.borrow_mut().push("fetch-fonts".to_string());
            sc.installed.clone()
        },
        move |sel| {
            log.borrow_mut().push(format!("get-element:{}", sel));
            match sel {
                "zen-boost-font-grid" => 100,
                "zen-boost-font-select" => 101,
                "zen-boost-font-toolbar" => 102,
                _ => 0,
            }
        },
        move |_| {
            let mut c = counter.borrow_mut();
            *c += 1;
            2000 + *c
        },
        move |el, name, value| {
            log.borrow_mut()
                .push(format!("set-attr:{}:{}={}", el, name, value));
        },
        move |el, c1, c2| {
            log.borrow_mut()
                .push(format!("class-add:{}:{},{}", el, c1, c2));
        },
        move |el, value| {
            log.borrow_mut()
                .push(format!("font-family:{}={}", el, value));
        },
        move |el, value| {
            log.borrow_mut()
                .push(format!("inner-html:{}={}", el, value));
        },
        move |el, value| {
            log.borrow_mut().push(format!("title:{}={}", el, value));
        },
        move |el, name| {
            log.borrow_mut()
                .push(format!("add-listener:{}:{}", el, name));
        },
        move |parent, child| {
            log.borrow_mut()
                .push(format!("append:{}:{}", parent, child));
        },
        move |name, default| {
            log.borrow_mut()
                .push(format!("get-bool-pref:{}:{}", name, default));
            sc.custom_fonts_pref
        },
        move |el, value| {
            log.borrow_mut().push(format!("hidden:{}={}", el, value));
        },
        move |sel| {
            log.borrow_mut().push(format!("query:{}", sel));
            103
        },
        move |el, value| {
            log.borrow_mut().push(format!("value:{}={}", el, value));
        },
        move |el, value| {
            log.borrow_mut().push(format!("label:{}={}", el, value));
        },
        move |slot, installed_list| {
            // The REAL resolve_font_slot (Q0464 DONE) — the
            // CHAIN-WITNESS (the installed slice adapts).
            resolve_font_slot(
                slot,
                &installed_list
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>(),
            )
        },
    );
}

// H2 — the HEAD legs: fetch + the TWO get-elements + the button1
// block (7 legs: system-ui → BARE family + «System» title) + the
// button2 head (Helvetica Neue INSTALLED → the resolve lands there).
#[test]
fn unit_head_legs() {
    let log = new_leg_log();
    let counter = RefCell::new(0);
    let sc = InitFontsScen::happy();
    run_init_fonts(&log, &counter, &sc);
    let legs = log.borrow();
    assert_eq!(
        &legs[..12],
        &[
            "fetch-fonts",
            "get-element:zen-boost-font-grid",
            "get-element:zen-boost-font-select",
            "set-attr:2001:font-data=system-ui",
            "class-add:2001:subviewbutton,no-squircles",
            "font-family:2001=system-ui",
            "inner-html:2001=Aa",
            "title:2001=System",
            "add-listener:2001:click",
            "append:100:2001",
            "set-attr:2002:font-data=Helvetica Neue",
            "class-add:2002:subviewbutton,no-squircles",
        ]
    );
}

// H3 — the INSTALLED resolve: button2 → «Helvetica Neue» (installed
// → the QUOTED family + the title FALLBACK (not a generic key)).
#[test]
fn behavioral_installed_resolve_quoted() {
    let log = new_leg_log();
    let counter = RefCell::new(0);
    let sc = InitFontsScen::happy();
    run_init_fonts(&log, &counter, &sc);
    let legs = log.borrow();
    let idx = legs
        .iter()
        .position(|l| l == "set-attr:2002:font-data=Helvetica Neue")
        .expect("the button2 font-data leg");
    assert_eq!(legs[idx + 2], "font-family:2002='Helvetica Neue'");
    assert_eq!(legs[idx + 4], "title:2002=Helvetica Neue");
}

// H4 — the 20-BUTTON cap: a 22-slot stub → the loop stops at 20
// (Math.min(commonFonts.length, buttonCount) — the literal 20).
#[test]
fn edge_button_cap() {
    let mut stub: Vec<Vec<&'static str>> = common_fonts();
    stub.push(vec!["x"]);
    stub.push(vec!["y"]);
    assert_eq!(stub.len(), 22);
    let log = new_leg_log();
    let counter = RefCell::new(0);
    let sc = InitFontsScen {
        custom_fonts_pref: false,
        fonts_data: Some(stub),
        installed: vec![],
    };
    run_init_fonts(&log, &counter, &sc);
    let legs = log.borrow();
    let font_data_count = legs
        .iter()
        .filter(|l| l.starts_with("set-attr:20") && l.contains("font-data"))
        .count();
    assert_eq!(font_data_count, 20, "the cap at 20 buttons");
    assert!(
        !legs.iter().any(|l| l.starts_with("set-attr:2021")),
        "button 2021 never created"
    );
}

// H5 — the PREFS-FALSE early return: the toolbar + separator hidden;
// NO default option / hr / option loop / change listener (the
// buttons survive).
#[test]
fn behavioral_prefs_false_early_return() {
    let log = new_leg_log();
    let counter = RefCell::new(0);
    let sc = InitFontsScen {
        custom_fonts_pref: false,
        fonts_data: None,
        installed: vec!["Roboto".to_string()],
    };
    run_init_fonts(&log, &counter, &sc);
    let legs = log.borrow();
    assert_eq!(
        &legs[legs.len() - 5..],
        &[
            "get-bool-pref:zen.boosts.custom-fonts:false",
            "get-element:zen-boost-font-toolbar",
            "hidden:102=true",
            "query:#zen-boost-font-wrapper .visible-separator",
            "hidden:103=true",
        ]
    );
    assert!(
        !legs.iter().any(|l| l.starts_with("value:")),
        "no default-option value leg"
    );
    assert!(
        !legs.iter().any(|l| l.ends_with(":change")),
        "no change listener"
    );
}

// H6 — the PREFS-TRUE tail: the default option (value «» EMPTY +
// label «Default») + the hr + the option loop (the ALWAYS-QUOTED
// family) + the change listener LAST.
#[test]
fn unit_prefs_true_tail() {
    let log = new_leg_log();
    let counter = RefCell::new(0);
    let sc = InitFontsScen {
        custom_fonts_pref: true,
        fonts_data: None,
        installed: vec!["Roboto".to_string()],
    };
    run_init_fonts(&log, &counter, &sc);
    let legs = log.borrow();
    assert_eq!(
        &legs[legs.len() - 9..],
        &[
            "value:2021=",
            "label:2021=Default",
            "append:101:2021",
            "append:101:2022",
            "font-family:2023='Roboto'",
            "value:2023=Roboto",
            "label:2023=Roboto",
            "append:101:2023",
            "add-listener:101:change",
        ]
    );
}

// H7 — the option loop ALWAYS QUOTES (even a generic-looking
// installed font — the button-loop conditional has NO option twin —
// the probe H7 quirk).
#[test]
fn behavioral_option_always_quoted() {
    let log = new_leg_log();
    let counter = RefCell::new(0);
    let sc = InitFontsScen {
        custom_fonts_pref: true,
        fonts_data: None,
        installed: vec!["sans-serif".to_string()],
    };
    run_init_fonts(&log, &counter, &sc);
    let legs = log.borrow();
    assert!(
        legs.iter().any(|l| l == "font-family:2023='sans-serif'"),
        "the option family is quoted even for a generic name"
    );
}

// H8 — the listener ORDER: the «click» registration per button
// (20×, INSIDE the loop) + the «change» LAST; the bodies NEVER fire
// (registration-only — the harness has no callback wiring).
#[test]
fn behavioral_listener_order() {
    let log = new_leg_log();
    let counter = RefCell::new(0);
    let sc = InitFontsScen::happy();
    run_init_fonts(&log, &counter, &sc);
    let legs = log.borrow();
    let click_count = legs.iter().filter(|l| l.ends_with(":click")).count();
    assert_eq!(click_count, 20);
    assert_eq!(legs[legs.len() - 1], "add-listener:101:change");
}

// H9 — the PURITY: the FULL sequence ×1000 — identical legs (the
// prefs-true scenario: 3 head + 140 button + 1 pref + 3 default +
// 1 hr + 4 option + 1 change = 153).
#[test]
fn purity_1000_full_sequence() {
    let sc = InitFontsScen {
        custom_fonts_pref: true,
        fonts_data: None,
        installed: vec!["Roboto".to_string()],
    };
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        let counter = RefCell::new(0);
        run_init_fonts(&log, &counter, &sc);
        log.into_inner()
    });
    assert_eq!(legs.len(), 153);
    assert_eq!(legs[0], "fetch-fonts");
    assert_eq!(legs[legs.len() - 1], "add-listener:101:change");
}

// CHAIN-WITNESS — the REAL family flows: the REAL common_fonts
// (Q0463) + the REAL resolve_font_slot (Q0464) with an EMPTY
// installed list — every slot resolves to its GENERIC TAIL (the
// find() falls through to the generic): button1 → system-ui BARE +
// «System»; button2 → sans-serif (the slot-2 tail) BARE + «Sans
// Serif»; button8 → monospace + «Monospace»; button17 → cursive +
// «Cursive»; button19 → fantasy + «Fantasy». A stub would diverge —
// the real data + the real resolver are the witness.
#[test]
fn chain_witness_real_family() {
    let log = new_leg_log();
    let counter = RefCell::new(0);
    let sc = InitFontsScen {
        custom_fonts_pref: false,
        fonts_data: None,
        installed: vec![],
    };
    run_init_fonts(&log, &counter, &sc);
    let legs = log.borrow();
    let pairs = [
        (2001u64, "system-ui", "System"),
        (2002, "sans-serif", "Sans Serif"),
        (2008, "monospace", "Monospace"),
        (2017, "cursive", "Cursive"),
        (2019, "fantasy", "Fantasy"),
    ];
    for (el, family, title) in pairs {
        let family_leg = format!("font-family:{}={}", el, family);
        let title_leg = format!("title:{}={}", el, title);
        let data_leg = format!("set-attr:{}:font-data={}", el, family);
        assert!(
            legs.iter().any(|l| *l == family_leg),
            "missing {family_leg}"
        );
        assert!(legs.iter().any(|l| *l == title_leg), "missing {title_leg}");
        assert!(legs.iter().any(|l| *l == data_leg), "missing {data_leg}");
    }
    // The FULL chain shape: the prefs-false early return tail.
    assert_eq!(legs.len(), 148, "3 head + 140 button + 5 tail");
}
