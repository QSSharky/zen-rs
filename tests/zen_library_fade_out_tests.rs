// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{fade_out, Keyframe, CHROME_OUT};
use serde_json::{json, Value};

/// One keyframe with a single numeric `opacity` member.
fn opacity_frame(opacity: f64) -> Keyframe {
    let mut m = Keyframe::new();
    m.insert("opacity".to_string(), Value::from(opacity));
    m
}

#[test]
fn unit_closing_replaces_with_three_pinned_offsets() {
    // The closing branch replaces the arriving keyframes with three:
    // the LAST frame at offset 0, the FIRST frame at offset CHROME_OUT,
    // the FIRST frame at offset 1 — the other members ride along.
    let input = vec![opacity_frame(0.0), opacity_frame(1.0)];
    let out = fade_out(&input, false);
    assert_eq!(out.len(), 3);
    assert_eq!(out[0].get("offset"), Some(&Value::from(0.0)));
    assert_eq!(out[1].get("offset"), Some(&Value::from(CHROME_OUT)));
    assert_eq!(out[2].get("offset"), Some(&Value::from(1.0)));
    assert_eq!(out[0].get("opacity"), Some(&Value::from(1.0)));
    assert_eq!(out[1].get("opacity"), Some(&Value::from(0.0)));
    assert_eq!(out[2].get("opacity"), Some(&Value::from(0.0)));
}

#[test]
fn unit_opening_passes_input_through_unchanged() {
    // The opening branch is the pass-through: every frame keeps its
    // members AND any pre-existing offset (unlike the closing branch,
    // which overwrites `offset`).
    let mut f0 = Keyframe::new();
    f0.insert("opacity".to_string(), Value::from(0.0));
    f0.insert("offset".to_string(), Value::from(0.2));
    let mut f1 = Keyframe::new();
    f1.insert("opacity".to_string(), Value::from(1.0));
    f1.insert("offset".to_string(), Value::from(0.8));
    let input = vec![f0, f1];
    let out = fade_out(&input, true);
    assert_eq!(out, input);
}

#[test]
fn behavioral_matches_independent_reference_over_domain_sample() {
    // Independent reference: the expected closing output built through
    // the `json!` macro (a distinct construction path from the unit's
    // clone-and-insert), compared key-set and value-exact.
    let input = vec![opacity_frame(0.0), opacity_frame(1.0)];
    let out = fade_out(&input, false);
    let expected: Vec<Keyframe> = [
        json!({ "opacity": 1.0, "offset": 0.0 }),
        json!({ "opacity": 0.0, "offset": 0.25 }),
        json!({ "opacity": 0.0, "offset": 1.0 }),
    ]
    .iter()
    .map(|v| v.as_object().expect("json object").clone())
    .collect();
    assert_eq!(out, expected);
}

#[test]
fn edge_empty_input_yields_three_offset_only_frames() {
    // JS edge kept verbatim: on an empty list `arriving.at(-1)` and
    // `arriving[0]` are `undefined`, and spreading `undefined` adds no
    // keys — the closing branch still yields three offset-only frames.
    let out = fade_out(&[], false);
    assert_eq!(out.len(), 3);
    let offsets = [0.0, CHROME_OUT, 1.0];
    for (i, off) in offsets.into_iter().enumerate() {
        assert_eq!(out[i].len(), 1);
        assert_eq!(out[i].get("offset"), Some(&Value::from(off)));
    }
    // The opening branch on an empty list stays empty.
    assert!(fade_out(&[], true).is_empty());
}

#[test]
fn purity_input_slice_and_frames_untouched() {
    // The unit borrows the slice and clones the frames it spreads — the
    // caller's list and its frames are unchanged after the call.
    let input = vec![opacity_frame(0.0), opacity_frame(1.0)];
    let before = input.clone();
    let _ = fade_out(&input, false);
    assert_eq!(input, before);
    let _ = fade_out(&input, true);
    assert_eq!(input, before);
}

#[test]
fn edge_existing_offset_overwritten_other_members_kept() {
    // The consumer shape at `:335` (header fade — frames already carry
    // `offset`): the closing branch overwrites `offset` (the literal key
    // follows the spread in the object literal) and keeps the other
    // members of the source frames.
    let mut f0 = Keyframe::new();
    f0.insert("opacity".to_string(), Value::from(0.0));
    f0.insert("offset".to_string(), Value::from(0.0));
    let mut f1 = Keyframe::new();
    f1.insert("opacity".to_string(), Value::from(0.0));
    f1.insert("offset".to_string(), Value::from(0.3));
    let mut f2 = Keyframe::new();
    f2.insert("opacity".to_string(), Value::from(1.0));
    f2.insert("offset".to_string(), Value::from(1.0));
    let out = fade_out(&[f0, f1, f2], false);
    assert_eq!(out.len(), 3);
    // frame 0 derives from the LAST input frame (opacity 1), offset -> 0
    assert_eq!(out[0].get("opacity"), Some(&Value::from(1.0)));
    assert_eq!(out[0].get("offset"), Some(&Value::from(0.0)));
    // frames 1-2 derive from the FIRST input frame (opacity 0)
    assert_eq!(out[1].get("opacity"), Some(&Value::from(0.0)));
    assert_eq!(out[1].get("offset"), Some(&Value::from(CHROME_OUT)));
    assert_eq!(out[2].get("opacity"), Some(&Value::from(0.0)));
    assert_eq!(out[2].get("offset"), Some(&Value::from(1.0)));
    // every frame carries exactly the two members
    for frame in &out {
        assert_eq!(frame.len(), 2);
    }
}

#[test]
fn security_chrome_out_pinned_and_no_panic_on_large_input() {
    // Family/constant pin: CHROME_OUT is exactly 0.25 and distinct from
    // the unported sibling morph constant HANDOVER (0.3) — the closing
    // branch's middle offset is pinned to CHROME_OUT, not to any sibling.
    assert_eq!(CHROME_OUT, 0.25);
    assert_ne!(CHROME_OUT, 0.3);
    // No panic on a large input; the opening path clones the whole list.
    let big: Vec<Keyframe> = (0..1000).map(|i| opacity_frame(i as f64)).collect();
    let out = fade_out(&big, false);
    assert_eq!(out.len(), 3);
    assert_eq!(out[0].get("opacity"), Some(&Value::from(999.0)));
    assert_eq!(out[1].get("opacity"), Some(&Value::from(0.0)));
    assert_eq!(fade_out(&big, true), big);
}
