// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! Adapter family 5 — LIBRARY seams (the layer-1 catalog closure
//! classes, INTEGRATION.md §2: the three top-level library files —
//! widget.rs, zen_library_utils.rs, media_preview.rs — the 13
//! `&dyn Fn` sites).
//!
//! Same FACT-RESOLVER pattern as families 3-4: the adapters SERVE
//! recorded oracle facts (and the ambient-mutable observables) as
//! the closures the ports take as seams; an unknown fact yields the
//! RECORDED default ("" / None) — a miss is a trace gap the layer-4
//! oracle comparison catches. The adapters NEVER guess.
//!
//! Seam classes:
//! A. `WidgetAmbient` — the widget's HOST ambient (widget.rs): the
//!    `stacks` registry Map (the `set` Q1128 on_created registration
//!    and the `get` Q1130/Q1131 attach/detach lookups) + the `#update`
//!    member dispatch counter (the FOUR update seams: Q1490
//!    on_download_changed :83, Q1491 on_download_removed :441, the
//!    batch-ended handler :664, on_download_added :717) + the
//!    attach/detach dispatch action log. The set leg WRITES the
//!    table (the JS Map is live — a later get HITS, the registry
//!    fidelity) AND records the action; the get miss yields None —
//!    the `?.` OPTIONAL-CHAIN semantics (`stacks.get(x)?.method()`
//!    is a NO-OP on a missing key — the TRUE ambient behavior, not
//!    a simplification; an unrecorded key is still a trace gap).
//! B. `FormatFacts` — the l10n resolvers (zen_library_utils.rs):
//!    the Q1104 download_string `format_value_sync` (the opaque
//!    DownloadStringArgs(u64) handle key), the Q1451
//!    join_download_status DEDICATED separator seam (the id + the
//!    start/end STRINGS key — the "downloads-status-separator"
//!    domain rides the port VERBATIM), and the Q1458 speed_text
//!    `format_value_sync` (the SpeedTextArgs pair key — the
//!    "library-downloads-speed" domain). Unknown inputs -> ""
//!    (RECORDED — the l10n miss is a trace gap).
//! C. media_preview.rs `relative_date` (:188) — the SAME seam shape
//!    as the family-4 DateFacts `relative_day_format` (the (f64,
//!    unit) -> String pairs — the "day"/"week" inline-unit domain,
//!    b379 R-pins): the family-4 `DateFacts` is REUSED (the
//!    cross-family import within the host layer — the fact domain
//!    is identical, the traces differ).

use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::zen::library::widget::{DownloadStack, LibraryElement};
use crate::zen::library::zen_library_utils::{DownloadStringArgs, SpeedTextArgs};

// --- A. WIDGET AMBIENT ---------------------------------------------------

/// One recorded stacks-registry action (the sequence IS the
/// observable — the layer-4 equivalence report compares it against
/// the oracle trace: the set registration + the attach/detach
/// dispatch, with the VERBATIM args).
#[derive(Debug, Clone, PartialEq)]
pub enum StackAction {
    /// The `stacks.set(ownerDocument, stack)` registration (the
    /// Q1128 on_created leg).
    Set { key: u64, stack: DownloadStack },
    /// The `stack.attachLibrary` / `stack.detachLibrary` dispatch
    /// (the Q1130/Q1131 leg — the action itself does NOT
    /// distinguish attach from detach: the PORT decides, the
    /// recorder logs the call; the ORDER is the observable).
    Dispatch {
        stack: DownloadStack,
        library: LibraryElement,
    },
}

/// The widget's host ambient: the live `stacks` registry Map + the
/// `#update` member dispatch counter + the dispatch action log
/// (one RefCell triple — every seam closure stays `Fn` (the seam
/// types) while recording; the B415 clock-handle pattern).
#[derive(Debug, Default)]
pub struct WidgetAmbient {
    table: RefCell<BTreeMap<u64, DownloadStack>>,
    dispatches: RefCell<usize>,
    actions: RefCell<Vec<StackAction>>,
}

impl WidgetAmbient {
    /// A fresh ambient (the Map empty, the counter zero, the log
    /// empty — the JS fresh-widget state).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Pre-record a stacks-registry fact (the trace table: a key
    /// the oracle HAD at run start; the re-record REPLACES).
    pub fn record_stack(&self, key: u64, stack: DownloadStack) {
        self.table.borrow_mut().insert(key, stack);
    }

    /// The `update` seam closure (the `#update` member — the FOUR
    /// update-seam call sites take `&dyn Fn()`): the dispatch
    /// COUNTER is the observable (the update legs carry no args —
    /// the B177 D2 count-is-the-sequence precedent).
    #[must_use = "the seam closure"]
    pub fn update_seam(&self) -> impl Fn() + '_ {
        || *self.dispatches.borrow_mut() += 1
    }

    /// The `set` seam closure (Q1128 on_created): WRITES the table
    /// (the JS Map is live — a later `get` HITS) AND records the
    /// Set action.
    #[must_use = "the seam closure"]
    pub fn set_seam(&self) -> impl Fn(u64, DownloadStack) + '_ {
        |key, stack| {
            self.table.borrow_mut().insert(key, stack);
            self.push_action(StackAction::Set { key, stack });
        }
    }

    /// The `get` seam closure (Q1130/Q1131 attach/detach): the
    /// table lookup; a MISS yields None — the `?.` OPTIONAL-CHAIN
    /// semantics (the attach/detach on a missing key is a NO-OP in
    /// the JS — the TRUE ambient behavior; an unrecorded key is
    /// still a trace gap, RECORDED).
    #[must_use = "the seam closure"]
    pub fn get_seam(&self) -> impl Fn(u64) -> Option<DownloadStack> + '_ {
        |key| self.table.borrow().get(&key).copied()
    }

    /// The `dispatch` seam closure (Q1130/Q1131): records the
    /// Dispatch action (the JS member call itself —
    /// `stack.attachLibrary(library)` — is host-side beyond this
    /// layer; the recorded call IS the observable).
    #[must_use = "the seam closure"]
    pub fn dispatch_seam(&self) -> impl Fn(DownloadStack, LibraryElement) + '_ {
        |stack, library| {
            self.push_action(StackAction::Dispatch { stack, library });
        }
    }

    /// The `#update` dispatch count (a snapshot).
    #[must_use]
    pub fn dispatches(&self) -> usize {
        *self.dispatches.borrow()
    }

    /// The recorded action sequence (a snapshot clone).
    #[must_use]
    pub fn actions(&self) -> Vec<StackAction> {
        self.actions.borrow().clone()
    }

    /// Reset the ambient to a fresh state (the table, the counter
    /// AND the log — the next run starts empty).
    pub fn clear(&self) {
        self.table.borrow_mut().clear();
        *self.dispatches.borrow_mut() = 0;
        self.actions.borrow_mut().clear();
    }

    fn push_action(&self, action: StackAction) {
        self.actions.borrow_mut().push(action);
    }
}

// --- B. FORMAT FACTS -----------------------------------------------------

/// The recorded l10n fact tables (the three format-seam domains):
/// the Q1104 download_string (the opaque handle key), the Q1451
/// separator (the id + start/end strings key) and the Q1458 speed
/// (the id + rate/unit pair key).
#[derive(Debug, Clone, Default)]
pub struct FormatFacts {
    format_value: BTreeMap<(String, Option<u64>), String>,
    separator: BTreeMap<(String, String, String), String>,
    speed: BTreeMap<(String, Option<(u64, u64)>), String>,
}

impl FormatFacts {
    /// An empty fact table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record the oracle `formatValueSync(id, args)` answer for the
    /// download_string domain (the opaque handle rides as its u64 —
    /// the port reads NO members, the B350 opaque-handle precedent).
    pub fn record_format_value(&mut self, id: &str, handle: Option<u64>, formatted: &str) {
        self.format_value
            .insert((id.to_string(), handle), formatted.to_string());
    }

    /// Record the oracle separator answer (the Q1451 DEDICATED
    /// seam — the id + the start/end STRINGS; the key domain rides
    /// the port VERBATIM: "downloads-status-separator").
    pub fn record_format_download_string(
        &mut self,
        id: &str,
        start: &str,
        end: &str,
        formatted: &str,
    ) {
        self.separator.insert(
            (id.to_string(), start.to_string(), end.to_string()),
            formatted.to_string(),
        );
    }

    /// Record the oracle speed-format answer (the id + the
    /// (rate, unit) pair — the "library-downloads-speed" domain).
    pub fn record_speed_format(&mut self, id: &str, args: Option<(u64, u64)>, formatted: &str) {
        self.speed
            .insert((id.to_string(), args), formatted.to_string());
    }

    /// The Q1104 download_string `format_value_sync` seam closure.
    /// An UNKNOWN (id, handle) pair yields "" — RECORDED simplification
    /// (the l10n would format; the trace defines the domain, a miss
    /// is a trace gap).
    #[must_use = "the seam closure"]
    pub fn format_value_sync_seam(
        &self,
    ) -> impl Fn(&str, Option<DownloadStringArgs>) -> String + '_ {
        |id, args| {
            self.format_value
                .get(&(id.to_string(), args.map(|a| a.0)))
                .cloned()
                .unwrap_or_default()
        }
    }

    /// The Q1451 join_download_status DEDICATED separator seam
    /// closure (the `&dyn Fn(&str, &str, &str)` shape — the id, the
    /// start and the end strings). An UNKNOWN triple yields "" —
    /// RECORDED (the fold would ride the empty leg; a miss is a
    /// trace gap).
    #[must_use = "the seam closure"]
    pub fn format_download_string_seam(&self) -> impl Fn(&str, &str, &str) -> String + '_ {
        |id, start, end| {
            self.separator
                .get(&(id.to_string(), start.to_string(), end.to_string()))
                .cloned()
                .unwrap_or_default()
        }
    }

    /// The Q1458 speed_text `format_value_sync` seam closure (the
    /// SpeedTextArgs pair variant). An UNKNOWN (id, pair) yields ""
    /// — RECORDED (same leg as above).
    #[must_use = "the seam closure"]
    pub fn speed_format_value_seam(&self) -> impl Fn(&str, Option<SpeedTextArgs>) -> String + '_ {
        |id, args| {
            self.speed
                .get(&(id.to_string(), args.map(|a| (a.rate, a.unit))))
                .cloned()
                .unwrap_or_default()
        }
    }
}
