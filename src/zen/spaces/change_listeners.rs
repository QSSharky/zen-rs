// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Original `{ once: boolean }`; default `once=false`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChangeListenerOptions {
    pub once: bool,
}

/// Original `{ func, opts }`; no JS callback/DOM event is fabricated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeListener<T> {
    pub func: T,
    pub opts: ChangeListenerOptions,
}

impl<T> ChangeListener<T> {
    #[must_use]
    pub fn new(func: T, opts: ChangeListenerOptions) -> Self {
        Self { func, opts }
    }
}

/// Clean-room `addChangeListeners(func, opts={once:false})`. Original `ZenSpaceManager.mjs`: init `_changeListeners=[]`, push `{func,opts}`; `removeChangeListeners` separate
/// details: FUNCTIONS.md (add_change_listeners).
pub fn add_change_listeners<T>(
    change_listeners: &mut Vec<ChangeListener<T>>,
    func: T,
    opts: Option<ChangeListenerOptions>,
) {
    change_listeners.push(ChangeListener {
        func,
        opts: opts.unwrap_or_default(),
    });
}

/// Clean-room `removeChangeListeners(func)` —
/// `src/zen/spaces/ZenSpaceManager.mjs:1944-1951` (Q2723 — size
/// 8): the falsy-guard + filter body. The guard `if
/// (!this._changeListeners) { return; }` — the field starts
/// UNDEFINED (no initializer; `addChangeListeners` :1938-1940
/// lazily inits to `[]`): the early return leaves the field
/// UNDEFINED (an empty-`Vec` model would instead OBSERVE an empty
/// list after the call — the `Option` shape is the faithful one;
/// the add port's lazy-init branch is host-side, the Q2722
/// precedent). The filter `listener.func !== func` — STRICT
/// inequality on the func identity (the port's own logic, `T:
/// PartialEq`): EVERY matching entry is removed (duplicates — no
/// dedup), the rest KEEP their order and `opts` (probe P4); the
/// JS reassigns the field to the filtered array — `retain` in
/// place is observationally identical (contents equal; object
/// identity unobservable here). An EMPTY array is TRUTHY — the
/// guard passes, zero predicate items (probe P4). Consumer: :2774.
pub fn remove_change_listeners<T: PartialEq>(
    change_listeners: &mut Option<Vec<ChangeListener<T>>>,
    func: T,
) {
    // JS: if (!this._changeListeners) {
    //       return;
    //     }
    if let Some(listeners) = change_listeners.as_mut() {
        // JS: this._changeListeners = this._changeListeners.filter(
        //       listener => listener.func !== func);
        listeners.retain(|listener| listener.func != func);
    }
}
