// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getTargetFromEvent()` —
// `src/zen/common/actors/ZenContentHandlerChild.sys.mjs:110-118` (Q0702).
// Pins from probe b408_probe.js (T1-T7 — Node v24 host-language
// reimplementation; NOT original-code runs). The host import
// `lazy.BrowserUtils.hrefAndLinkNodeForClickEvent` is opaque — the triple
// arrives host-resolved; the port REPACKS it (link_data Q0708 precedent).
// The JS array-destructuring quirks (short array -> undefined; extra
// elements ignored) are host-side and unrepresentable in the fixed Rust
// struct — recorded, not pinned here.
use rewritten_rust::zen::common::{get_target_from_event, ClickRect, ClickTarget};

fn rect(l: f64, t: f64, w: f64, h: f64) -> ClickRect {
    ClickRect {
        left: l,
        top: t,
        width: w,
        height: h,
    }
}

fn target(href: u64, node: Option<ClickRect>, principal: u64) -> ClickTarget {
    ClickTarget {
        href,
        node,
        principal,
    }
}

// T1: the repack preserves href/node/principal exactly.
#[test]
fn unit_repack_preserves_triple() {
    let node = rect(1.0, 2.0, 3.0, 4.0);
    let out = get_target_from_event(target(7, Some(node), 42));
    assert_eq!(out.href, 7);
    assert_eq!(out.node, Some(node));
    assert_eq!(out.principal, 42);
}

// T2: a null node passes through as null.
#[test]
fn unit_null_node_passthrough() {
    let out = get_target_from_event(target(1, None, 2));
    assert_eq!(out.node, None);
    assert_eq!(out.href, 1);
    assert_eq!(out.principal, 2);
}

// T3: opaque handles — boundary values ride unchanged.
#[test]
fn unit_opaque_handle_boundaries() {
    let out = get_target_from_event(target(0, None, u64::MAX));
    assert_eq!(out.href, 0);
    assert_eq!(out.principal, u64::MAX);
    let out2 = get_target_from_event(target(u64::MAX, None, 0));
    assert_eq!(out2.href, u64::MAX);
    assert_eq!(out2.principal, 0);
}

// T4: the node rect's four fields are preserved verbatim.
#[test]
fn unit_rect_fields_preserved() {
    let out = get_target_from_event(target(5, Some(rect(-1.5, -2.5, 3.25, 4.75)), 6));
    let node = out.node.expect("node present");
    assert_eq!(node.left, -1.5);
    assert_eq!(node.top, -2.5);
    assert_eq!(node.width, 3.25);
    assert_eq!(node.height, 4.75);
}

// T5: node identity — Copy semantics, output equals input.
#[test]
fn unit_node_copy_equality() {
    let node = rect(9.0, 8.0, 7.0, 6.0);
    let input = target(1, Some(node), 2);
    let out = get_target_from_event(input);
    assert_eq!(out.node, Some(node));
    assert_eq!(out, input);
}

// T6: href/principal are never read by the repack (opaque round-trip).
#[test]
fn unit_handles_roundtrip_untouched() {
    let input = target(123456789, Some(rect(0.0, 0.0, 1.0, 1.0)), 987654321);
    let out = get_target_from_event(input);
    assert_eq!(out.href, 123456789);
    assert_eq!(out.principal, 987654321);
}

// T7: the repack is pure — repeated calls yield equal output; input intact.
#[test]
fn unit_repack_is_pure() {
    let input = target(3, Some(rect(1.0, 2.0, 3.0, 4.0)), 5);
    let a = get_target_from_event(input);
    let b = get_target_from_event(input);
    assert_eq!(a, b);
    assert_eq!(input.href, 3);
    assert_eq!(input.node.map(|r| r.width), Some(3.0));
    assert_eq!(input.principal, 5);
}
