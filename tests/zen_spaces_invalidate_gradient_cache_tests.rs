// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `invalidateGradientCache` —
// `src/zen/spaces/ZenGradientGenerator.mjs:2545` (Q2513):
// `delete this.#gradientsCache[uuid]; workspaceElement(uuid)?.
// onGradientCacheChanged();`. Probe pins (/tmp/opencode/b092_probe.js
// I1–I3): existing key removed; absent key → no-op; the notify fires
// REGARDLESS of key presence; the Map-bracket quirk (entries live as
// own properties — `cache.size` stays 0; all four access sites bracket)
// makes the HashMap mirror faithful. Seam: the `?.` element check lives
// at the caller boundary. NOT original-code runs.
use rewritten_rust::zen::spaces::invalidate_gradient_cache;
use std::cell::RefCell;
use std::collections::HashMap;

fn cache_with(entries: &[(&str, &str)]) -> HashMap<String, String> {
    entries
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

#[test]
fn unit_existing_key_removed() {
    // Probe I1: uuid-1 removed, uuid-2 untouched.
    let mut cache = cache_with(&[("uuid-1", "sig1"), ("uuid-2", "sig2")]);
    invalidate_gradient_cache(&mut cache, "uuid-1", &|_| {});
    assert_eq!(cache.len(), 1);
    assert!(cache.contains_key("uuid-2"));
    assert!(!cache.contains_key("uuid-1"));
}

#[test]
fn unit_notify_fires_with_uuid() {
    // Probe I1: the notify callback receives the uuid verbatim.
    let mut cache = cache_with(&[("uuid-1", "sig1")]);
    let seen = RefCell::new(Vec::<String>::new());
    invalidate_gradient_cache(&mut cache, "uuid-1", &|uuid| {
        seen.borrow_mut().push(uuid.to_string());
    });
    assert_eq!(*seen.borrow(), vec!["uuid-1".to_string()]);
}

#[test]
fn branch_missing_key_noop() {
    // Probe I2: deleting an ABSENT key is a no-op (no crash) — and the
    // notify STILL fires (the JS `?.` check is about the element, not
    // the key; the seam boundary encodes it caller-side).
    let mut cache = cache_with(&[("uuid-2", "sig2")]);
    let seen = RefCell::new(Vec::<String>::new());
    invalidate_gradient_cache(&mut cache, "uuid-missing", &|uuid| {
        seen.borrow_mut().push(uuid.to_string());
    });
    assert_eq!(cache.len(), 1);
    assert_eq!(*seen.borrow(), vec!["uuid-missing".to_string()]);
}

#[test]
fn branch_map_ness_quirk_mirror() {
    // Probe I3: the ORIGINAL Map never holds entries (all four access
    // sites use brackets — `delete map[uuid]` removes own properties,
    // `cache.size` stays 0). The HashMap mirror is faithful to the
    // BRACKET semantics: after invalidating every key the map is empty.
    let mut cache = cache_with(&[("uuid-1", "sig1"), ("uuid-2", "sig2")]);
    invalidate_gradient_cache(&mut cache, "uuid-1", &|_| {});
    invalidate_gradient_cache(&mut cache, "uuid-2", &|_| {});
    assert_eq!(cache.len(), 0);
    assert!(cache.is_empty());
}

#[test]
fn domain_sequential_invalidations() {
    // Domain: repeated invalidations of the same key are idempotent
    // (delete-of-absent no-op — B089 invalidate idempotence precedent).
    let mut cache = cache_with(&[("uuid-1", "sig1")]);
    for _ in 0..3 {
        invalidate_gradient_cache(&mut cache, "uuid-1", &|_| {});
    }
    assert!(cache.is_empty());
}

#[test]
fn family_notify_per_call() {
    // Family: exactly one notify per call, in call order, even when the
    // cache is empty.
    let mut cache: HashMap<String, String> = HashMap::new();
    let seen = RefCell::new(Vec::<String>::new());
    invalidate_gradient_cache(&mut cache, "a", &|u| seen.borrow_mut().push(u.to_string()));
    invalidate_gradient_cache(&mut cache, "b", &|u| seen.borrow_mut().push(u.to_string()));
    invalidate_gradient_cache(&mut cache, "a", &|u| seen.borrow_mut().push(u.to_string()));
    assert_eq!(
        *seen.borrow(),
        vec!["a".to_string(), "b".to_string(), "a".to_string()]
    );
}

#[test]
fn purity_determinism() {
    // Identical setup twice → identical end state.
    for _ in 0..3 {
        let mut cache = cache_with(&[("uuid-1", "sig1"), ("uuid-2", "sig2")]);
        invalidate_gradient_cache(&mut cache, "uuid-1", &|_| {});
        assert_eq!(cache.len(), 1);
        assert!(cache.contains_key("uuid-2"));
    }
}
