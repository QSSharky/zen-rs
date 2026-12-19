// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
//
// --- B362: the CROSS-MODULE PAIR part 2 (Q2593 —
//     ZenSpaceCreation.mjs; the space-creation file joins the
//     established spaces module — the add_swipe.rs /
//     spaces_swipe.rs class-name pattern: ZenSpaceCreation ->
//     space_creation; every other spaces file stays UNTOUCHED).

/// Clean-room port: the static command-ID list (`static get
/// elementsToDisable`, `src/zen/spaces/ZenSpaceCreation.mjs:27-36`,
/// Q2593 — size 10): SIX VERBATIM command IDs in the original
/// order (:29-34 — four `cmd_zen*` workspace/sidebar commands +
/// two `cmd_newNavigator*` tab commands). The JS `return [...]`
/// (:28) answers a FRESH mutable array on EVERY call — the port
/// mirrors with a fresh `Vec` (caller-owned; probe E3 pins the
/// mutation independence). The IDs are PORT-OWNED identifiers
/// (the B359 header-name precedent — identifiers, NOT Gecko
/// values; QUESTIONS.md record). The static convention is
/// DROPPED (B171 — free fn). Probe b362_probe.js 18/18 (pins
/// E1-E8).
#[must_use]
pub fn elements_to_disable() -> Vec<&'static str> {
    // JS :28-35 — return [ the six VERBATIM IDs ]; — the
    // order is part of the contract (probe E2).
    vec![
        "cmd_zenOpenWorkspacePanel",
        "cmd_zenOpenWorkspaceCreation",
        "cmd_zenOpenFolderCreation",
        "cmd_zenToggleSidebar",
        "cmd_newNavigatorTab",
        "cmd_newNavigatorTabNoEvent",
    ]
}
