// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Disposition of a `pinned` setter call; observed intentional no-op.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PinnedSetterDisposition {
    /// The value was accepted and discarded; no state changed.
    Ignored,
}

/// Clean-room `ZenFolder` `pinned` property. Original `src/zen/folders/ZenFolder.mjs`: `get pinned()` (lines 207-209) returns
/// details: FUNCTIONS.md (ZenFolderPinned).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZenFolderPinned {
    pub is_zen_folder: bool,
}

impl ZenFolderPinned {
    /// Clean-room `get pinned()`.
    #[must_use]
    pub fn pinned(&self) -> bool {
        self.is_zen_folder
    }

    /// Clean-room `set pinned(value) {}` — observed intentional no-op setter
    /// (original comment lines 211-217). Returns the disposition; no mutation.
    #[must_use]
    pub fn set_pinned(&self, _value: bool) -> PinnedSetterDisposition {
        PinnedSetterDisposition::Ignored
    }
}
