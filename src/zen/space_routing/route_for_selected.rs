// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room port of `addRouteForSelected` (queue Q2381,
//! original `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:801-825`,
//! size 25). That DONE row's Rust host is a partial mock with
//! underscore parameters — `src/zen/space_routing/lib.rs:62` — that
//! also skips the `saveRoutes()`/`openSpaceRoutingSettings(...)`
//! calls; the mock is LEFT UNTOUCHED (P4 space-routing decision
//! 2026-12-16, drag-and-drop/Q1086 precedent: the port lives in the
//! function's OWN module, `zen/space_routing/`).
//!
//! Pure data in/out. Seam inventory: the per-tab
//! `selectedTabs[i].linkedBrowser.currentURI.host` extraction
//! becomes the `selected_hosts` input list; `this.createNewRoute()`
//! / `updateRoute` / `saveRoutes` are DONE rows with their own
//! ports — this port models only the data THIS function builds plus
//! the recorded calls; `openSpaceRoutingSettings(parentWindow)`
//! (ported in B342 — routing_ops.rs) becomes a recorded call with
//! the parent-window passthrough.
//!
//! PINNED QUIRK (byte-verified, 2026-12-16): the JS multi-tab arm
//! does `domain.replaceAll(".", "\.")` — but the replacement literal
//! `"\."` EVALUATES TO `"."` in JavaScript (a backslash before a
//! non-escape character is dropped), so the replaceAll is a NO-OP:
//! dots pass through UNESCAPED (the original author presumably
//! meant `"\\."`). The port models the no-op as the identity and
//! keeps the JS loop structure (the `i != length - 1` separator
//! test) verbatim. Consequence pinned by tests: regex
//! metacharacters in hosts also pass through raw. The empty
//! selection converges with the old mock: `length == 1` is false →
//! the regex arm with zero iterations → the reference `"()"`.

/// Modeled inputs of one `addRouteForSelected(selectedTabs, parentWindow)` call.
#[derive(Clone, Debug, PartialEq)]
pub struct AddRouteForSelectedInput {
    /// the per-tab `linkedBrowser.currentURI.host` values (the
    /// extraction is a caller seam — order preserved)
    pub selected_hosts: Vec<String>,
    /// the `openSpaceRoutingSettings(parentWindow)` passthrough
    /// (Q2372 — B342-ported; here recorded, not interpreted)
    pub parent_window: String,
}

/// Modeled outcome of one `addRouteForSelected` call.
#[derive(Clone, Debug, PartialEq)]
pub struct AddRouteForSelectedUpdate {
    /// `newRoute.matchType`: `"contains"` (exactly one tab) or
    /// `"regex"` (zero or two-plus tabs)
    pub match_type: String,
    /// `newRoute.reference`: the single host verbatim (the single
    /// arm NEVER escapes), or `"(" + hosts-joined-by-"|" + ")"` with
    /// the pinned no-op escaping (dots raw — see module docs)
    pub reference: String,
    /// `this.updateRoute(newRoute)` ran
    pub update_route_called: bool,
    /// `this.saveRoutes()` ran (the mock host SKIPPED it)
    pub save_routes_called: bool,
    /// `this.openSpaceRoutingSettings(parentWindow)` ran
    pub open_settings_called: bool,
    /// the parent-window passthrough (empty when… never — the call
    /// is unconditional; the field mirrors the input)
    pub open_settings_parent_window: String,
}

/// Clean-room `addRouteForSelected(selectedTabs, parentWindow)`.
/// Original `ZenSpaceRoutingManager.sys.mjs:801-825`: the single-tab
/// arm (`"contains"`, the host verbatim) versus the regex arm
/// (`"(" + domains joined with "|" + ")"`, the `replaceAll(".",
/// "\.")` NO-OP quirk pinned above); then the three calls (update,
/// save, open-settings-with-passthrough) — all unconditional (the
/// function has no guard). details: FUNCTIONS.md
/// (add_route_for_selected).
#[must_use]
pub fn add_route_for_selected(input: &AddRouteForSelectedInput) -> AddRouteForSelectedUpdate {
    // const newRoute = this.createNewRoute();   (DONE-row seam — the
    // port models only the data this function builds.)
    // if (selectedTabs.length == 1) { ... } else { ... }
    let match_type;
    let mut reference = String::new();
    if input.selected_hosts.len() == 1 {
        // newRoute.matchType = "contains";
        // routeReference = selectedTabs[0].linkedBrowser.currentURI.host;
        // (the single arm NEVER escapes — even if the multi arm's
        // escaping were live, this path skips it)
        match_type = "contains";
        reference = input.selected_hosts[0].clone();
    } else {
        // newRoute.matchType = "regex";
        // routeReference = "(";
        match_type = "regex";
        reference.push('(');
        // for (let i = 0; i < selectedTabs.length; i++) { ... }
        for (i, domain) in input.selected_hosts.iter().enumerate() {
            // routeReference += domain.replaceAll(".", "\.");
            // QUIRK (pinned): "\." evaluates to "." in JS — the
            // replaceAll is a NO-OP; dots pass through unescaped.
            reference.push_str(domain);
            // if (i != selectedTabs.length - 1) { routeReference += "|"; }
            if i != input.selected_hosts.len() - 1 {
                reference.push('|');
            }
        }
        // routeReference += ")";   (empty selection: the loop never
        // runs — the reference is exactly "()", same as the old mock)
        reference.push(')');
    }

    // newRoute.reference = routeReference;
    // this.updateRoute(newRoute);
    // this.saveRoutes();
    // this.openSpaceRoutingSettings(parentWindow);
    // (all three calls unconditional — the function has no guard)
    AddRouteForSelectedUpdate {
        match_type: match_type.to_string(),
        reference,
        update_route_called: true,
        save_routes_called: true,
        open_settings_called: true,
        open_settings_parent_window: input.parent_window.clone(),
    }
}
