// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::sessionstore::browser_windows_list;
use std::cell::Cell;

/// Generator-shaped source mirroring the original `#browserWindows`
/// iterator object (`ZenWindowSync.sys.mjs:148-160`): counts every
/// pull so the drain witness is independent of the copy.
struct CountingSource<'a> {
    items: Vec<&'a str>,
    index: usize,
    pulls: Cell<u64>,
}

impl<'a> Iterator for CountingSource<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        self.pulls.set(self.pulls.get() + 1);
        let item = self.items.get(self.index).copied();
        if item.is_some() {
            self.index += 1;
        }
        item
    }
}

#[test]
fn unit_materializes_all_windows_in_order() {
    // Observed contract (`ZenWindowSync.sys.mjs:165-167`):
    // `Array.from(this.#browserWindows)` — the injected iterable is
    // copied into a fresh list, every element once, in order.
    let list = browser_windows_list(vec!["win-a", "win-b", "win-c"]);
    assert_eq!(list, vec!["win-a", "win-b", "win-c"]);
    assert_eq!(list.len(), 3);
}

#[test]
fn fresh_copy_witnessed_elementwise_and_independent() {
    // `Array.from` materializes a fresh array: the result is owned and
    // independent — witnessed element-wise and by mutating one result
    // while the other (from an equal source) stays intact.
    let mut left = browser_windows_list(vec!["win-a".to_string(), "win-b".to_string()]);
    let right = browser_windows_list(vec!["win-a".to_string(), "win-b".to_string()]);
    assert_eq!(left[0], "win-a");
    assert_eq!(left[1], "win-b");
    assert_eq!(right[0], "win-a");
    left.push("win-c".to_string());
    assert_eq!(right.len(), 2);
    assert_eq!(right[1], "win-b");
}

#[test]
fn edge_empty_source_yields_empty_vec() {
    // Edge: an exhausted iterable (the generator yielding nothing)
    // copies to an empty list — no placeholder, no error.
    let borrowed: Vec<&str> = Vec::new();
    assert!(browser_windows_list(borrowed).is_empty());
    let owned: Vec<String> = Vec::new();
    assert!(browser_windows_list(owned).is_empty());
}

#[test]
fn repeated_invocations_no_shared_state() {
    // Distinct invocations materialize distinct lists — no caching,
    // no shared buffer inside the unit.
    let mut first = browser_windows_list(vec!["w1", "w2"]);
    let second = browser_windows_list(vec!["w1", "w2"]);
    assert_eq!(first, second);
    first.push("w3");
    assert_eq!(second, vec!["w1", "w2"]);
}

#[test]
fn behavioral_generator_source_is_fully_drained_in_order() {
    // Independent witness (distinct code path): a generator-shaped
    // source (the original `#browserWindows` is an object with a
    // `[Symbol.iterator]` generator, `:149-159`) is pulled to
    // exhaustion — every element yielded once, in order, plus the
    // final terminating pull; the copy matches the yielded sequence.
    let mut source = CountingSource {
        items: vec!["win-1", "win-2", "win-3"],
        index: 0,
        pulls: Cell::new(0),
    };
    let list = browser_windows_list(&mut source);
    assert_eq!(list, vec!["win-1", "win-2", "win-3"]);
    assert_eq!(source.pulls.get(), 4);
    assert_eq!(source.index, 3);
}

#[test]
fn family_pin_list_vs_first_window_and_consumer_shapes() {
    // Family pin: the sibling `firstSyncedWindow` getter (`:170-176`,
    // observed only, not ported) returns the first yielded window or
    // null — for the same source the list's head element is exactly
    // what the sibling would return. The observed consumers use the
    // list as an array: `.length` (`:245`) and `.find(...)` (`:1147`)
    // — both shapes are exercised on the result.
    let list = browser_windows_list(vec!["win-a", "win-b"]);
    assert_eq!(list[0], "win-a");
    assert!(!list.is_empty());
    assert_eq!(list.iter().find(|win| **win != "win-b"), Some(&"win-a"));
    assert_eq!(list.iter().find(|win| **win != "win-a"), Some(&"win-b"));
    let empty: Vec<&str> = Vec::new();
    assert!(browser_windows_list(empty).is_empty());
}

#[test]
fn adversarial_element_values_exact_copy_no_interpretation() {
    // Security: adversarial window-identity values pass through the
    // copy unchanged — NUL byte, traversal segments, slash runs,
    // unicode, very long string — no interpretation, no I/O, no
    // panic.
    let long = "x".repeat(10_000);
    let cases: [&str; 7] = ["a\0b", "..", "/", "//", "", "окно", long.as_str()];
    for case in cases {
        let list = browser_windows_list(vec![case]);
        assert_eq!(list, vec![case]);
        assert_eq!(list.len(), 1);
    }
    let owned = browser_windows_list(cases.iter().copied().map(String::from));
    assert_eq!(owned.len(), 7);
    assert_eq!(owned[0], "a\0b");
    assert_eq!(owned[6], long);
}
