// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::migration::{
    arc_space_icon, ArcCustomInfo, ArcIconType, ArcSpaceIconSource,
};

fn icon_source(emoji_v2: Option<&str>, emoji: Option<i64>) -> ArcSpaceIconSource {
    ArcSpaceIconSource {
        custom_info: Some(ArcCustomInfo {
            icon_type: Some(ArcIconType {
                emoji_v2: emoji_v2.map(str::to_string),
                emoji,
            }),
        }),
    }
}

fn reference_icon(space: &ArcSpaceIconSource) -> Option<String> {
    // Independent test reference for
    // `if (typeof iconType?.emoji_v2 === "string" && iconType.emoji_v2) {
    // return iconType.emoji_v2; } if (Number.isInteger(iconType?.emoji)) {
    // try { return String.fromCodePoint(iconType.emoji); } catch {} } return
    // undefined;` (ZenMigrationUtils.sys.mjs:128-136): a different code
    // shape to the same observed contract.
    let icon_type = space
        .custom_info
        .as_ref()
        .and_then(|i| i.icon_type.as_ref())?;
    if let Some(v2) = &icon_type.emoji_v2 {
        if !v2.is_empty() {
            return Some(v2.clone());
        }
    }
    let cp = icon_type.emoji?;
    if !(0..=0x10FFFF).contains(&cp) {
        return None;
    }
    let c = char::from_u32(cp as u32)?;
    Some(c.to_string())
}

#[test]
fn unit_non_empty_emoji_v2_wins() {
    // Observed contract: a non-empty `emoji_v2` string is returned verbatim
    // (`ZenMigrationUtils.sys.mjs:128-130`); the integer branch is never
    // reached.
    let got = arc_space_icon(&icon_source(Some("v2-emoji"), Some(128512)));
    assert_eq!(got.as_deref(), Some("v2-emoji"));
}

#[test]
fn edge_empty_emoji_v2_falls_through_to_emoji() {
    // `emoji_v2: ""` passes the typeof check but fails the truthiness check
    // (`:128`) — the integer branch then runs (`:131-135`).
    let got = arc_space_icon(&icon_source(Some(""), Some(128512)));
    assert_eq!(got.as_deref(), Some("\u{1F600}"));
    let got = arc_space_icon(&icon_source(None, Some(0x1F600)));
    assert_eq!(got.as_deref(), Some("\u{1F600}"));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let cases = [
        icon_source(Some("v2"), None),
        icon_source(Some(""), Some(65)),
        icon_source(None, Some(0)),
        icon_source(None, Some(-1)),
        icon_source(None, None),
        ArcSpaceIconSource { custom_info: None },
    ];
    for case in &cases {
        assert_eq!(arc_space_icon(case), reference_icon(case));
    }
}

#[test]
fn edge_range_boundaries_and_missing_chain() {
    // `String.fromCodePoint` range: 0 and 0x10FFFF decode; -1 and 0x110000
    // raise RangeError → caught (`:134`) → `undefined` (`None`). The `?.`
    // chain: missing `customInfo` or missing `iconType` → `undefined`
    // (`None`) — observationally identical at this position.
    assert_eq!(
        arc_space_icon(&icon_source(None, Some(0))),
        Some("\u{0}".to_string())
    );
    assert_eq!(
        arc_space_icon(&icon_source(None, Some(0x10FFFF))),
        Some("\u{10FFFF}".to_string())
    );
    assert_eq!(arc_space_icon(&icon_source(None, Some(-1))), None);
    assert_eq!(arc_space_icon(&icon_source(None, Some(0x110000))), None);
    let no_custom = ArcSpaceIconSource { custom_info: None };
    assert_eq!(arc_space_icon(&no_custom), None);
    let no_icon_type = ArcSpaceIconSource {
        custom_info: Some(ArcCustomInfo { icon_type: None }),
    };
    assert_eq!(arc_space_icon(&no_icon_type), None);
}

#[test]
fn edge_surrogate_range_is_a_recorded_representation_limit() {
    // Recorded divergence (unit doc): `String.fromCodePoint` accepts
    // 0xD800..=0xDFFF and yields a lone surrogate, which Rust `String`
    // cannot hold — the model yields `None` there; inference: real emoji
    // data is non-surrogate.
    assert_eq!(arc_space_icon(&icon_source(None, Some(0xD800))), None);
    assert_eq!(arc_space_icon(&icon_source(None, Some(0xDFFF))), None);
}

#[test]
fn security_inert_payloads_are_plain_data() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — `emoji_v2` is plain data returned verbatim; nothing is
    // resolved, no DOM, no FFI, no command execution, no panic. The icon's
    // consumer side (`:387` `icon: arcSpaceIcon(space)`) is a separate
    // position.
    let got = arc_space_icon(&icon_source(Some("<script>alert(1)</script>"), None));
    assert_eq!(got.as_deref(), Some("<script>alert(1)</script>"));
    let got = arc_space_icon(&icon_source(Some("javascript:alert(1)"), None));
    assert_eq!(got.as_deref(), Some("javascript:alert(1)"));
    let got = arc_space_icon(&icon_source(Some("; rm -rf /"), None));
    assert_eq!(got.as_deref(), Some("; rm -rf /"));
}
