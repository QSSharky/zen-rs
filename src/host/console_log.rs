// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! Integration phase LAYER 3, DOM GROUP 5 — the CONSOLE write log
//! adapter (INTEGRATION-14). The console legs ride the ports as
//! `impl Fn` seams (the census class — INTEGRATION.md §4); this
//! group serves the `console.error` / `console.warn` domains with
//! the shapes VERIFIED at the port call sites (the INTEGRATION-6
//! lesson — the seam shape rides the PORT) and the semantics read
//! from the JS mirrors.
//!
//! The JS `console.error` is VARIADIC — the port shapes fix the
//! arity at each call site, and the port NAMES differ
//! (`log_error` / `console_error`) while the JS method is the
//! SAME: the log MERGES them by arity (the layer-4 oracle trace
//! records `console.error(...)` calls — the observable is the
//! arg sequence, NOT the port-side name). The args ride VERBATIM
//! in call order (the literals — «WebGL is not supported.»,
//! «gZenWorkspaces: Error changing workspace» — are PORT-OWNED
//! domains and ride the PORT).
//!
//! The shapes (VERIFIED at the call sites):
//!
//! `log_error: impl Fn(String)` — the `console.error(e)` CATCH
//! leg (welcome/welcome_ops.rs:275 — the caught exception travels
//! AS DATA (P5c — never rethrown), the loop CONTINUES (P2b); the
//! same domain: sync/tracker_ops.rs, downloads/
//! download_animation.rs, library/sections/downloads_lifecycle.rs,
//! space_routing/routing_ops.rs x3, space_routing/
//! routing_callbacks.rs x2).
//!
//! `log_error: impl Fn(&str, String)` — the `console.error(
//! prefix, e)` leg (spaces/manager_getters.rs:2619 — «gZen
//! Workspaces: Error changing workspace»; boosts/share_dialog_
//! lifecycle.rs x2 — «ZenBoostShare: could not ...»).
//!
//! `log_error: impl Fn(&str, &str, String)` — the
//! `console.error(prefix, l10n_id, e)` leg (kbs/shortcuts.rs:560
//! default_binding_of — the L10N_ERROR_PREFIX + the l10n id +
//! the caught error).
//!
//! `console_error: impl Fn(&str)` — the `console.error(msg)`
//! leg (common/multi_window.rs — the thrown value; boosts/
//! manager_ops.rs x7 — the guard messages; boosts/zap_dissolve.rs
//! :947 — «WebGL is not supported.»).
//!
//! `console_error: impl Fn(&str, &str)` — the `console.error(
//! prefix, log)` leg (boosts/zap_dissolve.rs:347/:1143 — the
//! shader-compilation messages + the info log).
//!
//! `console_warn: impl Fn(&str)` — the `console.warn(msg)` leg —
//! the SEPARATE JS method (boosts/zap_dissolve.rs:1200, boosts/
//! zap_overlay_ops.rs:193).
//!
//! The generic-error shape `console_error: impl FnOnce(&str, &E)`
//! (share/share_ops.rs:149 — the typed error rides) is the
//! TYPED domain (the same class as the typed-event prevent_default
//! shapes) — RECORDED, not served here: the host wiring
//! stringifies the error before the seam.
//!
//! The STYLE: a plain RefCell log (the ElementLog precedent — ONE
//! field, no bundle needed; every seam closure stays `Fn` (the
//! seam types) while recording — the Fn closures satisfy the
//! FnMut/FnOnce port constraints).

use std::cell::RefCell;

/// One recorded console call (the sequence IS the observable —
/// the layer-4 equivalence report compares it against the oracle
/// trace: the METHOD (error/warn) + the args VERBATIM in call
/// order — the message literals ride the PORT).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConsoleAction {
    /// The `console.error(...)` leg — the args ride VERBATIM
    /// (the JS console.error is variadic; the port shapes fix the
    /// arity at each call site; the log_error / console_error port
    /// names MERGE — the SAME JS method).
    Error { args: Vec<String> },
    /// The `console.warn(...)` leg — the SEPARATE JS method (the
    /// two port sites are 1-arg).
    Warn { args: Vec<String> },
}

/// The console-write ambient log (the RefCell — every seam closure
/// stays `Fn` (the seam types) while recording; the ElementLog
/// precedent; ONE field — no bundle needed).
#[derive(Debug, Default)]
pub struct ConsoleLog {
    actions: RefCell<Vec<ConsoleAction>>,
}

impl ConsoleLog {
    /// An empty log.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The `log_error` seam — the ONE-arg `console.error(e)` CATCH
    /// leg (`impl Fn(String)`; welcome/welcome_ops.rs:275 — the
    /// caught exception travels AS DATA, P5c).
    #[must_use = "the seam closure"]
    pub fn log_error_seam(&self) -> impl Fn(String) + '_ {
        |message| {
            self.push_action(ConsoleAction::Error {
                args: vec![message],
            })
        }
    }

    /// The `log_error` seam — the TWO-arg `console.error(prefix,
    /// e)` leg (`impl Fn(&str, String)`; spaces/manager_getters.rs
    /// :2619, boosts/share_dialog_lifecycle.rs x2).
    #[must_use = "the seam closure"]
    pub fn log_error_pair_seam(&self) -> impl Fn(&str, String) + '_ {
        |prefix, error| {
            self.push_action(ConsoleAction::Error {
                args: vec![prefix.to_owned(), error],
            })
        }
    }

    /// The `log_error` seam — the THREE-arg `console.error(prefix,
    /// l10n_id, e)` leg (`impl Fn(&str, &str, String)`;
    /// kbs/shortcuts.rs:560 default_binding_of).
    #[must_use = "the seam closure"]
    pub fn log_error_triple_seam(&self) -> impl Fn(&str, &str, String) + '_ {
        |prefix, l10n_id, error| {
            self.push_action(ConsoleAction::Error {
                args: vec![prefix.to_owned(), l10n_id.to_owned(), error],
            })
        }
    }

    /// The `console_error` seam — the ONE-arg `console.error(msg)`
    /// leg (`impl Fn(&str)`; common/multi_window.rs, boosts/
    /// manager_ops.rs x7, boosts/zap_dissolve.rs:947). The SAME
    /// Error action as the log_error one-arg leg — the port NAME
    /// differs, the JS method is the SAME.
    #[must_use = "the seam closure"]
    pub fn console_error_seam(&self) -> impl Fn(&str) + '_ {
        |message| {
            self.push_action(ConsoleAction::Error {
                args: vec![message.to_owned()],
            })
        }
    }

    /// The `console_error` seam — the TWO-arg `console.error(
    /// prefix, log)` leg (`impl Fn(&str, &str)`; boosts/
    /// zap_dissolve.rs:347/:1143 — the shader-compilation
    /// messages).
    #[must_use = "the seam closure"]
    pub fn console_error_pair_seam(&self) -> impl Fn(&str, &str) + '_ {
        |prefix, log| {
            self.push_action(ConsoleAction::Error {
                args: vec![prefix.to_owned(), log.to_owned()],
            })
        }
    }

    /// The `console_warn` seam — the ONE-arg `console.warn(msg)`
    /// leg (`impl Fn(&str)`; boosts/zap_dissolve.rs:1200, boosts/
    /// zap_overlay_ops.rs:193) — the SEPARATE JS method (the Warn
    /// action).
    #[must_use = "the seam closure"]
    pub fn console_warn_seam(&self) -> impl Fn(&str) + '_ {
        |message| {
            self.push_action(ConsoleAction::Warn {
                args: vec![message.to_owned()],
            })
        }
    }

    /// The recorded action sequence (a snapshot clone — the ORDER
    /// is the observable).
    #[must_use]
    pub fn actions(&self) -> Vec<ConsoleAction> {
        self.actions.borrow().clone()
    }

    /// Reset the log (the next run starts empty).
    pub fn clear(&self) {
        self.actions.borrow_mut().clear();
    }

    fn push_action(&self, action: ConsoleAction) {
        self.actions.borrow_mut().push(action);
    }
}
