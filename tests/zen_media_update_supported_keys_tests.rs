// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updateSupportedKeys()` —
// `src/zen/media/ZenMediaController.sys.mjs:239` (Q1914): the
// per-key button-disable sweep. Pins from probe b115_probe.js P2
// (Node v24 host-language reimplementation with recording harness;
// NOT original-code runs).
use rewritten_rust::zen::media::{on_supported_keys_change, update_supported_keys};
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

fn keys_of(controller_keys: &[&str]) -> Vec<String> {
    controller_keys.iter().map(|k| k.to_string()).collect()
}

#[test]
fn unit_all_supported_all_enabled() {
    // P2a: the controller supports ALL static keys → every button
    // enabled (disabled=false ×3).
    let h = Harness::default();
    update_supported_keys(
        || keys_of(&["playpause", "previoustrack", "nexttrack"]),
        |_| 1,
        |b, disabled| h.log.borrow_mut().push(format!("disabled:{b}:{disabled}")),
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            "disabled:1:false".to_string(),
            "disabled:1:false".to_string(),
            "disabled:1:false".to_string()
        ]
    );
}

#[test]
fn unit_key_order_and_selectors() {
    // P2e/P2f: the static key order VERBATIM (playpause,
    // previoustrack, nexttrack — :28) and the selector template
    // `.zen-media-${key}-button` VERBATIM.
    let h = Harness::default();
    update_supported_keys(
        || Vec::new(),
        |sel| {
            h.log.borrow_mut().push(sel.to_string());
            1
        },
        |_, _| {},
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            ".zen-media-playpause-button".to_string(),
            ".zen-media-previoustrack-button".to_string(),
            ".zen-media-nexttrack-button".to_string()
        ]
    );
}

#[test]
fn unit_none_supported_all_disabled() {
    // P2c: the controller supports NOTHING → every button disabled
    // (the `!includes` inversion).
    let h = Harness::default();
    let dis = std::cell::RefCell::new(Vec::new());
    update_supported_keys(
        || keys_of(&[]),
        |sel| {
            dis.borrow_mut().push(sel.to_string());
            1
        },
        |_, disabled| dis.borrow_mut().push(disabled.to_string()),
    );
    assert_eq!(
        *dis.borrow(),
        vec![
            ".zen-media-playpause-button",
            "true",
            ".zen-media-previoustrack-button",
            "true",
            ".zen-media-nexttrack-button",
            "true"
        ]
    );
}

#[test]
fn unit_partial_supported() {
    // P2d: only nexttrack supported → the first two disabled, the
    // third enabled.
    let h = Harness::default();
    let dis = std::cell::RefCell::new(Vec::new());
    update_supported_keys(
        || keys_of(&["nexttrack"]),
        |_| 1,
        |_, disabled| dis.borrow_mut().push(disabled.to_string()),
    );
    assert_eq!(*dis.borrow(), vec!["true", "true", "false"]);
}

#[test]
fn unit_keys_read_inside_loop() {
    // P2b: the controller keys are read ONCE PER KEY (three reads —
    // the JS property access inside the loop body mirrors; the
    // count witness).
    let h = Harness::default();
    let reads = std::cell::Cell::new(0_usize);
    update_supported_keys(
        || {
            reads.set(reads.get() + 1);
            keys_of(&["playpause"])
        },
        |_| u64::MAX,
        |_, _| {},
    );
    assert_eq!(reads.get(), 3);
}

#[test]
fn unit_disabled_write_unconditional() {
    // The disabled write fires for EVERY key (no guard — the source
    // has no null check; a missing button would throw in JS — the
    // recorded quirk; the write itself is unconditional).
    let writes = std::cell::Cell::new(0_usize);
    update_supported_keys(
        || keys_of(&[]),
        |_| 7,
        |b, _| {
            assert_eq!(b, 7);
            writes.set(writes.get() + 1);
        },
    );
    assert_eq!(writes.get(), 3);
}

#[test]
fn family_adapter_body() {
    // P3b: this updater IS the body behind the Q1904 adapter
    // (#onSupportedKeysChange → this.updateSupportedKeys()) — the
    // adapter delegates; the sweep does the work.
    let h = Harness::default();
    on_supported_keys_change(|| {
        update_supported_keys(
            || keys_of(&["playpause", "previoustrack", "nexttrack"]),
            |_| 1,
            |_, _| h.log.borrow_mut().push("sweep".to_string()),
        )
    });
    assert_eq!(h.log.borrow().len(), 3); // one disabled-write per key
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical selector logs.
    let h = Harness::default();
    for _ in 0..1000 {
        update_supported_keys(
            || keys_of(&["nexttrack"]),
            |sel| {
                h.log.borrow_mut().push(sel.to_string());
                1
            },
            |_, _| {},
        );
    }
    assert_eq!(h.log.borrow().len(), 3000);
    assert_eq!(h.log.borrow()[0], h.log.borrow()[3]);
}

#[test]
fn security_no_surface() {
    // The key list is a fixed VERBATIM const; the controller keys
    // are compared with `==` (no format/regex surface — a hostile
    // key string is inert data).
    let h = Harness::default();
    update_supported_keys(
        || keys_of(&["{}{:#?}"]),
        |sel| {
            h.log.borrow_mut().push(sel.to_string());
            1
        },
        |_, _| {},
    );
    assert!(h.log.borrow().iter().all(|s| s.starts_with(".zen-media-")));
}
