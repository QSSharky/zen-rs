// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::file_group_of;
use std::collections::HashMap;

/// The mime seam frozen at one content type.
fn fixed(mime: &'static str) -> impl Fn(&str) -> Option<String> {
    move |_| Some(mime.to_string())
}

#[test]
fn image_kind_is_pluralized() {
    // Observed contract (`ZenLibraryUtils.sys.mjs:166`): the kind
    // "image" alone becomes "images" (:169) — probe
    // `fg:image-plural`.
    let mut cache = HashMap::new();
    assert_eq!(
        file_group_of(Some("x.png"), fixed("image/png"), &mut cache),
        Some("images")
    );
}

#[test]
fn video_and_audio_kinds_stay_singular() {
    // Only "image" is pluralized; the other kinds pass through
    // verbatim (:169) — probe `fg:video-not-plural` / `fg:audio`.
    let mut cache = HashMap::new();
    assert_eq!(
        file_group_of(Some("x.mp4"), fixed("video/mp4"), &mut cache),
        Some("video")
    );
    assert_eq!(
        file_group_of(Some("x.mp3"), fixed("audio/mpeg"), &mut cache),
        Some("audio")
    );
}

#[test]
fn documents_group_from_the_extension() {
    // No media kind — the `GROUP_BY_EXTENSION` fallback (:171)
    // answers the verbatim documents list — probe `fg:documents`.
    let mut cache = HashMap::new();
    assert_eq!(
        file_group_of(Some("doc.pdf"), fixed("application/pdf"), &mut cache),
        Some("documents")
    );
}

#[test]
fn archives_group_from_the_extension() {
    // The archives list member — probe `fg:archives`.
    let mut cache = HashMap::new();
    assert_eq!(
        file_group_of(Some("arc.zip"), fixed("application/zip"), &mut cache),
        Some("archives")
    );
}

#[test]
fn apps_group_from_the_extension() {
    // The apps list member — probe `fg:apps`.
    let mut cache = HashMap::new();
    assert_eq!(
        file_group_of(
            Some("app.dmg"),
            fixed("application/x-apple-diskimage"),
            &mut cache
        ),
        Some("apps")
    );
}

#[test]
fn the_media_kind_beats_the_extension_group() {
    // The kind branch (:168-170) runs BEFORE the fallback: a `doc`
    // extension under an `image/png` content type answers
    // "images", never "documents" (probe `fg:kind-beats-group`,
    // adversarial priority witness).
    let mut cache = HashMap::new();
    assert_eq!(
        file_group_of(Some("x.doc"), fixed("image/png"), &mut cache),
        Some("images")
    );
}

#[test]
fn unknown_extension_and_type_is_none() {
    // No kind and no group entry — `?? null` (:171) — probe
    // `fg:unknown`.
    let mut cache = HashMap::new();
    assert_eq!(
        file_group_of(Some("x.qqq"), fixed("application/octet-stream"), &mut cache),
        None
    );
}

#[test]
fn adversarial_kind_via_fallback_and_group_boundaries() {
    // Boundaries (distinct witnesses): an `.mkv` with no content
    // type reaches the kind through `EXTRA_KINDS` and answers the
    // SINGULAR "video" — the pluralization only ever touches
    // "image"; `notes.txt` under a text type stays in documents;
    // a bare `x.app` resolves through the apps list (probe
    // `fg:mkv-kind-wins` family + boundary variants).
    let mut cache = HashMap::new();
    assert_eq!(
        file_group_of(Some("movie.mkv"), fixed(""), &mut cache),
        Some("video")
    );
    assert_eq!(
        file_group_of(Some("notes.txt"), fixed("text/plain"), &mut cache),
        Some("documents")
    );
    assert_eq!(
        file_group_of(Some("x.app"), fixed("application/x-executable"), &mut cache),
        Some("apps")
    );
}
