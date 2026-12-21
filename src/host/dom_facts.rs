// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! Integration phase LAYER 3, DOM GROUP 1 — the element/attribute
//! fact adapters (INTEGRATION-10). The layer-1 catalog correction
//! (INTEGRATION.md §4 census): the full closure-parameter class is
//! `impl Fn`/`impl FnOnce` — 2757 parameters in 104 files — and the
//! plan wires them as DOMAIN groups (the inline-callback class
//! receives the host context), NOT per file. This first group covers
//! the top DOM domains with the shapes VERIFIED at the port call
//! sites (the INTEGRATION-6 lesson — the seam shape rides the PORT):
//!
//! Seam shapes (VERIFIED at the port call sites):
//!
//! `get_element_by_id: impl FnOnce(&str) -> u64` — the id -> the
//! OPAQUE element handle (welcome_ops.rs:45/:56/:66/:77 — the
//! VERBATIM ids ride the PORT); an UNKNOWN id yields 0 (the
//! RECORDED default — the null-handle convention of the opaque
//! u64 domain; a miss is a trace gap the layer-4 oracle
//! comparison catches).
//!
//! `create_element: impl FnOnce(&str) -> u64` — the tag -> the
//! handle (glance/manager_lifecycle.rs:619); same miss leg.
//!
//! `has_attribute: impl Fn(u64, &str) -> bool` — the PRESENCE
//! read (zen_window_sync.rs:463/:654, manager_getters.rs:53 —
//! the handle is the tab/browser element the port holds); an
//! UNRECORDED pair yields false (RECORDED).
//!
//! `get_attribute: impl Fn(u64, &str) -> Option<String>` — the
//! value read (zen_window_sync.rs:346/:655,
//! library/sections/spaces.rs:191); an UNRECORDED pair yields
//! None — the SS7 null-survives precedent (the JS getAttribute
//! null; NEVER "").
//!
//! The WRITE observables (the recorded sequence IS the observable
//! the layer-4 report compares): `set_attribute: impl Fn(u64,
//! &str, Option<&str>)` (zen_window_sync.rs:656 — the Option
//! value rides; None = the JS null/absent leg),
//! `remove_attribute: impl Fn(u64, &str)` (zen_window_sync.rs:657,
//! library/sections/spaces.rs:70, space_element.rs:423) and
//! `append_child: impl Fn(u64, u64)` (manager_getters.rs:583,
//! glance/manager_lifecycle.rs:475 — the parent/child handles).
//!
//! The STYLE SPLIT follows the family canon (the E0599 lesson —
//! never mix the two styles within one type): `ElementFacts` =
//! plain BTreeMap tables + `&mut self` recorders (the facts are
//! SEALED after recording — the families 4/5/7 precedent);
//! `ElementLog` = the RefCell ambient (the write legs mutate it
//! DURING the run — the families 3/6 precedent). The empty-value
//! attribute: the JS distinguishes present-with-"" from absent —
//! the table keeps the distinction (the key EXISTS with "").

use std::cell::RefCell;
use std::collections::BTreeMap;

// --- A. ELEMENT FACTS (the read tables) ------------------------------------

/// The recorded element/attribute facts: the id -> handle table (the
/// `document.getElementById` domain), the created-tag -> handle table
/// (the `document.createElement` domain) and the attribute table
/// (the (handle, name) -> value pairs — the key EXISTS = the
/// attribute is PRESENT; the value "" is the empty-value attribute,
/// the JS distinction from the ABSENT key).
#[derive(Debug, Clone, Default)]
pub struct ElementFacts {
    by_id: BTreeMap<String, u64>,
    created: BTreeMap<String, u64>,
    attributes: BTreeMap<(u64, String), String>,
}

impl ElementFacts {
    /// An empty fact table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record the oracle `getElementById(id)` answer (the id + the
    /// opaque element handle; the re-record REPLACES).
    pub fn record_element_id(&mut self, id: &str, handle: u64) {
        self.by_id.insert(id.to_string(), handle);
    }

    /// Record the oracle `createElement(tag)` answer (the tag + the
    /// opaque handle).
    pub fn record_created_element(&mut self, tag: &str, handle: u64) {
        self.created.insert(tag.to_string(), handle);
    }

    /// Record the oracle `getAttribute` answer for one (handle,
    /// name) pair: `Some(value)` makes the attribute PRESENT (the
    /// value rides VERBATIM — "" is the empty-value attribute);
    /// `None` mirrors the JS null — the ABSENCE (the key is
    /// REMOVED; the re-record-null leg).
    pub fn record_attribute(&mut self, handle: u64, name: &str, value: Option<&str>) {
        match value {
            Some(v) => {
                self.attributes
                    .insert((handle, name.to_string()), v.to_string());
            }
            None => {
                self.attributes.remove(&(handle, name.to_string()));
            }
        }
    }

    /// The `get_element_by_id` seam (the `impl FnOnce(&str) -> u64`
    /// shape — the VERBATIM ids ride the PORT). An UNKNOWN id yields
    /// 0 — the RECORDED default (the null-handle convention of the
    /// opaque u64 domain; a miss is a trace gap).
    #[must_use = "the seam closure"]
    pub fn get_element_by_id_seam(&self) -> impl Fn(&str) -> u64 + '_ {
        |id| self.by_id.get(id).copied().unwrap_or(0)
    }

    /// The `create_element` seam (the `impl FnOnce(&str) -> u64`
    /// shape). An UNKNOWN tag yields 0 — RECORDED (same leg).
    #[must_use = "the seam closure"]
    pub fn create_element_seam(&self) -> impl Fn(&str) -> u64 + '_ {
        |tag| self.created.get(tag).copied().unwrap_or(0)
    }

    /// The `has_attribute` seam (the `impl Fn(u64, &str) -> bool`
    /// shape — the PRESENCE read; the empty-value attribute is
    /// PRESENT — the JS distinction). An UNRECORDED pair yields
    /// false — RECORDED (a miss is a trace gap).
    #[must_use = "the seam closure"]
    pub fn has_attribute_seam(&self) -> impl Fn(u64, &str) -> bool + '_ {
        |handle, name| self.attributes.contains_key(&(handle, name.to_string()))
    }

    /// The `get_attribute` seam (the `impl Fn(u64, &str) ->
    /// Option<String>` shape). An UNRECORDED pair yields None — the
    /// SS7 null-survives precedent (the JS getAttribute null;
    /// NEVER "").
    #[must_use = "the seam closure"]
    pub fn get_attribute_seam(&self) -> impl Fn(u64, &str) -> Option<String> + '_ {
        |handle, name| self.attributes.get(&(handle, name.to_string())).cloned()
    }

    /// Reset the fact table (the next run starts empty). The
    /// domain-prefixed name: the per-file fn-uniqueness dup canon
    /// (the INTEGRATION-6/7 precedents — `clear` collides with the
    /// ElementLog::clear in THIS file).
    pub fn facts_clear(&mut self) {
        self.by_id.clear();
        self.created.clear();
        self.attributes.clear();
    }
}

// --- B. ELEMENT LOG (the write observables) ---------------------------------

/// One recorded element WRITE action (the sequence IS the
/// observable — the layer-4 equivalence report compares it against
/// the oracle trace: the set/remove attribute + the append_child,
/// with the VERBATIM args — the Option value rides; None = the JS
/// null/absent leg, the SS7 precedent).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ElementAction {
    /// The `element.setAttribute(name, value)` leg (the value rides
    /// as the Option — None mirrors the JS null).
    SetAttribute {
        handle: u64,
        name: String,
        value: Option<String>,
    },
    /// The `element.removeAttribute(name)` leg.
    RemoveAttribute { handle: u64, name: String },
    /// The `parent.appendChild(child)` leg (the handles ride).
    AppendChild { parent: u64, child: u64 },
}

/// The element-write ambient log (the RefCell — every seam closure
/// stays `Fn` (the seam types) while recording; the B415
/// clock-handle pattern; the families 3/6 precedent).
#[derive(Debug, Default)]
pub struct ElementLog {
    actions: RefCell<Vec<ElementAction>>,
}

impl ElementLog {
    /// An empty log.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The `set_attribute` seam (the `impl Fn(u64, &str,
    /// Option<&str>)` shape — zen_window_sync.rs:656).
    #[must_use = "the seam closure"]
    pub fn set_attribute_seam(&self) -> impl Fn(u64, &str, Option<&str>) + '_ {
        |handle, name, value| {
            self.push_action(ElementAction::SetAttribute {
                handle,
                name: name.to_string(),
                value: value.map(str::to_owned),
            })
        }
    }

    /// The `remove_attribute` seam (the `impl Fn(u64, &str)`
    /// shape — the dominant variant).
    #[must_use = "the seam closure"]
    pub fn remove_attribute_seam(&self) -> impl Fn(u64, &str) + '_ {
        |handle, name| {
            self.push_action(ElementAction::RemoveAttribute {
                handle,
                name: name.to_string(),
            })
        }
    }

    /// The `append_child` seam (the `impl Fn(u64, u64)` shape —
    /// the parent/child handles).
    #[must_use = "the seam closure"]
    pub fn append_child_seam(&self) -> impl Fn(u64, u64) + '_ {
        |parent, child| self.push_action(ElementAction::AppendChild { parent, child })
    }

    /// The recorded action sequence (a snapshot clone — the ORDER
    /// is the observable).
    #[must_use]
    pub fn actions(&self) -> Vec<ElementAction> {
        self.actions.borrow().clone()
    }

    /// Reset the log (the next run starts empty).
    pub fn clear(&self) {
        self.actions.borrow_mut().clear();
    }

    fn push_action(&self, action: ElementAction) {
        self.actions.borrow_mut().push(action);
    }
}
