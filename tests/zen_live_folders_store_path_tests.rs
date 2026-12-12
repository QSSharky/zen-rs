// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;

use rewritten_rust::zen::live_folders::store_path;

/// Recording seam for the PathUtils.join FFI: captures the arguments
/// verbatim and returns a deterministic marker — the join semantics
/// belong to the host (unported FFI), the unit must pass through.
struct RecordingJoin {
    calls: std::cell::Cell<usize>,
    seen: RefCell<Vec<(String, String)>>,
}

impl RecordingJoin {
    fn new() -> Self {
        Self {
            calls: std::cell::Cell::new(0),
            seen: RefCell::new(Vec::new()),
        }
    }

    fn record(&self, first: &str, second: &str) -> String {
        self.calls.set(self.calls.get() + 1);
        self.seen
            .borrow_mut()
            .push((first.to_string(), second.to_string()));
        format!("joined:{first}|{second}")
    }
}

#[test]
fn unit_argument_order_profile_dir_first() {
    // The original body is `PathUtils.join(PathUtils.profileDir,
    // this.#saveFilename)` — profileDir FIRST, saveFilename SECOND.
    let recorder = RecordingJoin::new();
    let result = store_path("/profile", "state.jsonlz4", |a, b| recorder.record(a, b));
    assert_eq!(result, "joined:/profile|state.jsonlz4");
    let seen = recorder.seen.borrow();
    assert_eq!(seen.len(), 1);
    assert_eq!(
        seen[0],
        ("/profile".to_string(), "state.jsonlz4".to_string())
    );
}

#[test]
fn unit_returns_seam_result_verbatim() {
    // The port returns the seam result verbatim — no path
    // normalization is added (the original delegates entirely to
    // PathUtils; fabricating join semantics is out of scope).
    let recorder = RecordingJoin::new();
    let result = store_path("dir", "file", |a, b| recorder.record(a, b));
    assert_eq!(result, "joined:dir|file");
    // A seam returning an unrelated marker passes through unchanged.
    let other = store_path("x", "y", |_a, _b| String::from("host-result"));
    assert_eq!(other, "host-result");
}

#[test]
fn unit_seam_called_exactly_once() {
    // One getter read = one join call (no duplication, no caching
    // beyond the single observed call site).
    let recorder = RecordingJoin::new();
    let _ = store_path("/p", "f", |a, b| recorder.record(a, b));
    assert_eq!(recorder.calls.get(), 1);
}

#[test]
fn domain_observed_call_shape() {
    // The observed position: profileDir + the carrier's observed
    // #saveFilename constant ("zen-live-folders.jsonlz4", :35) —
    // the recorded arguments match the observed call shape exactly.
    let recorder = RecordingJoin::new();
    let _ = store_path("/mock/profileDir", "zen-live-folders.jsonlz4", |a, b| {
        recorder.record(a, b)
    });
    let seen = recorder.seen.borrow();
    assert_eq!(
        seen[0],
        (
            "/mock/profileDir".to_string(),
            "zen-live-folders.jsonlz4".to_string()
        )
    );
}

#[test]
fn edge_empty_inputs_pass_through() {
    // Empty profileDir / saveFilename reach the seam unchanged — the
    // unit adds no validation (the original delegates entirely).
    let recorder = RecordingJoin::new();
    let result = store_path("", "", |a, b| recorder.record(a, b));
    assert_eq!(result, "joined:|");
    let seen = recorder.seen.borrow();
    assert_eq!(seen[0], (String::new(), String::new()));
}

#[test]
fn purity_repeated_calls_same_result() {
    // The getter reads two projections and calls the seam — no
    // hidden state: identical inputs give identical outputs.
    let recorder = RecordingJoin::new();
    let first = store_path("/p", "f.jsonlz4", |a, b| recorder.record(a, b));
    let second = store_path("/p", "f.jsonlz4", |a, b| recorder.record(a, b));
    assert_eq!(first, second);
    assert_eq!(recorder.calls.get(), 2);
}

#[test]
fn family_sister_filename_generic() {
    // Family pin: the unit is filename-generic — the sisters Q0553
    // (ZenBoostsManager, "zen-boosts.jsonlz4") and Q2386
    // (ZenSpaceRoutingManager, "zen-space-routing.jsonlz4") use the
    // same getter shape; their positions stay module-prefixed future
    // work and are NOT fabricated here (the seam shape holds).
    for filename in ["zen-boosts.jsonlz4", "zen-space-routing.jsonlz4"] {
        let recorder = RecordingJoin::new();
        let result = store_path("/profile", filename, |a, b| recorder.record(a, b));
        let seen = recorder.seen.borrow();
        assert_eq!(seen[0].1, filename);
        assert_eq!(result, format!("joined:/profile|{filename}"));
    }
}
