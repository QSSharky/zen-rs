// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `#shouldSkipProcessing` —
// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:531-544`
// (Q2366 — size 14, the ZenSpaceRoutingManager «tab routing
// decisions» pair; the leading-`#` drops in the Rust name — the
// B171 / Q2757 precedent). Citation: ZenSpaceRoutingManager.sys.mjs
// :531 — the queue row Q2366 (own line, exact — the B348
// self-citation discipline: the sibling is_space_route/
// is_displaying_workspace cited by name/Q-id only). Pins from
// probe b351_probe.js S1-S10 (Node v24 host-language
// reimplementation; NOT original-code runs). HOST-SIDE legs the
// carrier does NOT model (probe-pinned only): the leg-1 TRUTHINESS
// over non-boolean option values (probe S8 — the host converts to
// booleans) and the `win.gZenStartup.isReady` direct access
// WITHOUT `?.` — a nullish gZenStartup THROWS the TypeError
// (probe S9 — host-side path, FINDINGS record). The run_ helper
// repeats the port signature argument-for-argument (the B270
// class).
use rewritten_rust::zen::space_routing::routing_predicates::{
    should_skip_processing, SkipProcessingProbe, SKIP_TYPE_NONE, SKIP_TYPE_RESTORED_TAB,
    SKIP_TYPE_SKIPPED_TAB,
};

fn run_should_skip_processing(options: SkipProcessingProbe) -> &'static str {
    should_skip_processing(options)
}

// --- fixtures (host-extract shapes) ---

fn clean() -> SkipProcessingProbe {
    SkipProcessingProbe {
        skip_route: false,
        pinned: false,
        tab_group: false,
        from_external: false,
        startup_ready: false,
    }
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_skip_route_flag() {
    // S1: skipRoute — leg 1 answers SKIPPED_TAB (startup state
    // irrelevant — leg 1 comes FIRST).
    assert_eq!(
        run_should_skip_processing(SkipProcessingProbe {
            skip_route: true,
            ..clean()
        }),
        SKIP_TYPE_SKIPPED_TAB
    );
    assert_eq!(
        run_should_skip_processing(SkipProcessingProbe {
            skip_route: true,
            startup_ready: true,
            ..clean()
        }),
        SKIP_TYPE_SKIPPED_TAB
    );
}

#[test]
fn unit_pinned_flag() {
    // S2: pinned (skipRoute false) — leg 1 via the second
    // disjunct; wins over the NOT-ready startup leg.
    assert_eq!(
        run_should_skip_processing(SkipProcessingProbe {
            pinned: true,
            ..clean()
        }),
        SKIP_TYPE_SKIPPED_TAB
    );
}

#[test]
fn unit_tab_group_flag() {
    // S3: tabGroup — leg 1 via the third disjunct.
    assert_eq!(
        run_should_skip_processing(SkipProcessingProbe {
            tab_group: true,
            startup_ready: true,
            ..clean()
        }),
        SKIP_TYPE_SKIPPED_TAB
    );
}

#[test]
fn unit_not_ready_restored() {
    // S4: nothing flagged, startup NOT ready, not external —
    // RESTORED_TAB.
    assert_eq!(
        run_should_skip_processing(SkipProcessingProbe {
            startup_ready: false,
            ..clean()
        }),
        SKIP_TYPE_RESTORED_TAB
    );
}

#[test]
fn behavioral_external_keeps_routing_when_not_ready() {
    // S5: the QUIRK — startup NOT ready but EXTERNAL — the
    // external leg keeps routing: NONE (the :536-538 comment:
    // restored tabs stay in their saved spaces WHILE external
    // links still route).
    assert_eq!(
        run_should_skip_processing(SkipProcessingProbe {
            from_external: true,
            startup_ready: false,
            ..clean()
        }),
        SKIP_TYPE_NONE
    );
}

#[test]
fn unit_ready_none() {
    // S6: startup ready — NONE.
    assert_eq!(
        run_should_skip_processing(SkipProcessingProbe {
            startup_ready: true,
            ..clean()
        }),
        SKIP_TYPE_NONE
    );
}

#[test]
fn behavioral_leg_order_skip_wins() {
    // S7: the leg ORDER — skipRoute wins over the startup leg
    // (NOT-ready + skipRoute => SKIPPED_TAB, not RESTORED_TAB).
    assert_eq!(
        run_should_skip_processing(SkipProcessingProbe {
            skip_route: true,
            startup_ready: false,
            ..clean()
        }),
        SKIP_TYPE_SKIPPED_TAB
    );
}

#[test]
fn behavioral_flags_beat_external() {
    // S7 blend: an opt-out flag AND external together — leg 1
    // still answers SKIPPED_TAB (the flags precede EVERY leg).
    assert_eq!(
        run_should_skip_processing(SkipProcessingProbe {
            pinned: true,
            from_external: true,
            startup_ready: false,
            ..clean()
        }),
        SKIP_TYPE_SKIPPED_TAB
    );
}

#[test]
fn unit_wire_strings_verbatim() {
    // The literal contract: the three answers are the EXACT
    // SKIP_TYPE wire strings (:24-28) — a one-character drift
    // would flip the caller's `!= SKIP_TYPE.NONE` comparison.
    assert_eq!(run_should_skip_processing(clean()), "restored_tab");
    assert_eq!(
        run_should_skip_processing(SkipProcessingProbe {
            startup_ready: true,
            ..clean()
        }),
        "none"
    );
    assert_eq!(
        run_should_skip_processing(SkipProcessingProbe {
            tab_group: true,
            ..clean()
        }),
        "skipped_tab"
    );
    // The exported constants ARE the wire strings.
    assert_eq!(SKIP_TYPE_NONE, "none");
    assert_eq!(SKIP_TYPE_SKIPPED_TAB, "skipped_tab");
    assert_eq!(SKIP_TYPE_RESTORED_TAB, "restored_tab");
}

#[test]
fn purity_deterministic_x1000() {
    // S10: the classifier is DETERMINISTIC per (flags, ready,
    // external) — 1000 runs with the witness re-derivation (the
    // independent path).
    for i in 0..1000 {
        let options = SkipProcessingProbe {
            skip_route: i % 7 == 0,
            pinned: i % 5 == 0,
            tab_group: i % 3 == 0,
            from_external: i % 11 == 0,
            startup_ready: i % 2 == 0,
        };
        let got = run_should_skip_processing(options);
        let expect = if options.skip_route || options.pinned || options.tab_group {
            SKIP_TYPE_SKIPPED_TAB
        } else if !options.startup_ready && !options.from_external {
            SKIP_TYPE_RESTORED_TAB
        } else {
            SKIP_TYPE_NONE
        };
        assert_eq!(got, expect, "iteration {i}");
    }
}
