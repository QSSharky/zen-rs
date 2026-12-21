// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! Adapter family 7 — CATALOG TAIL seams (the layer-1 catalog
//! closure classes, INTEGRATION.md §2: the five remaining files —
//! welcome_ops.rs (1 site), migration/utils.rs (2 sites — the
//! children_of leg RIDES family 2, the B6 decision),
//! little_window/chrome.rs (1 site), common/emoji_ops.rs (2
//! sites — the EmojiCallback alias), about/update_ops.rs (2
//! sites)).
//!
//! Same FACT-RESOLVER pattern as families 3-6: the adapters SERVE
//! recorded oracle facts (and the ambient-mutable observables) as
//! the closures the ports take as seams; an unknown fact yields
//! the RECORDED default (None / a no-action leg) — a miss is a
//! trace gap the layer-4 oracle comparison catches. The adapters
//! NEVER guess.
//!
//! Seam classes:
//! A. `DispatchLog` — the tail dispatch log: the welcome commit
//!    (the `currentPage?.commit?.(content)` DOUBLE optional chain —
//!    a None commit leg is a NO-OP, the show leg fires REGARDLESS),
//!    the about updater legs (the `#updater?.check()` / `?.allow()`
//!    null gates), the emoji-picker callbacks (the `#onSelect?.(emoji)`
//!    / `#currentPromiseResolve?.(emoji)` ?.-legs — the RESOLVED
//!    post-conversion value rides; the close_on_select early return
//!    skips the resolve leg) and the XULStore setValue hop (the
//!    width-then-height loop order IS the observable; the rounded
//!    strings ride the PORT — the R2 Math.round asymmetry pin).
//! B. `UrlFacts` — the migration parse_url resolver (the
//!    normalizeUrl FFI leg — the Q1959 DONE port consumes it via
//!    the convert/b397 tree walkers): the recorded (protocol, href)
//!    pairs; an unknown URL yields None — the normalize_url `?`
//!    skip leg (the recorded-null and the miss are the SAME
//!    downstream behavior). The scheme importability gate rides
//!    the PORT (the VERBATIM IMPORTABLE_SCHEMES domain — with the
//!    colon suffixes), NOT the adapter.

use std::cell::RefCell;
use std::collections::BTreeMap;

// --- A. DISPATCH LOG --------------------------------------------------------

/// One recorded tail dispatch action (the sequence IS the
/// observable — the layer-4 equivalence report compares it against
/// the oracle trace: the welcome commit, the about updater legs,
/// the emoji-picker callbacks and the XULStore setValue hop, with
/// the VERBATIM args).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TailAction {
    /// The welcome `next` commit leg (`currentPage?.commit?.(this
    /// .content)` — the page handle + the content field).
    Commit { page: u64, content: u64 },
    /// The about `checkForUpdates` leg (`this.#updater?.check()`).
    Check,
    /// The about `startDownload` leg (`this.#updater?.allow()`).
    StartDownload,
    /// The emoji-picker `#onSelect?.(emoji)` leg (the RESOLVED
    /// value — post-SVG-conversion; `None` = the JS null/undefined
    /// emoji leg).
    EmojiSelect { emoji: Option<String> },
    /// The emoji-picker `#currentPromiseResolve?.(emoji)` leg (the
    /// SAME resolved value — the close_on_select early return
    /// skips this leg entirely).
    EmojiResolve { emoji: Option<String> },
    /// The little-window XULStore `setValue` hop (the port-owned
    /// URL + store literals — the single source with the reader
    /// side; the name/value pair carries the ROUNDED string — the
    /// rounding is the PORT's, the log witnesses it).
    SetValue {
        url: String,
        store: String,
        name: String,
        value: String,
    },
}

/// The tail dispatch log (one RefCell — every seam closure stays
/// `Fn` (the seam types) while recording; the B415 clock-handle
/// pattern).
#[derive(Debug, Default)]
pub struct DispatchLog {
    actions: RefCell<Vec<TailAction>>,
}

impl DispatchLog {
    /// A fresh log (empty — the JS fresh-instance state).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The welcome `next` commit seam (the `Option<&dyn Fn(u64,
    /// u64)>` shape — the None gate rides the PORT; the recorded
    /// call IS the observable).
    #[must_use = "the seam closure"]
    pub fn commit_seam(&self) -> impl Fn(u64, u64) + '_ {
        |page, content| self.push(TailAction::Commit { page, content })
    }

    /// The about `checkForUpdates` updater seam (the
    /// `Option<&dyn Fn()>` null-gate shape — the S-precedent: the
    /// None leg is a NO-OP at the PORT).
    #[must_use = "the seam closure"]
    pub fn check_seam(&self) -> impl Fn() + '_ {
        || self.push(TailAction::Check)
    }

    /// The about `startDownload` updater seam (the SAME null-gate
    /// shape).
    #[must_use = "the seam closure"]
    pub fn download_seam(&self) -> impl Fn() + '_ {
        || self.push(TailAction::StartDownload)
    }

    /// The emoji-picker `#onSelect` seam (the EmojiCallback shape —
    /// `Fn(Option<&str>)`; the RESOLVED emoji rides as the argument
    /// — the port passes `resolved.as_deref()`).
    #[must_use = "the seam closure"]
    pub fn emoji_select_seam(&self) -> impl Fn(Option<&str>) + '_ {
        |emoji| {
            self.push(TailAction::EmojiSelect {
                emoji: emoji.map(str::to_owned),
            })
        }
    }

    /// The emoji-picker `#currentPromiseResolve` seam (the SAME
    /// EmojiCallback shape — the close_on_select gate rides the
    /// PORT).
    #[must_use = "the seam closure"]
    pub fn promise_resolve_seam(&self) -> impl Fn(Option<&str>) + '_ {
        |emoji| {
            self.push(TailAction::EmojiResolve {
                emoji: emoji.map(str::to_owned),
            })
        }
    }

    /// The little-window XULStore `setValue` seam (the four-string
    /// shape — url, store, name, value; the port loops width
    /// THEN height — the log order IS the pin).
    #[must_use = "the seam closure"]
    pub fn set_value_seam(&self) -> impl Fn(&str, &str, &str, &str) + '_ {
        |url, store, name, value| {
            self.push(TailAction::SetValue {
                url: url.to_owned(),
                store: store.to_owned(),
                name: name.to_owned(),
                value: value.to_owned(),
            })
        }
    }

    /// The recorded action sequence (a snapshot clone — the ORDER
    /// is the observable).
    #[must_use]
    pub fn actions(&self) -> Vec<TailAction> {
        self.actions.borrow().clone()
    }

    /// Reset the log to a fresh state (the next run starts empty).
    pub fn clear(&self) {
        self.actions.borrow_mut().clear();
    }

    fn push(&self, action: TailAction) {
        self.actions.borrow_mut().push(action);
    }
}

// --- B. URL FACTS -----------------------------------------------------------

/// The recorded migration URL facts (the normalizeUrl parse seam —
/// the Q1959 consumer legs: the convert Q1972 + the
/// bookmark_children_to_items Q1979 tree walkers; the recorded
/// (protocol, href) pair domain — the scheme importability gate
/// rides the PORT, the adapter serves the PAIR).
#[derive(Debug, Clone, Default)]
pub struct UrlFacts {
    parse_url: BTreeMap<String, Option<(String, String)>>,
}

impl UrlFacts {
    /// An empty fact table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record the oracle `new URL(url.trim())` answer (the
    /// (protocol, href) pair — the protocol rides the VERBATIM
    /// colon-suffix domain the port's IMPORTABLE_SCHEMES checks;
    /// `None` mirrors the JS parse THROW -> the catch -> null leg).
    pub fn record_parse_url(&mut self, url: &str, pair: Option<(&str, &str)>) {
        self.parse_url.insert(
            url.to_string(),
            pair.map(|(protocol, href)| (protocol.to_string(), href.to_string())),
        );
    }

    /// The parse_url seam closure (the `&dyn Fn(&str) ->
    /// Option<(String, String)>` shape — the TRIM + the falsy +
    /// the scheme gates ride the PORT). A RECORDED null AND a miss
    /// both serve None — observationally identical legs (the JS
    /// parse-throw and the trace gap are the SAME downstream
    /// behavior: the normalize_url `?` skip).
    #[must_use = "the seam closure"]
    pub fn parse_url_seam(&self) -> impl Fn(&str) -> Option<(String, String)> + '_ {
        |url| self.parse_url.get(url).cloned().flatten()
    }

    /// Reset the fact table (the next run starts empty). The
    /// domain-prefixed name: the per-file fn-uniqueness dup canon
    /// (the INTEGRATION-6 precedent — `clear` collides with the
    /// DispatchLog::clear in THIS file).
    pub fn facts_clear(&mut self) {
        self.parse_url.clear();
    }
}
