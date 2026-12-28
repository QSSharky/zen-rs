// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod css_ops;
pub mod lib;
pub mod merge_ops;
pub mod tests;

pub use css_ops::{css_value, TokenValue};
pub use lib::ZenTokens;
// B270 saturation pair: `merge_zen_tokens` (Q3043) + the
// carriers are FLAT — the names are unique repo-wide (the
// B355 non-flat pattern applies ONLY on collision; the
// urlbar_providers.rs doc-comment mention of mergeZenTokens is
// NOT a code symbol).
pub use merge_ops::{merge_zen_tokens, CategoryEntry, MergeToken};
