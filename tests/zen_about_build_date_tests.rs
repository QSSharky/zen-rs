// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::about::build_date;

fn reference_build_date(build_id: &str) -> String {
    // Independent test reference for
    // `${buildID.slice(0,4)}-${buildID.slice(4,6)}-${buildID.slice(6,8)}`
    // (zen-about.js:73), re-derived over ASCII bytes (a different mechanism
    // than UTF-16 code units, equivalent for the ASCII vectors below):
    // JS slice clamps the end to the length; a start past the length is "".
    let bytes = build_id.as_bytes();
    let part = |from: usize, to: usize| -> String {
        let end = to.min(bytes.len());
        if from >= end {
            return String::new();
        }
        String::from_utf8_lossy(&bytes[from..end]).into_owned()
    };
    format!("{}-{}-{}", part(0, 4), part(4, 6), part(6, 8))
}

#[test]
fn unit_full_build_id() {
    // Observed example from the doc comment (zen-about.js:71): "20261029120000".
    assert_eq!(build_date("20261029120000"), "2026-10-29");
    // Exactly 8 chars: only the date part is consumed.
    assert_eq!(build_date("20261029"), "2026-10-29");
}

#[test]
fn edge_short_inputs_slice_clamping() {
    // JS slice semantics: missing parts become "" (not padded).
    assert_eq!(build_date(""), "--");
    assert_eq!(build_date("2"), "2--");
    assert_eq!(build_date("2026"), "2026--");
    assert_eq!(build_date("20261"), "2026-1-");
    assert_eq!(build_date("202610"), "2026-10-");
    assert_eq!(build_date("2026102"), "2026-10-2");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let cases = [
        "",
        "0",
        "12",
        "123",
        "1234",
        "12345",
        "123456",
        "1234567",
        "12345678",
        "123456789",
        "20261029120000",
        "99999999999999",
    ];
    for build_id in cases {
        assert_eq!(
            build_date(build_id),
            reference_build_date(build_id),
            "mismatch for {build_id:?}"
        );
    }
    // Output shape is fixed: 8 input chars + 2 dashes at most, never longer.
    for build_id in cases {
        let out = build_date(build_id);
        assert!(out.len() <= 10, "output too long for {build_id:?}");
    }
}

#[test]
fn security_non_date_input_is_plain_data() {
    // Inert payloads (labels, never executed): build_date only slices and
    // formats — no path building, no URL, no DOM; hostile input cannot reach
    // a sink and cannot panic (clamped slices over UTF-16 units).
    assert!(build_date("<script>alert(1)</script>").starts_with("<sc"));
    // "javascript:alert(1)" units [0..4)="java", [4..6)="sc", [6..8)="ri".
    assert_eq!(build_date("javascript:alert(1)"), "java-sc-ri");
    // "; rm -rf /" parts "; rm" | " -" | "rf" joined with dashes — inert
    // formatted data, never a command.
    assert_eq!(build_date("; rm -rf /"), "; rm- --rf");
    // Astral char: two UTF-16 units each; units [0..4) are both emojis,
    // [4..6)="ab", [6..8)="cd" — exactly like JS slice over code units.
    assert_eq!(
        build_date("\u{1F600}\u{1F600}abcd"),
        "\u{1F600}\u{1F600}-ab-cd"
    );
    assert_eq!(build_date(&"9".repeat(1000)), "9999-99-99");
}
