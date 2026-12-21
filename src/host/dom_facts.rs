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
//! DOM GROUP 2 (INTEGRATION-11 — the same ElementLog, the write
//! styles): `set_style_display: impl FnMut(u64, String)`
//! (welcome_ops.rs:102, boosts/editor_ops.rs:1788/:1837/:1995 —
//! the OWNED value), `toggle_attribute: impl Fn(u64, &str, bool)`
//! (media/lib.rs:93, library/sections/spaces.rs:690),
//! `class_list_add: impl Fn(u64, &str)` (tabs/essentials_promo.rs:
//! 57, folders/zen_folder.rs:1032), `set_text_content: impl
//! Fn(u64, String)` (media/lib.rs:197, space_element.rs:1661) +
//! the BORROWED shape `impl Fn(u64, &str)` (boosts/share_dialog.rs:
//! 1150 — the same logged action, two argument domains) and
//! `set_property: impl Fn(u64, &str, String)`
//! (library/sections/spaces.rs:1216, space_element.rs:1026/
//! :1139). The ROOT-domain variants (zen_library.rs:294
//! `toggle_attribute: impl FnOnce(&str, bool)` — NO handle;
//! space_element.rs:701 `set_property: impl FnMut(&str, &str)`)
//! are the SEPARATE key domains — RECORDED, not served here.
//!
//! DOM GROUP 3 (INTEGRATION-12 — the EVENT legs):
//! `add_event_listener: impl Fn(u64, &str, u64)` — the target,
//! the event name and the LISTENER handle (folders/zen_folder.rs:
//! 842/:845 — the JS `window.addEventListener("TabGrouped",
//! this)` domain) AND the TWO-arg shape `impl Fn(u64, &str)` —
//! the listener is the HOST-WIRED lambda (glance/
//! manager_lifecycle.rs:1203/:1458 — the B224 close-detached
//! delegation; the logged listener rides None);
//! `dispatch_event: impl Fn(u64, &str, bool)` — the handle, the
//! event type and the bubbles flag (manager_lifecycle.rs:1511/
//! :1540 — `dispatch_event(current_tab, "GlanceOpen", true)`);
//! the no-handle `impl FnOnce(&str)` shape (mods/marketplace.rs:
//! 71/:329) is the SEPARATE domain — RECORDED, not served. The
//! typed-event `prevent_default` shapes (about/update_ops.rs:76/
//! :198 — `Fn(&mut E)`; library/sections/spaces.rs:904,
//! gradient_generator.rs:549 — `FnOnce()`) are the layer-3-core
//! event-object domain — RECORDED for a later group.
//! The set_attribute BOOL form (manager_lifecycle.rs:136/:204/
//! :930/:1507/:1561 — the JS `setAttribute("has-finished-
//! animation", true)` VERBATIM bool) rides
//! `set_attribute_flag_seam` -> the SAME SetAttribute action with
//! the JS DOM String() coercion ("true"/"false" — the DOM
//! semantics mirrored, NOT a quirk fixed).
//!
//! DOM GROUP 7 (INTEGRATION-16 — the QUERY legs, the read-domain
//! extension): `query_selector` / `query_selector_all` ride the
//! ports as `impl Fn` seams; the QUERY table ((scope, selector) ->
//! matched-handles IN DOM ORDER — the querySelectorAll semantics;
//! scope None = the document ROOT, Some(handle) = the SCOPED
//! element) serves the SEVEN shapes VERIFIED at the DONE-port call
//! sites: the SCOPED + OPTION `impl Fn(u64, &str) -> Option<u64>`
//! (sessionstore/zen_window_sync.rs:347 sync_tab_subtitle — Q2115
//! DONE, share/style_ops.rs:171 set_host_tab_subtitle — Q2321
//! DONE — the JS `el.querySelector(sel)` first-match-or-null, the
//! VERBATIM selector «.zen-tab-sublabel» rides the PORT); the
//! SCOPED null-handle `impl Fn(u64, &str) -> u64`; the ROOT
//! OPTION/null-handle `impl Fn(&str) -> Option<u64>` / `-> u64`;
//! the `query_selector_all` SCOPED/ROOT `-> Vec<u64>`; the COUNT
//! `impl Fn(u64, &str) -> usize`. The MISS domains CONVERGE — the
//! unrecorded pair reads the same as the recorded-empty one (the
//! Option leg None, the null-handle leg 0, the all leg the EMPTY
//! vec, the count leg 0; a miss is a trace gap). The TYPED
//! `impl Fn(&FolderElement, &str) -> Option<FolderIcon>` and the
//! GENERIC `impl Fn(&B, &str) -> B` shapes (folders/icon_ops.rs,
//! marketplace.rs) are the TYPED domains (the same class as the
//! generic-error shapes) — RECORDED, not served.
//!
//! DOM GROUP 8 (INTEGRATION-17 — the REMOVE/event long-tail legs):
//! the classList.remove / Node.remove / style.removeProperty /
//! removeEventListener legs MERGE by the JS method (the console
//! and timer precedents — the port names may differ, the SAME JS
//! method logs the SAME action): `class_list_remove` AND
//! `class_remove` (glance/manager_lifecycle.rs:514/:569/:1094 —
//! Q1270 configureGlanceElements DONE; split_view/mod.rs:467 —
//! Q2872 DONE; boosts/share_dialog.rs:886 — Q0439 DONE) are BOTH
//! the `el.classList.remove(name)` leg -> the ONE ClassListRemove
//! action (the ClassListAdd sibling); `element_remove` AND
//! `gradient_remove` (spaces/add_swipe.rs:357 destroy_element —
//! Q2583 DONE — `this.#element.remove()` /
//! `this.#backgroundGradient.remove()`) are BOTH the Node.remove()
//! leg -> the ONE ElementRemove action; `remove_style_property`
//! is the `el.style.removeProperty(name)` leg (the SetProperty
//! sibling — the «overflow» / «--zen-folder-indent» literals ride
//! the PORT VERBATIM); `remove_event_listener` (folders/
//! folders_ops.rs — `folder.removeEventListener
//! ("TabGroupAnimationComplete", listener)`, Q1138 DONE — the
//! AddEventListener sibling; the logged fields are target + name,
//! the listener is host-side). The boosts `add_listener(u64,
//! &str, u64)` (editor_ops.rs/selector_ops.rs —
//! `el.addEventListener(name, listener)`) is the SAME JS method
//! as the group-3 `add_event_listener` -> the SAME
//! AddEventListener action + the SAME seam (the `impl Fn`
//! closure satisfies the port-side `impl FnMut` bound). The
//! port-side `+ 'static` constraint on remove_event_listener =
//! the host-wiring territory (the Rc-collector precedent); the
//! adapter serves the BORROWED seam. RECORDED, not served (the
//! typed/app domains): the TYPED listeners (ScrollToTabListener /
//! PasteAndSearchListener / `Box<dyn FnMut()>` on `&B` targets;
//! the `remove_event_listener(&str, bool)` typed shape), the
//! dispatch PAYLOADS (CloseGlancePayload / Vec<String> / the ()
//! dispatch legs) and the app domains (remove_highlight — the
//! Q0479 DONE-port host-wire; mark_removed — the
//! #pickerObserverAdded flag write; close_detached_glance — the
//! B224; detach_shader — the WebGL Shader typed; remove_partial —
//! the download data domain; manager_remove_route — the app
//! manager; remove_picker_observer — the Q0479 host-wire;
//! remove_event_listeners_dispatch — the app dispatch).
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
/// (the `document.createElement` domain), the attribute table
/// (the (handle, name) -> value pairs — the key EXISTS = the
/// attribute is PRESENT; the value "" is the empty-value attribute,
/// the JS distinction from the ABSENT key) and the QUERY table
/// (the GROUP 7 domain — the (scope, selector) -> matched-handles
/// pairs; scope None = the document root, Some(handle) = the
/// scoped element; the value = the matches IN DOM ORDER — the
/// querySelectorAll semantics; the single-selector legs read the
/// FIRST match).
#[derive(Debug, Clone, Default)]
pub struct ElementFacts {
    by_id: BTreeMap<String, u64>,
    created: BTreeMap<String, u64>,
    attributes: BTreeMap<(u64, String), String>,
    queries: BTreeMap<(Option<u64>, String), Vec<u64>>,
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

    /// Record the oracle `querySelector`/`querySelectorAll` answer
    /// for one (scope, selector) pair (the GROUP 7 domain): the
    /// scope `None` = the document ROOT, `Some(handle)` = the
    /// SCOPED element; the matches ride IN DOM ORDER (the
    /// querySelectorAll semantics — the single-selector legs read
    /// the FIRST). The selector rides VERBATIM (the literals —
    /// «.zen-tab-sublabel» — are PORT-OWNED domains); the re-
    /// record REPLACES. An EMPTY matches list = the JS no-match
    /// leg (the miss domains CONVERGE — the unrecorded pair reads
    /// the same as the recorded-empty one).
    pub fn record_query(&mut self, scope: Option<u64>, selector: &str, matches: Vec<u64>) {
        self.queries.insert((scope, selector.to_string()), matches);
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

    /// The `query_selector` seam — the SCOPED + OPTION shape
    /// (`impl FnOnce(u64, &str) -> Option<u64>` — the dominant
    /// shape; sessionstore/zen_window_sync.rs:347 sync_tab_subtitle,
    /// share/style_ops.rs:171 set_host_tab_subtitle — the JS
    /// `el.querySelector(sel)` first-match-or-null). An UNMATCHED
    /// selector yields None — the JS null (the TRUTHINESS guard
    /// leg; a miss is a trace gap).
    #[must_use = "the seam closure"]
    pub fn query_selector_option_seam(&self) -> impl Fn(u64, &str) -> Option<u64> + '_ {
        |scope, selector| {
            self.queries
                .get(&(Some(scope), selector.to_string()))
                .and_then(|m| m.first().copied())
        }
    }

    /// The `query_selector` seam — the SCOPED + null-handle shape
    /// (`impl Fn(u64, &str) -> u64`). An UNMATCHED selector yields
    /// 0 — the null-handle convention (the same leg as
    /// get_element_by_id).
    #[must_use = "the seam closure"]
    pub fn query_selector_seam(&self) -> impl Fn(u64, &str) -> u64 + '_ {
        |scope, selector| {
            self.queries
                .get(&(Some(scope), selector.to_string()))
                .and_then(|m| m.first().copied())
                .unwrap_or(0)
        }
    }

    /// The `query_selector` seam — the ROOT + OPTION shape
    /// (`impl Fn(&str) -> Option<u64>` — the JS
    /// `document.querySelector(sel)`). An UNMATCHED selector
    /// yields None — RECORDED.
    #[must_use = "the seam closure"]
    pub fn query_selector_root_option_seam(&self) -> impl Fn(&str) -> Option<u64> + '_ {
        |selector| {
            self.queries
                .get(&(None, selector.to_string()))
                .and_then(|m| m.first().copied())
        }
    }

    /// The `query_selector` seam — the ROOT + null-handle shape
    /// (`impl Fn(&str) -> u64`). An UNMATCHED selector yields 0 —
    /// RECORDED.
    #[must_use = "the seam closure"]
    pub fn query_selector_root_seam(&self) -> impl Fn(&str) -> u64 + '_ {
        |selector| {
            self.queries
                .get(&(None, selector.to_string()))
                .and_then(|m| m.first().copied())
                .unwrap_or(0)
        }
    }

    /// The `query_selector_all` seam — the SCOPED shape
    /// (`impl Fn(u64, &str) -> Vec<u64>` — the JS
    /// `el.querySelectorAll(sel)`; the matches ride IN DOM
    /// ORDER). An UNMATCHED selector yields the EMPTY vec —
    /// RECORDED.
    #[must_use = "the seam closure"]
    pub fn query_selector_all_seam(&self) -> impl Fn(u64, &str) -> Vec<u64> + '_ {
        |scope, selector| {
            self.queries
                .get(&(Some(scope), selector.to_string()))
                .cloned()
                .unwrap_or_default()
        }
    }

    /// The `query_selector_all` seam — the ROOT shape
    /// (`impl Fn(&str) -> Vec<u64>`). An UNMATCHED selector yields
    /// the EMPTY vec — RECORDED.
    #[must_use = "the seam closure"]
    pub fn query_selector_all_root_seam(&self) -> impl Fn(&str) -> Vec<u64> + '_ {
        |selector| {
            self.queries
                .get(&(None, selector.to_string()))
                .cloned()
                .unwrap_or_default()
        }
    }

    /// The `query_selector` COUNT shape (`impl Fn(u64, &str) ->
    /// usize` — the match COUNT leg). An UNMATCHED selector yields
    /// 0 — RECORDED.
    #[must_use = "the seam closure"]
    pub fn query_selector_count_seam(&self) -> impl Fn(u64, &str) -> usize + '_ {
        |scope, selector| {
            self.queries
                .get(&(Some(scope), selector.to_string()))
                .map_or(0, Vec::len)
        }
    }

    /// Reset the fact table (the next run starts empty). The
    /// domain-prefixed name: the per-file fn-uniqueness dup canon
    /// (the INTEGRATION-6/7 precedents — `clear` collides with the
    /// ElementLog::clear in THIS file).
    pub fn facts_clear(&mut self) {
        self.by_id.clear();
        self.created.clear();
        self.attributes.clear();
        self.queries.clear();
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
    /// The `element.style.display = value` leg (the OWNED value —
    /// the "none" literal rides the PORT VERBATIM).
    SetStyleDisplay { handle: u64, value: String },
    /// The `element.toggleAttribute(name, on)` leg (the bool
    /// rides).
    ToggleAttribute { handle: u64, name: String, on: bool },
    /// The `element.classList.add(className)` leg.
    ClassListAdd { handle: u64, class: String },
    /// The `element.classList.remove(className)` leg (the GROUP 8
    /// domain — the ClassListAdd sibling; the `class_list_remove`
    /// AND the `class_remove` port names MERGE by the JS method —
    /// the SAME action).
    ClassListRemove { handle: u64, class: String },
    /// The `element.textContent = text` leg (BOTH argument shapes
    /// log the SAME action — the owned and the borrowed domains).
    SetTextContent { handle: u64, text: String },
    /// The `element.setProperty(name, value)` leg.
    SetProperty {
        handle: u64,
        name: String,
        value: String,
    },
    /// The `element.style.removeProperty(name)` leg (the GROUP 8
    /// domain — the SetProperty sibling; the «overflow» /
    /// «--zen-folder-indent» literals ride the PORT VERBATIM).
    RemoveStyleProperty { handle: u64, name: String },
    /// The `target.addEventListener(name, listener)` leg (the
    /// GROUP 3 domain — the listener handle rides; `None` = the
    /// B224 host-wired lambda shape, the TWO-arg port domain).
    AddEventListener {
        target: u64,
        name: String,
        listener: Option<u64>,
    },
    /// The `target.removeEventListener(name, listener)` leg (the
    /// GROUP 8 domain — the AddEventListener sibling; the
    /// listener is host-side, the logged fields are target +
    /// name).
    RemoveEventListener { target: u64, name: String },
    /// The `element.dispatchEvent(new CustomEvent(type,
    /// {bubbles}))` leg (the bubbles flag rides).
    DispatchEvent {
        handle: u64,
        event_type: String,
        bubbles: bool,
    },
    /// The `element.remove()` Node.remove() leg (the GROUP 8
    /// domain — the `element_remove` AND the `gradient_remove`
    /// port names MERGE by the JS method — one handle each, the
    /// SAME action).
    ElementRemove { handle: u64 },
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

    /// The `set_style_display` seam (the `impl FnMut(u64, String)`
    /// shape — the OWNED value; welcome_ops.rs:102).
    #[must_use = "the seam closure"]
    pub fn set_style_display_seam(&self) -> impl Fn(u64, String) + '_ {
        |handle, value| self.push_action(ElementAction::SetStyleDisplay { handle, value })
    }

    /// The `toggle_attribute` seam (the `impl Fn(u64, &str, bool)`
    /// shape — the handle domain; the ROOT variant is the separate
    /// domain, RECORDED in the module doc).
    #[must_use = "the seam closure"]
    pub fn toggle_attribute_seam(&self) -> impl Fn(u64, &str, bool) + '_ {
        |handle, name, on| {
            self.push_action(ElementAction::ToggleAttribute {
                handle,
                name: name.to_string(),
                on,
            })
        }
    }

    /// The `class_list_add` seam (the `impl Fn(u64, &str)` shape —
    /// the handle + the class name VERBATIM).
    #[must_use = "the seam closure"]
    pub fn class_list_add_seam(&self) -> impl Fn(u64, &str) + '_ {
        |handle, class| {
            self.push_action(ElementAction::ClassListAdd {
                handle,
                class: class.to_string(),
            })
        }
    }

    /// The `class_list_remove` seam (the `impl Fn(u64, &str)`
    /// shape — glance/manager_lifecycle.rs:514/:569/:1094,
    /// split_view/mod.rs:467 — the `el.classList.remove(name)`
    /// leg; the class name rides VERBATIM).
    #[must_use = "the seam closure"]
    pub fn class_list_remove_seam(&self) -> impl Fn(u64, &str) + '_ {
        |handle, class| {
            self.push_action(ElementAction::ClassListRemove {
                handle,
                class: class.to_string(),
            })
        }
    }

    /// The `class_remove` seam — the SAME `classList.remove(name)`
    /// JS method under the OTHER port name (glance/
    /// manager_lifecycle.rs:514 — the parent container losing the
    /// «zen-glance-overlay» class; the MERGE by JS method: the
    /// SAME ClassListRemove action — the console precedent).
    #[must_use = "the seam closure"]
    pub fn class_remove_seam(&self) -> impl Fn(u64, &str) + '_ {
        |handle, class| {
            self.push_action(ElementAction::ClassListRemove {
                handle,
                class: class.to_string(),
            })
        }
    }

    /// The `set_text_content` seam — the OWNED shape
    /// (`impl FnOnce(u64, String)`; media/lib.rs:197,
    /// space_element.rs:1661).
    #[must_use = "the seam closure"]
    pub fn set_text_content_seam(&self) -> impl Fn(u64, String) + '_ {
        |handle, text| self.push_action(ElementAction::SetTextContent { handle, text })
    }

    /// The `set_text_content` seam — the BORROWED shape
    /// (`impl FnMut(u64, &str)`; boosts/share_dialog.rs:1150 —
    /// the SAME logged action, the borrowed argument domain).
    #[must_use = "the seam closure"]
    pub fn set_text_content_ref_seam(&self) -> impl Fn(u64, &str) + '_ {
        |handle, text| {
            self.push_action(ElementAction::SetTextContent {
                handle,
                text: text.to_string(),
            })
        }
    }

    /// The `set_property` seam (the `impl Fn(u64, &str, String)`
    /// shape — the handle domain; the two-string ROOT variant is
    /// the separate domain, RECORDED in the module doc).
    #[must_use = "the seam closure"]
    pub fn set_property_seam(&self) -> impl Fn(u64, &str, String) + '_ {
        |handle, name, value| {
            self.push_action(ElementAction::SetProperty {
                handle,
                name: name.to_string(),
                value,
            })
        }
    }

    /// The `remove_style_property` seam (the `impl Fn(u64, &str)`
    /// shape — the `el.style.removeProperty(name)` leg; the
    /// «overflow» / «--zen-folder-indent» literals ride the PORT
    /// VERBATIM; the SetProperty sibling).
    #[must_use = "the seam closure"]
    pub fn remove_style_property_seam(&self) -> impl Fn(u64, &str) + '_ {
        |handle, name| {
            self.push_action(ElementAction::RemoveStyleProperty {
                handle,
                name: name.to_string(),
            })
        }
    }

    /// The `add_event_listener` seam — the THREE-arg shape
    /// (`impl Fn(u64, &str, u64)`; folders/zen_folder.rs:842/
    /// :845 — the target, the event name and the LISTENER handle;
    /// the JS `addEventListener(name, this)` domain).
    #[must_use = "the seam closure"]
    pub fn add_event_listener_seam(&self) -> impl Fn(u64, &str, u64) + '_ {
        |target, name, listener| {
            self.push_action(ElementAction::AddEventListener {
                target,
                name: name.to_string(),
                listener: Some(listener),
            })
        }
    }

    /// The `add_event_listener` seam — the TWO-arg shape
    /// (`impl Fn(u64, &str)`; glance/manager_lifecycle.rs:1203/
    /// :1458 — the listener is the HOST-WIRED lambda, the B224
    /// close-detached delegation; the logged listener rides
    /// None).
    #[must_use = "the seam closure"]
    pub fn add_event_listener_bare_seam(&self) -> impl Fn(u64, &str) + '_ {
        |target, name| {
            self.push_action(ElementAction::AddEventListener {
                target,
                name: name.to_string(),
                listener: None,
            })
        }
    }

    /// The `remove_event_listener` seam (the `impl Fn(u64, &str)`
    /// shape — folders/folders_ops.rs: the folder losing the
    /// «TabGroupAnimationComplete» listener, Q1138 DONE; the
    /// listener is host-side, the logged fields are target +
    /// name — the AddEventListener sibling). The port-side
    /// `+ 'static` constraint = the host-wiring territory (the
    /// Rc-collector precedent); this serves the BORROWED seam.
    #[must_use = "the seam closure"]
    pub fn remove_event_listener_seam(&self) -> impl Fn(u64, &str) + '_ {
        |target, name| {
            self.push_action(ElementAction::RemoveEventListener {
                target,
                name: name.to_string(),
            })
        }
    }

    /// The `dispatch_event` seam (the `impl Fn(u64, &str, bool)`
    /// shape — the handle, the event type and the bubbles flag;
    /// manager_lifecycle.rs:1511/:1540).
    #[must_use = "the seam closure"]
    pub fn dispatch_event_seam(&self) -> impl Fn(u64, &str, bool) + '_ {
        |handle, event_type, bubbles| {
            self.push_action(ElementAction::DispatchEvent {
                handle,
                event_type: event_type.to_string(),
                bubbles,
            })
        }
    }

    /// The `element_remove` seam (the `impl FnOnce(u64)` shape —
    /// spaces/add_swipe.rs:357 destroy_element, Q2583 DONE — the
    /// `this.#element.remove()` leg; the `impl Fn` closure
    /// satisfies the port-side `FnOnce` bound).
    #[must_use = "the seam closure"]
    pub fn element_remove_seam(&self) -> impl Fn(u64) + '_ {
        |handle| self.push_action(ElementAction::ElementRemove { handle })
    }

    /// The `gradient_remove` seam — the SAME Node.remove() JS
    /// method under the OTHER port name (destroy_element — the
    /// background gradient element leaving the DOM; the MERGE by
    /// JS method: the SAME ElementRemove action).
    #[must_use = "the seam closure"]
    pub fn gradient_remove_seam(&self) -> impl Fn(u64) + '_ {
        |handle| self.push_action(ElementAction::ElementRemove { handle })
    }

    /// The `set_attribute` seam — the BOOL form
    /// (`impl Fn(u64, &str, bool)`; glance/manager_lifecycle.rs:
    /// 136/:204/:930/:1507/:1561 — the JS `setAttribute(name,
    /// true)` VERBATIM bool). The logged value rides the JS DOM
    /// String() coercion ("true"/"false") — the DOM semantics
    /// mirrored, NOT a quirk fixed; the SAME SetAttribute action
    /// as the Option-value shape.
    #[must_use = "the seam closure"]
    pub fn set_attribute_flag_seam(&self) -> impl Fn(u64, &str, bool) + '_ {
        |handle, name, on| {
            let coerced = if on { "true" } else { "false" };
            self.push_action(ElementAction::SetAttribute {
                handle,
                name: name.to_string(),
                value: Some(coerced.to_owned()),
            })
        }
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
