// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::live_folders::sniff_charset;

// Pins from probe b411_probe.js C1–C13 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenLiveFolder.sys.mjs:266 — the queue row Q1836 (exact line, no
// ranges). The windows-1252 decode rides the `decode_head` seam
// (from_utf8_lossy stand-in — identical for the ASCII pins); the
// TextDecoder validation rides `validate` (the KNOWN-labels map —
// unknown → None mirrors the constructor throw).

// The KNOWN-labels validate seam (the probe mirror): known labels
// normalize; unknown → None (the TextDecoder throw mirror).
fn validate_fn(label: &str) -> Option<String> {
    match label {
        "utf-8" | "UTF-8" => Some("utf-8".to_owned()),
        "utf-16" => Some("utf-16".to_owned()),
        "iso-8859-1" => Some("iso-8859-1".to_owned()),
        _ => None,
    }
}

// The windows-1252 decode stand-in (the probe used latin1 — identical
// for the ASCII pins; the non-UTF8 BOM bytes never reach the scan leg
// — the BOM gates fire first).
fn decode_fn(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn unit_utf8_bom_wins_over_header() {
    // JS :268-275 — the UTF-8 BOM (EF BB BF) is HIGHEST priority: it
    // wins even over a valid header charset (C1).
    let bytes = [0xefu8, 0xbb, 0xbf, 0x3c, 0x6d]; // BOM + "<m"
    let r = sniff_charset(&bytes, "iso-8859-1", &decode_fn, &validate_fn);
    assert_eq!(r, "utf-8");
}

#[test]
fn unit_utf16_boms_be_before_le() {
    // JS :276-283 — FE FF → "utf-16be"; FF FE → "utf-16le" (the
    // BE-before-LE check order — C2).
    let be = [0xfeu8, 0xff, 0x00, 0x41];
    let le = [0xffu8, 0xfe, 0x41, 0x00];
    assert_eq!(sniff_charset(&be, "", &decode_fn, &validate_fn), "utf-16be");
    assert_eq!(sniff_charset(&le, "", &decode_fn, &validate_fn), "utf-16le");
}

#[test]
fn edge_short_bom_falls_through() {
    // JS :269 — the length gate >= 3: [EF BB] with len 2 is NOT a
    // BOM → the scan leg → no meta → no header → default (C3).
    let bytes = [0xefu8, 0xbb];
    let r = sniff_charset(&bytes, "", &decode_fn, &validate_fn);
    assert_eq!(r, "utf-8");
}

#[test]
fn unit_meta_charset_quoted() {
    // JS :294-296 — the quoted meta charset capture → validate →
    // return (C4).
    let bytes = b"<html><meta charset=\"utf-16\"><body>";
    let r = sniff_charset(bytes, "", &decode_fn, &validate_fn);
    assert_eq!(r, "utf-16");
}

#[test]
fn unit_meta_charset_unquoted() {
    // JS :294 — ["']? optional: the unquoted form captures too (C5).
    let bytes = b"<meta charset=utf-8>";
    let r = sniff_charset(bytes, "", &decode_fn, &validate_fn);
    assert_eq!(r, "utf-8");
}

#[test]
fn behavioral_case_insensitive_patterns() {
    // JS /i flag — both patterns are case-insensitive (C6): the
    // uppercase META form + the uppercase http-equiv form.
    let upper = b"<META CHARSET=UTF-8>";
    assert_eq!(sniff_charset(upper, "", &decode_fn, &validate_fn), "utf-8");
    let upper_equiv =
        b"<META Http-Equiv=\"Content-Type\" content=\"text/html; charset=iso-8859-1\">";
    assert_eq!(
        sniff_charset(upper_equiv, "", &decode_fn, &validate_fn),
        "iso-8859-1"
    );
}

#[test]
fn unit_http_equiv_form() {
    // JS :298-300 — the second pattern (http-equiv content-type form)
    // captures the charset (C7).
    let bytes = b"<meta http-equiv=\"Content-Type\" content=\"text/html; charset=iso-8859-1\">";
    let r = sniff_charset(bytes, "", &decode_fn, &validate_fn);
    assert_eq!(r, "iso-8859-1");
}

#[test]
fn unit_meta_null_falls_to_header() {
    // JS :303-308 + :313-319 — the meta capture "bogus" normalizes to
    // null → the header leg decides (C8).
    let bytes = b"<meta charset=\"bogus\">";
    let r = sniff_charset(bytes, "utf-16", &decode_fn, &validate_fn);
    assert_eq!(r, "utf-16");
}

#[test]
fn unit_8kb_scan_boundary() {
    // JS :289 — Math.min(bytes.length, 8192): a meta tag at offset
    // 9000 is NOT scanned → default (C9).
    let mut bytes = vec![b'x'; 9000];
    bytes.extend_from_slice(b"<meta charset=\"utf-16\">");
    let r = sniff_charset(&bytes, "", &decode_fn, &validate_fn);
    assert_eq!(r, "utf-8");
}

#[test]
fn unit_decode_seam_receives_truncated_slice() {
    // The slice mirror: the decode seam receives EXACTLY
    // min(len, 8192) bytes (the :291 subarray pin).
    let seen = Rc::new(RefCell::new(0usize));
    let seen_clone = Rc::clone(&seen);
    let decode = |b: &[u8]| {
        *seen_clone.borrow_mut() = b.len();
        String::from_utf8_lossy(b).into_owned()
    };
    let bytes = b"<html>";
    let _ = sniff_charset(bytes, "", &decode, &validate_fn);
    assert_eq!(*seen.borrow(), 6);
    let mut big = vec![b'x'; 9000];
    big.extend_from_slice(b"<meta charset=\"utf-16\">");
    let _ = sniff_charset(&big, "", &decode, &validate_fn);
    assert_eq!(*seen.borrow(), 8192);
}

#[test]
fn unit_header_legs() {
    // JS :314-319 — a valid header charset returns; "" is falsy →
    // skipped → default (C10).
    let bytes = b"<html>";
    assert_eq!(
        sniff_charset(bytes, "utf-16", &decode_fn, &validate_fn),
        "utf-16"
    );
    assert_eq!(sniff_charset(bytes, "", &decode_fn, &validate_fn), "utf-8");
}

#[test]
fn unit_header_invalid_default() {
    // JS :316-318 — an invalid header (norm null) → the :322 default
    // (C11).
    let bytes = b"<html>";
    let r = sniff_charset(bytes, "bogus", &decode_fn, &validate_fn);
    assert_eq!(r, "utf-8");
}

#[test]
fn unit_capture_verbatim_uppercase() {
    // JS :304 — the capture rides VERBATIM (the /i flag applies to
    // the char class — "UTF-8" captures uppercase; the KNOWN map
    // normalizes it — C13).
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_validate = Rc::clone(&log);
    let validate = move |l: &str| {
        log_validate.borrow_mut().push(l.to_owned());
        validate_fn(l)
    };
    let bytes = b"<meta charset=UTF-8>";
    let r = sniff_charset(bytes, "", &decode_fn, &validate);
    assert_eq!(r, "utf-8");
    assert_eq!(*log.borrow(), vec!["UTF-8".to_owned()]);
}

#[test]
fn behavioral_meta_priority_over_header() {
    // JS :285-287 — the meta scan PRECEDES the header («a heuristic
    // for misconfigured servers»): both present → meta wins.
    let bytes = b"<meta charset=\"utf-16\">";
    let r = sniff_charset(bytes, "iso-8859-1", &decode_fn, &validate_fn);
    assert_eq!(r, "utf-16");
}

#[test]
fn edge_empty_bytes_default() {
    // len 0 — no BOM gate, empty decode slice, no meta, no header →
    // the default (the :322 leg).
    let r = sniff_charset(&[], "", &decode_fn, &validate_fn);
    assert_eq!(r, "utf-8");
}

#[test]
fn unit_header_empty_result_gated() {
    // The truthy gate on the normalize result (the `if (norm)` — ""
    // is FALSY — the port doc quirk): a header normalizing to Some("")
    // is SKIPPED → default (the C8/N7 split on the header side).
    let validate = |l: &str| {
        if l == "weird" {
            Some(String::new())
        } else {
            validate_fn(l)
        }
    };
    let bytes = b"<html>";
    let r = sniff_charset(bytes, "weird", &decode_fn, &validate);
    assert_eq!(r, "utf-8");
}
