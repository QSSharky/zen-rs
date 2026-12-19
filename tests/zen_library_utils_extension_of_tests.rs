// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::extension_of;

#[test]
fn missing_file_name_is_empty() {
    // Observed contract (`ZenLibraryUtils.sys.mjs:117`): the
    // `fileName?.split(/[/\\]/).pop() ?? ""` chain (:118) folds a
    // nullish file name to the empty string — probe `ext:undef` /
    // `ext:null`. The `Option` models the `?.` hop.
    assert_eq!(extension_of(None), "");
}

#[test]
fn name_without_dot_has_no_extension() {
    // `lastIndexOf(".")` returns -1, `dot > 0` fails, the empty
    // string answers — probe `ext:no-dot` / `ext:empty`.
    assert_eq!(extension_of(Some("abc")), "");
    assert_eq!(extension_of(Some("")), "");
}

#[test]
fn leading_dot_is_not_an_extension() {
    // `dot > 0` is STRICT (:120): a dot at position 0 (a dotfile
    // like `.bashrc`) answers "" — probe `ext:dotfile`.
    assert_eq!(extension_of(Some(".bashrc")), "");
}

#[test]
fn trailing_dot_slices_to_empty() {
    // The dot IS > 0, but `slice(dot + 1)` past the end is "" —
    // probe `ext:trailing-dot`.
    assert_eq!(extension_of(Some("trailing.")), "");
}

#[test]
fn extension_is_lowercased() {
    // `toLowerCase()` (:120) — probe `ext:upper`; the mixed-case
    // variant pins the same leg through a second witness.
    assert_eq!(extension_of(Some("photo.JPG")), "jpg");
    assert_eq!(extension_of(Some("MiXeD.TxT")), "txt");
}

#[test]
fn last_separator_segment_wins() {
    // `split(/[/\\]/).pop()` (:118) keeps the LAST segment for both
    // separators; the directory part never leaks: `dir.d/file`
    // answers "" because the last segment carries no dot (probe
    // `ext:slash` / `ext:backslash` / `ext:dir-with-dot` /
    // `ext:dir-dot-file-ext`).
    assert_eq!(extension_of(Some("a/b/c.png")), "png");
    assert_eq!(extension_of(Some("C:\\path\\file.pdf")), "pdf");
    assert_eq!(extension_of(Some("dir.d/file")), "");
    assert_eq!(extension_of(Some("dir.d/file.png")), "png");
}

#[test]
fn mixed_separators_split_together() {
    // One regex class `[/\\]` — both separators split in the same
    // pass, so a mixed path takes its last segment identically
    // (probe `ext:mixed-sep`, distinct witness direction).
    assert_eq!(extension_of(Some("a\\b/c.png")), "png");
    assert_eq!(extension_of(Some("a/b\\c.png")), "png");
}

#[test]
fn adversarial_multi_dot_takes_the_last() {
    // `lastIndexOf` finds the FINAL dot — consecutive and multiple
    // dots all resolve to the last segment's tail (probe
    // `ext:multi-dot`; the archive variant is a distinct witness).
    assert_eq!(extension_of(Some("multi..dots.txt")), "txt");
    assert_eq!(extension_of(Some("archive.tar.gz")), "gz");
}
