// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::folders::{group, FolderElement};

fn element(identity: u64, parent: Option<Box<FolderElement>>) -> FolderElement {
    FolderElement {
        identity,
        // The `group` unit reads no tag — the member is inert here.
        tag_name: String::new(),
        parent_element: parent,
    }
}

/// Build a chain from the tag list `[folder, parent, grandparent, ...]`
/// (index-wise, no shared helper with the unit's carrier walk).
fn build(ids: &[u64]) -> Option<FolderElement> {
    let (head, rest) = ids.split_first()?;
    let mut node: Option<Box<FolderElement>> = None;
    for &id in rest.iter().rev() {
        node = Some(Box::new(FolderElement {
            identity: id,
            tag_name: String::new(),
            parent_element: node.take(),
        }));
    }
    Some(FolderElement {
        identity: *head,
        tag_name: String::new(),
        parent_element: node,
    })
}

/// The observed full chain: folder(1) → parent(2) → grandparent(3).
fn chain() -> FolderElement {
    element(
        1,
        Some(Box::new(element(2, Some(Box::new(element(3, None)))))),
    )
}

/// Independent reference: the index-wise grandparent (`ids[2]`, the
/// original's `this.parentElement?.parentElement` with `undefined`/`null`
/// folded) through the injected predicate.
fn reference_group(ids: &[u64], pred: impl Fn(Option<u64>) -> bool) -> Option<u64> {
    let grandparent = ids.get(2).copied();
    if pred(grandparent) {
        grandparent
    } else {
        None
    }
}

#[test]
fn unit_returns_the_grandparent_when_the_predicate_holds() {
    // Observed contract (`ZenFolder.mjs:103-108`): `gBrowser.isTabGroup`
    // over `this.parentElement?.parentElement` — when it answers, the
    // grandparent element itself answers; the injected predicate sees the
    // grandparent tag (3).
    let got = group(&chain(), |node| node.map(|n| n.identity) == Some(3));
    assert!(got.is_some());
    assert_eq!(got.map(|element| element.identity), Some(3));
}

#[test]
fn edge_missing_levels_and_adversarial_predicate() {
    // No parent (`?.` short-circuit): the predicate sees the folded side.
    let no_parent = build(&[1]).map(|folder| {
        let seen = group(&folder, |node| node.is_none());
        assert!(seen.is_none());
        folder.identity
    });
    assert_eq!(no_parent, Some(1));
    // Parent without grandparent: the second-level `null` folds too — the
    // predicate sees `None` (the observed `isTabGroup` domain answers
    // false for `null`/`undefined`, so the unit answers `None`).
    let no_grandparent = build(&[1, 2]);
    let seen_none = group(
        &no_grandparent.unwrap_or_else(|| element(0, None)),
        |node| node.is_none(),
    );
    assert!(seen_none.is_none());
    // Adversarial: a predicate answering `true` over the folded side would
    // make the original's direct `.parentElement` return throw there —
    // unreachable through the observed domain; the unit is total (no
    // panic) and answers `None`.
    let single = element(9, None);
    let adversarial = group(&single, |_| true);
    assert!(adversarial.is_none());
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over chain shapes × predicate sides against the index-wise
    // reference.
    let chains: [&[u64]; 3] = [&[1, 2, 3], &[1, 2], &[1]];
    let preds: [fn(Option<u64>) -> bool; 3] = [|_| true, |side| side == Some(3), |_| false];
    for ids in chains {
        let folder = match build(ids) {
            Some(folder) => folder,
            None => element(0, None),
        };
        for &pred in &preds {
            let unit_result = group(&folder, |node| pred(node.map(|n| n.identity)))
                .map(|element| element.identity);
            let ref_result = reference_group(ids, pred);
            assert_eq!(unit_result, ref_result, "ids={ids:?}");
        }
    }
}

#[test]
fn member_selection_pin_grandparent_not_parent() {
    // Distinct identity tags pin the member selection: the predicate sees
    // the grandparent (3), never the parent (2) or the folder (1).
    let seen = std::cell::Cell::new(None);
    let got = group(&chain(), |node| {
        seen.set(node.map(|n| n.identity));
        true
    });
    assert_eq!(seen.get(), Some(3));
    assert_eq!(got.map(|element| element.identity), Some(3));
    // The folded side answers `None` through the predicate as well.
    let seen2 = std::cell::Cell::new(Some(u64::MAX));
    let got2 = group(&element(1, None), |node| {
        seen2.set(node.map(|n| n.identity));
        false
    });
    assert_eq!(seen2.get(), None);
    assert!(got2.is_none());
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeated calls over the same carrier and predicate
    // agree.
    for _ in 0..3 {
        let first = group(&chain(), |node| node.map(|n| n.identity) == Some(3));
        let second = group(&chain(), |_| false);
        assert_eq!(first.map(|element| element.identity), Some(3));
        assert!(second.is_none());
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carriers are opaque element handles (u64 identity
    // tags; inert strings are not representable, pinned by the type) and
    // the injected `gBrowser.isTabGroup` target (a closure — no string
    // surface); no DOM walk beyond the carrier's observed member, no FFI,
    // no command execution, no panic. The strict-`None` pin: the typed
    // binding fixes the option type and the assertion the value.
    let strict_none: Option<FolderElement> = group(&element(9, None), |_| false);
    assert!(strict_none.is_none());
    let strict_some: Option<FolderElement> = group(&chain(), |node| node.is_some());
    assert!(strict_some.is_some());
}
