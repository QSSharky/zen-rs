// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! Adapter family 3 — SPACES seams (the ZenGradientGenerator family;
//! the layer-1 catalog closure classes, INTEGRATION.md §2).
//!
//! FACT-RESOLVER PATTERN: the layer-4 harness records the oracle's
//! platform facts (the InspectorUtils.colorToRGBA answers per colour
//! string, the matchMedia answers per query, the workspace table, the
//! action sequence); these adapters SERVE those facts as the closures
//! the ports take as seams. An adapter NEVER guesses: an unknown fact
//! yields None/false (RECORDED simplification — a miss is a trace gap
//! the layer-4 oracle comparison catches).
//!
//! Adapters:
//! A. `ColorFacts` — the `color_to_rgba` seam (FOUR call sites:
//!    accent_color.rs:35/:92, theme_structure.rs:258,
//!    gradient_pipeline.rs:114) + the `to_rgb` wiring (the
//!    theme_structure.rs:251 documented pattern: DONE `color_to_rgb`
//!    Q2462 + the FFI facts);
//! B. `NativeAccent` — the `native_accent` resolver (TWO call sites:
//!    theme_structure.rs:178, gradient_generator.rs:1260):
//!    DIRECT-CALL `get_native_accent_color` (DONE B097 — the cache +
//!    pref + dark legs) + `picker_actions::invalidate` (DONE Q2497);
//! C. `MediaFacts` — the `match_media` seam (media_queries.rs:56/:76);
//! D. `WorkspaceFacts` — the gZenWorkspaces ambient seams
//!    (picker_actions.rs:132/:184-185);
//! E. `ActionRecorder` — the DOM-action seams (the recorded sequence
//!    IS the observable the layer-4 equivalence report compares);
//! F. `PanelTimer` — the `set_timeout` seam (picker_actions.rs:80 —
//!    the port does NOT model the async clock, "the firing is the
//!    caller's seam" :76).

use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::zen::spaces::accent_color::get_native_accent_color;
use crate::zen::spaces::media_queries::MediaQueryList;
use crate::zen::spaces::picker_actions::invalidate;
use crate::zen::spaces::theme_structure::{color_to_rgb, GradientColor};
use crate::zen::spaces::Workspace;

// --- A. COLOR FACTS ---------------------------------------------------

/// The recorded `InspectorUtils.colorToRGBA` answers (the FFI seam
/// domain): each colour string -> the resolved RGB triple or the
/// recorded falsy (None ≡ the JS null/undefined — the `!rgba` /
/// `rgba ?` checks live AT the seam boundary, the B093 convention).
#[derive(Debug, Clone, Default)]
pub struct ColorFacts {
    resolved: BTreeMap<String, Option<[f64; 3]>>,
}

impl ColorFacts {
    /// An empty fact table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record the oracle answer for one colour string (the trace
    /// fact; a re-record REPLACES — the oracle answer per input is
    /// unique).
    pub fn record_rgba(&mut self, color: &str, rgba: Option<[f64; 3]>) {
        self.resolved.insert(color.to_string(), rgba);
    }

    /// The `color_to_rgba` seam closure. An UNKNOWN string yields
    /// None — the same observable as a recorded falsy (the port
    /// fallbacks fire); RECORDED simplification: the JS FFI would
    /// resolve an unrecorded string — the trace defines the domain,
    /// a miss is a trace gap (layer-4 oracle comparison).
    #[must_use = "the seam closure"]
    pub fn color_to_rgba_seam(&self) -> impl Fn(&str) -> Option<[f64; 3]> + '_ {
        |s| self.resolved.get(s).copied().flatten()
    }

    /// The `to_rgb` seam wiring (theme_structure.rs:192-197/:251 —
    /// the caller wires `&|color| color_to_rgb(color, &ffi_seam)`
    /// into `get_single_rgbcolor`): the DONE `color_to_rgb` (Q2462)
    /// over THESE facts — the Rgb-triple passthrough never consults
    /// the seam (probe C1).
    #[must_use = "the seam closure"]
    pub fn to_rgb_seam(&self) -> impl Fn(&GradientColor) -> [f64; 3] + '_ {
        |color| color_to_rgb(color, &self.color_to_rgba_seam())
    }
}

// --- B. NATIVE ACCENT -------------------------------------------------

/// The `native_accent` resolver wiring: the DONE `get_native_accent_color`
/// (B097) over the caller's recorded facts, with the
/// `#nativeAccentColorCache` field OWNED by the adapter (the B415
/// clock-handle pattern: RefCell reflects the JS single-threaded field
/// mutation — `resolve` never re-enters the adapter, so no borrow
/// panic path; the RefCell keeps the seam closure `Fn`, the seam type).
#[derive(Debug)]
pub struct NativeAccent {
    cache: RefCell<Option<[f64; 3]>>,
    accent_color_pref: String,
    is_dark_mode: bool,
    allow_transparency_on_sidebar: bool,
    color_facts: ColorFacts,
}

impl NativeAccent {
    /// A fresh wiring (the cache starts `None` — the `null` field
    /// :194, the B089 invalidate convention).
    #[must_use]
    pub fn new(
        accent_color_pref: &str,
        is_dark_mode: bool,
        allow_transparency_on_sidebar: bool,
        color_facts: ColorFacts,
    ) -> Self {
        Self {
            cache: RefCell::new(None),
            accent_color_pref: accent_color_pref.to_string(),
            is_dark_mode,
            allow_transparency_on_sidebar,
            color_facts,
        }
    }

    /// The resolver body: DIRECT-CALL `get_native_accent_color`
    /// (DONE B097 — the E1-E5/W1/N1 pins: the cache hit skips ALL
    /// computation, the AccentColor sentinel blends with the base-raw
    /// slice at p=80/50, the hex branch `hex_to_rgb`, the dark path
    /// blends p=40).
    #[must_use]
    pub fn resolve(&self) -> [f64; 3] {
        get_native_accent_color(
            &mut self.cache.borrow_mut(),
            self.is_dark_mode,
            self.allow_transparency_on_sidebar,
            &self.accent_color_pref,
            &self.color_facts.color_to_rgba_seam(),
        )
    }

    /// The `native_accent` resolver seam (Fn — captures &self; the
    /// call sites take `&dyn Fn() -> [f64; 3]`).
    #[must_use = "the seam closure"]
    pub fn native_accent_seam(&self) -> impl Fn() -> [f64; 3] + '_ {
        || self.resolve()
    }

    /// The invalidate leg: DIRECT-CALL `picker_actions::invalidate`
    /// (DONE Q2497 — the cache to null, idempotent; the observer
    /// registrations stay caller-side, :2316-2318).
    pub fn invalidate(&self) {
        invalidate(&mut self.cache.borrow_mut());
    }
}

// --- C. MEDIA FACTS ---------------------------------------------------

/// The recorded `window.matchMedia` answers: each query string -> the
/// platform `matches` (the MINIMAL seam struct domain — consumers read
/// only `.matches`, media_queries.rs:16-19).
#[derive(Debug, Clone, Default)]
pub struct MediaFacts {
    matches: BTreeMap<String, bool>,
}

impl MediaFacts {
    /// An empty fact table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record the oracle answer for one query (VERBATIM query string
    /// — the `K_MICA_QUERY` domain, "(-moz-windows-mica)").
    pub fn record_matches(&mut self, query: &str, matches: bool) {
        self.matches.insert(query.to_string(), matches);
    }

    /// The `match_media` seam closure. An UNKNOWN query yields
    /// `matches: false` — RECORDED simplification: the JS platform
    /// would evaluate; the trace defines the domain, a miss is a trace
    /// gap (layer-4 oracle comparison).
    #[must_use = "the seam closure"]
    pub fn match_media_seam(&self) -> impl Fn(&str) -> MediaQueryList + '_ {
        |q| MediaQueryList {
            matches: self.matches.get(q).copied().unwrap_or(false),
        }
    }
}

// --- D. WORKSPACE FACTS -----------------------------------------------

/// The recorded gZenWorkspaces ambient table: the uuid-indexed
/// workspaces + the active one (the `Workspace` value — uuid +
/// container_tab_id, spaces/mod.rs:198 — passes through as an OWNED
/// clone, the B089 owned-value convention).
#[derive(Debug, Clone, Default)]
pub struct WorkspaceFacts {
    by_id: BTreeMap<String, Workspace>,
    active: Option<Workspace>,
}

impl WorkspaceFacts {
    /// An empty fact table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record one workspace (the uuid keys the lookup).
    pub fn record_workspace(&mut self, workspace: Workspace) {
        self.by_id.insert(workspace.uuid.clone(), workspace);
    }

    /// Record the active workspace.
    pub fn set_active(&mut self, workspace: Workspace) {
        self.active = Some(workspace);
    }

    /// The `get_workspace_from_id` seam (picker_actions.rs:184): the
    /// RAW id (null ≡ None); a miss yields None (the ambient unknown-id
    /// semantics — the `??` chain falls through to the active).
    #[must_use = "the seam closure"]
    pub fn from_id_seam(&self) -> impl Fn(Option<&str>) -> Option<Workspace> + '_ {
        |id| id.and_then(|i| self.by_id.get(i).cloned())
    }

    /// The `get_active_workspace` seam — the Option shape
    /// (picker_actions.rs:185, workspaceBeingEdited).
    #[must_use = "the seam closure"]
    pub fn active_seam(&self) -> impl Fn() -> Option<Workspace> + '_ {
        || self.active.clone()
    }

    /// The `get_active_workspace` seam — the DIRECT shape
    /// (picker_actions.rs:132, handle_panel_close). The AMBIENT
    /// CONTRACT: the active workspace EXISTS at panel-close (a null
    /// pass would TypeError at onWorkspaceChange :2000 — the
    /// B094 P8 ambient-pattern precedent, picker_actions.rs:119-122).
    /// A missing fact panics via `expect` — the JS TypeError domain
    /// mirrored (the harness records the failure; the lib discipline:
    /// expect WITH msg, never bare unwrap).
    #[must_use = "the seam closure"]
    pub fn active_direct_seam(&self) -> impl Fn() -> Workspace + '_ {
        || {
            self.active.clone().expect(
            "ambient contract: the active workspace exists at panel-close (JS TypeError domain)",
        )
        }
    }
}

// --- E. ACTION RECORDER ------------------------------------------------

/// One recorded DOM action (the touch sequence IS the observable —
/// the layer-4 equivalence report compares the recorded sequence
/// against the oracle trace: the action ORDER + the VERBATIM args).
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// `createDot` (picker_actions.rs:61 — the colour + the
    /// from_workspace arg, VERBATIM `true` from recalculateDots).
    CreateDot {
        color: GradientColor,
        from_workspace: bool,
    },
    /// `initThemePicker` (the synchronous leg of handle_panel_open).
    InitThemePicker,
    /// `uninitThemePicker` (the unconditional leg of
    /// handle_panel_close, :2493).
    UninitThemePicker,
    /// `updateCurrentWorkspace` — the Fn() OPEN-path shape
    /// (:2505; the `skipSave = true` default of :2432 lives
    /// caller-side — this variant IS the caller side).
    UpdateCurrentWorkspaceOpen,
    /// `updateCurrentWorkspace` — the Fn(bool) CLOSE-path shape
    /// (:2490 — the close path passes `false` VERBATIM).
    UpdateCurrentWorkspace { skip_save: bool },
    /// `panel.setAttribute` (the name/value literals VERBATIM —
    /// "hidepopovertail"/"true", :2496).
    PanelSetAttribute { name: String, value: String },
    /// `panel.removeAttribute` (the name literal VERBATIM, :2425).
    PanelRemoveAttribute { name: String },
    /// `PanelMultiView.openPopup` (the position literal VERBATIM —
    /// "bottomleft topleft", :2427).
    OpenPopup { position: String },
    /// `onWorkspaceChange` (the workspace passthrough, :2000+).
    WorkspaceChanged { workspace: Workspace },
    /// `onGradientCacheChanged` (the uuid arg, :2547).
    GradientCacheChanged { uuid: String },
}

/// The DOM-action seam recorder: every picker-family closure seam
/// pushes its action (with the VERBATIM args) into the ordered log.
/// RefCell interior mutability — every seam closure stays `Fn` (the
/// seam types) while recording (the B415 clock-handle pattern).
#[derive(Debug, Default)]
pub struct ActionRecorder {
    actions: RefCell<Vec<Action>>,
}

impl ActionRecorder {
    /// An empty recorder.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The recorded sequence (a snapshot clone).
    #[must_use]
    pub fn actions(&self) -> Vec<Action> {
        self.actions.borrow().clone()
    }

    /// Clear the log (the next run starts empty).
    pub fn clear(&self) {
        self.actions.borrow_mut().clear();
    }

    fn push(&self, action: Action) {
        self.actions.borrow_mut().push(action);
    }

    /// The `create_dot` seam (recalculate_dots, Q2503).
    #[must_use = "the seam closure"]
    pub fn create_dot_seam(&self) -> impl Fn(&GradientColor, bool) + '_ {
        |color, from_workspace| {
            self.push(Action::CreateDot {
                color: color.clone(),
                from_workspace,
            })
        }
    }

    /// The `init_theme_picker` seam (handle_panel_open, :645).
    #[must_use = "the seam closure"]
    pub fn init_theme_picker_seam(&self) -> impl Fn() + '_ {
        || self.push(Action::InitThemePicker)
    }

    /// The `uninit_theme_picker` seam (handle_panel_close, :657).
    #[must_use = "the seam closure"]
    pub fn uninit_theme_picker_seam(&self) -> impl Fn() + '_ {
        || self.push(Action::UninitThemePicker)
    }

    /// The `update_current_workspace` seam — the Fn() OPEN-path
    /// shape (handle_panel_open, :2505).
    #[must_use = "the seam closure"]
    pub fn update_open_seam(&self) -> impl Fn() + '_ {
        || self.push(Action::UpdateCurrentWorkspaceOpen)
    }

    /// The `update_current_workspace` seam — the Fn(bool) CLOSE-path
    /// shape (handle_panel_close, :2490).
    #[must_use = "the seam closure"]
    pub fn update_bool_seam(&self) -> impl Fn(bool) + '_ {
        |skip_save| self.push(Action::UpdateCurrentWorkspace { skip_save })
    }

    /// The `panel_set_attribute` seam (:2496).
    #[must_use = "the seam closure"]
    pub fn panel_set_attribute_seam(&self) -> impl Fn(&str, &str) + '_ {
        |name, value| {
            self.push(Action::PanelSetAttribute {
                name: name.to_string(),
                value: value.to_string(),
            })
        }
    }

    /// The `panel_remove_attribute` seam (:2425).
    #[must_use = "the seam closure"]
    pub fn panel_remove_attribute_seam(&self) -> impl Fn(&str) + '_ {
        |name| {
            self.push(Action::PanelRemoveAttribute {
                name: name.to_string(),
            })
        }
    }

    /// The `open_popup` seam (:2427).
    #[must_use = "the seam closure"]
    pub fn open_popup_seam(&self) -> impl Fn(&str) + '_ {
        |position| {
            self.push(Action::OpenPopup {
                position: position.to_string(),
            })
        }
    }

    /// The `on_workspace_change` seam (Q2492 — :2000+).
    #[must_use = "the seam closure"]
    pub fn on_workspace_change_seam(&self) -> impl Fn(&Workspace) + '_ {
        |workspace| {
            self.push(Action::WorkspaceChanged {
                workspace: workspace.clone(),
            })
        }
    }

    /// The `on_gradient_cache_changed` seam (Q2513 — :2547).
    #[must_use = "the seam closure"]
    pub fn on_gradient_cache_changed_seam(&self) -> impl Fn(&str) + '_ {
        |uuid| {
            self.push(Action::GradientCacheChanged {
                uuid: uuid.to_string(),
            })
        }
    }
}

// --- F. PANEL TIMER ----------------------------------------------------

/// The `set_timeout` seam recorder (picker_actions.rs:80). The port
/// does NOT model the async clock — "the firing is the caller's seam"
/// (:76). The adapter RECORDS the scheduled delays (the VERBATIM arg
/// passes through — K_PANEL_OPEN_DELAY_MS = 200); the deferred
/// callback itself is fired by the caller from the ActionRecorder
/// seam (the harness scope owns the borrowed `&dyn Fn()` lifetimes —
/// a storing collector cannot outlive the higher-ranked call; the
/// existing port tests pin the same fake-timer pattern). Time-ordered
/// scenarios compose with VirtualClock (family 1); single-shot panel
/// flows use this recorder + the manual fire.
///
/// RECORDED simplification: the f64 delay truncates to u64 (the trace
/// delays are integers — 200.0 is exact; JS setTimeout rounds the
/// f64 — the divergence domain is recorded, NOT fixed).
#[derive(Debug, Default)]
pub struct PanelTimer {
    scheduled: RefCell<Vec<u64>>,
}

impl PanelTimer {
    /// An empty recorder.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The seam closure: records the delay (u64 truncation — the
    /// callback arg is consumed, the caller fires via the recorder).
    #[must_use = "the seam closure"]
    pub fn set_timeout_seam(&self) -> impl Fn(f64, &dyn Fn()) + '_ {
        |delay: f64, _callback: &dyn Fn()| {
            self.scheduled.borrow_mut().push(delay as u64);
        }
    }

    /// The recorded delays (in schedule order).
    #[must_use]
    pub fn scheduled(&self) -> Vec<u64> {
        self.scheduled.borrow().clone()
    }
}
