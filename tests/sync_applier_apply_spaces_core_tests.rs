/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::{apply_spaces_core, SpaceApplyFields};

fn f(uuid: &str, name: &str, icon: Option<&str>, container: u64) -> SpaceApplyFields {
    SpaceApplyFields {
        uuid: uuid.into(),
        name: name.into(),
        icon: icon.map(|s| s.into()),
        theme: None,
        container_tab_id: container,
    }
}

#[test]
fn test_add_new() {
    let r = apply_spaces_core(vec![], vec![f("u", "N", None, 0)]);
    assert!(r.changed);
    assert_eq!(r.list.len(), 1);
    assert_eq!(r.repaint, vec!["u"]);
}

#[test]
fn test_update_changed() {
    let r = apply_spaces_core(vec![f("u", "A", None, 0)], vec![f("u", "B", None, 0)]);
    assert!(r.changed);
    assert_eq!(r.list[0].name, "B");
    assert_eq!(r.repaint, vec!["u"]);
}

#[test]
fn test_unchanged() {
    let r = apply_spaces_core(vec![f("u", "A", None, 0)], vec![f("u", "A", None, 0)]);
    assert!(!r.changed);
    assert!(r.repaint.is_empty());
}

#[test]
fn test_container_only_changed_not_repaint() {
    let r = apply_spaces_core(vec![f("u", "A", None, 0)], vec![f("u", "A", None, 1)]);
    assert!(r.changed);
    assert!(r.repaint.is_empty());
}

#[test]
fn test_empty_incoming() {
    let r = apply_spaces_core(vec![f("u", "A", None, 0)], vec![]);
    assert!(!r.changed);
}

#[test]
fn test_security_inert() {
    let _ = apply_spaces_core(
        vec![],
        vec![f("<script>alert(1)</script>", "; rm -rf /", None, u64::MAX)],
    );
}
