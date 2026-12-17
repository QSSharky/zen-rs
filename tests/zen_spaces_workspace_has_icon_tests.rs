// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `workspaceHasIcon(workspace)` —
// `src/zen/spaces/ZenSpaceManager.mjs:1531` (Q2703 — size 3):
// `workspace.icon && workspace.icon !== ""` — the && truthiness
// conjunction (the RAW JS answer is the falsy operand itself; the
// port folds to bool — truthiness-equivalent; the observed
// consumer getWorkspaceIcon :1536 reads boolean context only).
// Citation: ZenSpaceManager.mjs:1531 — the queue row Q2703 (own
// line, exact, no range). Pins from probe b192_probe.js P3 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::workspace_has_icon;

/// The IN-TEST reference — the RAW JS answer model: the falsy
/// operand ITSELF for falsy icons (null/undefined → nullish, "" →
/// empty), `true` for non-empty ones — the recorded quirk.
enum RawAnswer {
    Nullish,
    Empty,
    True,
}

fn ref_raw(icon: Option<&str>) -> RawAnswer {
    // JS: icon && icon !== ""  —  the raw && answer.
    match icon {
        None => RawAnswer::Nullish,   // null/undefined — falsy, returned as-is
        Some("") => RawAnswer::Empty, // "" — falsy, returned as-is
        Some(_) => RawAnswer::True,   // non-empty → `!== ""` → true
    }
}

fn ref_folded(icon: Option<&str>) -> bool {
    // The RAW answer's truthiness — the witness the port's bool
    // domain must match.
    !matches!(ref_raw(icon), RawAnswer::Nullish | RawAnswer::Empty)
}

#[test]
fn unit_nonempty_true() {
    // P3: a non-empty icon → true.
    assert!(workspace_has_icon(Some("icon.png")));
    assert!(workspace_has_icon(Some("x")));
}

#[test]
fn unit_empty_false() {
    // P3 QUIRK PIN: the empty icon → false. The RAW JS answer is
    // "" itself (falsy); the fold to bool is truthiness-equivalent
    // (the recorded quirk — the FINDINGS B192 entry).
    assert!(!workspace_has_icon(Some("")));
}

#[test]
fn unit_none_false() {
    // P3 QUIRK PIN: a null/undefined icon → false. The RAW JS
    // answer is null itself (falsy); same fold.
    assert!(!workspace_has_icon(None));
}

#[test]
fn unit_whitespace_truthy() {
    // P3: the whitespace icon " " is TRUTHY (`" " !== ""` → true)
    // — the fold must NOT trim (the JS !== is exact).
    assert!(workspace_has_icon(Some(" ")));
    assert!(workspace_has_icon(Some("\t")));
}

#[test]
fn unit_quirk_falsy_passthrough_equivalence() {
    // The fold is truthiness-EQUIVALENT with the raw model for
    // EVERY observed icon value: Boolean(raw) === folded.
    for icon in [None, Some(""), Some(" "), Some("i"), Some("icon.png")] {
        let raw = ref_raw(icon);
        let raw_truthy = matches!(raw, RawAnswer::True);
        assert_eq!(workspace_has_icon(icon), raw_truthy);
    }
}

#[test]
fn unit_reference_equivalence() {
    // The port's answer equals the IN-TEST folded reference.
    for icon in [None, Some(""), Some(" "), Some("a"), Some("ab")] {
        assert_eq!(workspace_has_icon(icon), ref_folded(icon));
    }
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the answer is exact every round.
    for i in 0..1000 {
        let icon = if i % 3 == 0 { Some("") } else { Some("i") };
        assert_eq!(workspace_has_icon(icon), i % 3 != 0);
        assert!(!workspace_has_icon(None));
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port takes the observed icon value ONLY — no
    // closure, no host state, no FFI (the && conjunction is pure).
    // No DOM, no panic.
    assert!(workspace_has_icon(Some("safe")));
    assert!(!workspace_has_icon(Some("")));
}
