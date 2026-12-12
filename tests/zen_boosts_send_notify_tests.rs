// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::{send_notify, NotifyPayload};

fn reference_send_notify<'a>(
    topic: &'a str,
    msg: Option<&'a str>,
) -> (&'static str, NotifyPayload<'a>) {
    // Independent test reference for `sendNotify(topic, msg = null)`
    // (ZenBoostsChild.sys.mjs:436-438): fixed message name "ZenBoost:Notify"
    // with the `{ topic, msg }` payload object — re-derived as a returned
    // tuple instead of a closure capture, a different code shape.
    ("ZenBoost:Notify", NotifyPayload { topic, msg })
}

#[test]
fn unit_fixed_message_name_and_payload() {
    // Observed contract: exactly one dispatch under the fixed name
    // "ZenBoost:Notify" with the payload { topic, msg }. Owned captures —
    // the injected transport's argument lifetimes are universally
    // quantified, so borrowed args cannot be stored outside the closure.
    let mut names: Vec<String> = Vec::new();
    let mut topics: Vec<String> = Vec::new();
    let mut msgs: Vec<Option<String>> = Vec::new();
    send_notify("zap-list-update", None, |name, payload| {
        names.push(name.to_string());
        topics.push(payload.topic.to_string());
        msgs.push(payload.msg.map(str::to_string));
    });
    assert_eq!(names, vec!["ZenBoost:Notify"]);
    assert_eq!(topics, vec!["zap-list-update"]);
    assert_eq!(msgs, vec![None]); // JS default `msg = null` → None
}

#[test]
fn edge_msg_none_default_and_repeated_dispatches() {
    // Observed call sites: one-arg calls (:230/:231) → msg None; two-arg
    // call (:315) → msg Some. Repeated dispatches are independent.
    let mut seen: Vec<(String, Option<String>)> = Vec::new();
    send_notify("zap-list-update", None, |_, p| {
        seen.push((p.topic.to_string(), p.msg.map(str::to_string)));
    });
    send_notify("selector-picker-state-update", Some("onenable"), |_, p| {
        seen.push((p.topic.to_string(), p.msg.map(str::to_string)));
    });
    send_notify("zap-state-update", None, |_, p| {
        seen.push((p.topic.to_string(), p.msg.map(str::to_string)));
    });
    assert_eq!(seen.len(), 3);
    assert_eq!(seen[0], ("zap-list-update".to_string(), None));
    assert_eq!(
        seen[1],
        (
            "selector-picker-state-update".to_string(),
            Some("onenable".to_string())
        )
    );
    assert_eq!(seen[2], ("zap-state-update".to_string(), None));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let cases: Vec<(&str, Option<&str>)> = vec![
        ("zap-list-update", None),
        ("zap-state-update", None),
        ("selector-picker-state-update", Some("onenable")),
        ("selector-picker-picked", Some("#id")),
        ("", None),
        ("", Some("")),
    ];
    for (topic, msg) in cases {
        let mut captured: Option<(String, String, Option<String>)> = None;
        send_notify(topic, msg, |name, payload| {
            captured = Some((
                name.to_string(),
                payload.topic.to_string(),
                payload.msg.map(str::to_string),
            ));
        });
        let (ref_name, ref_payload) = reference_send_notify(topic, msg);
        let (name, p_topic, p_msg) = captured.map_or_else(
            || (String::new(), String::new(), None),
            |(n, t, m)| (n, t, m),
        );
        assert_eq!(name, ref_name, "message-name mismatch for {topic:?}");
        assert_eq!(
            p_topic, ref_payload.topic,
            "payload topic mismatch for {topic:?}"
        );
        assert_eq!(
            p_msg,
            ref_payload.msg.map(str::to_string),
            "payload msg mismatch for {topic:?}"
        );
    }
}

#[test]
fn security_topic_and_msg_are_plain_data() {
    // Inert payloads (labels, never executed): topic/msg flow out as data
    // inside the payload object only. The actor transport is injected — the
    // unit itself performs no FFI, no message send, no command execution,
    // no panic.
    let mut captured: Option<(String, Option<String>)> = None;
    send_notify(
        "<script>alert(1)</script>",
        Some("javascript:alert(1)"),
        |_, p| captured = Some((p.topic.to_string(), p.msg.map(str::to_string))),
    );
    let (t, m) = captured.map_or_else(|| (String::new(), None), |c| c);
    assert_eq!(t, "<script>alert(1)</script>");
    assert_eq!(m, Some("javascript:alert(1)".to_string()));

    let mut shell: Option<(String, Option<String>)> = None;
    send_notify("; rm -rf /", None, |_, p| {
        shell = Some((p.topic.to_string(), p.msg.map(str::to_string)));
    });
    let (st, sm) = shell.map_or_else(|| (String::new(), None), |c| c);
    assert_eq!(st, "; rm -rf /");
    assert_eq!(sm, None);
}
