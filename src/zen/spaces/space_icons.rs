// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Pure `toolbarbutton` fact relevant to `activeIndex`; no DOM.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceButton {
    pub zen_workspace_id: Option<String>,
}

impl WorkspaceButton {
    #[must_use]
    pub fn new(zen_workspace_id: Option<String>) -> Self {
        Self { zen_workspace_id }
    }
}

/// Clean-room `get activeIndex()` from `ZenSpaceIcons.mjs`.
///
/// `selected` numeric index into `toolbarbutton`s; returns `zen-workspace-id` or `None`.
/// Original `i==selected`, `selected` attribute string; Rust `Option<usize>`, no `==` string coercion.
/// No DOM/`querySelectorAll`/`getAttribute`, no `setAttribute`, no scroll, no unknown kind, no unsafe, no bounds/overflow.
#[must_use]
pub fn active_index(buttons: &[WorkspaceButton], selected: Option<usize>) -> Option<&str> {
    let selected = selected?;
    buttons.get(selected)?.zen_workspace_id.as_deref()
}
