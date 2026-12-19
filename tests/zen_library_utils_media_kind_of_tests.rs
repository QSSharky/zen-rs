// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::media_kind_of;
use std::collections::HashMap;

/// The mime seam frozen at one content type — every extension
/// answers the same, isolating the kind logic from the lookup.
fn fixed(mime: &'static str) -> impl Fn(&str) -> Option<String> {
    move |_| Some(mime.to_string())
}

#[test]
fn image_prefix_kind() {
    // Observed contract (`ZenLibraryUtils.sys.mjs:152`): a content
    // type starting with `image/` answers "image" (:154-157) —
    // probe `mk:image`.
    let mut cache = HashMap::new();
    assert_eq!(
        media_kind_of(Some("x.png"), fixed("image/png"), &mut cache),
        Some("image")
    );
}

#[test]
fn video_prefix_kind() {
    // The second loop entry — probe `mk:video-prefix`.
    let mut cache = HashMap::new();
    assert_eq!(
        media_kind_of(Some("x.mp4"), fixed("video/mp4"), &mut cache),
        Some("video")
    );
}

#[test]
fn audio_prefix_kind() {
    // The third loop entry — probe `mk:audio-prefix`.
    let mut cache = HashMap::new();
    assert_eq!(
        media_kind_of(Some("x.mp3"), fixed("audio/mpeg"), &mut cache),
        Some("audio")
    );
}

#[test]
fn non_media_type_is_none() {
    // No prefix match and no `EXTRA_KINDS` entry — the `?? null`
    // leg (:159) answers null (probe `mk:other-type` / `mk:text`).
    let mut cache = HashMap::new();
    assert_eq!(
        media_kind_of(Some("x.pdf"), fixed("application/pdf"), &mut cache),
        None
    );
    assert_eq!(
        media_kind_of(Some("x.html"), fixed("text/html"), &mut cache),
        None
    );
}

#[test]
fn mkv_extension_falls_back_to_video() {
    // The browser types Matroska as nothing — the `EXTRA_KINDS`
    // fallback (:159) carries it (probe `mk:mkv-extra`).
    let mut cache = HashMap::new();
    assert_eq!(
        media_kind_of(Some("x.mkv"), fixed(""), &mut cache),
        Some("video")
    );
}

#[test]
fn ogg_extension_falls_back_to_audio() {
    // Ogg is reported as a container, not as sound — the fallback
    // table corrects it (probe `mk:ogg-extra`).
    let mut cache = HashMap::new();
    assert_eq!(
        media_kind_of(Some("x.ogg"), fixed(""), &mut cache),
        Some("audio")
    );
}

#[test]
fn no_extension_is_none() {
    // The type is "" (guard) and `EXTRA_KINDS` holds no "" key —
    // `get("") ?? null` answers null (probe `mk:no-ext`).
    let mut cache = HashMap::new();
    assert_eq!(media_kind_of(Some("abc"), fixed(""), &mut cache), None);
    assert_eq!(media_kind_of(None, fixed(""), &mut cache), None);
}

#[test]
fn content_type_beats_the_extra_kinds_fallback() {
    // The startsWith loop runs BEFORE the fallback: an `image/png`
    // type on an `.mkv` name answers "image", never "video" —
    // probe `mk:image-before-video` (fixed loop order
    // image/video/audio, :154).
    let mut cache = HashMap::new();
    assert_eq!(
        media_kind_of(Some("x.mkv"), fixed("image/png"), &mut cache),
        Some("image")
    );
}

#[test]
fn adversarial_unknown_extension_with_a_real_type() {
    // An unlisted extension under a non-media type stays null —
    // the fallback table only carries its two members (adversarial
    // near-miss: `qqq` looks extension-shaped but is absent).
    let mut cache = HashMap::new();
    assert_eq!(
        media_kind_of(Some("x.qqq"), fixed("application/octet-stream"), &mut cache),
        None
    );
}
