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

/// Clean-room `addChangeListeners(func, opts={once:false})`.
///
/// Original `ZenSpaceManager.mjs`: init `_changeListeners=[]`, push `{func,opts}`; `removeChangeListeners` separate.
/// No event dispatch, no JS `func` invocation, no DOM/`ZenSpaceCreation`, no unknown kind; no no-op.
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
