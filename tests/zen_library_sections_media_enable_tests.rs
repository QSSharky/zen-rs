// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#enable()` —
// `src/zen/library/sections/ZenLibraryMediaSection.mjs:151`
// (Q1636 — size 3). Citation: ZenLibraryMediaSection.mjs:151 —
// the queue row Q1636 (own line, exact, no range). Sibling
// (name-only — the B169 audit lesson): the `enabled` getter
// direction (Q1635 — its own binary; the round-trip below uses
// the full-path sibling call — the B173/B175 precedent). Pins
// from probe b176_probe.js E3/E4/P-T2 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::media::{enable, enabled};

/// The PORT-OWNED dotted pref key — pinned EXACTLY here (the P-T2
/// differential: the underscore variant addresses a DIFFERENT
/// slot and misses).
const KEY: &str = "zen.library.media.enabled";

#[test]
fn unit_writes_true_verbatim() {
    // E3: the write stores the literal `true` under the dotted
    // key — the recorded seam arguments are the observable pin.
    let slot: Option<bool> = None;
    let cell = std::cell::RefCell::new(slot);
    enable(|k, v| {
        assert_eq!(k, KEY);
        *cell.borrow_mut() = Some(v);
    });
    assert_eq!(*cell.borrow(), Some(true));
}

#[test]
fn unit_key_dotted_verbatim() {
    // P-T2: the key string is the EXACT dotted form — a port that
    // mangled dots to underscores would address a different slot.
    let mut seen = String::new();
    enable(|k, _v| {
        seen = k.to_string();
    });
    assert_eq!(seen, KEY);
    assert_ne!(seen, "zen.library.media_enabled");
}

#[test]
fn unit_no_return_value() {
    // E3: the JS expression evaluates to undefined — the port
    // returns `()` (the type-level pin: the call IS the statement;
    // binding it as () compiles or the port grew a value).
    let r: () = enable(|_k, _v| {});
    let _ = r;
}

#[test]
fn unit_roundtrip_enable_then_enabled() {
    // E4 (family): after the write, the getter direction answers
    // true through a common host slot (full-path sibling call).
    let cell = std::cell::RefCell::new(None);
    enable(|_k, v| {
        *cell.borrow_mut() = Some(v);
    });
    let answer = enabled(|_k, d| cell.borrow().unwrap_or(d));
    assert_eq!(answer, true);
}

#[test]
fn unit_one_host_call_per_write() {
    // The write makes EXACTLY ONE host call (no double-set).
    let calls = std::cell::Cell::new(0usize);
    enable(|_k, _v| {
        calls.set(calls.get() + 1);
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_purity_x1000_idempotent() {
    // P-L: 1000 repeated writes — idempotent (the value is the
    // SAME literal true every time; the final read stays true).
    let cell = std::cell::RefCell::new(None);
    for _ in 0..1000 {
        enable(|_k, v| {
            *cell.borrow_mut() = Some(v);
        });
    }
    assert_eq!(*cell.borrow(), Some(true));
    let answer = enabled(|_k, d| cell.borrow().unwrap_or(d));
    assert_eq!(answer, true);
}

#[test]
fn unit_family_interleaving_write_read() {
    // Adversarial interleaving of the pair directions through one
    // slot: the write always lands true, the read always answers
    // from the slot (no cross-talk, no stale default).
    let cell = std::cell::RefCell::new(None);
    let mut reads = 0usize;
    for _ in 0..100 {
        enable(|_k, v| {
            *cell.borrow_mut() = Some(v);
        });
        let answer = enabled(|_k, d| cell.borrow().unwrap_or(d));
        assert_eq!(answer, true);
        reads += 1;
    }
    assert_eq!(reads, 100);
}
