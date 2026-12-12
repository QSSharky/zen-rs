// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::rc::Rc;

use rewritten_rust::zen::about::start_download;

fn reference_start_download(updater: Option<&dyn Fn()>) -> usize {
    // Independent test reference for `this.#updater?.allowUpdateDownload();`
    // (zen-about.js:225-227): optional-chain dispatch — one
    // `allowUpdateDownload()` when an updater exists, nothing when null
    // (`#updater = null` at :27). Returns the observed dispatch count.
    match updater {
        Some(f) => {
            f();
            1
        }
        None => 0,
    }
}

#[test]
fn unit_dispatches_once_when_updater_present() {
    let calls = Rc::new(Cell::new(0usize));
    let updater = || calls.set(calls.get() + 1);
    start_download(Some(&updater));
    assert_eq!(calls.get(), 1);
}

#[test]
fn edge_null_updater_is_inert_and_repeated_calls_independent() {
    // Null-guard path: no panic, no state, nothing performed.
    start_download(None);
    start_download(None);
    // Present updater: every call dispatches independently (no hidden state,
    // no dedup — the original has no guard beyond the optional chain).
    let calls = Rc::new(Cell::new(0usize));
    let updater = || calls.set(calls.get() + 1);
    start_download(Some(&updater));
    start_download(Some(&updater));
    start_download(None);
    start_download(Some(&updater));
    assert_eq!(calls.get(), 3);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let impl_calls = Rc::new(Cell::new(0usize));
    let updater = || impl_calls.set(impl_calls.get() + 1);
    start_download(Some(&updater));
    start_download(None);

    let ref_calls = Rc::new(Cell::new(0usize));
    let ref_updater = || ref_calls.set(ref_calls.get() + 1);
    let count = reference_start_download(Some(&ref_updater));
    let null_count = reference_start_download(None);

    assert_eq!(impl_calls.get(), ref_calls.get());
    assert_eq!(count, 1);
    assert_eq!(null_count, 0);
}

#[test]
fn security_no_string_surface_no_download_side_effects() {
    // The parameter is `Option<&dyn Fn()>` — caller-controlled code, not data:
    // `<script>alert(1)</script>`, `javascript:alert(1)`, `; rm -rf /` are not
    // representable as inputs. The real download start (AppUpdater/FFI/network)
    // is outside the modeled domain — the injected closure is a test counter;
    // no network, no command execution, no panic on None.
    start_download(None);
    let touched = Rc::new(Cell::new(false));
    let updater = || touched.set(true);
    start_download(Some(&updater));
    assert!(touched.get());
}
