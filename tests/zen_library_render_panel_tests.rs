// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::render_panel;
use std::cell::RefCell;

#[test]
fn unit_delegation_returns_seam_output_verbatim() {
    // The base contract (`ZenLibrarySearchSection.mjs:217-219`):
    // `renderPanel() { return this.#renderFilterPanel(); }` — pure
    // delegation, output passes through unchanged.
    let out = render_panel(|| "PANEL".to_string());
    assert_eq!(out, "PANEL");
}

#[test]
fn unit_seam_invoked_exactly_once_per_call() {
    let calls = RefCell::new(0usize);
    let out = render_panel(|| {
        *calls.borrow_mut() += 1;
        "once".to_string()
    });
    assert_eq!(*calls.borrow(), 1); // exactly one seam call — no retry, no extra pass
    assert_eq!(out, "once");
}

#[test]
fn behavioral_matches_independent_reference_over_domain_sample() {
    // Independent reference: the delegation contract — the result equals
    // the seam's value when the seam is invoked directly once. Domain of
    // seam outputs: empty, ASCII, unicode, inert HTML, long.
    let outputs: Vec<String> = vec![
        String::new(),
        "x".to_string(),
        "日:本".to_string(),
        "<div class=\"zen-library-filter-header\">…</div>".to_string(),
        "y".repeat(4096),
    ];
    for expected in outputs {
        let seen = RefCell::new(0usize);
        let got = render_panel(|| {
            *seen.borrow_mut() += 1;
            expected.clone()
        });
        assert_eq!(got, expected); // verbatim — no wrapping, escaping, trimming
        assert_eq!(*seen.borrow(), 1);
        // Reference: direct invocation yields the identical value.
        let direct = {
            let mut n = 0usize;
            let r = (|| {
                n += 1;
                expected.clone()
            })();
            assert_eq!(n, 1);
            r
        };
        assert_eq!(got, direct);
    }
}

#[test]
fn purity_repeated_calls_stable() {
    let calls = RefCell::new(0usize);
    let seam = || {
        *calls.borrow_mut() += 1;
        "stable".to_string()
    };
    let first = render_panel(seam);
    for _ in 0..64 {
        assert_eq!(render_panel(seam), first); // no hidden state between calls
    }
    assert_eq!(*calls.borrow(), 65); // one seam call per render_panel call
}

#[test]
fn edge_empty_seam_output_passes_through() {
    // The delegation is faithful at the degenerate corner too: an empty
    // seam output yields an empty result — no default, no fallback.
    let out = render_panel(String::new);
    assert_eq!(out, "");
    assert!(out.is_empty());
}

#[test]
fn security_inert_payloads_verbatim_no_escaping() {
    // No escaping at this position (quirk of the original, recorded, not
    // fixed): the seam's payload passes through verbatim.
    let payload = "<script>alert(1)</script>";
    let out = render_panel(|| payload.to_string());
    assert_eq!(out, payload);
    // Long inert payload — no truncation, no panic.
    let long = "<b>".to_string() + &"日".repeat(10_000) + "</b>";
    let out2 = render_panel(move || long.clone());
    assert_eq!(out2.len(), "<b>".len() + 10_000 * "日".len() + "</b>".len());
}

#[test]
fn family_base_delegation_sister_separate_position() {
    // Divergent family (B038 rule — canonical name at the queue head):
    // sister SpaceRouting `:352` (Q1678, rank 1353) builds its own
    // draft-based template at its own position — separate queue row, not
    // this delegation. Consumer `:306`: `${when(!!topButton, () =>
    // this.renderPanel())}`. The base contract pinned: always verbatim.
    for i in 0..8 {
        let out = render_panel(move || format!("panel-{}", i));
        assert_eq!(out, format!("panel-{}", i));
    }
}
