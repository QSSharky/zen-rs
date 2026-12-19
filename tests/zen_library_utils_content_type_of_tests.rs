// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::content_type_of;
use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

/// The seam models `lazy.mimeService.getTypeFromExtension`: a
/// string answer, or `None` for the throw the original catches.
fn png_like(extension: &str) -> Option<String> {
    if extension == "png" {
        Some("image/png".to_string())
    } else {
        Some("text/plain".to_string())
    }
}

#[test]
fn no_extension_short_circuits_before_the_seam() {
    // Observed contract (`ZenLibraryUtils.sys.mjs:130`): the
    // `!extension` guard (:132) returns "" BEFORE the mime seam
    // runs — a name without a usable extension never reaches
    // `lazy.mimeService` (probe `ct:no-ext` / `ct:no-ext-calls`).
    let calls = Rc::new(Cell::new(0u32));
    let counter = Rc::clone(&calls);
    let mut cache = HashMap::new();
    let result = content_type_of(
        Some("abc"),
        move |extension: &str| {
            counter.set(counter.get() + 1);
            png_like(extension)
        },
        &mut cache,
    );
    assert_eq!(result, "");
    assert_eq!(calls.get(), 0);
}

#[test]
fn seam_result_passes_through() {
    // A usable extension reaches the seam and its answer returns
    // verbatim — probe `ct:png`.
    let mut cache = HashMap::new();
    assert_eq!(
        content_type_of(Some("x.png"), png_like, &mut cache),
        "image/png"
    );
}

#[test]
fn cache_hit_skips_the_seam() {
    // The `TYPE_BY_EXTENSION` cache (:135-143): a second name with
    // the SAME extension answers from the cache — the seam runs
    // exactly once across both calls (probe `ct:png-cached` /
    // `ct:png-calls`).
    let calls = Rc::new(Cell::new(0u32));
    let mut cache = HashMap::new();
    let counter = Rc::clone(&calls);
    let first = content_type_of(
        Some("x.png"),
        move |extension: &str| {
            counter.set(counter.get() + 1);
            png_like(extension)
        },
        &mut cache,
    );
    let counter = Rc::clone(&calls);
    let second = content_type_of(
        Some("y.png"),
        move |extension: &str| {
            counter.set(counter.get() + 1);
            png_like(extension)
        },
        &mut cache,
    );
    assert_eq!(first, "image/png");
    assert_eq!(second, "image/png");
    assert_eq!(calls.get(), 1);
}

#[test]
fn throwing_seam_yields_empty() {
    // The catch leg (:139-141) maps a throwing lookup to "" — the
    // seam models the throw with `None` (probe `ct:throw`).
    let mut cache = HashMap::new();
    let result = content_type_of(Some("a.zz"), |_| None, &mut cache);
    assert_eq!(result, "");
}

#[test]
fn empty_result_is_cached_like_a_thrown_one() {
    // The cache WRITE (:142) runs after the catch too — "" is
    // cached exactly like a real answer, so the second call never
    // reaches the seam again (probe `ct:throw-cached` /
    // `ct:throw-calls`).
    let calls = Rc::new(Cell::new(0u32));
    let mut cache = HashMap::new();
    let counter = Rc::clone(&calls);
    let first = content_type_of(
        Some("a.zz"),
        move |extension: &str| {
            counter.set(counter.get() + 1);
            if extension == "zz" {
                None
            } else {
                png_like(extension)
            }
        },
        &mut cache,
    );
    let counter = Rc::clone(&calls);
    let second = content_type_of(
        Some("b.zz"),
        move |extension: &str| {
            counter.set(counter.get() + 1);
            if extension == "zz" {
                None
            } else {
                png_like(extension)
            }
        },
        &mut cache,
    );
    assert_eq!(first, "");
    assert_eq!(second, "");
    assert_eq!(calls.get(), 1);
}

#[test]
fn trailing_dot_guard_never_calls_the_seam() {
    // A trailing dot leaves the extension "" — the guard answers
    // before the seam, through the extension rule, not the cache
    // (probe `ct:empty-ext-guard`, distinct witness).
    let calls = Rc::new(Cell::new(0u32));
    let counter = Rc::clone(&calls);
    let mut cache = HashMap::new();
    let result = content_type_of(
        Some("file."),
        move |extension: &str| {
            counter.set(counter.get() + 1);
            png_like(extension)
        },
        &mut cache,
    );
    assert_eq!(result, "");
    assert_eq!(calls.get(), 0);
    assert!(cache.is_empty());
}

#[test]
fn distinct_extensions_are_separate_entries() {
    // Different extensions are different cache keys — the seam runs
    // once per extension and both answers coexist (adversarial: the
    // cache must not conflate `png` with `jpg`).
    let calls = Rc::new(Cell::new(0u32));
    let mut cache = HashMap::new();
    let counter = Rc::clone(&calls);
    let png = content_type_of(
        Some("x.png"),
        move |extension: &str| {
            counter.set(counter.get() + 1);
            png_like(extension)
        },
        &mut cache,
    );
    let counter = Rc::clone(&calls);
    let jpg = content_type_of(
        Some("y.jpg"),
        move |extension: &str| {
            counter.set(counter.get() + 1);
            png_like(extension)
        },
        &mut cache,
    );
    assert_eq!(png, "image/png");
    assert_eq!(jpg, "text/plain");
    assert_eq!(calls.get(), 2);
    assert_eq!(cache.len(), 2);
}

#[test]
fn adversarial_guard_does_not_pollute_the_cache() {
    // The guarded "" answer is NOT a cache entry — a later real
    // extension still calls the seam exactly once and the cache
    // holds only that entry (adversarial: guard-before-cache,
    // distinct code path from the throw-caching witness above).
    let calls = Rc::new(Cell::new(0u32));
    let mut cache = HashMap::new();
    let counter = Rc::clone(&calls);
    let guarded = content_type_of(
        Some("abc"),
        move |extension: &str| {
            counter.set(counter.get() + 1);
            png_like(extension)
        },
        &mut cache,
    );
    let counter = Rc::clone(&calls);
    let real = content_type_of(
        Some("x.png"),
        move |extension: &str| {
            counter.set(counter.get() + 1);
            png_like(extension)
        },
        &mut cache,
    );
    assert_eq!(guarded, "");
    assert_eq!(real, "image/png");
    assert_eq!(calls.get(), 1);
    assert_eq!(cache.len(), 1);
}
