// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::glance::{detached_browser, DetachedGlanceHost, GlanceNode};

fn node(identity: u64) -> GlanceNode {
    GlanceNode { identity }
}

fn reference_detached_browser(host: Option<DetachedGlanceHost>) -> Option<GlanceNode> {
    // Independent test reference for `this.#detached?.browser ?? null`
    // (ZenGlanceManager.mjs:70): an explicit match on the host carrier
    // instead of Option::map; the `?? null` coalesces undefined to null,
    // both folding into None (no null-vs-undefined distinction in the
    // carrier model — recorded).
    match host {
        Some(detached) => {
            let browser = detached.browser;
            Some(browser)
        }
        None => None,
    }
}

#[test]
fn unit_host_carrier_yields_its_browser_member() {
    // Observed contract (`:69-71`): the `browser` member of the detached
    // host object (assigned at `:136-143`, only `browser` read here).
    let host = DetachedGlanceHost { browser: node(7) };
    assert_eq!(detached_browser(Some(host)), Some(node(7)));
}

#[test]
fn edge_absent_host_is_none() {
    // `#detached` is null (`:67`, reset `:204`) → `?.` short-circuits and
    // `?? null` yields null → None.
    assert_eq!(detached_browser(None), None);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid of identity tags through the match-based reference.
    for identity in [0u64, 1, 7, u64::MAX / 2, u64::MAX] {
        let host = Some(DetachedGlanceHost {
            browser: node(identity),
        });
        let got = detached_browser(host);
        let expected = reference_detached_browser(host);
        assert_eq!(got, expected, "identity={identity}");
    }
    assert_eq!(
        detached_browser(None),
        reference_detached_browser(None),
        "absent host"
    );
}

#[test]
fn carrier_shape_pins_the_single_read_member() {
    // The carrier carries only the observed member `browser`; the other
    // observed members of the `:136-143` host object (host, wrapper,
    // startPoint, closing, resolveClosed) are not fabricated — the unit's
    // result is exactly the carrier's browser member, whatever its tag.
    let host = DetachedGlanceHost { browser: node(42) };
    let result = detached_browser(Some(host));
    assert_eq!(result, Some(GlanceNode { identity: 42 }));
    assert_ne!(result, Some(node(0)));
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: the unit reads the injected carrier only.
    let host = DetachedGlanceHost { browser: node(3) };
    for _ in 0..3 {
        assert_eq!(detached_browser(Some(host)), Some(node(3)));
    }
    assert_eq!(detached_browser(None), None);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier is an opaque node handle (a u64 identity
    // tag; inert strings are not representable, pinned by the type); no
    // DOM, no FFI, no command execution, no panic. The `#detached`
    // producer (`openDetachedGlance`, Q0973 — `#createDetachedHost`,
    // Services/MozXULElement side) is host state, injected as the computed
    // carrier, not fabricated. The `:204` reset side is a separate
    // position.
    let host = DetachedGlanceHost {
        browser: node(u64::MAX),
    };
    assert_eq!(detached_browser(Some(host)), Some(node(u64::MAX)));
}
