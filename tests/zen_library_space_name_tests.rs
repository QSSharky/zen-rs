// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{space, space_name, RoutingSpaceParts};

/// Carrier builder — the workspace objects as the unported getter would
/// yield them (`window.gZenWorkspaces.getWorkspaces()`, `:97`).
fn carrier(uuid: &str, name: Option<&str>) -> RoutingSpaceParts {
    RoutingSpaceParts {
        uuid: uuid.to_string(),
        name: name.map(|n| n.to_string()),
    }
}

/// Independent reference model: manual scan plus the nullish chain
/// written out — a distinct code path from the unit's `and_then` +
/// `unwrap_or_default`.
fn reference_space_name(open_in: &str, spaces: &[RoutingSpaceParts]) -> String {
    let mut name: Option<String> = None;
    for candidate in spaces.iter() {
        if candidate.uuid == open_in {
            name = candidate.name.clone();
            break;
        }
    }
    match name {
        Some(n) => n,
        None => String::new(),
    }
}

#[test]
fn unit_found_name_and_absent_empty_string() {
    let spaces = vec![carrier("ws-1", Some("Work")), carrier("ws-2", None)];
    // Found space with a name ⇒ that name, verbatim.
    assert_eq!(space_name("ws-1", &spaces), "Work");
    // Not a space of its own ⇒ the empty string (JSDoc `:109-113`),
    // never null and never a placeholder.
    assert_eq!(space_name("ws-3", &spaces), "");
    assert_eq!(space_name("", &spaces), "");
}

#[test]
fn behavioral_matches_independent_reference_over_domain_sample() {
    let spaces = vec![
        carrier("a", Some("A")),
        carrier("", Some("")),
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
        assert_eq!(
            space_name(open_in, &spaces),
            reference_space_name(open_in, &spaces),
            "mismatch for {open_in:?}"
        );
    }
}

#[test]
fn purity_repeatability_and_input_untouched() {
    let spaces = vec![carrier("ws-1", Some("Work")), carrier("ws-2", None)];
    let before: Vec<(String, Option<String>)> = spaces
        .iter()
        .map(|s| (s.uuid.clone(), s.name.clone()))
        .collect();
    // Repeated calls agree.
    assert_eq!(space_name("ws-1", &spaces), space_name("ws-1", &spaces));
    assert_eq!(space_name("ws-9", &spaces), space_name("ws-9", &spaces));
    // The input slice is unchanged — the lookup only reads.
    let after: Vec<(String, Option<String>)> = spaces
        .iter()
        .map(|s| (s.uuid.clone(), s.name.clone()))
        .collect();
    assert_eq!(before, after);
}

#[test]
fn edge_nullish_layers_collapse_to_empty() {
    // Layer 1: no matching space ⇒ "".
    let spaces = vec![carrier("ws-1", Some("Work"))];
    assert_eq!(space_name("absent", &spaces), "");
    // Layer 2: found space whose name is nullish ⇒ "" — the `?.name`
    // of `:115` reads undefined, `??` maps it to the empty string.
    assert_eq!(space_name("ws-1", &vec![carrier("ws-1", None)]), "");
    // An explicitly empty name passes through as "" — indistinguishable
    // from the fallback, which is the observable contract.
    assert_eq!(space_name("ws-1", &vec![carrier("ws-1", Some(""))]), "");
    // Empty slice ⇒ "" for every destination.
    let empty: Vec<RoutingSpaceParts> = Vec::new();
    assert_eq!(space_name("ws-1", &empty), "");
    assert_eq!(space_name("", &empty), "");
}

#[test]
fn security_names_verbatim_no_escaping() {
    // The pure logic returns the name verbatim — no escaping, trimming
    // or markup stripping; the consumers (`:461`, `:522`) interpolate
    // into lit templates, which escape at render time, not here.
    let nasty = "<script>alert(1)</script> \"'\\\" \n\t\u{0}";
    let spaces = vec![carrier("ws-1", Some(nasty))];
    assert_eq!(space_name("ws-1", &spaces), nasty);
    // Unicode and control characters survive whole.
    let uni = "\u{65e5}\u{672c} \u{437}\u{435}\u{441}\u{442}\u{00e9}";
    let spaces2 = vec![carrier("\u{65e5}", Some(uni))];
    assert_eq!(space_name("\u{65e5}", &spaces2), uni);
    // The fallback is exactly the empty string — length zero, no
    // whitespace, no placeholder text.
    assert_eq!(space_name("nope", &spaces2).len(), 0);
}

#[test]
fn family_single_row_and_delegation_pin() {
    // Family pin: the queue holds exactly one row with the name
    // `spaceName` (Q1662) — no sisters; the port is the canonical
    // position.
    // Delegation pin: the lookup agrees with `space` — the name is
    // produced from exactly the carrier the lookup returns (same
    // strict-equality, first-wins order), never from a different match.
    let spaces = vec![
        carrier("dup", None),
        carrier("dup", Some("second")),
        carrier("ws-1", Some("Work")),
    ];
    for open_in in ["dup", "ws-1", "absent", ""] {
        let via_lookup = space(open_in, &spaces).and_then(|c| c.name.clone());
        let expected = via_lookup.unwrap_or_default();
        assert_eq!(space_name(open_in, &spaces), expected);
    }
}

#[test]
fn filter_consumer_semantics_lowercase_substring() {
    // The `:495` consumer: `this.#spaceName(route.openIn).toLowerCase()
    // .includes(query)` — the empty fallback is load-bearing: a route
    // whose destination is not a space matches on its reference alone,
    // and the empty string never matches a non-empty query.
    let spaces = vec![carrier("ws-1", Some("Work"))];
    let name_of_space = space_name("ws-1", &spaces).to_lowercase();
    assert!(name_of_space.contains("wor"));
    let name_of_absent = space_name("external", &spaces).to_lowercase();
    assert!(name_of_absent.is_empty());
    // Empty name never contains a non-empty query.
    assert!(!name_of_absent.contains("w"));
    // But it does contain the empty query — `includes("")` is true,
    // matching the original's filter behaviour for empty queries
    // (the consumer guards `!query` earlier, `:489`).
    assert!(name_of_absent.contains(""));
}
