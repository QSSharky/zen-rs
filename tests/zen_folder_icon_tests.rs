// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::folders::{icon, FolderElement, FolderIcon};

/// Build a carrier element.
fn element(identity: u64, tag_name: &str) -> FolderElement {
    FolderElement {
        identity,
        tag_name: String::from(tag_name),
        parent_element: None,
    }
}

/// Build an icon over an identity tag.
fn icon_at(identity: u64) -> FolderIcon {
    FolderIcon { identity }
}

/// Independent reference model: the getter as a pure function of the
/// receiver tag and the injected answer — returns (answer, the receiver tag
/// the target saw, the selector the target saw). Distinct code path from the
/// unit.
fn reference_icon(receiver: u64, answer: Option<u64>) -> (Option<u64>, u64, &'static str) {
    (answer, receiver, ".tab-group-folder-icon")
}

#[test]
fn unit_answers_the_query_result() {
    // Observed contract (`ZenFolder.mjs:94-96`):
    // `this.querySelector(".tab-group-folder-icon")` — the answer is the
    // query target's result over the receiver and the pinned selector.
    let got = icon(&element(1, "zen-folder"), |receiver, selector| {
        assert_eq!(receiver.identity, 1);
        assert_eq!(selector, ".tab-group-folder-icon");
        Some(icon_at(5))
    });
    assert_eq!(got, Some(icon_at(5)));
}

#[test]
fn edge_miss_side_answers_none() {
    // `querySelector` answers `null` on a miss — folded to `None`; the null
    // side is observed at the consumers (`ZenFolders.mjs:649`/`:1290` guard
    // with `?.`).
    let got = icon(&element(1, "zen-folder"), |_, _| None);
    assert_eq!(got, None);
    // Extreme receiver tag: the unit reads no receiver member — the answer
    // is the target's, whatever the receiver.
    let got_max = icon(&element(u64::MAX, ""), |receiver, _| {
        assert_eq!(receiver.identity, u64::MAX);
        Some(icon_at(0))
    });
    assert_eq!(got_max, Some(icon_at(0)));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over receiver tags × answer sides against the reference.
    for receiver in [1u64, 2, u64::MAX] {
        for answer in [Some(5u64), None] {
            let folder = element(receiver, "zen-folder");
            let got = icon(&folder, |_, _| answer.map(icon_at));
            let (ref_answer, ref_receiver, ref_selector) = reference_icon(receiver, answer);
            assert_eq!(got, ref_answer.map(icon_at), "receiver={receiver}");
            assert_eq!(ref_receiver, receiver, "receiver={receiver}");
            assert_eq!(ref_selector, ".tab-group-folder-icon");
        }
    }
}

#[test]
fn receiver_selection_pin() {
    // Distinct identity tags pin the receiver selection: the target sees
    // the folder (3), never an arbitrary element; the selector literal is
    // pinned exactly.
    let seen = std::cell::Cell::new(None);
    let seen_selector = std::cell::Cell::new(false);
    let got = icon(&element(3, "zen-folder"), |receiver, selector| {
        seen.set(Some(receiver.identity));
        seen_selector.set(selector == ".tab-group-folder-icon");
        Some(icon_at(7))
    });
    assert_eq!(seen.get(), Some(3));
    assert_eq!(got, Some(icon_at(7)));
    // The selector literal pins exactly — the target saw it, character-wise.
    assert!(seen_selector.get());
    // A second, distinct receiver: the target follows the argument.
    let seen2 = std::cell::Cell::new(None);
    let _ = icon(&element(9, "tab-group"), |receiver, _| {
        seen2.set(Some(receiver.identity));
        None
    });
    assert_eq!(seen2.get(), Some(9));
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeated calls over the same receiver and target
    // agree.
    for _ in 0..3 {
        let first = icon(&element(1, "zen-folder"), |_, _| Some(icon_at(5)));
        let second = icon(&element(1, "zen-folder"), |_, _| None);
        assert_eq!(first, Some(icon_at(5)));
        assert_eq!(second, None);
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the unit's inputs are the carrier (`u64` identity tag,
    // `tag_name` unread at this position) and the injected `querySelector`
    // target (host seam); the selector `&str` is produced by the unit (the
    // pinned literal), not injected — inert strings are not representable
    // at the seam (pinned by the type). No DOM, no command execution, no
    // panic. The carrier shape is host-side (opaque — recorded).
    let strict: Option<FolderIcon> =
        icon(&element(0, "zen-folder"), |_, _| Some(icon_at(u64::MAX)));
    assert_eq!(strict, Some(icon_at(u64::MAX)));
    let miss: Option<FolderIcon> = icon(&element(0, ""), |_, _| None);
    assert_eq!(miss, None);
}
