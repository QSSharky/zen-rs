// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! Adapter family 2 — MIGRATION ITEMS closure seam (the layer-1
//! catalog class 1: closure seams; the decision-B6 host-side
//! `children_of`).
//!
//! The `convert` port (Q1972, utils.rs:191) rides the childrenOf
//! seam `children_of: &dyn Fn(&str) -> Vec<ConvertItem>` — the
//! items-Map + parentID-fallback traversal is HOST-side (decision
//! B6, 2026-12-20: Q1971 stays unported). This adapter is that
//! host side for the layer-4 harness feed: it ingests a recorded
//! trace (the `container.items` pairs-array — the ORIGINAL shape the
//! `pairs()` helper consumes, ZenMigrationUtils.sys.mjs:73-82),
//! host-extracts the ConvertItem facts once, and serves the seam.
//!
//! Trace-shape fidelity (the JS semantics mirrored, NOT copied):
//! - `pairs(list)`: a NON-array yields NO items; the array is read
//!   as alternating [key, value] pairs and the loop takes the VALUE
//!   leg only (`for (const [, item] of pairs(...))` — :313) — the
//!   key leg is ignored;
//! - item filter (:314): kept ONLY when the value is an object with
//!   a string `id`;
//! - Map.set semantics: a duplicate id REPLACES the value but keeps
//!   the FIRST insertion position (JS Map order rule);
//! - childrenOf (:318-329) leg 1: `parent?.childrenIds` mapped
//!   through the items-Map, missing ids filtered out (Boolean);
//!   leg 2 (fallback, taken when leg 1 yields NOTHING): all items
//!   with `parentID === parentId` in INSERTION order.
//! - RECORDED simplification: a non-array `childrenIds` would throw
//!   in the JS original (`.map` on a non-function); the adapter
//!   treats it as absent (leg 1 empty -> fallback). Real traces
//!   carry arrays; the divergence domain is recorded here, not
//!   fixed.

use serde_json::Value;

use crate::zen::migration::utils::{convert, ConvertEntry, ConvertItem};

/// One recorded item, host-extracted ONCE at ingest (the BARE
/// host-extract pattern: the port consumes plain fields, never the
/// raw JSON). Field domains mirror the ConvertItem carrier docs
/// (utils.rs:114-130) plus the traversal members (parentID,
/// childrenIds).
#[derive(Debug, Clone)]
pub struct HostItem {
    /// The `item.id` member — ALWAYS a string (the ingest filter).
    pub id: String,
    /// The `item.title` member (falsy -> ""; the carrier is
    /// String-typed per B397 — a non-string truthy title in the
    /// trace coerces to ""; recorded observation, real traces carry
    /// string titles).
    pub title: String,
    /// The `item.parentID` member when a string (the fallback-leg
    /// strict-equality domain); None = absent/non-string.
    pub parent_id: Option<String>,
    /// The `item.childrenIds` array entries that are strings (the
    /// leg-1 lookup domain — a non-string entry can never match a
    /// string Map key); empty = absent/non-array (the recorded
    /// simplification above).
    pub children_ids: Vec<String>,
    /// The `data.tab` truthiness (the host-extracted flag).
    pub data_tab: bool,
    /// The `data.tab.savedURL` member (None = non-string/absent).
    pub data_tab_saved_url: Option<String>,
    /// The `data.tab.savedTitle` member (None = non-string/absent).
    pub data_tab_saved_title: Option<String>,
    /// The `data.list` truthiness.
    pub data_list: bool,
    /// The `data.splitView` truthiness.
    pub data_split_view: bool,
}

impl HostItem {
    /// Host-extract one raw JSON item (the ingest filter already
    /// guaranteed an object with a string id).
    fn extract(item: &Value) -> Self {
        // JS: const title = item.title || "" (falsy folds to "").
        let title = match item.get("title") {
            Some(Value::String(s)) if !s.is_empty() => s.clone(),
            _ => String::new(),
        };
        // JS: item.parentID === parentId — the strict-equality
        // domain is strings only.
        let parent_id = item
            .get("parentID")
            .and_then(Value::as_str)
            .map(String::from);
        // JS: parent?.childrenIds?.map(id => items.get(id)) — only
        // string entries can ever hit a string key.
        let children_ids = item
            .get("childrenIds")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default();
        // JS: const data = item.data ?? {} — an absent/null data
        // folds to all-falsy (probe CV10); a non-object truthy data
        // yields undefined member reads = falsy (the Rust get() on
        // a non-object returns None — the mirror).
        let data = item.get("data");
        let tab = data.and_then(|d| d.get("tab"));
        let saved_url = tab
            .and_then(|t| t.get("savedURL"))
            .and_then(Value::as_str)
            .map(String::from);
        let saved_title = tab
            .and_then(|t| t.get("savedTitle"))
            .and_then(Value::as_str)
            .map(String::from);
        Self {
            id: item
                .get("id")
                .and_then(Value::as_str)
                .map(String::from)
                .unwrap_or_default(),
            title,
            parent_id,
            children_ids,
            data_tab: tab.map(js_truthy).unwrap_or(false),
            data_tab_saved_url: saved_url,
            data_tab_saved_title: saved_title,
            data_list: data
                .and_then(|d| d.get("list"))
                .map(js_truthy)
                .unwrap_or(false),
            data_split_view: data
                .and_then(|d| d.get("splitView"))
                .map(js_truthy)
                .unwrap_or(false),
        }
    }

    /// The ConvertItem projection (the member-selection surface the
    /// `convert` body READS — utils.rs:98-112).
    #[must_use]
    pub fn to_convert_item(&self) -> ConvertItem {
        ConvertItem {
            id: self.id.clone(),
            title: self.title.clone(),
            data_tab: self.data_tab,
            data_tab_saved_url: self.data_tab_saved_url.clone(),
            data_tab_saved_title: self.data_tab_saved_title.clone(),
            data_list: self.data_list,
            data_split_view: self.data_split_view,
        }
    }
}

/// The JS truthiness of a JSON value (falsy: null, false, 0/-0, "";
/// JSON carries no undefined/NaN).
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|f| f != 0.0).unwrap_or(true),
        Value::String(s) => !s.is_empty(),
        // Arrays and objects are truthy.
        _ => true,
    }
}

/// The host-side items-list for the childrenOf seam: ONE Vec in
/// insertion order IS the storage — the JS Map.set duplicate
/// semantics (last value wins, first position kept) fall out of
/// replace-in-place, and there is NO index collection to keep in
/// sync. Linear lookup is the harness-scale choice: traces carry
/// hundreds of items, and the equivalence contract is the
/// OBSERVABLE output (order + values), not lookup complexity.
/// (thermo-nuclear review 2026-12-21: the previous order+HashMap
/// dual structure was rearranged complexity — one collection is the
/// simpler model.)
#[derive(Debug, Default)]
pub struct MigrationItems {
    items: Vec<HostItem>,
}

impl MigrationItems {
    /// Ingest a recorded `container.items` trace value (the pairs-
    /// array shape — see the module doc). A non-array yields an
    /// empty map (the `pairs()` non-array leg, :74-76).
    #[must_use]
    pub fn from_pairs_array(items: &Value) -> Self {
        let mut out = Self::default();
        let arr = match items.as_array() {
            Some(a) => a,
            None => return out,
        };
        // pairs(): [list[i], list[i+1]] while i+1 < length; the loop
        // consumes the VALUE leg only — the key is ignored.
        let mut i = 0;
        while i + 1 < arr.len() {
            let item = &arr[i + 1];
            if let Some(id) = item.get("id").and_then(Value::as_str) {
                out.set(id.to_string(), HostItem::extract(item));
            }
            i += 2;
        }
        out
    }

    /// Map.set: a duplicate id REPLACES the value in place (the
    /// first position is kept); a fresh id appends.
    fn set(&mut self, id: String, item: HostItem) {
        match self.items.iter().position(|i| i.id == id) {
            Some(pos) => self.items[pos] = item,
            None => self.items.push(item),
        }
    }

    /// The id lookup (the `items.get(id)` legs of the JS original).
    fn find(&self, id: &str) -> Option<&HostItem> {
        self.items.iter().find(|i| i.id == id)
    }

    /// The number of ingested items.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether no item survived the ingest filter.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The childrenOf seam body (the :318-329 two-leg lookup):
    /// leg 1 = parent.childrenIds mapped through the items (missing
    /// ids filtered); leg 2 (fallback when leg 1 yields NOTHING) =
    /// all items with parentID === parentId in insertion order.
    #[must_use]
    pub fn children_of(&self, parent_id: &str) -> Vec<ConvertItem> {
        // Leg 1: const parent = items.get(parentId);
        //   let children = parent?.childrenIds?.map(id =>
        //   items.get(id)).filter(Boolean);
        let mut children: Vec<ConvertItem> = Vec::new();
        if let Some(parent) = self.find(parent_id) {
            for cid in &parent.children_ids {
                if let Some(item) = self.find(cid) {
                    children.push(item.to_convert_item());
                }
            }
        }
        // Leg 2: if (!children?.length) { children =
        //   [...items.values()].filter(item => item.parentID ===
        //   parentId); } — the Vec order IS the values() order.
        if children.is_empty() {
            children = self
                .items
                .iter()
                .filter(|i| i.parent_id.as_deref() == Some(parent_id))
                .map(|i| i.to_convert_item())
                .collect();
        }
        children
    }

    /// End-to-end convenience for the harness: wire THIS adapter as
    /// the childrenOf seam and call the `convert` port (Q1972) at
    /// depth 0 with the caller-supplied parse seam (the normalizeUrl
    /// FFI leg — layer 4 supplies the real parser; tests supply a
    /// mirror).
    #[must_use]
    pub fn convert_with(
        &self,
        root_id: &str,
        parse_url: &dyn Fn(&str) -> Option<(String, String)>,
    ) -> Vec<ConvertEntry> {
        let children = |id: &str| self.children_of(id);
        convert(root_id, 0, &children, parse_url)
    }
}
