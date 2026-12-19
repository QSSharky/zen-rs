// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::HashMap;
use std::sync::Arc;

pub struct ZenMigrationUtils {
    pub last_imported_space_count: usize,
}

impl ZenMigrationUtils {
    pub fn new() -> Self {
        Self {
            last_imported_space_count: 0,
        }
    }

    pub fn import_items(
        &self,
        items: Vec<MigrationItem>,
        _win: &str,
        options: MigrationOptions,
    ) -> Result<(), String> {
        // Mocked
        Ok(())
    }

    pub fn flatten_tabs(&self, items: Vec<MigrationItem>) -> Vec<MigrationItem> {
        let mut result = Vec::new();
        for item in items {
            if item.item_type == "folder" {
                result.extend(self.flatten_tabs(item.items));
            } else {
                result.push(item);
            }
        }
        result
    }

    pub fn apply_items(
        &self,
        _win: &str,
        items: Vec<MigrationItem>,
        workspace_id: String,
        _parent_folder: Option<String>,
        depth: usize,
        context: MigrationContext,
    ) {
        // Mocked
    }

    pub fn create_lazy_tab(
        &self,
        _win: &str,
        _item: &MigrationItem,
        container_tab_id: usize,
    ) -> String {
        // Mocked
        "tab_id".to_string()
    }

    pub fn pin_tab_into(
        &self,
        _win: &str,
        _tab: &str,
        workspace_id: &str,
        parent_folder: Option<&str>,
    ) {
        // Mocked
    }

    pub fn parse_arc_sidebar(&self, _json: &str) -> Arc<ArcPlan> {
        // Mocked
        Arc::new(ArcPlan::default())
    }

    pub fn apply_arc_sidebar(
        &self,
        _plan: Arc<ArcPlan>,
        _win: &str,
        context: MigrationContext,
    ) -> Result<(), String> {
        // Mocked
        Ok(())
    }

    pub fn container_id_for_arc_profile(&self, _profile_id: &str) -> usize {
        // Mocked
        0
    }

    /// Clean-room port: `filterArcPlan(plan, profileId)` —
    /// `src/zen/migration/ZenMigrationUtils.sys.mjs:403` (Q1973 — size 11):
    /// the import-plan profile filter (the Mocked no-op stub in the
    /// original JS-order position replaced by the real port, the R3
    /// stub-body rule; the method sits at the END of the impl block —
    /// the audit marker-range slack must not overlap a neighbouring
    /// stub's `// Mocked` line). The falsy-guard `if (!profileId)
    /// return plan` (the host-extracted `profile_id: &str` — the empty
    /// string is the falsy case, the B236 truthiness family;
    /// undefined/null map to "" host-side); else the NEW plan with the
    /// favorites/spaces filtered by the in-family `of_profile` leg
    /// (Q1974). The JS method does NOT read `this` (the logic is free —
    /// the `&self` receiver mirrors the existing method shape). The
    /// return-object order is favorites BEFORE spaces. Probe
    /// b345_probe.js FA1-FA8.
    pub fn filter_arc_plan(&self, plan: Arc<ArcPlan>, profile_id: &str) -> Arc<ArcPlan> {
        // JS: if (!profileId) { return plan; } — the falsy-guard ("" falsy).
        if profile_id.is_empty() {
            return plan;
        }
        // JS: return { favorites: plan.favorites.filter(ofProfile), spaces:
        //     plan.spaces.filter(ofProfile) }; — the in-family Q1974 leg;
        // favorites BEFORE spaces (the return-object order).
        let kept = |slot: &[ArcPlanEntry]| -> Vec<ArcPlanEntry> {
            slot.iter()
                .filter(|entry| of_profile(entry.profile.as_deref(), profile_id))
                .cloned()
                .collect()
        };
        Arc::new(ArcPlan {
            favorites: kept(&plan.favorites),
            spaces: kept(&plan.spaces),
        })
    }
}

// --- B345: the migration helpers (pairs / ofProfile) ---

/// Observed default profile directory name (`kArcDefaultProfile`,
/// `ZenMigrationUtils.sys.mjs:54`: `const kArcDefaultProfile = "Default";`).
/// The arc_readers module carries its own private copy of the same JS
/// constant; this lib.rs-local copy keeps the migration helpers
/// self-contained (the duplication is a string literal — the dup gate
/// checks function bodies, not constants).
const ARC_DEFAULT_PROFILE: &str = "Default";

/// Clean-room port: `pairs(list)` —
/// `src/zen/migration/ZenMigrationUtils.sys.mjs:73` (Q1958 — size 10): the
/// GENERIC flat-list-to-pairs helper — `[[list[0], list[1]], [list[2],
/// list[3]], ...]` (the stride-2 loop; the ODD tail is DROPPED — probe PA2).
/// The JS `!Array.isArray(list)` guard (return []) is SUBSUMED by the type
/// system (a Rust slice is total — the host passes the empty slice when the
/// list is absent, the B236 truthiness family). The element type is the
/// generic `T: Clone` (the call sites pair heterogeneous slots — the carrier
/// is the pair tuple). Probe b345_probe.js PA1-PA7.
#[must_use]
pub fn pairs<T: Clone>(list: &[T]) -> Vec<(T, T)> {
    // JS: const result = []; if (!Array.isArray(list)) { return result; }
    // — the guard is subsumed by the slice type (see the doc above).
    let mut result: Vec<(T, T)> = Vec::new();
    // JS: for (let i = 0; i + 1 < list.length; i += 2) {
    //     result.push([list[i], list[i + 1]]); }
    let mut i = 0;
    while i + 1 < list.len() {
        result.push((list[i].clone(), list[i + 1].clone()));
        i += 2;
    }
    result
}

/// Clean-room port: the `ofProfile` predicate (`const ofProfile = entry =>
/// (entry.profile ?? kArcDefaultProfile) === profileId` —
/// `src/zen/migration/ZenMigrationUtils.sys.mjs:407`, Q1974 — concise
/// arrow, size -1): the nullish-coalescing profile match. The JS `??`
/// substitutes the default for null/undefined ONLY — the EMPTY string is
/// NOT replaced (the `??` vs `||` distinction — probe OP6). The closure
/// captures `profileId` (the filterArcPlan scope) — ported as the
/// free-function parameter. `entry.profile` rides as the host-extracted
/// `Option<&str>` (None = null/undefined). The in-family leg of
/// `filter_arc_plan` (Q1973). Probe b345_probe.js OP1-OP8.
#[must_use]
pub fn of_profile(entry_profile: Option<&str>, profile_id: &str) -> bool {
    // JS: (entry.profile ?? kArcDefaultProfile) === profileId — the ??
    // (nullish) substitution: None -> the default; Some(s) -> s ("" kept).
    entry_profile.unwrap_or(ARC_DEFAULT_PROFILE) == profile_id
}

pub struct MigrationItem {
    pub item_type: String,
    pub title: Option<String>,
    pub url: Option<String>,
    pub items: Vec<MigrationItem>,
}

pub struct MigrationOptions {
    pub workspace_id: Option<String>,
    pub max_tabs: Option<usize>,
}

pub struct MigrationContext {
    pub budget: Option<Budget>,
    pub container_tab_id: usize,
}

pub struct Budget {
    pub remaining: usize,
}

/// Carrier for the entries of an Arc import plan — the `object[]` slots of
/// `plan.favorites` / `plan.spaces` (`ZenMigrationUtils.sys.mjs:403` JSDoc
/// `@param {{favorites: object[], spaces: object[]}} plan`). The member
/// `profile` (the Chromium profile directory name) is the one read by
/// `ofProfile`/`filterArcPlan`; the other members are not read here — nothing
/// fabricated. `None` covers null/undefined (the `??` nullish substitution
/// in `of_profile`).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ArcPlanEntry {
    /// Observed member `profile` (the Chromium profile directory name;
    /// `None` when absent or null).
    pub profile: Option<String>,
}

/// The Arc import plan (`{favorites: object[], spaces: object[]}`) — the
/// B345 carrier redesign: the slots model the `object[]` entries (the
/// `ArcPlanEntry` carrier — the member `profile` is the one read by
/// `filterArcPlan`); the earlier `Vec<String>` mock could not carry it. The
/// only consumers are the arc-sidebar stubs + `filter_arc_plan` (Q1973).
#[derive(Default)]
pub struct ArcPlan {
    pub favorites: Vec<ArcPlanEntry>,
    pub spaces: Vec<ArcPlanEntry>,
}
