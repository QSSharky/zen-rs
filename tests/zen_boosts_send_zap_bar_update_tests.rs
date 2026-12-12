// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::{send_zap_bar_update, ZapBarEntry};

fn reference_send_zap_bar_update(entries: &[ZapBarEntry]) -> (&'static str, usize) {
    // Independent test reference for `sendZapBarUpdate(entries) {
    //   this.#sendToZapBar("ZenBoost:ZapBarUpdate", { entries }); }`
    // (ZenBoostsChild.sys.mjs:404-406): fixed message name
    // "ZenBoost:ZapBarUpdate" with the `{ entries }` payload — re-derived as
    // a returned tuple (name, entry count) instead of a closure capture, a
    // different code shape.
    ("ZenBoost:ZapBarUpdate", entries.len())
}

#[test]
fn unit_fixed_message_name_and_entries_payload() {
    // Observed contract: exactly one dispatch under the fixed name
    // "ZenBoost:ZapBarUpdate" with the payload { entries }. Owned captures —
    // the injected transport's argument lifetimes are universally
    // quantified, so borrowed args cannot be stored outside the closure.
    let mut names: Vec<String> = Vec::new();
    let mut counts: Vec<usize> = Vec::new();
    let entries = [ZapBarEntry, ZapBarEntry];
    send_zap_bar_update(&entries, |name, payload| {
        names.push(name.to_string());
        counts.push(payload.entries.len());
    });
    assert_eq!(names, vec!["ZenBoost:ZapBarUpdate"]);
    assert_eq!(counts, vec![2]);
}

#[test]
fn edge_empty_entries_and_repeated_dispatches() {
    // Empty array is a valid payload (no guard observed at :404-406);
    // repeated dispatches are independent.
    let empty: &[ZapBarEntry] = &[];
    let one = [ZapBarEntry];
    let mut seen: Vec<usize> = Vec::new();
    send_zap_bar_update(empty, |_, payload| {
        seen.push(payload.entries.len());
    });
    send_zap_bar_update(&one, |_, payload| {
        seen.push(payload.entries.len());
    });
    send_zap_bar_update(empty, |_, payload| {
        seen.push(payload.entries.len());
    });
    assert_eq!(seen, vec![0, 1, 0]);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let mut impl_names: Vec<String> = Vec::new();
    let mut impl_counts: Vec<usize> = Vec::new();
    let entries = [ZapBarEntry, ZapBarEntry, ZapBarEntry];
    send_zap_bar_update(&entries, |name, payload| {
        impl_names.push(name.to_string());
        impl_counts.push(payload.entries.len());
    });

    let (ref_name, ref_count) = reference_send_zap_bar_update(&entries);

    assert_eq!(impl_names.len(), 1);
    assert_eq!(impl_counts.len(), 1);
    assert_eq!(impl_names[0], ref_name);
    assert_eq!(impl_counts[0], ref_count);
    assert_eq!(ref_name, "ZenBoost:ZapBarUpdate");
    assert_eq!(ref_count, 3);
}

#[test]
fn unit_forwards_entries_verbatim() {
    // Observed contract: the entries array reaches the payload unchanged
    // (ZenBoostsChild.sys.mjs:405 `{ entries }` shorthand); entries are
    // opaque carriers (no members observed at this position, no fabricated
    // data), so identity is checked by equality — same slice, same length.
    let entries: &[ZapBarEntry] = &[ZapBarEntry, ZapBarEntry];
    let mut matched = false;
    send_zap_bar_update(entries, |_, payload| {
        matched = payload.entries == entries;
    });
    assert!(matched);
}

#[test]
fn edge_purity_no_shared_state() {
    // No hidden state: two calls with different payloads stay independent.
    let mut lens: Vec<usize> = Vec::new();
    let one = [ZapBarEntry];
    let three = [ZapBarEntry, ZapBarEntry, ZapBarEntry];
    send_zap_bar_update(&one, |_, p| lens.push(p.entries.len()));
    send_zap_bar_update(&three, |_, p| lens.push(p.entries.len()));
    send_zap_bar_update(&one, |_, p| lens.push(p.entries.len()));
    assert_eq!(lens, vec![1, 3, 1]);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the entries elements are opaque carriers (JSDoc shape
    // `{selector: string, count: number}` documented at
    // ZenBoostsChild.sys.mjs:402, no members observed at this position, no
    // fabricated data), and the dispatch name is the fixed observed constant
    // "ZenBoost:ZapBarUpdate", never derived from entries; the delegation
    // resolves nothing. The caller-side count computation
    // (`querySelectorAll(selector).length`, ZenZapOverlayChild.sys.mjs:171-178)
    // and the `#sendToZapBar` try/catch drop (`:415-421`) are outside the
    // modeled domain. No DOM, no FFI, no command execution, no panic.
    let entries: &[ZapBarEntry] = &[ZapBarEntry, ZapBarEntry, ZapBarEntry];
    let mut seen_name = String::new();
    let mut seen_len = 0usize;
    send_zap_bar_update(entries, |name, payload| {
        seen_name = name.to_string();
        seen_len = payload.entries.len();
    });
    assert_eq!(seen_name, "ZenBoost:ZapBarUpdate");
    assert_eq!(seen_len, 3);
}
