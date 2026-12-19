// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B367 (2026-12-20): backs queue Q3051 updateCopyUrlButton —
// original ZenSiteDataPanel.sys.mjs:176. Ground truth: probe
// b367_probe.js 17/17 (pins U1-U6, W1-W2). The canCopyUrl
// sibling (Q3064) is name-only (the B348 self-citation
// discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::urlbar::{can_copy_url, update_copy_url_button};

#[test]
fn behavioral_eligible() {
    // U1 — the eligible location: remove_disabled (the :181 leg).
    assert_eq!(
        update_copy_url_button(true, "https://x"),
        rewritten_rust::zen::urlbar::CopyUrlButtonEffects {
            set_disabled: false,
            remove_disabled: true,
        }
    );
}

#[test]
fn behavioral_ineligible() {
    // U2 — the ineligible location: set_disabled (the :179 leg).
    assert_eq!(
        update_copy_url_button(true, "ftp://x"),
        rewritten_rust::zen::urlbar::CopyUrlButtonEffects {
            set_disabled: true,
            remove_disabled: false,
        }
    );
}

#[test]
fn behavioral_delegation_consistency() {
    // U3 — the delegation consistency: the update answer mirrors
    // the canCopyUrl answer for the SAME facts (:178 link).
    let facts = [(true, "https://x"), (true, "ftp://x"), (false, "https://x")];
    for (exists, scheme) in facts {
        assert_eq!(
            update_copy_url_button(exists, scheme).set_disabled,
            !can_copy_url(exists, scheme)
        );
    }
}

#[test]
fn behavioral_missing_uri_composition() {
    // U4 — the missing-uri composition: the guard path drives
    // set_disabled (canCopyUrl false -> the :179 leg).
    assert!(update_copy_url_button(false, "http://x").set_disabled);
}

#[test]
fn behavioral_if_else_exclusivity() {
    // U5 — the if/else exclusivity: EXACTLY ONE flag is true
    // across the whole fact space (:178-182 — no both/neither).
    let schemes = [
        "http://x",
        "https://x",
        "ftp://x",
        "",
        "httpsfoo",
        "HTTP://x",
    ];
    for exists in [true, false] {
        for scheme in schemes {
            let out = update_copy_url_button(exists, scheme);
            assert_ne!(out.set_disabled, out.remove_disabled);
        }
    }
}

#[test]
fn purity_deterministic() {
    // U6 — purity: identical inputs, identical answers (x2).
    assert_eq!(
        update_copy_url_button(true, "https://x"),
        update_copy_url_button(true, "https://x")
    );
}

#[test]
fn purity_family() {
    // W1 — family purity: the whole family x2 identical (deep
    // equal).
    let run = || {
        (
            can_copy_url(true, "http://x"),
            update_copy_url_button(false, "ftp://x"),
        )
    };
    assert_eq!(run(), run());
}

#[test]
fn behavioral_handoff_sweep() {
    // W2 — the hand-off sweep: for EVERY fact combination the
    // update set_disabled flag equals the NEGATED canCopyUrl
    // answer (the :178 delegation is faithful across the space).
    let schemes = [
        "http://x",
        "https://x",
        "ftp://x",
        "",
        "httpsfoo",
        "HTTP://x",
    ];
    for exists in [true, false] {
        for scheme in schemes {
            assert_ne!(
                update_copy_url_button(exists, scheme).set_disabled,
                can_copy_url(exists, scheme)
            );
        }
    }
}
