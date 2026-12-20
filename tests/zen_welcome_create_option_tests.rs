// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::welcome::welcome_ops::{
    create_option, OptionArgs, OptionNode, OptionRender,
};

// Pins from probe b414_probe.js CO1-CO10 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenWelcome.mjs:151 — the queue row Q3143 (exact line, no ranges).

fn args<'a>(
    id: &'a str,
    group: &'a str,
    checked: Option<bool>,
    l10n: Option<&'a str>,
    text: Option<&'a str>,
    extra: Option<u64>,
) -> OptionArgs<'a> {
    OptionArgs {
        id,
        group,
        checked,
        l10n,
        text,
        extra,
    }
}

#[test]
fn unit_label_class_and_for() {
    // CO1 — the label legs: class VERBATIM + the for-attr = id.
    let r = create_option(&args("i1", "g1", Some(true), None, None, None));
    match &r.node {
        OptionNode::Element {
            tag,
            attrs,
            children,
        } => {
            assert_eq!(*tag, "label");
            assert_eq!(
                attrs,
                &vec![
                    ("class", "zen-welcome-option".to_string()),
                    ("for", "i1".to_string()),
                ]
            );
            assert_eq!(children.len(), 3);
        }
        other => panic!("expected Element, got {other:?}"),
    }
}

#[test]
fn unit_input_props_and_checked_falsy() {
    // CO2 — the input props (reflected — ride as attrs, assignment
    // order) + !!undefined -> false.
    let r = create_option(&args("i2", "g2", None, None, None, None));
    assert!(!r.checked);
    match &r.node {
        OptionNode::Element { children, .. } => match &children[0] {
            OptionNode::Element { tag, attrs, .. } => {
                assert_eq!(*tag, "input");
                assert_eq!(
                    attrs,
                    &vec![
                        ("type", "radio".to_string()),
                        ("id", "i2".to_string()),
                        ("name", "g2".to_string()),
                    ]
                );
            }
            other => panic!("expected input Element, got {other:?}"),
        },
        other => panic!("expected label Element, got {other:?}"),
    }
}

#[test]
fn unit_checked_coercion() {
    // CO3 — !!true stays true; !!false stays false.
    assert!(create_option(&args("a", "g", Some(true), None, None, None)).checked);
    assert!(!create_option(&args("b", "g", Some(false), None, None, None)).checked);
}

#[test]
fn unit_child_order_no_extra() {
    // CO4 — [input, radio, labelText] (3) without extra.
    let r = create_option(&args("i4", "g4", None, Some("L4"), None, None));
    let tags: Vec<&str> = match &r.node {
        OptionNode::Element { children, .. } => children
            .iter()
            .map(|c| match c {
                OptionNode::Element { tag, .. } => *tag,
                _ => "?",
            })
            .collect(),
        _ => vec![],
    };
    assert_eq!(tags, vec!["input", "span", "span"]);
}

#[test]
fn unit_extra_position() {
    // CO5 — the extra child sits BETWEEN radio and labelText (4).
    let r = create_option(&args("i5", "g5", None, Some("L5"), None, Some(42)));
    match &r.node {
        OptionNode::Element { children, .. } => {
            assert_eq!(children.len(), 4);
            assert_eq!(children[2], OptionNode::Extra(42));
        }
        other => panic!("expected Element, got {other:?}"),
    }
}

#[test]
fn unit_l10n_leg() {
    // CO6 — the l10n truthy leg: the data-l10n-id attr (setAttributes
    // SETS exactly that attribute — the B344 declarative form); NO
    // text child.
    let r = create_option(&args("i6", "g6", None, Some("zen-x"), None, None));
    match &r.node {
        OptionNode::Element { children, .. } => match &children[2] {
            OptionNode::Element {
                attrs, children, ..
            } => {
                assert_eq!(
                    attrs,
                    &vec![
                        ("class", "zen-welcome-option-label".to_string()),
                        ("data-l10n-id", "zen-x".to_string()),
                    ]
                );
                assert!(children.is_empty());
            }
            other => panic!("expected labelText Element, got {other:?}"),
        },
        other => panic!("expected label Element, got {other:?}"),
    }
}

#[test]
fn unit_l10n_empty_falsy() {
    // CO7 — the EMPTY string l10n is FALSY (the B344 FC6 family) ->
    // the text branch runs.
    let r = create_option(&args("i7", "g7", None, Some(""), Some("T7"), None));
    match &r.node {
        OptionNode::Element { children, .. } => match &children[2] {
            OptionNode::Element {
                attrs, children, ..
            } => {
                assert_eq!(
                    attrs,
                    &vec![("class", "zen-welcome-option-label".to_string())]
                );
                assert_eq!(children, &vec![OptionNode::Text("T7".to_string())]);
            }
            other => panic!("expected labelText Element, got {other:?}"),
        },
        other => panic!("expected label Element, got {other:?}"),
    }
}

#[test]
fn unit_text_leg() {
    // CO8 — the text branch: textContent = text verbatim.
    let r = create_option(&args("i8", "g8", None, None, Some("Hello"), None));
    match &r.node {
        OptionNode::Element { children, .. } => match &children[2] {
            OptionNode::Element { children, .. } => {
                assert_eq!(children, &vec![OptionNode::Text("Hello".to_string())]);
            }
            other => panic!("expected labelText Element, got {other:?}"),
        },
        other => panic!("expected label Element, got {other:?}"),
    }
}

#[test]
fn edge_undefined_text_quirk() {
    // CO9 — the QUIRK: neither l10n nor text -> the JS assigns
    // undefined; the port records the EMPTY string (the B344
    // unwrap_or_default precedent; the DOM stringification is
    // HOST-side business).
    let r = create_option(&args("i9", "g9", None, None, None, None));
    match &r.node {
        OptionNode::Element { children, .. } => match &children[2] {
            OptionNode::Element { children, .. } => {
                assert_eq!(children, &vec![OptionNode::Text(String::new())]);
            }
            other => panic!("expected labelText Element, got {other:?}"),
        },
        other => panic!("expected label Element, got {other:?}"),
    }
}

#[test]
fn edge_classes_verbatim() {
    // CO10 — the radio + labelText classes VERBATIM (the B227
    // constant precedent). The text branch keeps the labelText attrs
    // to the class alone.
    let r = create_option(&args("i10", "g10", None, None, Some("T10"), None));
    match &r.node {
        OptionNode::Element { children, .. } => {
            match &children[1] {
                OptionNode::Element { attrs, .. } => {
                    assert_eq!(
                        attrs,
                        &vec![("class", "zen-welcome-option-radio no-squircles".to_string())]
                    );
                }
                other => panic!("expected radio Element, got {other:?}"),
            }
            match &children[2] {
                OptionNode::Element { attrs, .. } => {
                    assert_eq!(
                        attrs,
                        &vec![("class", "zen-welcome-option-label".to_string())]
                    );
                }
                other => panic!("expected labelText Element, got {other:?}"),
            }
        }
        other => panic!("expected label Element, got {other:?}"),
    }
}

#[test]
fn behavioral_full_tree() {
    // The FULL descriptor: label(class, for) -> [input(type, id, name),
    // radio(class), extra, labelText(class, data-l10n-id)] — the whole
    // tree in ONE pin.
    let r = create_option(&args("fid", "fg", Some(true), Some("fl"), None, Some(7)));
    let expected = OptionRender {
        node: OptionNode::Element {
            tag: "label",
            attrs: vec![
                ("class", "zen-welcome-option".to_string()),
                ("for", "fid".to_string()),
            ],
            children: vec![
                OptionNode::Element {
                    tag: "input",
                    attrs: vec![
                        ("type", "radio".to_string()),
                        ("id", "fid".to_string()),
                        ("name", "fg".to_string()),
                    ],
                    children: vec![],
                },
                OptionNode::Element {
                    tag: "span",
                    attrs: vec![("class", "zen-welcome-option-radio no-squircles".to_string())],
                    children: vec![],
                },
                OptionNode::Extra(7),
                OptionNode::Element {
                    tag: "span",
                    attrs: vec![
                        ("class", "zen-welcome-option-label".to_string()),
                        ("data-l10n-id", "fl".to_string()),
                    ],
                    children: vec![],
                },
            ],
        },
        checked: true,
    };
    assert_eq!(r, expected);
}

#[test]
fn edge_empty_id_and_group() {
    // The empty id/group ride VERBATIM into the attrs (the port does
    // NOT filter — the host owns the domain).
    let r = create_option(&args("", "", None, Some("L"), None, None));
    match &r.node {
        OptionNode::Element { attrs, .. } => {
            assert_eq!(
                attrs,
                &vec![
                    ("class", "zen-welcome-option".to_string()),
                    ("for", String::new()),
                ]
            );
        }
        other => panic!("expected Element, got {other:?}"),
    }
    match &r.node {
        OptionNode::Element { children, .. } => match &children[0] {
            OptionNode::Element { attrs, .. } => {
                assert_eq!(
                    attrs,
                    &vec![
                        ("type", "radio".to_string()),
                        ("id", String::new()),
                        ("name", String::new()),
                    ]
                );
            }
            other => panic!("expected input Element, got {other:?}"),
        },
        other => panic!("expected label Element, got {other:?}"),
    }
}
