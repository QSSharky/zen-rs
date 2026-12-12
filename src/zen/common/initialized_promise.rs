// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room `promiseInitialized` getter units (B010).
//!
//! Observed hosts: `src/zen/common/modules/ZenSessionStore.mjs` and
//! `src/zen/common/modules/ZenStartup.mjs` — both classes hold
//! `#initialized = Promise.withResolvers();` (`ZenSessionStore.mjs:8`,
//! `ZenStartup.mjs:18`) and expose the same one-member getter
//! `get promiseInitialized() { return this.#initialized.promise; }`
//! (`ZenSessionStore.mjs:17-19`, `ZenStartup.mjs:26-28`). No JS runtime
//! semantics are fabricated: no `Promise.withResolvers` machinery, no
//! then/await, no event loop (`promise` unit in
//! `src/zen/mods/marketplace.rs:77-108` and `ToastShowPromise` B009
//! precedent — the handle is read verbatim). No DOM, no FFI, no panic.

/// Opaque carrier for the Promise handle returned by the
/// `promiseInitialized` getter.
///
/// Observation: the getter `return this.#initialized.promise;`
/// (`ZenSessionStore.mjs:18`, `ZenStartup.mjs:27`) returns the `.promise`
/// member of the `Promise.withResolvers()` result verbatim. No handle
/// internals are observed at this position and none are fabricated — an
/// opaque type marker only (same pattern as `ToastShowPromise` B009).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitializedPromise;

/// Opaque carrier for the observed `resolve` member of the resolvers object.
///
/// Observation: `resolve` is called at `ZenSessionStore.mjs:11`
/// (`SessionStore.promiseInitialized.then(() => this.#initialized.resolve());`)
/// and `ZenStartup.mjs:128` (`this.#initialized.resolve();`). It is a JS
/// function; its semantics are target-side and are not modeled here — an
/// opaque type marker only, kept so the carrier below reflects the full
/// observed member set of `#initialized`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitializedResolve;

/// Carrier for the observed `#initialized = Promise.withResolvers()` object.
///
/// Observed members: `promise` (returned by the `promiseInitialized` getter,
/// `ZenSessionStore.mjs:18` / `ZenStartup.mjs:27`) and `resolve` (called at
/// `ZenSessionStore.mjs:11` / `ZenStartup.mjs:128`). Unknown: `reject` — part
/// of the `Promise.withResolvers()` result per the host API, but never touched
/// in either file, so it is not observed at these positions and is not
/// fabricated (recorded, not dropped). No other members are fabricated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitializedResolvers {
    /// Observed member `promise` (the Promise handle).
    pub promise: InitializedPromise,
    /// Observed member `resolve` (the resolve function handle).
    pub resolve: InitializedResolve,
}

/// Clean-room `promiseInitialized` getter.
///
/// Originals (identical shape, two classes):
/// `src/zen/common/modules/ZenSessionStore.mjs:17-19` —
/// `get promiseInitialized() { return this.#initialized.promise; }`, doc
/// `:14-16`: "Resolves once Firefox's SessionStore has finished
/// initializing."; and `src/zen/common/modules/ZenStartup.mjs:26-28` —
/// `get promiseInitialized() { return this.#initialized.promise; }`, doc
/// `:22-25`: "Resolves once the window has been laid out, the session
/// restored and every startup-ordered Zen feature initialized." The getter is
/// a pure member read of `#initialized` (constructed `:8` / `:18` via
/// `Promise.withResolvers()`); the instance is host state and is not
/// fabricated — the observed resolvers object is injected as a carrier.
/// No JS runtime semantics are fabricated: no `withResolvers` machinery, no
/// then/await, no event loop (marketplace.rs / `ToastShowPromise` B009
/// precedent). Observed contract: one read = the `.promise` member, verbatim,
/// no side effects. Queue note: canonical name `promiseInitialized` covers 2
/// original positions (Q0650 `ZenSessionStore.mjs:17`, Q0657
/// `ZenStartup.mjs:26`) — both bodies read identically; equivalence observed
/// at both, name-matched coverage recorded. No DOM, no FFI, no panic.
#[must_use]
pub fn promise_initialized(resolvers: &InitializedResolvers) -> InitializedPromise {
    resolvers.promise
}
