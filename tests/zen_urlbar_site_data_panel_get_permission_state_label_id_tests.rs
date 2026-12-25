// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#getPermissionStateLabelId(permission)` —
// `src/zen/urlbar/ZenSiteDataPanel.sys.mjs:621` (Q3071 — the
// label-dispatch half of the B213 dispatch pair; the name is UNIQUE
// on the original side — the name-match confirms the row). The
// sibling `handleEvent` (Q3078, :895) is covered by
// zen_urlbar_site_data_panel_handle_event_tests.rs.
// Citations: ZenSiteDataPanel.sys.mjs:621 — the queue row Q3071
// (own line, exact, no range). Pins from probe b213_probe.js P1
// (Node host-language reimplementation; NOT original-code runs).
// The SitePermissions constants are host-side (:622 destructuring) —
// the test rides arbitrary values 1/2/3 (the STRUCTURE of the switch
// is pinned, not the constant values).
// Complexity 19 ≤ 20 — the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::urlbar::get_permission_state_label_id;

const ALLOW: i64 = 1;
const BLOCK: i64 = 2;
const AUTOPLAY_BLOCKED_ALL: i64 = 3;

// L1: allow + «site-protection» -> protections-enabled (:626-627).
#[test]
fn l1_allow_protection_enabled() {
    assert_eq!(
        get_permission_state_label_id(ALLOW, "site-protection", ALLOW, BLOCK, AUTOPLAY_BLOCKED_ALL),
        Some("zen-site-data-protections-enabled")
    );
}

// L2: allow + другой id -> setting-allow (:628).
#[test]
fn l2_allow_other_setting_allow() {
    assert_eq!(
        get_permission_state_label_id(ALLOW, "camera", ALLOW, BLOCK, AUTOPLAY_BLOCKED_ALL),
        Some("zen-site-data-setting-allow")
    );
}

// L3: block + «site-protection» -> protections-disabled (:632-633).
#[test]
fn l3_block_protection_disabled() {
    assert_eq!(
        get_permission_state_label_id(BLOCK, "site-protection", ALLOW, BLOCK, AUTOPLAY_BLOCKED_ALL),
        Some("zen-site-data-protections-disabled")
    );
}

// L4: block + другой id -> setting-block (:634).
#[test]
fn l4_block_other_setting_block() {
    assert_eq!(
        get_permission_state_label_id(BLOCK, "camera", ALLOW, BLOCK, AUTOPLAY_BLOCKED_ALL),
        Some("zen-site-data-setting-block")
    );
}

// L5: AUTOPLAY_BLOCKED_ALL + другой id -> setting-block — the SHARED
// branch (:630-631 fall-through: two constants, one body).
#[test]
fn l5_autoplay_shared_branch_setting_block() {
    assert_eq!(
        get_permission_state_label_id(
            AUTOPLAY_BLOCKED_ALL,
            "camera",
            ALLOW,
            BLOCK,
            AUTOPLAY_BLOCKED_ALL
        ),
        Some("zen-site-data-setting-block")
    );
}

// L6: AUTOPLAY_BLOCKED_ALL + «site-protection» -> protections-disabled
// (the shared branch AND the site-protection sub-branch together).
#[test]
fn l6_autoplay_shared_branch_protection_disabled() {
    assert_eq!(
        get_permission_state_label_id(
            AUTOPLAY_BLOCKED_ALL,
            "site-protection",
            ALLOW,
            BLOCK,
            AUTOPLAY_BLOCKED_ALL
        ),
        Some("zen-site-data-protections-disabled")
    );
}

// L7: неизвестный state -> None (:637-638 — default null).
#[test]
fn l7_unknown_state_default_null() {
    assert_eq!(
        get_permission_state_label_id(999, "camera", ALLOW, BLOCK, AUTOPLAY_BLOCKED_ALL),
        None
    );
}

// L8: strict — state ВНЕ всех констант (4 не равна 1/2/3) -> default.
// (Проба b213: первый запуск поймал near-miss A+1=2, СОВПАВШИЙ с
// block-константой — баг пробы; пин = значение за пределами констант.)
#[test]
fn l8_strict_out_of_constants_default() {
    assert_eq!(
        get_permission_state_label_id(4, "site-protection", ALLOW, BLOCK, AUTOPLAY_BLOCKED_ALL),
        None
    );
}
