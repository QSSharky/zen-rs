// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RecordKind {
    Container,
    Space,
    Tab,
    Folder,
    Split,
    Layout,
}

impl RecordKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            RecordKind::Container => "container",
            RecordKind::Space => "space",
            RecordKind::Tab => "tab",
            RecordKind::Folder => "folder",
            RecordKind::Split => "split",
            RecordKind::Layout => "layout",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "container" => Some(RecordKind::Container),
            "space" => Some(RecordKind::Space),
            "tab" => Some(RecordKind::Tab),
            "folder" => Some(RecordKind::Folder),
            "split" => Some(RecordKind::Split),
            "layout" => Some(RecordKind::Layout),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
    pub id: String,
    pub deleted: bool,
    pub cleartext: Option<Cleartext>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cleartext {
    pub kind: RecordKind,
    pub data: serde_json::Value,
}
