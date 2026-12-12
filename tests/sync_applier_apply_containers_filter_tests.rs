/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::{
    apply_containers_filter, Cleartext, IncomingRecords, Record,
};
use serde_json::json;

fn rec(kind: &str, data: serde_json::Value) -> Record {
    Record {
        id: "c".into(),
        deleted: false,
        cleartext: Some(Cleartext {
            kind: kind.into(),
            data,
        }),
    }
}

#[test]
fn test_skip_empty_name() {
    let mut inc = IncomingRecords::default();
    inc.containers.push(rec("container", json!({"name":""})));
    inc.containers.push(rec("container", json!({})));
    inc.containers
        .push(rec("container", json!({"name":"Work"})));
    let out = apply_containers_filter(&inc);
    assert_eq!(out.len(), 1);
}

#[test]
fn test_security_inert() {
    let mut inc = IncomingRecords::default();
    inc.containers.push(rec(
        "container",
        json!({"name":"<script>alert(1)</script>"}),
    ));
    inc.containers
        .push(rec("container", json!({"name":"; rm -rf /"})));
    let out = apply_containers_filter(&inc); // no execution
    assert_eq!(out.len(), 2);
}
