// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::sections::on_filters_changed;
use rewritten_rust::zen::library::sections::SectionHookDisposition;

fn reference_on_filters_changed() -> SectionHookDisposition {
    // Independent test reference for the original empty base-class hook
    // `onFiltersChanged() {}`: no base behavior is defined; subclasses override.
    // The contract is observed, not fabricated: the constant models it explicitly.
    SectionHookDisposition::NoBaseBehavior
}

#[test]
fn unit_returns_no_base_behavior() {
    assert_eq!(on_filters_changed(), SectionHookDisposition::NoBaseBehavior);
}

#[test]
fn edge_repeated_calls_stable() {
    // The hook takes no arguments and holds no state: every call yields the
    // same observed disposition; no ordering dependence.
    for _ in 0..5 {
        assert_eq!(on_filters_changed(), SectionHookDisposition::NoBaseBehavior);
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    assert_eq!(on_filters_changed(), reference_on_filters_changed());
    // Separate original position: both hooks share the contract but are
    // independent units; calling one does not affect the other.
    assert_eq!(on_search_changed_probe(), on_filters_changed());
}

fn on_search_changed_probe() -> SectionHookDisposition {
    // Probe for independence: read the sibling hook from its own module path.
    rewritten_rust::zen::library::sections::on_search_changed()
}

#[test]
fn security_no_parameters_no_injection_surface() {
    // The function takes no parameters and returns a plain enum: strings such
    // as `<script>alert(1)</script>`, `javascript:alert(1)`, `; rm -rf /` are
    // not representable as inputs (type-level guarantee); no DOM, no events,
    // no string output at all; no panic possible.
    assert_eq!(on_filters_changed(), reference_on_filters_changed());
}
