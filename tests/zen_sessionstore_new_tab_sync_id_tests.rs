// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #newTabSyncId()` —
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:338` (Q2103 — size
// 8): the template + slice(1, -1) UUID brace-strip. Citation:
// ZenWindowSync.sys.mjs:338 — the queue row Q2103 (own line,
// exact, no range). Pins from probe b195_probe.js P4 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::sessionstore::new_tab_sync_id;
use std::cell::Cell;

/// The IN-TEST reference — an independent template+slice model
/// (char-based, JS slice semantics).
fn ref_sync_id(stamp: u64, uuid: &str) -> String {
    let chars: Vec<char> = uuid.chars().collect();
    let trimmed: String = if chars.len() >= 2 {
        chars[1..chars.len() - 1].iter().collect()
    } else {
        String::new()
    };
    format!("{}-{}", stamp, trimmed)
}

#[test]
fn unit_braced_uuid_format() {
    // P4: the braced UUID — the braces (first+last chars) are
    // stripped; the stamp leads with the "-" separator.
    let out = new_tab_sync_id(
        || 1234567890,
        || "{xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx}".to_string(),
    );
    // exact: stamp + "-" + the INNER 32-char uuid (8-4-4-4-12):
    assert_eq!(
        out,
        format!(
            "{}-{}",
            1234567890u64, "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx"
        )
    );
}

#[test]
fn unit_evaluation_order_stamp_first() {
    // P4: the template evaluates LEFT TO RIGHT — the stamp seam
    // fires BEFORE the uuid seam.
    let order = Cell::new(0u8);
    let _ = new_tab_sync_id(
        || {
            order.set(1);
            42
        },
        || {
            assert_eq!(order.get(), 1);
            "{}".to_string()
        },
    );
}

#[test]
fn unit_slice_edge_len2() {
    // P4: the two-char UUID — slice(1, -1) → "" (start == end);
    // NO panic.
    let out = new_tab_sync_id(|| 1, || "ab".to_string());
    assert_eq!(out, "1-");
}

#[test]
fn unit_slice_edge_len1_len0() {
    // P4: the one-char and empty UUIDs — slice(1, -1) → "" (JS
    // slice never panics on start > end).
    assert_eq!(new_tab_sync_id(|| 1, || "a".to_string()), "1-");
    assert_eq!(new_tab_sync_id(|| 1, || String::new()), "1-");
}

#[test]
fn unit_reference_equivalence() {
    // The port's answer equals the IN-TEST reference's.
    for (stamp, uuid) in [
        (0u64, "{u}".to_string()),
        (9, "{}".to_string()),
        (7, "{xxxxxxxx-xxxx}".to_string()),
        (1, String::new()),
    ] {
        assert_eq!(
            new_tab_sync_id(|| stamp, || uuid.clone()),
            ref_sync_id(stamp, &uuid)
        );
    }
}

#[test]
fn unit_real_uuid_shape() {
    // P4: the REAL shape — the 38-char braced UUID yields the
    // 36-char inner (8-4-4-4-12 groups preserved).
    let uuid = "{12345678-1234-1234-1234-123456789012}".to_string();
    let out = new_tab_sync_id(|| 5, || uuid.clone());
    assert_eq!(out, "5-12345678-1234-1234-1234-123456789012");
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the format is exact every round
    // (the port holds no state).
    for i in 0..1000 {
        let out = new_tab_sync_id(|| i, || format!("{{{i}}}"));
        assert_eq!(out, ref_sync_id(i, &format!("{{{i}}}")));
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port formats ONLY the two seam answers — no
    // ambient Date/Services.uuid access at this position. The
    // uuid string stays inert data (no interpretation): the
    // payload's first/last chars are stripped AS DATA, the rest
    // passes through verbatim.
    let out = new_tab_sync_id(|| 1, || "<script>alert(1)</script>".to_string());
    // slice(1, -1) on the payload drops "<" and ">":
    assert_eq!(out, "1-script>alert(1)</script");
}
