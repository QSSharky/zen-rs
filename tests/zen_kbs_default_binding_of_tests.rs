// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `defaultBindingOf` —
// `src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:240`
// (Q1307 — size 22, medium): the l10n default-binding resolver
// — the falsy-key/keycode gate + the l10n seam (the await hop
// as a SYNC seam — the add_keys precedent) + LAST-WINS
// attribute iteration + the throw→console.error leg + the
// delegation into the ALREADY-PORTED bindingFromAttributes.
// Citation: ZenKeyboardShortcuts.sys.mjs:240 — the queue row
// Q1307 (own line, exact, no range). Siblings (name-only — the
// B169 audit lesson): bindingFromAttributes / bindingFrom /
// normalizeModifiers / sameBinding (the family in shortcuts.rs
// — their own binaries). Pins from probe b186_probe.js
// D1-D11/P-L/P-T2 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::kbs::{default_binding_of, CustomKeysBinding, L10N_ERROR_PREFIX};
use std::cell::RefCell;
use std::rc::Rc;

/// The host model — the recorded (name, answer) read sequence.
/// Rc — the clones SHARE the one record (the B178 lesson).
type Reads = Rc<RefCell<Vec<(String, Option<String>)>>>;

fn reads() -> Reads {
    Rc::new(RefCell::new(Vec::new()))
}

/// The host model — the recorded console.error triple
/// (prefix, l10n-id, error-as-data).
type Sinks = Rc<RefCell<Vec<(String, String, String)>>>;

fn sinks() -> Sinks {
    Rc::new(RefCell::new(Vec::new()))
}

/// The host model — the recorded binding_from triples
/// (names, key, keycode) + the constructed binding.
type Bindings = Rc<RefCell<Vec<(Vec<String>, Option<String>, Option<String>)>>>;

fn bindings() -> Bindings {
    Rc::new(RefCell::new(Vec::new()))
}

/// The element store as the get_attribute seam — EVERY read is
/// recorded (name + answer); a missing name answers None (the
/// JS null).
fn attr_seam(
    attrs: Vec<(&'static str, Option<String>)>,
    rec: Reads,
) -> impl Fn(&str) -> Option<String> {
    move |name: &str| {
        let answer = attrs
            .iter()
            .find(|(n, _)| *n == name)
            .and_then(|(_, v)| v.clone());
        rec.borrow_mut().push((name.to_string(), answer.clone()));
        answer
    }
}

/// The console.error seam — the triple travels AS DATA (the
/// welcome_ops precedent — never rethrown).
fn sink_seam(sink: Sinks) -> impl FnOnce(&str, &str, String) {
    move |prefix: &str, id: &str, err: String| {
        sink.borrow_mut()
            .push((prefix.to_string(), id.to_string(), err));
    }
}

/// The binding_from seam — records the parsed names + the
/// key/keycode legs, then constructs the binding (the
/// presence-folding contract of the family).
fn binding_seam(
    rec: Bindings,
) -> impl FnOnce(Vec<String>, Option<&str>, Option<&str>) -> CustomKeysBinding {
    move |names: Vec<String>, key: Option<&str>, keycode: Option<&str>| {
        rec.borrow_mut().push((
            names.clone(),
            key.map(str::to_string),
            keycode.map(str::to_string),
        ));
        CustomKeysBinding {
            modifiers: if names.is_empty() {
                None
            } else {
                Some(names.join(","))
            },
            key: key.map(str::to_string),
            keycode: keycode.map(str::to_string),
        }
    }
}

/// The one-invocation harness — the full port call with the
/// l10n seam yielding `l10n` (Ok: the attribute list; Err:
/// the caught value as data).
struct Run {
    got: CustomKeysBinding,
    reads: Reads,
    sinks: Sinks,
    bindings: Bindings,
    seam_calls: Rc<RefCell<Vec<String>>>,
}

fn run(
    attrs: Vec<(&'static str, Option<String>)>,
    l10n: Result<Vec<(String, String)>, String>,
) -> Run {
    let reads = reads();
    let r = reads.clone();
    let seam_calls: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let sc = seam_calls.clone();
    let sinks = sinks();
    let s = sinks.clone();
    let bindings = bindings();
    let b = bindings.clone();
    let got = default_binding_of(
        attr_seam(attrs, r),
        move |id: &str| {
            sc.borrow_mut().push(id.to_string());
            l10n
        },
        sink_seam(s),
        binding_seam(b),
    );
    Run {
        got,
        reads,
        sinks,
        bindings,
        seam_calls,
    }
}

/// The IN-TEST reference — the flow re-modelled with a
/// DIFFERENT structure: the LAST-WINS legs are extracted via
/// iterator REVERSE-FIND (not the port's single-pass
/// assignment), the falsy test is a named helper, the
/// modifiers presence-folding mirrors the
/// binding_from_attributes contract (split on ',' — the
/// round-trip split→join is exact). Structurally distinct
/// from the port.
fn ref_default_binding(
    attrs: &[(&str, Option<String>)],
    l10n: Result<Vec<(String, String)>, String>,
) -> CustomKeysBinding {
    let read = |name: &str| -> Option<String> {
        attrs
            .iter()
            .find(|(n, _)| *n == name)
            .and_then(|(_, v)| v.clone())
    };
    let falsy = |v: &Option<String>| v.as_deref().map_or(true, str::is_empty);
    let mut key = read("key");
    let mut keycode = read("keycode");
    let l10n_id = read("data-l10n-id");
    // JS: if (!key && !keycode && l10nId) { ... }
    if falsy(&key) && falsy(&keycode) && l10n_id.as_deref().is_some_and(|s| !s.is_empty()) {
        if let Ok(attributes) = l10n {
            let key_last = attributes
                .iter()
                .rev()
                .find(|(n, _)| n == "key")
                .map(|(_, v)| v.clone());
            let keycode_last = attributes
                .iter()
                .rev()
                .find(|(n, _)| n == "keycode")
                .map(|(_, v)| v.clone());
            if key_last.is_some() {
                key = key_last;
            }
            if keycode_last.is_some() {
                keycode = keycode_last;
            }
        }
    }
    // JS: return bindingFromAttributes(read("modifiers"), key, keycode);
    let modifiers = read("modifiers");
    CustomKeysBinding {
        modifiers: modifiers.filter(|m| !m.is_empty()),
        key,
        keycode,
    }
}

#[test]
fn unit_gate_matrix() {
    // D1-D3: the gate (!key && !keycode && l10nId) — ANY of
    // the three legs failing keeps the l10n seam at ZERO
    // calls; the present values forward verbatim.
    let out = run(
        vec![
            ("key", Some("k".into())),
            ("data-l10n-id", Some("id".into())),
            ("modifiers", Some("ctrl".into())),
        ],
        Ok(vec![("key".into(), "X".into())]),
    );
    assert_eq!(out.seam_calls.borrow().len(), 0); // seam NEVER runs
    assert_eq!(out.got.key.as_deref(), Some("k"));
    assert_eq!(out.got.modifiers.as_deref(), Some("ctrl"));

    let out2 = run(
        vec![
            ("keycode", Some("c".into())),
            ("data-l10n-id", Some("id".into())),
        ],
        Ok(vec![("key".into(), "X".into())]),
    );
    assert_eq!(out2.seam_calls.borrow().len(), 0);
    assert_eq!(out2.got.keycode.as_deref(), Some("c"));

    // D3: l10n id MISSING (null) or EMPTY — the gate fails
    // even with both key/keycode falsy.
    for l10n_attr in [None, Some(String::new())] {
        let out3 = run(
            vec![("data-l10n-id", l10n_attr)],
            Ok(vec![("key".into(), "X".into())]),
        );
        assert_eq!(out3.seam_calls.borrow().len(), 0);
        assert_eq!(out3.got.key, None);
        assert_eq!(out3.got.keycode, None);
    }
}

#[test]
fn unit_truthiness_boundaries() {
    // D10/D10b: JS TRUTHINESS — "" is FALSY (the gate PASSES
    // with key=""+keycode=""); a single SPACE is TRUTHY (the
    // gate FAILS). NOT whitespace-emptiness.
    let out = run(
        vec![
            ("key", Some(String::new())),
            ("keycode", Some(String::new())),
            ("data-l10n-id", Some("id".into())),
        ],
        Ok(vec![("key".into(), "K".into())]),
    );
    assert_eq!(out.seam_calls.borrow().len(), 1); // "" falsy → gate passes
    assert_eq!(out.got.key.as_deref(), Some("K"));

    let out2 = run(
        vec![
            ("key", Some(" ".into())),
            ("data-l10n-id", Some("id".into())),
        ],
        Ok(vec![("key".into(), "K".into())]),
    );
    assert_eq!(out2.seam_calls.borrow().len(), 0); // " " truthy → gate fails
    assert_eq!(out2.got.key.as_deref(), Some(" "));
}

#[test]
fn unit_l10n_sets_and_last_wins() {
    // D4: the l10n path sets BOTH legs (the values reach the
    // binding verbatim). D5: LAST-WINS (assignment semantics)
    // — the last "key" attribute overwrites; mixed names all
    // apply.
    let out = run(
        vec![
            ("data-l10n-id", Some("save-id".into())),
            ("modifiers", Some("ctrl+shift".into())),
        ],
        Ok(vec![
            ("key".into(), "S".into()),
            ("keycode".into(), "C".into()),
        ]),
    );
    assert_eq!(out.got.key.as_deref(), Some("S"));
    assert_eq!(out.got.keycode.as_deref(), Some("C"));
    assert_eq!(out.got.modifiers.as_deref(), Some("ctrl+shift"));
    assert_eq!(*out.sinks.borrow(), vec![]); // no throw

    let out2 = run(
        vec![("data-l10n-id", Some("id".into()))],
        Ok(vec![
            ("key".into(), "a".into()),
            ("key".into(), "b".into()),
            ("keycode".into(), "x".into()),
        ]),
    );
    assert_eq!(out2.got.key.as_deref(), Some("b")); // LAST wins
    assert_eq!(out2.got.keycode.as_deref(), Some("x"));
}

#[test]
fn unit_unknown_and_empty_attributes() {
    // D6: unknown attribute names are IGNORED (key/keycode
    // stay falsy — the original nulls); an EMPTY attribute
    // list behaves the same.
    let out = run(
        vec![("data-l10n-id", Some("id".into()))],
        Ok(vec![
            ("foo".into(), "1".into()),
            ("accel".into(), "2".into()),
        ]),
    );
    assert_eq!(out.got.key, None);
    assert_eq!(out.got.keycode, None);

    let out2 = run(vec![("data-l10n-id", Some("id".into()))], Ok(vec![]));
    assert_eq!(out2.got.key, None);
    assert_eq!(out2.seam_calls.borrow().len(), 1); // the seam DID run
}

#[test]
fn unit_throw_error_sink_continues() {
    // D7: the throw leg — console.error seam ONCE (the prefix
    // literal VERBATIM + the l10n id + the caught value AS
    // DATA) + the binding CONTINUES with the original falsy
    // values (never rethrown).
    let out = run(
        vec![
            ("data-l10n-id", Some("boom-id".into())),
            ("modifiers", Some("alt".into())),
        ],
        Err("format-failed".into()),
    );
    assert_eq!(
        *out.sinks.borrow(),
        vec![(
            L10N_ERROR_PREFIX.to_string(),
            "boom-id".to_string(),
            "format-failed".to_string()
        )]
    );
    assert_eq!(
        L10N_ERROR_PREFIX,
        "Zen CKS: Could not resolve default key for"
    ); // the literal VERBATIM
    assert_eq!(out.got.key, None);
    assert_eq!(out.got.keycode, None);
    assert_eq!(out.got.modifiers.as_deref(), Some("alt")); // the return leg still runs
}

#[test]
fn unit_call_order_and_exactly_once() {
    // D9/D9b/D11: the READ ORDER key → keycode →
    // data-l10n-id → modifiers (LAST — the return line); the
    // l10n seam EXACTLY ONCE when the gate passes, ZERO when
    // it fails; the seam receives the id VERBATIM.
    let out = run(
        vec![
            ("data-l10n-id", Some("id".into())),
            ("modifiers", Some("m".into())),
        ],
        Ok(vec![]),
    );
    let names: Vec<String> = out.reads.borrow().iter().map(|(n, _)| n.clone()).collect();
    assert_eq!(names, vec!["key", "keycode", "data-l10n-id", "modifiers"]);
    assert_eq!(*out.seam_calls.borrow(), vec!["id".to_string()]);
    assert_eq!(out.got.modifiers.as_deref(), Some("m"));

    let out2 = run(
        vec![
            ("key", Some("k".into())),
            ("data-l10n-id", Some("id".into())),
        ],
        Ok(vec![]),
    );
    assert_eq!(out2.seam_calls.borrow().len(), 0); // gate fails → zero
    let names2: Vec<String> = out2.reads.borrow().iter().map(|(n, _)| n.clone()).collect();
    assert_eq!(names2, vec!["key", "keycode", "data-l10n-id", "modifiers"]); // order holds on BOTH paths
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the
    // reverse-find re-modelling) across the case matrix —
    // gate legs × l10n outcomes; the sink count tracks the
    // Err leg (the reference models the data flow only).
    let base: Vec<(&'static str, Option<String>)> = vec![
        ("data-l10n-id", Some("id".into())),
        ("modifiers", Some("ctrl".into())),
    ];
    let cases: Vec<(
        Vec<(&'static str, Option<String>)>,
        Result<Vec<(String, String)>, String>,
    )> = vec![
        (base.clone(), Ok(vec![])),
        (base.clone(), Ok(vec![("key".into(), "K".into())])),
        (
            base.clone(),
            Ok(vec![("key".into(), "a".into()), ("key".into(), "b".into())]),
        ),
        (base.clone(), Ok(vec![("keycode".into(), "X".into())])),
        (base.clone(), Ok(vec![("foo".into(), "1".into())])),
        (
            vec![
                ("key".into(), Some("k".into())),
                ("data-l10n-id", Some("id".into())),
            ],
            Ok(vec![("key".into(), "K".into())]),
        ),
        (
            vec![("keycode".into(), Some("c".into()))],
            Ok(vec![("key".into(), "K".into())]),
        ),
        (
            vec![("data-l10n-id", Some(String::new()))],
            Ok(vec![("key".into(), "K".into())]),
        ),
        (base.clone(), Err("boom".into())),
    ];
    for (attrs, l10n) in cases {
        let want = ref_default_binding(
            &attrs
                .iter()
                .map(|(n, v)| (*n, v.clone()))
                .collect::<Vec<_>>(),
            l10n.clone(),
        );
        let is_err = l10n.is_err();
        let out = run(attrs, l10n);
        assert_eq!(out.got, want);
        // The sink count: the Err leg → exactly one; Ok → zero.
        assert_eq!(out.sinks.borrow().len(), usize::from(is_err));
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations — IDENTICAL answers (the port is
    // stateless; the seam answers are data).
    for _ in 0..1000 {
        let out = run(
            vec![
                ("data-l10n-id", Some("id".into())),
                ("modifiers", Some("m".into())),
            ],
            Ok(vec![("key".into(), "K".into())]),
        );
        assert_eq!(out.got.key.as_deref(), Some("K"));
        assert_eq!(out.got.modifiers.as_deref(), Some("m"));
        assert!(out.sinks.borrow().is_empty());
    }
}

#[test]
fn security_seam_data_is_injection_shaped() {
    // SECURITY: the attribute names/values + the l10n id +
    // the caught error reach the port ONLY as immutable DATA
    // — injection-shaped payloads are carried verbatim into
    // the binding / the sink (never evaluated, never
    // rethrown). No panic, no escape.
    let out = run(
        vec![
            ("data-l10n-id", Some("'; drop--".into())),
            ("modifiers", Some("<script>alert(1)</script>".into())),
        ],
        Ok(vec![("key".into(), "'; DROP TABLE bindings; --".into())]),
    );
    assert_eq!(out.got.key.as_deref(), Some("'; DROP TABLE bindings; --"));
    assert_eq!(
        out.got.modifiers.as_deref(),
        Some("<script>alert(1)</script>")
    );

    let out2 = run(
        vec![("data-l10n-id", Some("'; drop--".into()))],
        Err("'; drop--".into()),
    );
    assert_eq!(
        *out2.sinks.borrow(),
        vec![(
            L10N_ERROR_PREFIX.to_string(),
            "'; drop--".to_string(),
            "'; drop--".to_string()
        )]
    );
}
