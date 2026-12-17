// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the folder-actions context-menu
// `addEventListener` callback cluster — ONE dispatch, THREE sites
// (the B120 precedent): `src/zen/folders/ZenFolders.mjs:141`
// (Q1114 — the workspace-menuitem command guard+action),
// `src/zen/folders/ZenFolders.mjs:154` (Q1115 — the popuphidden
// identity clear), `src/zen/folders/ZenFolders.mjs:164` (Q1116 —
// the EIGHT-case menu command switch). Pins from probe
// b146_probe.js P1–P9 (Node v24 host-language reimplementation;
// NOT original-code runs). Citations: the three queue rows' exact
// lines (no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::menu_listeners_ops::{
    add_event_listener, FolderMenuCommand, FolderMenuEffect, FolderMenuSite,
};

/// The EIGHT switch literals (the port's VERBATIM case labels —
/// the matrix drives both the port and the reference).
const IDS: [&str; 8] = [
    "context_zenFolderRename",
    "context_zenFolderUnpack",
    "context_zenFolderUnloadAll",
    "context_zenFolderNewSubfolder",
    "context_zenFolderDelete",
    "context_zenFolderToSpace",
    "context_zenFolderChangeIcon",
    "context_zenShareFolder",
];

/// The expected command per id (the receiver-pinned mapping).
fn expected_command(id: &str, folder: u64, event: u64) -> FolderMenuCommand {
    match id {
        "context_zenFolderRename" => FolderMenuCommand::RenameFolder(folder),
        "context_zenFolderUnpack" => FolderMenuCommand::UnpackTabs(folder),
        "context_zenFolderUnloadAll" => FolderMenuCommand::UnloadAllTabs(folder, event),
        "context_zenFolderNewSubfolder" => FolderMenuCommand::CreateSubfolder(folder),
        "context_zenFolderDelete" => FolderMenuCommand::DeleteFolder(folder),
        "context_zenFolderToSpace" => FolderMenuCommand::ConvertFolderToSpace(folder),
        "context_zenFolderChangeIcon" => FolderMenuCommand::ChangeFolderUserIcon(folder),
        _ => FolderMenuCommand::ShareFolder(folder),
    }
}

/// Independent reference — explicit if-chain shape (the port is a
/// match); the space id is a PRE-READ fact (the port reads it
/// through the seam).
fn reference(
    site: FolderMenuSite,
    last_folder: Option<u64>,
    menu: u64,
    target: u64,
    target_id: &str,
    event: u64,
    space_id: Option<u64>,
) -> FolderMenuEffect {
    if site == FolderMenuSite::WorkspaceItemCommand {
        if last_folder.is_none() {
            return FolderMenuEffect::None;
        }
        let folder = match last_folder {
            Some(f) => f,
            None => 0, // unreachable — guarded above
        };
        return FolderMenuEffect::ChangeFolderToSpace(folder, space_id);
    }
    if site == FolderMenuSite::PopupHidden {
        if target == menu {
            return FolderMenuEffect::ClearLastFolder;
        }
        return FolderMenuEffect::None;
    }
    // MenuCommand:
    if last_folder.is_none() {
        return FolderMenuEffect::None;
    }
    let folder = match last_folder {
        Some(f) => f,
        None => 0, // unreachable — guarded above
    };
    if target_id == "context_zenFolderRename" {
        return FolderMenuEffect::Command(FolderMenuCommand::RenameFolder(folder));
    }
    if target_id == "context_zenFolderUnpack" {
        return FolderMenuEffect::Command(FolderMenuCommand::UnpackTabs(folder));
    }
    if target_id == "context_zenFolderUnloadAll" {
        return FolderMenuEffect::Command(FolderMenuCommand::UnloadAllTabs(folder, event));
    }
    if target_id == "context_zenFolderNewSubfolder" {
        return FolderMenuEffect::Command(FolderMenuCommand::CreateSubfolder(folder));
    }
    if target_id == "context_zenFolderDelete" {
        return FolderMenuEffect::Command(FolderMenuCommand::DeleteFolder(folder));
    }
    if target_id == "context_zenFolderToSpace" {
        return FolderMenuEffect::Command(FolderMenuCommand::ConvertFolderToSpace(folder));
    }
    if target_id == "context_zenFolderChangeIcon" {
        return FolderMenuEffect::Command(FolderMenuCommand::ChangeFolderUserIcon(folder));
    }
    if target_id == "context_zenShareFolder" {
        return FolderMenuEffect::Command(FolderMenuCommand::ShareFolder(folder));
    }
    FolderMenuEffect::None
}

/// The recording seam — captures the (handle, attribute) pair.
fn recording_seam(
    log: &Rc<RefCell<Vec<(u64, String)>>>,
    space_id: Option<u64>,
) -> impl FnMut(u64, &str) -> Option<u64> {
    let l = Rc::clone(log);
    move |t, a| {
        l.borrow_mut().push((t, a.to_string()));
        space_id
    }
}

// ---- Q1114 (:141) workspace-item command — guard + action ----

#[test]
fn unit_item_command_guard_null_silent() {
    // P1: #lastFolderContextMenu falsy → EARLY return — the
    // attribute seam NEVER fires.
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut seam = recording_seam(&log, Some(100));
    let effect = add_event_listener(
        FolderMenuSite::WorkspaceItemCommand,
        None,
        0,
        5,
        "",
        0,
        &mut seam,
    );
    assert_eq!(effect, FolderMenuEffect::None);
    assert!(log.borrow().is_empty(), "seam fired despite the guard");
}

#[test]
fn unit_item_command_action_with_space_id() {
    // P2: guard passes — changeFolderToSpace(folder, spaceId);
    // the space id rides the effect.
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut seam = recording_seam(&log, Some(100));
    let effect = add_event_listener(
        FolderMenuSite::WorkspaceItemCommand,
        Some(42),
        0,
        5,
        "",
        0,
        &mut seam,
    );
    assert_eq!(effect, FolderMenuEffect::ChangeFolderToSpace(42, Some(100)));
}

#[test]
fn unit_item_command_null_space_id_passthrough() {
    // P3: the attribute is ABSENT (null) — the null TRAVELS to
    // the effect (the port does not swallow it; changeFolderToSpace's
    // null handling is its own queue line).
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut seam = recording_seam(&log, None);
    let effect = add_event_listener(
        FolderMenuSite::WorkspaceItemCommand,
        Some(42),
        0,
        5,
        "",
        0,
        &mut seam,
    );
    assert_eq!(effect, FolderMenuEffect::ChangeFolderToSpace(42, None));
}

#[test]
fn unit_item_command_literal_attribute_name() {
    // P4: the seam receives the VERBATIM literal
    // "zen-workspace-id" AND the target handle (the seam models
    // closest("menuitem").getAttribute(...)).
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut seam = recording_seam(&log, Some(1));
    let _ = add_event_listener(
        FolderMenuSite::WorkspaceItemCommand,
        Some(7),
        0,
        u64::MAX,
        "",
        0,
        &mut seam,
    );
    assert_eq!(
        *log.borrow(),
        vec![(u64::MAX, "zen-workspace-id".to_string())]
    );
}

// ---- Q1115 (:154) popuphidden — the identity clear ----

#[test]
fn unit_popuphidden_identity_clears() {
    // P5a: event.target === folderActionsMenu (STRICT identity) →
    // the state clear fires.
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut seam = recording_seam(&log, None);
    let effect = add_event_listener(
        FolderMenuSite::PopupHidden,
        Some(42),
        9,
        9, // target === menu
        "",
        0,
        &mut seam,
    );
    assert_eq!(effect, FolderMenuEffect::ClearLastFolder);
}

#[test]
fn unit_popuphidden_other_target_silent() {
    // P5b: a DIFFERENT target → NOTHING (the state is NOT
    // touched — no effect at all).
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut seam = recording_seam(&log, None);
    let effect = add_event_listener(
        FolderMenuSite::PopupHidden,
        Some(42),
        9,
        8,
        "",
        0,
        &mut seam,
    );
    assert_eq!(effect, FolderMenuEffect::None);
    // The identity is EXACT — 8 vs 9 differ; so do distant
    // handles (the u64::MAX edge).
    let effect2 = add_event_listener(
        FolderMenuSite::PopupHidden,
        Some(42),
        u64::MAX,
        u64::MAX - 1,
        "",
        0,
        &mut seam,
    );
    assert_eq!(effect2, FolderMenuEffect::None);
}

// ---- Q1116 (:164) menu command — guard + switch ----

#[test]
fn unit_menu_command_guard_null_silent() {
    // P6: guard fails — NO dispatch even with a valid id.
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut seam = recording_seam(&log, None);
    let effect = add_event_listener(
        FolderMenuSite::MenuCommand,
        None,
        0,
        0,
        "context_zenFolderRename",
        0,
        &mut seam,
    );
    assert_eq!(effect, FolderMenuEffect::None);
}

#[test]
fn unit_menu_command_switch_matrix() {
    // P7: every id maps to its receiver-pinned command; the
    // folder handle rides along.
    for (i, id) in IDS.iter().enumerate() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut seam = recording_seam(&log, None);
        let event = 1000 + i as u64;
        let effect = add_event_listener(
            FolderMenuSite::MenuCommand,
            Some(55),
            0,
            0,
            id,
            event,
            &mut seam,
        );
        assert_eq!(
            effect,
            FolderMenuEffect::Command(expected_command(id, 55, event)),
            "id={id}"
        );
    }
}

#[test]
fn unit_menu_command_unload_carries_event_only() {
    // P7b: ONLY unloadAllTabs receives the event handle — the
    // other seven commands carry the folder alone.
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut seam = recording_seam(&log, None);
    for id in IDS.iter() {
        let effect = add_event_listener(
            FolderMenuSite::MenuCommand,
            Some(55),
            0,
            0,
            id,
            777,
            &mut seam,
        );
        match effect {
            FolderMenuEffect::Command(FolderMenuCommand::UnloadAllTabs(f, e)) => {
                assert_eq!((f, e), (55, 777), "id={id}");
            }
            FolderMenuEffect::Command(c) => {
                // Every non-unload command: the payload is the
                // folder (no event anywhere).
                match c {
                    FolderMenuCommand::RenameFolder(f)
                    | FolderMenuCommand::UnpackTabs(f)
                    | FolderMenuCommand::CreateSubfolder(f)
                    | FolderMenuCommand::DeleteFolder(f)
                    | FolderMenuCommand::ConvertFolderToSpace(f)
                    | FolderMenuCommand::ChangeFolderUserIcon(f)
                    | FolderMenuCommand::ShareFolder(f) => {
                        assert_eq!(f, 55, "id={id}")
                    }
                    FolderMenuCommand::UnloadAllTabs(_, _) => {
                        unreachable!("the first arm consumed it")
                    }
                }
            }
            other => panic!("id={id}: {other:?}"),
        }
    }
}

#[test]
fn unit_menu_command_unknown_id_silent() {
    // P8: the switch has NO default — stray ids (empty,
    // near-misses, case variants) fire NOTHING.
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut seam = recording_seam(&log, None);
    for id in [
        "",
        "other",
        "context_zenFolderRename2",
        "CONTEXT_ZENFOLDERRENAME",
    ] {
        let effect = add_event_listener(
            FolderMenuSite::MenuCommand,
            Some(55),
            0,
            0,
            id,
            0,
            &mut seam,
        );
        assert_eq!(effect, FolderMenuEffect::None, "id={id:?}");
    }
}

// ---- reference equivalence ----

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The dispatch and the independent if-chain reference agree
    // across the probed domain (3 sites × guard facts × ids ×
    // space ids × events).
    let log = Rc::new(RefCell::new(Vec::new()));
    for site in [
        FolderMenuSite::WorkspaceItemCommand,
        FolderMenuSite::PopupHidden,
        FolderMenuSite::MenuCommand,
    ] {
        for last_folder in [None, Some(42)] {
            for (target, menu) in [(5_u64, 5_u64), (5, 9), (u64::MAX, u64::MAX)] {
                for id in IDS.iter().chain(["", "stray"].iter()) {
                    for space_id in [None, Some(100)] {
                        for event in [0_u64, 777] {
                            let mut seam = recording_seam(&log, space_id);
                            let got = add_event_listener(
                                site,
                                last_folder,
                                menu,
                                target,
                                id,
                                event,
                                &mut seam,
                            );
                            let want =
                                reference(site, last_folder, menu, target, id, event, space_id);
                            assert_eq!(got, want, "site={site:?} id={id:?}");
                        }
                    }
                }
            }
        }
    }
}

// ---- family pins ----

#[test]
fn family_site_dispatch_and_literal_ownership() {
    // The FAMILY pin: the site-enum ONE-dispatch convention is
    // the B120 add_event_listener precedent (SpaceEventSite —
    // several queue rows, one port); the VERBATIM attribute-name
    // ownership (the seam RECEIVES "zen-workspace-id") is the
    // B145 filter precedent. End-to-end: the literal reaches the
    // seam verbatim, the guard+switch decide the effect.
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut seam = recording_seam(&log, Some(3));
    let effect = add_event_listener(
        FolderMenuSite::WorkspaceItemCommand,
        Some(1),
        0,
        2,
        "",
        0,
        &mut seam,
    );
    assert_eq!(effect, FolderMenuEffect::ChangeFolderToSpace(1, Some(3)));
    assert_eq!(log.borrow()[0].1, "zen-workspace-id");
}

#[test]
fn family_change_versus_convert_distinction() {
    // P9c: site 1's changeFolderToSpace EFFECT and site 3's
    // convertFolderToSpace COMMAND are DISTINCT names — the
    // change ≠ convert conflation is forbidden (the JS methods
    // differ: :144 vs :184).
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut seam = recording_seam(&log, Some(1));
    let effect1 = add_event_listener(
        FolderMenuSite::WorkspaceItemCommand,
        Some(1),
        0,
        2,
        "",
        0,
        &mut seam,
    );
    let effect3 = add_event_listener(
        FolderMenuSite::MenuCommand,
        Some(1),
        0,
        0,
        "context_zenFolderToSpace",
        0,
        &mut seam,
    );
    assert!(matches!(
        effect1,
        FolderMenuEffect::ChangeFolderToSpace(1, Some(1))
    ));
    assert!(matches!(
        effect3,
        FolderMenuEffect::Command(FolderMenuCommand::ConvertFolderToSpace(1))
    ));
    assert_ne!(effect1, effect3);
}

// ---- purity + security ----

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls per site — the identical effect each time.
    let log = Rc::new(RefCell::new(Vec::new()));
    for i in 0..1000 {
        let mut seam = recording_seam(&log, Some(100));
        assert_eq!(
            add_event_listener(
                FolderMenuSite::WorkspaceItemCommand,
                Some(42),
                0,
                5,
                "",
                0,
                &mut seam
            ),
            FolderMenuEffect::ChangeFolderToSpace(42, Some(100)),
            "i={i}"
        );
        let mut seam2 = recording_seam(&log, None);
        assert_eq!(
            add_event_listener(
                FolderMenuSite::PopupHidden,
                Some(1),
                9,
                9,
                "",
                0,
                &mut seam2
            ),
            FolderMenuEffect::ClearLastFolder,
            "i={i}"
        );
        let mut seam3 = recording_seam(&log, None);
        assert_eq!(
            add_event_listener(
                FolderMenuSite::MenuCommand,
                Some(55),
                0,
                0,
                "context_zenShareFolder",
                777,
                &mut seam3
            ),
            FolderMenuEffect::Command(FolderMenuCommand::ShareFolder(55)),
            "i={i}"
        );
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX travels verbatim through
    // every site (folder, menu, target, event); the guard treats
    // them as DEFINED (Some) handles.
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut seam = recording_seam(&log, Some(u64::MAX));
    let effect = add_event_listener(
        FolderMenuSite::WorkspaceItemCommand,
        Some(u64::MAX),
        u64::MAX,
        u64::MAX,
        "",
        u64::MAX,
        &mut seam,
    );
    assert_eq!(
        effect,
        FolderMenuEffect::ChangeFolderToSpace(u64::MAX, Some(u64::MAX))
    );
    let mut seam2 = recording_seam(&log, None);
    let effect2 = add_event_listener(
        FolderMenuSite::PopupHidden,
        Some(u64::MAX),
        u64::MAX,
        u64::MAX,
        "",
        u64::MAX,
        &mut seam2,
    );
    assert_eq!(effect2, FolderMenuEffect::ClearLastFolder);
    let mut seam3 = recording_seam(&log, None);
    let effect3 = add_event_listener(
        FolderMenuSite::MenuCommand,
        Some(u64::MAX),
        u64::MAX,
        u64::MAX,
        "context_zenFolderUnloadAll",
        u64::MAX,
        &mut seam3,
    );
    assert_eq!(
        effect3,
        FolderMenuEffect::Command(FolderMenuCommand::UnloadAllTabs(u64::MAX, u64::MAX))
    );
}
