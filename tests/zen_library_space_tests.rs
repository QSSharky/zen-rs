// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{space, RoutingSpaceParts};

/// Carrier builder — the workspace objects as the unported getter would
/// yield them (`window.gZenWorkspaces.getWorkspaces()`, `:97`).
fn carrier(uuid: &str, name: Option<&str>) -> RoutingSpaceParts {
    RoutingSpaceParts {
        uuid: uuid.to_string(),
        name: name.map(|n| n.to_string()),
    }
}

/// Independent reference model: manual index scan over the slice — a
/// distinct code path from the unit's iterator `find`.
fn reference_space<'a>(
    open_in: &str,
    spaces: &'a [RoutingSpaceParts],
) -> Option<&'a RoutingSpaceParts> {
    let mut found: Option<usize> = None;
    for (i, candidate) in spaces.iter().enumerate() {
        if candidate.uuid == open_in {
            found = Some(i);
            break;
        }
    }
    match found {
        Some(i) => Some(&spaces[i]),
        None => None,
    }
}

#[test]
fn unit_lookup_hit_and_miss() {
    let spaces = vec![carrier("ws-1", Some("Work")), carrier("ws-2", None)];
    // Hit: the carrier whose uuid equals openIn is returned whole.
    let hit = space("ws-1", &spaces).expect("match");
    assert_eq!(hit.uuid, "ws-1");
    assert_eq!(hit.name.as_deref(), Some("Work"));
    // Miss: no space of its own ⇒ None (the `?? null` of `:106`).
    assert!(space("ws-3", &spaces).is_none());
    assert!(space("", &spaces).is_none());
}

#[test]
fn behavioral_matches_independent_reference_over_domain_sample() {
    let spaces = vec![
        carrier("a", Some("A")),
        carrier("", Some("empty-uuid")),
        carrier("\u{437}\u{435}", None),
        carrier("ws-1", Some("Work")),
        carrier("ws-1", Some("duplicate")), // duplicate uuid: first wins
    ];
    let domain = [
        "a",
        "",
        "\u{437}\u{435}",
        "ws-1",
        "b",
        "A",
        "ws-2",
        " x",
        "x ",
    ];
    for open_in in domain {
        let unit = space(open_in, &spaces);
        let reference = reference_space(open_in, &spaces);
        match (unit, reference) {
            (Some(u), Some(r)) => {
                assert_eq!(u.uuid, r.uuid);
                assert_eq!(u.name, r.name);
            }
            (None, None) => {}
            _ => panic!("mismatch for {open_in:?}"),
        }
    }
}

#[test]
fn purity_repeatability_and_input_untouched() {
    let spaces = vec![carrier("ws-1", Some("Work")), carrier("ws-2", None)];
    let before: Vec<(String, Option<String>)> = spaces
        .iter()
        .map(|s| (s.uuid.clone(), s.name.clone()))
        .collect();
    // Repeated calls agree, including on the borrowed identity.
    let first = space("ws-1", &spaces);
    let second = space("ws-1", &spaces);
    assert_eq!(first.map(|s| &s.uuid), second.map(|s| &s.uuid));
    assert_eq!(first.map(|s| &s.name), second.map(|s| &s.name));
    // The input slice is unchanged — the lookup only reads.
    let after: Vec<(String, Option<String>)> = spaces
        .iter()
        .map(|s| (s.uuid.clone(), s.name.clone()))
        .collect();
    assert_eq!(before, after);
}

#[test]
fn edge_empty_slice_and_absent_destination() {
    // Empty slice ⇒ None — no space of its own.
    let empty: Vec<RoutingSpaceParts> = Vec::new();
    assert!(space("ws-1", &empty).is_none());
    assert!(space("", &empty).is_none());
    // Empty openIn matches only an empty uuid — strict equality, no
    // special-casing.
    let spaces = vec![carrier("", Some("blank"))];
    assert!(space("", &spaces).is_some());
    assert!(space(" ", &spaces).is_none());
    // The `?? null` collapse: undefined (find) and null both read as
    // None — consumers test truthiness only (`:128`, `:455`).
    assert!(space("nope", &spaces).is_none());
}

#[test]
fn security_strict_equality_no_normalization() {
    // Strict `===`: case and whitespace differences are NOT equal.
    let spaces = vec![carrier("Ws-1", Some("Work"))];
    assert!(space("ws-1", &spaces).is_none()); // case differs
    assert!(space("WS-1", &spaces).is_none());
    assert!(space(" Ws-1", &spaces).is_none()); // leading space
    assert!(space("Ws-1 ", &spaces).is_none()); // trailing space
    assert!(space("Ws\u{0}-1", &spaces).is_none()); // control char
                                                    // Exact match — including unicode — hits.
    assert!(space("Ws-1", &spaces).is_some());
    let uni = vec![carrier("\u{65e5}\u{672c}-\u{7a7a}\u{9593}", None)];
    assert!(space("\u{65e5}\u{672c}-\u{7a7a}\u{9593}", &uni).is_some());
    assert!(space("\u{65e5}\u{672c}", &uni).is_none()); // prefix is not a match
}

#[test]
fn family_single_row_and_borrowed_identity_pin() {
    // Family pin: the queue holds exactly one row with the name `space`
    // (Q1661); the getter row `spaces` (Q1660) is a different name and
    // is not touched by this port.
    // Identity pin: the result borrows from the input — the returned
    // carrier IS the matching element (uuid and name verbatim), never a
    // rebuilt or reordered copy.
    let spaces = vec![
        carrier("first", Some("F")),
        carrier("target", Some("T")),
        carrier("last", None),
    ];
    let hit = space("target", &spaces).expect("match");
    let target = &spaces[1];
    assert_eq!(hit.uuid, target.uuid);
    assert_eq!(hit.name, target.name);
    assert!(std::ptr::eq(hit, spaces.iter().nth(1).expect("element")));
}

#[test]
fn duplicate_uuids_first_wins() {
    // Array.prototype.find order: the FIRST carrier with a duplicate
    // uuid is returned, even when a later one carries the name.
    let spaces = vec![
        carrier("dup", None),
        carrier("dup", Some("second")),
        carrier("dup", Some("third")),
    ];
    let hit = space("dup", &spaces).expect("match");
    assert!(hit.name.is_none()); // the first entry — no name
    let spaces2 = vec![
        carrier("dup", Some("first")),
        carrier("dup", Some("second")),
    ];
    let hit2 = space("dup", &spaces2).expect("match");
    assert_eq!(hit2.name.as_deref(), Some("first"));
}
