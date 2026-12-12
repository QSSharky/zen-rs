// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Pure `scrollbox`/`arrowScrollbox` handle; no DOM element is fabricated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scrollbox {
    pub id: String,
}

impl Scrollbox {
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }
}

/// Pure `activeWorkspaceElement`; no DOM.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActiveWorkspaceElement {
    pub scrollbox: Option<Scrollbox>,
}

impl ActiveWorkspaceElement {
    #[must_use]
    pub fn new(scrollbox: Option<Scrollbox>) -> Self {
        Self { scrollbox }
    }
}

/// Clean-room `get activeScrollbox()`.
///
/// Original `ZenSpaceManager.mjs`: `activeWorkspaceElement?.scrollbox ?? gBrowser.tabContainer.arrowScrollbox`.
/// `??` nullish; `None` fallback. No DOM/`gBrowser`, no `activeWorkspaceStrip`, no `pinnedTabsContainer`, no unknown kind.
#[must_use]
pub fn active_scrollbox<'a>(
    active_workspace_element: Option<&'a ActiveWorkspaceElement>,
    fallback_arrow_scrollbox: &'a Scrollbox,
) -> &'a Scrollbox {
    match active_workspace_element {
        Some(element) => match &element.scrollbox {
            Some(scrollbox) => scrollbox,
            None => fallback_arrow_scrollbox,
        },
        None => fallback_arrow_scrollbox,
    }
}
