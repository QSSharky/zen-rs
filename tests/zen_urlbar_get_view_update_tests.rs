// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::urlbar::urlbar_providers::{
    get_view_update, AttrValue, ViewPart, ViewUpdate, ViewUpdatePayload,
};

// Pins from probe b414_probe.js VU1-VU9 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenUBSidebarProvider.sys.mjs:166 — the queue row Q3117 (exact
// line, no ranges). The formatValueSync seam rides (the AMBIENT
// cross-file fn — the in-crate format_value_sync composition).

fn payload<'a>(
    icon: &'a str,
    title_l10n: &'a str,
    path: &'a str,
    user_icon: &'a str,
) -> ViewUpdatePayload<'a> {
    ViewUpdatePayload {
        icon,
        title_l10n,
        path,
        user_icon,
    }
}

fn identity(id: &str) -> String {
    id.to_string()
}

#[test]
fn unit_icon_shape() {
    // VU2 — icon: NO textContent key; the src attr ONLY (1 attr).
    let vu = get_view_update(&payload("ICO", "T", "P", "UI"), identity);
    assert_eq!(
        vu.icon,
        ViewPart {
            text_content: None,
            attributes: vec![("src", AttrValue::Text("ICO".to_string()))],
        }
    );
}

#[test]
fn unit_title_seam() {
    // VU3 — the seam runs EXACTLY ONCE with title_l10n; the result
    // rides VERBATIM into textContent.
    let mut calls: Vec<String> = Vec::new();
    let vu = get_view_update(&payload("ICO", "zen-t", "P", "UI"), |id| {
        calls.push(id.to_string());
        "Formatted".to_string()
    });
    assert_eq!(vu.title_strong.text_content.as_deref(), Some("Formatted"));
    assert_eq!(calls, vec!["zen-t".to_string()]);
}

#[test]
fn unit_title_attrs() {
    // VU4 — titleStrong: the dir: "ltr" attr ONLY.
    let vu = get_view_update(&payload("ICO", "T", "P", "UI"), identity);
    assert_eq!(
        vu.title_strong.attributes,
        vec![("dir", AttrValue::Text("ltr".to_string()))]
    );
}

#[test]
fn unit_path_shape() {
    // VU5 — path: the verbatim textContent + [dir, hidden] IN ORDER;
    // the non-empty path -> hidden = false.
    let vu = get_view_update(&payload("ICO", "T", "/a/b", "UI"), identity);
    assert_eq!(vu.path.text_content.as_deref(), Some("/a/b"));
    assert_eq!(
        vu.path.attributes,
        vec![
            ("dir", AttrValue::Text("ltr".to_string())),
            ("hidden", AttrValue::Bool(false)),
        ]
    );
}

#[test]
fn edge_path_empty_hidden() {
    // VU6 — the QUIRK: the EMPTY path -> hidden = !"" = true (the
    // B236 truthiness family); the textContent still rides (empty).
    let vu = get_view_update(&payload("ICO", "T", "", "UI"), identity);
    assert_eq!(vu.path.text_content.as_deref(), Some(""));
    assert_eq!(vu.path.attributes[1], ("hidden", AttrValue::Bool(true)));
}

#[test]
fn unit_user_icon_shape() {
    // VU7 — userIcon: NO textContent key; [src, hidden] IN ORDER.
    let vu = get_view_update(&payload("ICO", "T", "P", "UI-7"), identity);
    assert_eq!(vu.user_icon.text_content, None);
    assert_eq!(
        vu.user_icon.attributes,
        vec![
            ("src", AttrValue::Text("UI-7".to_string())),
            ("hidden", AttrValue::Bool(false)),
        ]
    );
}

#[test]
fn edge_user_icon_empty_hidden() {
    // VU8 — the QUIRK: the EMPTY userIcon -> hidden = true.
    let vu = get_view_update(&payload("ICO", "T", "P", ""), identity);
    assert_eq!(
        vu.user_icon.attributes[1],
        ("hidden", AttrValue::Bool(true))
    );
}

#[test]
fn unit_empty_format_rides() {
    // VU9 — the format-leg result rides VERBATIM even when EMPTY (the
    // leg is NOT re-checked).
    let vu = get_view_update(&payload("ICO", "T", "P", "UI"), |_| String::new());
    assert_eq!(vu.title_strong.text_content.as_deref(), Some(""));
}

#[test]
fn behavioral_full_payload() {
    // The FULL four-part update in ONE pin (the key order icon,
    // titleStrong, path, userIcon — the struct field order mirrors
    // the JS literal; VU1).
    let vu = get_view_update(
        &payload("icon-src", "zen-title", "/home/x", "user-src"),
        identity,
    );
    let expected = ViewUpdate {
        icon: ViewPart {
            text_content: None,
            attributes: vec![("src", AttrValue::Text("icon-src".to_string()))],
        },
        title_strong: ViewPart {
            text_content: Some("zen-title".to_string()),
            attributes: vec![("dir", AttrValue::Text("ltr".to_string()))],
        },
        path: ViewPart {
            text_content: Some("/home/x".to_string()),
            attributes: vec![
                ("dir", AttrValue::Text("ltr".to_string())),
                ("hidden", AttrValue::Bool(false)),
            ],
        },
        user_icon: ViewPart {
            text_content: None,
            attributes: vec![
                ("src", AttrValue::Text("user-src".to_string())),
                ("hidden", AttrValue::Bool(false)),
            ],
        },
    };
    assert_eq!(vu, expected);
}

#[test]
fn unit_parts_independent() {
    // The parts are built INDEPENDENTLY — the icon src does NOT leak
    // into the userIcon src (the four literal legs).
    let vu = get_view_update(&payload("A", "T", "P", "B"), identity);
    match (&vu.icon.attributes[0].1, &vu.user_icon.attributes[0].1) {
        (AttrValue::Text(a), AttrValue::Text(b)) => {
            assert_ne!(a, b);
            assert_eq!(a, "A");
            assert_eq!(b, "B");
        }
        other => panic!("expected Text attrs, got {other:?}"),
    }
}

#[test]
fn edge_seam_result_verbatim() {
    // The seam result rides VERBATIM (the port does NOT transform the
    // format-leg output — the B238 verbatim precedent).
    let vu = get_view_update(&payload("ICO", "T", "P", "UI"), |_| "X: y -> z".to_string());
    assert_eq!(vu.title_strong.text_content.as_deref(), Some("X: y -> z"));
}
