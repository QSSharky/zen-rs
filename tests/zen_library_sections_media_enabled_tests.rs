// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #enabled()` —
// `src/zen/library/sections/ZenLibraryMediaSection.mjs:147`
// (Q1635 — size 3). Citation: ZenLibraryMediaSection.mjs:147 —
// the queue row Q1635 (own line, exact, no range). Siblings
// (name-only — the B169 audit lesson): the `enable` setter
// direction (Q1636 — its own binary) and the unrelated share
// `enabled` port (Q2304/Q2994 — the full-path import below is
// what keeps this row's affinity unique, the B175 plan). Pins
// from probe b176_probe.js E1/E2/E4/E5/P-T2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::media::{enable, enabled};

/// The PORT-OWNED dotted pref key — pinned EXACTLY here (dots NOT
/// underscores — the P-T2 differential).
const KEY: &str = "zen.library.media.enabled";

#[test]
fn unit_default_false_on_miss() {
    // E1/E5: an UNSET slot reads the default `false` — and the
    // port forwards the dotted key + the false default VERBATIM
    // (the recorded seam arguments are the observable pin).
    let slot: Option<bool> = None;
    let mut seen_key = String::new();
    let mut seen_default = None;
    let answer = enabled(|k, d| {
        seen_key = k.to_string();
        seen_default = Some(d);
        slot.unwrap_or(d)
    });
    assert_eq!(answer, false);
    assert_eq!(seen_key, KEY);
    assert_eq!(seen_default, Some(false));
}

#[test]
fn unit_verbatim_reads_matrix() {
    // E2: a stored true/false comes back UNCHANGED (no coercion —
    // the host answer passes through verbatim).
    for stored in [true, false] {
        let answer = enabled(|_k, d| Some(stored).unwrap_or(d));
        assert_eq!(answer, stored);
    }
}

#[test]
fn unit_roundtrip_enable_then_enabled() {
    // E4 (family): the Q1636 `enable` direction writes `true` under
    // the SAME key; the getter then answers true through a common
    // host slot (full-path sibling call — the B173 precedent).
    let mut slot: Option<bool> = None;
    enable(|k, v| {
        assert_eq!(k, KEY);
        slot = Some(v);
    });
    let answer = enabled(|k, d| {
        assert_eq!(k, KEY);
        slot.unwrap_or(d)
    });
    assert_eq!(answer, true);
}

#[test]
fn unit_one_host_call_per_read() {
    // The read makes EXACTLY ONE host call (no double-read, no
    // cache-shape re-query).
    let calls = std::cell::Cell::new(0usize);
    let answer = enabled(|_k, d| {
        calls.set(calls.get() + 1);
        d
    });
    assert_eq!(answer, false);
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 reads on the same slot — byte-stable answer.
    let slot = Some(true);
    for _ in 0..1000 {
        let answer = enabled(|_k, d| slot.unwrap_or(d));
        assert_eq!(answer, true);
    }
}

#[test]
fn unit_default_argument_always_false() {
    // E5 port-side: EVERY read forwards `false` as the default —
    // a port that mangled the default (true, or the stored value)
    // fails this pin.
    let slot = Some(true);
    let mut defaults: Vec<bool> = Vec::new();
    for _ in 0..10 {
        let answer = enabled(|_k, d| {
            defaults.push(d);
            slot.unwrap_or(d)
        });
        assert_eq!(answer, true);
    }
    assert!(defaults.iter().all(|&d| !d));
    assert_eq!(defaults.len(), 10);
}

#[test]
fn security_no_input_surface() {
    // SECURITY: the key/default are PORT-OWNED literals — no
    // argument of the port can steer the pref address (an
    // injection-shaped key is not even expressible); the seam
    // receives immutable strings only. No DOM, no FFI beyond the
    // single injected pref hop, no panic.
    let mut seen: Vec<(String, bool)> = Vec::new();
    let answer = enabled(|k, d| {
        seen.push((k.to_string(), d));
        false
    });
    assert_eq!(answer, false);
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].0, KEY);
    assert!(!seen[0].0.contains('\n'));
    assert!(!seen[0].0.contains(';'));
}
