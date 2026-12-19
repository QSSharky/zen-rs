// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `kindFor(fileName)` —
// `src/zen/library/sections/ZenLibraryMediaSection.mjs:44`
// (Q1627 — size 10, top-level function). Citation:
// ZenLibraryMediaSection.mjs:44 — the queue row Q1627 (own line,
// exact). Siblings (name-only — the B169 audit lesson): the DONE
// utils it COMPOSES (`media_kind_of` Q1446 / `can_draw_thumbnail`
// Q1448 — zen_library_utils.rs:213/:262, the in-crate
// `file_group_of` → `media_kind_of` precedent). Pins from probe
// b347_probe.js KF1–KF7 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::library::sections::media::kind_for;
use std::cell::Cell;
use std::collections::HashMap;

fn run_kind_for(
    file_name: Option<&str>,
    mime_lookup: impl Fn(&str) -> Option<String>,
    cache: &mut HashMap<String, String>,
) -> Option<&'static str> {
    kind_for(file_name, mime_lookup, cache)
}

/// The mime seam answering from a fixed table (the extension →
/// content-type model of the browser side).
fn mime_of(ext: &str) -> Option<String> {
    match ext {
        "mp4" => Some("video/mp4".to_string()),
        "png" => Some("image/png".to_string()),
        "svg" => Some("image/svg+xml".to_string()),
        "mp3" => Some("audio/mpeg".to_string()),
        "txt" => Some("text/plain".to_string()),
        _ => None,
    }
}

#[test]
fn unit_video_mime_passthrough() {
    // KF1: the "video" kind passes through VERBATIM (the
    // media_kind_of leg — a video/ content type; the port answers
    // "video" without consulting the canDrawThumbnail leg).
    let mut cache = HashMap::new();
    let answer = run_kind_for(Some("clip.mp4"), mime_of, &mut cache);
    assert_eq!(answer, Some("video"));
}

#[test]
fn unit_video_extra_kind_mkv() {
    // The EXTRA_KINDS fallback leg (zen_library_utils.rs:87 — the
    // verbatim mkv table): an mkv with NO content type still
    // answers "video" — the port's video leg fires on the kind
    // alone (the mime seam never matters here).
    let mut cache = HashMap::new();
    let answer = run_kind_for(Some("movie.mkv"), |_| None, &mut cache);
    assert_eq!(answer, Some("video"));
}

#[test]
fn unit_image_drawable_answer_image() {
    // KF2: image + canDrawThumbnail TRUE — "image" (the drawable
    // leg: image/png is NOT in the NOT_DRAWN set).
    let mut cache = HashMap::new();
    let answer = run_kind_for(Some("photo.png"), mime_of, &mut cache);
    assert_eq!(answer, Some("image"));
}

#[test]
fn unit_image_not_drawn_answer_file() {
    // KF3: image + canDrawThumbnail FALSE — "file" (the
    // thumbnail-ineligible leg: image/svg+xml IS in the NOT_DRAWN
    // set — the can_draw_thumbnail conjunction fails).
    let mut cache = HashMap::new();
    let answer = run_kind_for(Some("icon.svg"), mime_of, &mut cache);
    assert_eq!(answer, Some("file"));
}

#[test]
fn quirk_audio_kind_answer_null() {
    // KF4: the QUIRK — "audio" is DROPPED (the grid shows only
    // video/image/file): an audio/ content type answers None. The
    // EXTRA_KINDS ogg leg (audio) drops the SAME way.
    let mut cache = HashMap::new();
    assert_eq!(run_kind_for(Some("song.mp3"), mime_of, &mut cache), None);
    let mut cache2 = HashMap::new();
    assert_eq!(run_kind_for(Some("song.ogg"), |_| None, &mut cache2), None);
}

#[test]
fn unit_null_kind_answer_null_lazy_leg() {
    // KF5: a null media kind (text/plain) answers None — and the
    // seam ran EXACTLY ONCE (the media_kind_of leg only). The
    // canDrawThumbnail leg is STRUCTURALLY unreachable for
    // non-image kinds (the port's if-chain consults it ONLY inside
    // the image branch — the probe KF5 lazy witness is the Node
    // model; note the caller-owned cache would mask a second seam
    // call anyway, so the count pins the FIRST leg).
    let calls = Cell::new(0usize);
    let mut cache = HashMap::new();
    let answer = run_kind_for(
        Some("notes.txt"),
        |ext| {
            calls.set(calls.get() + 1);
            mime_of(ext)
        },
        &mut cache,
    );
    assert_eq!(answer, None);
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_no_extension_no_seam() {
    // The ct:no-ext-calls chain (zen_library_utils.rs:188 — the
    // `!extension` guard returns BEFORE the mime seam): a name
    // without a usable extension never reaches the seam — None +
    // 0 calls (the kind leg answers null the same way).
    let calls = Cell::new(0usize);
    let mut cache = HashMap::new();
    let answer = run_kind_for(
        Some("notes"),
        |ext| {
            calls.set(calls.get() + 1);
            mime_of(ext)
        },
        &mut cache,
    );
    assert_eq!(answer, None);
    assert_eq!(calls.get(), 0);
}

#[test]
fn purity_1000_deterministic() {
    // KF7: x1000 — deterministic per kind class (the cache is
    // caller-owned — the same inputs answer the same regardless of
    // the sharing; the four kind classes cycle).
    let mut cache = HashMap::new();
    for i in 0..1000 {
        let file = match i % 4 {
            0 => Some("clip.mp4"),
            1 => Some("photo.png"),
            2 => Some("song.mp3"),
            _ => Some("notes.txt"),
        };
        let first = run_kind_for(file, mime_of, &mut cache);
        let second = run_kind_for(file, mime_of, &mut cache);
        assert_eq!(first, second, "nondeterministic at i={i}");
    }
}
