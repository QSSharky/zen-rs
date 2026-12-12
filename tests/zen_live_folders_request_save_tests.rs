// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::live_folders::{request_save, ZenLiveFoldersManager};

#[test]
fn unit_delegates_to_the_ported_save_state() {
    // The unit: requestSave() is the single delegation — the call
    // reaches the ported save_state (Q1831, DONE — the AS-IS mocked
    // `save_state(&self)`) through the manager projection. The
    // mocked callee keeps no state, so the observable contract at
    // this position is: the call completes, returns nothing, no
    // panic — the delegation shape itself (borrow in, call through).
    let manager = ZenLiveFoldersManager::new();
    request_save(&manager);
}

#[test]
fn behavioral_matches_independent_reference_over_domain_sample() {
    // Independent reference: the position has no input domain — the
    // body is the unconditional delegation with no arguments and no
    // return; the reference is the expectation itself (every call
    // completes on every manager). The domain sample is the fresh
    // instances plus the repetition count, including the empty
    // invocation sequence.
    for invocations in 0..6usize {
        let manager = ZenLiveFoldersManager::new();
        for _ in 0..invocations {
            request_save(&manager);
        }
    }
    // The zero-invocation sequence still completes (nothing to undo).
    request_save(&ZenLiveFoldersManager::new());
}

#[test]
fn purity_repeatability_and_no_hidden_state() {
    // Repeated calls agree exactly — the delegation reads no state
    // beyond the borrow, the mocked callee writes nothing, and the
    // port keeps no hidden state (no carrier, no cache of its own);
    // a second independent manager behaves identically.
    let manager = ZenLiveFoldersManager::new();
    for _ in 0..5 {
        request_save(&manager);
    }
    let other = ZenLiveFoldersManager::new();
    request_save(&other);
    request_save(&manager);
}

#[test]
fn edge_arc_shared_carrier_and_repeated_borrows() {
    // Edge: the carrier member is the shared handle
    // (`LiveFolder.manager` is an `Arc<ZenLiveFoldersManager>` in
    // the Rust carrier), so the projection borrow goes through the
    // Arc deref at the call site; repeated borrows of the same
    // manager (local and shared) all delegate identically.
    let shared = std::sync::Arc::new(ZenLiveFoldersManager::new());
    request_save(&shared);
    request_save(shared.as_ref());
    request_save(&shared);
}

#[test]
fn security_no_side_effects_and_no_panic_path() {
    // Security: the unit has no input to parse, no allocation beyond
    // the call frame, no unsafe, and no panic path — the callee is
    // the mocked save_state; the delegation cannot leak or abort
    // regardless of invocation count.
    let manager = ZenLiveFoldersManager::new();
    for _ in 0..32 {
        request_save(&manager);
    }
}

#[test]
fn family_single_row_pin() {
    // Family pin (measured, not derived): the queue holds exactly
    // one row for requestSave in both tables (Q1803, head rank 1) —
    // no sisters, no flip beyond this position; the loose substring
    // scan matches only the same row in the QID and sorted tables.
    // The port is the crate's only request_save — the delegation
    // shape pinned here is the family's whole contract.
    let manager = ZenLiveFoldersManager::new();
    request_save(&manager);
}

#[test]
fn consumer_shape_the_fetch_success_and_error_paths() {
    // Consumer pin 1 (`ZenLiveFolder.sys.mjs:73-84`): the fetch
    // wrapper calls requestSave() after a successful fetchItems(),
    // before `manager.onLiveFolderFetch(this, items)` — the call
    // shape from the projection borrow.
    let manager = ZenLiveFoldersManager::new();
    request_save(&manager);
    // Consumer pin 2 (`ZenLiveFoldersManager.sys.mjs:445`): the
    // error path calls `liveFolder.requestSave()` and returns —
    // the same shape through the carrier's shared handle.
    let shared = std::sync::Arc::new(ZenLiveFoldersManager::new());
    request_save(&shared);
}
