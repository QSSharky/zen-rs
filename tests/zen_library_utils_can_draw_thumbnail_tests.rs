// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::can_draw_thumbnail;
use std::collections::HashMap;

/// The mime seam frozen at one content type.
fn fixed(mime: &'static str) -> impl Fn(&str) -> Option<String> {
    move |_| Some(mime.to_string())
}

/// The verbatim `NOT_DRAWN` set (`ZenLibraryUtils.sys.mjs:99-111`).
const NOT_DRAWN: [&str; 11] = [
    "image/svg+xml",
    "image/heic",
    "image/heic-sequence",
    "image/heif",
    "image/heif-sequence",
    "image/jxl",
    "image/tiff",
    "image/x-canon-cr2",
    "image/x-nikon-nef",
    "image/x-sony-arw",
    "image/x-adobe-dng",
];

#[test]
fn drawable_image_type_is_true() {
    // Observed contract (`ZenLibraryUtils.sys.mjs:178`): an
    // `image/` content type outside the refused set stands in for
    // its icon (:180) — probe `dt:image-png`.
    let mut cache = HashMap::new();
    assert!(can_draw_thumbnail(
        Some("x.png"),
        fixed("image/png"),
        &mut cache
    ));
}

#[test]
fn video_and_non_image_types_are_false() {
    // The startsWith leg fails for anything not `image/` — probe
    // `dt:video` / `dt:pdf`.
    let mut cache = HashMap::new();
    assert!(!can_draw_thumbnail(
        Some("x.mp4"),
        fixed("video/mp4"),
        &mut cache
    ));
    assert!(!can_draw_thumbnail(
        Some("x.pdf"),
        fixed("application/pdf"),
        &mut cache
    ));
}

#[test]
fn empty_type_fails_the_prefix_leg() {
    // The guard-less "" from a missing extension answers false —
    // `"".startsWith("image/")` is false (probe `dt:empty-type`).
    let mut cache = HashMap::new();
    assert!(!can_draw_thumbnail(Some("abc"), fixed(""), &mut cache));
}

#[test]
fn every_not_drawn_member_is_rejected() {
    // All eleven `NOT_DRAWN` members answer false through the
    // `!NOT_DRAWN.has(type)` leg (:180) — probe `dt:not-drawn`
    // looped over the verbatim table.
    for mime in NOT_DRAWN {
        let mut cache = HashMap::new();
        assert!(
            !can_draw_thumbnail(Some("x.any"), fixed(mime), &mut cache),
            "{mime}"
        );
    }
}

#[test]
fn images_outside_the_set_are_drawable() {
    // The set is a refusal list, not an allow list — other image
    // types stay drawable (probe `dt:image-other`, distinct
    // witnesses).
    let mut cache = HashMap::new();
    assert!(can_draw_thumbnail(
        Some("x.webp"),
        fixed("image/webp"),
        &mut cache
    ));
    assert!(can_draw_thumbnail(
        Some("x.jpg"),
        fixed("image/jpeg"),
        &mut cache
    ));
}

#[test]
fn adversarial_set_membership_is_exact_not_a_prefix() {
    // `Set.has` compares WHOLE types: `image/svg+xml_extra` is a
    // non-member and stays drawable, while `images/png` fails the
    // startsWith leg (`images/` is not `image/`) — adversarial
    // near-misses on both sides of the conjunction.
    let mut cache = HashMap::new();
    assert!(can_draw_thumbnail(
        Some("x.a"),
        fixed("image/svg+xml_extra"),
        &mut cache
    ));
    assert!(!can_draw_thumbnail(
        Some("x.b"),
        fixed("images/png"),
        &mut cache
    ));
}

#[test]
fn adversarial_whitespace_variant_of_a_member() {
    // A trailing space breaks the exact membership but not the
    // prefix — the type stays drawable (adversarial: the set is
    // not trimmed, mirroring `Set.has` semantics).
    let mut cache = HashMap::new();
    assert!(can_draw_thumbnail(
        Some("x.c"),
        fixed("image/heic "),
        &mut cache
    ));
}
