// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// DOM `EventListenerOptions`; no `signal`/`AbortSignal` or DOM event dispatch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EventListenerOptions {
    pub capture: bool,
    pub once: bool,
    pub passive: bool,
}

/// `addEventListener(type, listener, options)` registry entry; `callback` inert data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventListener<T> {
    pub event_type: String,
    pub callback: T,
    pub options: EventListenerOptions,
}

impl<T> EventListener<T> {
    #[must_use]
    pub fn new(event_type: impl Into<String>, callback: T, options: EventListenerOptions) -> Self {
        Self {
            event_type: event_type.into(),
            callback,
            options,
        }
    }
}

/// Clean-room `addEventListener(type, listener, options)`.
///
/// Appends `EventListener`; no DOM `EventTarget`, no callback invocation, no `removeEventListener`, no `AbortSignal`.
/// Original `EventTarget.addEventListener`; no no-op. `add_change_listeners` separate `ChangeListener`.
pub fn add_event_listener<T>(
    listeners: &mut Vec<EventListener<T>>,
    event_type: impl Into<String>,
    callback: T,
    options: Option<EventListenerOptions>,
) {
    listeners.push(EventListener::new(
        event_type,
        callback,
        options.unwrap_or_default(),
    ));
}

/// Clean-room generic `addListener(listener)`.
///
/// Original `CustomizableUI.addListener`, `MousePosTracker.addListener`, `gURLBar.controller.addListener`,
/// `PlacesObservers.addListener`, `nsIObserver`, `EventListener`. Appends inert listener data; no callback/DOM invocation.
/// `add_event_listener` separate event-type/options registry; no no-op.
pub fn add_listener<T>(listeners: &mut Vec<T>, listener: T) {
    listeners.push(listener);
}
