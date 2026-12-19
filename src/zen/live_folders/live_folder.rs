// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use super::lib::ZenLiveFoldersManager;

/// The abstract stubs' throw side (`ZenLiveFolder.sys.mjs:22` and `:26`:
/// `throw new Error("Unimplemented")`), modeled as a `Result` error — the
/// units themselves never panic; the observed message is the constant,
/// pinned in tests. One carrier shared by both stub positions: they throw
/// the same error value (house pattern: the sessionstore `set data`
/// throw-side error type).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveFolderProviderError;

impl LiveFolderProviderError {
    /// The observed error message (`:22`/`:26`: `throw new Error(
    /// "Unimplemented")`).
    #[must_use]
    pub const fn message(&self) -> &'static str {
        "Unimplemented"
    }
}

/// Clean-room port: `fetchItems()` (`fetchItems`, `ZenLiveFolder.sys.mjs:21-23`, Q1825). Original observation
/// details: archive/FUNCTIONS_modules_B046.md.
pub fn fetch_items() -> Result<(), LiveFolderProviderError> {
    Err(LiveFolderProviderError)
}

/// Clean-room port: `getMetadata()` (`getMetadata`, `ZenLiveFolder.sys.mjs:25-27`, Q1826). Original observation
/// details: archive/FUNCTIONS_modules_B046.md.
pub fn get_metadata() -> Result<(), LiveFolderProviderError> {
    Err(LiveFolderProviderError)
}

/// Clean-room port: `get options()` (`options`, `ZenLiveFolder.sys.mjs:86-88`, Q1831). Original observation
/// details: archive/FUNCTIONS_modules_B046.md.
pub fn options() -> Vec<()> {
    Vec::new()
}

/// Clean-room port of `requestSave()` (`requestSave`, `ZenLiveFolder.sys.mjs:121-123`, Q1834)
/// details: archive/FUNCTIONS_modules_B045.md.
pub fn request_save(manager: &ZenLiveFoldersManager) {
    manager.save_state();
}
