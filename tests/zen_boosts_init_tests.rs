// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `init` —
// `src/zen/boosts/ZenBoostReceiveDialog.mjs:55` (Q0417 — size 36,
// SYNC): the ReceiveDialog initializer — the wiring hub of the DONE
// receive/share family (drawSignature Q0419 + onGetPressed Q0420 +
// onBoostInfoButtonPressed Q0421). Pins from probe b290_probe.js
// H1-H8 (19/19; Node v24 host-language reimplementation with
// deterministic mocks — the listener CALLBACKS register but NEVER
// fire inside init). The canonical name `init` is NOT flat
// re-exported (the zen-level flat init rides zen::mods::marketplace
// — the B245/B155/B121-B172 precedent chain) — the FULL canonical
// path below. The CHAIN-WITNESS test wires the REAL draw_signature
// (Q0419 DONE) into the seam — the signature handle 77 maps to the
// REAL SerializedSignature and the inner port's SEVEN legs ride
// INSIDE the draw slot (viewBox + createNS + the per-path FIVE-leg
// block).
use std::cell::RefCell;

// The canonical path (the B245/B290 mod.rs NOTE — NOT flat).
use rewritten_rust::zen::boosts::share_dialog::{draw_signature, init, SerializedSignature};

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

// The scenario — the host-side state (the RAW shared members + the
// author).
#[derive(Debug)]
struct InitScen<'a> {
    domain: &'a str,
    boost_name: &'a str,
    preview: Option<&'a str>,
    signature: Option<u64>,
    icon: Option<&'a str>,
    author: &'a str,
}

impl<'a> InitScen<'a> {
    /// H1 — the happy: the full chain.
    fn happy() -> Self {
        InitScen {
            domain: "example.com",
            boost_name: "My Boost",
            preview: Some("data:image/png;base64,AAA"),
            signature: Some(77),
            icon: Some("data:image/x-icon;base64,BB"),
            author: "Jane",
        }
    }
}

/// The run — the logging harness (the FIXED handles: doc=101,
/// info_button=102, domain=103, name=104, favicon=105,
/// screenshot_favicon=106, info_panel_p=107, author_name=108,
/// author=109, screenshot_image=110, card=111; get_button yields
/// cancel=112).
fn run_init(log: &RefCell<Vec<String>>, sc: &InitScen) {
    init(
        sc.domain,
        sc.boost_name,
        sc.preview,
        sc.signature,
        sc.icon,
        sc.author,
        101,
        102,
        103,
        104,
        105,
        106,
        107,
        108,
        109,
        110,
        111,
        |name| {
            log.borrow_mut().push(format!("get-button:{}", name));
            112
        },
        |el, cls| {
            log.borrow_mut()
                .push(format!("class-list-add:{}:{}", el, cls));
        },
        |el, value| {
            log.borrow_mut()
                .push(format!("style-order:{}={}", el, value));
        },
        |el, name, value, priority| {
            log.borrow_mut().push(format!(
                "style-property:{}:{}={}:{}",
                el, name, value, priority
            ));
        },
        |el, name| {
            log.borrow_mut()
                .push(format!("add-listener:{}:{}", el, name));
        },
        |el, value| {
            log.borrow_mut()
                .push(format!("text-content:{}={}", el, value));
        },
        |el, value| {
            log.borrow_mut().push(format!("src:{}={}", el, value));
        },
        |el, domain| {
            log.borrow_mut()
                .push(format!("l10n-set-args:{}:{}", el, domain));
        },
        |el, value| {
            log.borrow_mut().push(format!("hidden:{}={}", el, value));
        },
        |el, name, value| {
            log.borrow_mut()
                .push(format!("set-attr:{}:{}={}", el, name, value));
        },
        |handle| {
            log.borrow_mut().push(format!("draw-signature:{}", handle));
        },
    );
}

// H1 — the FULL happy chain: 14 legs (the listener bodies NEVER
// fire — registration only) + the order witness (dialogaccept
// BEFORE click — probe H7).
#[test]
fn unit_happy_full_chain() {
    let log = new_leg_log();
    let sc = InitScen::happy();
    run_init(&log, &sc);
    assert_legs(
        &log,
        &[
            "get-button:cancel",
            "class-list-add:112:ghost",
            "style-order:112=-1",
            "style-property:112:margin-inline-end=auto:important",
            "add-listener:101:dialogaccept",
            "add-listener:102:click",
            "text-content:103=example.com",
            "text-content:104=My Boost",
            "src:105=data:image/x-icon;base64,BB",
            "src:106=data:image/x-icon;base64,BB",
            "l10n-set-args:107:example.com",
            "text-content:108=Jane",
            "src:110=data:image/png;base64,AAA",
            "draw-signature:77",
        ],
    );
}

// H2 — the icon fallback: None (the JS non-string typeof) + the bad
// prefix -> the page-icon fallback format (the 128 literal
// PORT-SIDE); the chrome:// prefix MATCHES.
#[test]
fn behavioral_icon_fallback() {
    let fallback = "src:105=page-icon:https://example.com/#size=128";
    let log = new_leg_log();
    let mut sc = InitScen::happy();
    sc.icon = None;
    run_init(&log, &sc);
    assert_eq!(log.borrow()[8], fallback);
    assert_eq!(
        log.borrow()[9],
        "src:106=page-icon:https://example.com/#size=128",
        "the SAME value flows to BOTH"
    );
    let log = new_leg_log();
    let mut sc = InitScen::happy();
    sc.icon = Some("https://evil.com/x");
    run_init(&log, &sc);
    assert_eq!(log.borrow()[8], fallback);
    let log = new_leg_log();
    let mut sc = InitScen::happy();
    sc.icon = Some("chrome://foo/bar");
    run_init(&log, &sc);
    assert_eq!(log.borrow()[8], "src:105=chrome://foo/bar");
}

// H6 — the icon prefix boundary: «data:image/» EXACT passes (the
// regex requires the slash — the prefix equivalence); «data:imageX»
// FAILS.
#[test]
fn behavioral_icon_prefix_boundary() {
    let log = new_leg_log();
    let mut sc = InitScen::happy();
    sc.icon = Some("data:image/");
    run_init(&log, &sc);
    assert_eq!(log.borrow()[8], "src:105=data:image/");
    let log = new_leg_log();
    let mut sc = InitScen::happy();
    sc.icon = Some("data:imageX");
    run_init(&log, &sc);
    assert_eq!(
        log.borrow()[8],
        "src:105=page-icon:https://example.com/#size=128"
    );
}

// H3 — the author TRUTHY branch: the "" EMPTY string is FALSY ->
// the hidden leg (the author-name text leg NEVER fires); a
// non-empty name -> the text-content leg.
#[test]
fn behavioral_author_truthy() {
    let log = new_leg_log();
    let mut sc = InitScen::happy();
    sc.author = "";
    run_init(&log, &sc);
    assert_eq!(log.borrow()[11], "hidden:109=true");
    let log = new_leg_log();
    let mut sc = InitScen::happy();
    sc.author = "Jane";
    run_init(&log, &sc);
    assert_eq!(log.borrow()[11], "text-content:108=Jane");
}

// H4 — the preview branch: the bad prefix / None -> the
// «screenshot-hidden» attribute with the STRING «true» (NOT a
// bool); the valid data:image/ prefix -> the src leg; the boundary
// pair (imageX fails — the exact prefix passes).
#[test]
fn behavioral_preview_branch() {
    let attr = "set-attr:111:screenshot-hidden=true";
    let log = new_leg_log();
    let mut sc = InitScen::happy();
    sc.preview = Some("http://x/y");
    run_init(&log, &sc);
    assert_eq!(log.borrow()[12], attr);
    let log = new_leg_log();
    let mut sc = InitScen::happy();
    sc.preview = None;
    run_init(&log, &sc);
    assert_eq!(log.borrow()[12], attr);
    let log = new_leg_log();
    let mut sc = InitScen::happy();
    sc.preview = Some("data:imageX");
    run_init(&log, &sc);
    assert_eq!(log.borrow()[12], attr);
    let log = new_leg_log();
    let mut sc = InitScen::happy();
    sc.preview = Some("data:image/");
    run_init(&log, &sc);
    assert_eq!(log.borrow()[12], "src:110=data:image/");
}

// H5 — the signature TRUTHY guard: None -> 13 legs (the draw slot
// EMPTY); Some -> 14 legs (the draw leg LAST).
#[test]
fn behavioral_signature_guard() {
    let log = new_leg_log();
    let mut sc = InitScen::happy();
    sc.signature = None;
    run_init(&log, &sc);
    let legs = log.borrow();
    assert_eq!(legs.len(), 13);
    assert_eq!(legs[12], "src:110=data:image/png;base64,AAA");
    drop(legs);
    let log = new_leg_log();
    let sc = InitScen::happy();
    run_init(&log, &sc);
    assert_eq!(log.borrow()[13], "draw-signature:77");
}

// H8 — the PURITY: the SAME scenario x1000 — the leg sequence
// identical.
#[test]
fn purity_1000_full_sequence() {
    let sc = InitScen::happy();
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        run_init(&log, &sc);
        log.into_inner()
    });
    assert_eq!(legs.len(), 14);
    assert_eq!(legs[13], "draw-signature:77");
}

// CHAIN-WITNESS — the REAL draw_signature (Q0419 DONE) inside the
// draw seam: the signature handle 77 maps to the REAL
// SerializedSignature (viewBox «0 0 24 24» + ONE path) — the inner
// port's SEVEN legs ride INSIDE the draw slot (the viewBox FIRST +
// the createNS + the per-path FIVE-leg block: d + fill + linecap +
// linejoin + append). 13 outer + 7 inner = 20 legs.
#[test]
fn chain_witness_draw_signature() {
    let log = new_leg_log();
    let sc = InitScen::happy();
    let signature = SerializedSignature {
        view_box: Some("0 0 24 24".to_string()),
        paths: vec!["M1 1 L2 2".to_string()],
    };
    init(
        sc.domain,
        sc.boost_name,
        sc.preview,
        sc.signature,
        sc.icon,
        sc.author,
        101,
        102,
        103,
        104,
        105,
        106,
        107,
        108,
        109,
        110,
        111,
        |name| {
            log.borrow_mut().push(format!("get-button:{}", name));
            112
        },
        |el, cls| {
            log.borrow_mut()
                .push(format!("class-list-add:{}:{}", el, cls));
        },
        |el, value| {
            log.borrow_mut()
                .push(format!("style-order:{}={}", el, value));
        },
        |el, name, value, priority| {
            log.borrow_mut().push(format!(
                "style-property:{}:{}={}:{}",
                el, name, value, priority
            ));
        },
        |el, name| {
            log.borrow_mut()
                .push(format!("add-listener:{}:{}", el, name));
        },
        |el, value| {
            log.borrow_mut()
                .push(format!("text-content:{}={}", el, value));
        },
        |el, value| {
            log.borrow_mut().push(format!("src:{}={}", el, value));
        },
        |el, domain| {
            log.borrow_mut()
                .push(format!("l10n-set-args:{}:{}", el, domain));
        },
        |el, value| {
            log.borrow_mut().push(format!("hidden:{}={}", el, value));
        },
        |el, name, value| {
            log.borrow_mut()
                .push(format!("set-attr:{}:{}={}", el, name, value));
        },
        |handle| {
            // The REAL draw_signature port inside the seam (svg =
            // 88; the path handle = 99).
            if handle == 77 {
                draw_signature(
                    &signature,
                    88,
                    |ns, tag| {
                        log.borrow_mut().push(format!("create-ns:{}:{}", ns, tag));
                        99
                    },
                    |el, name, value| {
                        log.borrow_mut()
                            .push(format!("set-attr-in:{}:{}={}", el, name, value));
                    },
                    |svg, path| {
                        log.borrow_mut()
                            .push(format!("append-child:{}:{}", svg, path));
                    },
                );
            }
        },
    );
    assert_legs(
        &log,
        &[
            "get-button:cancel",
            "class-list-add:112:ghost",
            "style-order:112=-1",
            "style-property:112:margin-inline-end=auto:important",
            "add-listener:101:dialogaccept",
            "add-listener:102:click",
            "text-content:103=example.com",
            "text-content:104=My Boost",
            "src:105=data:image/x-icon;base64,BB",
            "src:106=data:image/x-icon;base64,BB",
            "l10n-set-args:107:example.com",
            "text-content:108=Jane",
            "src:110=data:image/png;base64,AAA",
            "set-attr-in:88:viewBox=0 0 24 24",
            "create-ns:http://www.w3.org/2000/svg:path",
            "set-attr-in:99:d=M1 1 L2 2",
            "set-attr-in:99:fill=none",
            "set-attr-in:99:stroke-linecap=round",
            "set-attr-in:99:stroke-linejoin=round",
            "append-child:88:99",
        ],
    );
}
