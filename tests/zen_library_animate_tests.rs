// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{animate, SpringConfig, SpringControls};

fn observed_config() -> SpringConfig {
    // The call-site literal (`ZenLibrary.mjs:606-609`): type "spring", 720, 47, 1.2.
    SpringConfig {
        kind: "spring",
        stiffness: 720.0,
        damping: 47.0,
        mass: 1.2,
    }
}

fn reference_forward(
    from: f64,
    to: f64,
    config: SpringConfig,
    run: impl FnOnce(f64, f64, SpringConfig) -> SpringControls,
) -> SpringControls {
    // Independent reference: the seam invoked directly — the forwarder-equivalence baseline.
    run(from, to, config)
}

#[test]
fn unit_forwards_args_and_result() {
    let mut seen: Option<(u64, u64, &'static str, u64, u64, u64)> = None;
    let controls = animate(0.0, 1.0, observed_config(), |from, to, config| {
        seen = Some((
            from.to_bits(),
            to.to_bits(),
            config.kind,
            config.stiffness.to_bits(),
            config.damping.to_bits(),
            config.mass.to_bits(),
        ));
        SpringControls { handle: 42 }
    });
    assert_eq!(controls.handle, 42);
    assert_eq!(
        seen,
        Some((
            0f64.to_bits(),
            1f64.to_bits(),
            "spring",
            720f64.to_bits(),
            47f64.to_bits(),
            1.2f64.to_bits()
        ))
    );
}

#[test]
fn unit_observed_call_shape() {
    // The library call site passes (openProgress, target, config) — the start value is the live
    // getter's f64; the config kind arrives untouched.
    let mut kind = "";
    let controls = animate(0.25, 1.0, observed_config(), |_from, _to, config| {
        kind = config.kind;
        SpringControls { handle: 7 }
    });
    assert_eq!(kind, "spring");
    assert_eq!(controls.handle, 7);
}

#[test]
fn edge_f64_bits_passthrough() {
    // f64 arguments pass through bit-exactly — NaN and `-0.0` included (no normalization).
    let mut seen: Option<(u64, u64)> = None;
    let controls = animate(f64::NAN, -0.0, observed_config(), |from, to, _config| {
        seen = Some((from.to_bits(), to.to_bits()));
        SpringControls { handle: 1 }
    });
    assert_eq!(seen, Some((f64::NAN.to_bits(), (-0.0f64).to_bits())));
    assert_eq!(controls.handle, 1);
}

#[test]
fn behavioral_equivalence_forwarder() {
    // Unit vs the independent reference: same arguments seen, same result returned.
    let mut unit_seen: Option<(u64, u64, u64)> = None;
    let mut ref_seen: Option<(u64, u64, u64)> = None;
    let unit_out = animate(0.3, 0.8, observed_config(), |from, to, config| {
        unit_seen = Some((from.to_bits(), to.to_bits(), config.mass.to_bits()));
        SpringControls { handle: 99 }
    });
    let ref_out = reference_forward(0.3, 0.8, observed_config(), |from, to, config| {
        ref_seen = Some((from.to_bits(), to.to_bits(), config.mass.to_bits()));
        SpringControls { handle: 99 }
    });
    assert_eq!(unit_out.handle, ref_out.handle);
    assert_eq!(unit_seen, ref_seen);
    assert_eq!(
        unit_seen,
        Some((0.3f64.to_bits(), 0.8f64.to_bits(), 1.2f64.to_bits()))
    );
}

#[test]
fn edge_empty_kind_no_interpretation() {
    let mut seen_kind = "unset";
    let out = animate(
        0.0,
        0.0,
        SpringConfig {
            kind: "",
            stiffness: 0.0,
            damping: 0.0,
            mass: 0.0,
        },
        |_from, _to, config| {
            seen_kind = config.kind;
            SpringControls { handle: 3 }
        },
    );
    assert_eq!(seen_kind, "");
    assert_eq!(out.handle, 3);
}

#[test]
fn security_inert_payloads_no_interpretation() {
    // `kind` payloads are forwarded literally — nothing parses or executes them (no DOM, no
    // command exec); the seam is the only consumer.
    for payload in [
        "<script>alert(1)</script>",
        "javascript:void(0)",
        "; rm -rf /",
    ] {
        let mut seen_kind = "unset";
        let out = animate(
            0.0,
            1.0,
            SpringConfig {
                kind: payload,
                stiffness: 720.0,
                damping: 47.0,
                mass: 1.2,
            },
            |_from, _to, config| {
                seen_kind = config.kind;
                SpringControls { handle: 5 }
            },
        );
        assert_eq!(seen_kind, payload);
        assert_eq!(out.handle, 5);
    }
}
