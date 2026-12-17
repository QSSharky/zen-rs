// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onGradientCacheChanged()` —
// `src/zen/spaces/ZenSpace.mjs:695` (Q2561): the gradient-cache
// apply (workspace guard + color-scheme ternary + strict-equality
// cache + the stringify shape). Pins from probe b127_probe.js
// P2/P4/P5/P6 (Node v24 host-language reimplementation; NOT
// original-code runs). size 23 > 20 — per-branch tests.
use rewritten_rust::zen::spaces::{on_gradient_cache_changed, ThemeGradient, Workspace};

type Log = std::cell::RefCell<Vec<String>>;

fn ws(uuid: &str) -> Workspace {
    Workspace {
        uuid: uuid.to_string(),
        container_tab_id: 0,
    }
}

fn run(uuid: &str, found: bool, gradient: ThemeGradient, applied: Option<&str>, log: &Log) {
    let workspace = ws(uuid);
    on_gradient_cache_changed(
        uuid,
        move || {
            log.borrow_mut().push("lookup".to_string());
            Ok(if found { vec![workspace] } else { vec![] })
        },
        |w| {
            log.borrow_mut().push(format!("gradient:{}", w.uuid));
            gradient.clone()
        },
        applied,
        |v| log.borrow_mut().push(format!("field:{v}")),
        |v| log.borrow_mut().push(format!("colorScheme:{v}")),
        |k, v| log.borrow_mut().push(format!("setProperty:{k}={v}")),
    );
}

/// Independent reference (ZenSpace.mjs:700-716): the string
/// escape as SEQUENTIAL REPLACEMENTS (backslash pass, then
/// quote pass, then a control-char table) — a different shape
/// than the port's per-char match.
fn ref_json_string(s: &str) -> String {
    let step1 = s.replace('\\', "\\\\");
    let step2 = step1.replace('"', "\\\"");
    let mut step3 = String::new();
    for c in step2.chars() {
        match c {
            '\u{0008}' => step3.push_str("\\b"),
            '\u{000C}' => step3.push_str("\\f"),
            '\n' => step3.push_str("\\n"),
            '\r' => step3.push_str("\\r"),
            '\t' => step3.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                step3.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => step3.push(c),
        }
    }
    format!("\"{step3}\"")
}

/// Independent reference: the array/object shape built with
/// format! macros.
fn ref_applied(color_scheme: &str, palette: &[(String, String)]) -> String {
    let mut out = format!("[{},{{", ref_json_string(color_scheme));
    for (i, (k, v)) in palette.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!("{}:{}", ref_json_string(k), ref_json_string(v)));
    }
    out.push_str("}]");
    out
}

fn gradient(dark: bool, explicit: bool, palette: Vec<(&str, &str)>) -> ThemeGradient {
    ThemeGradient {
        is_dark_mode: dark,
        is_explicit_mode: explicit,
        palette_styles: palette
            .into_iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    }
}

#[test]
fn branch_no_workspace_guard() {
    // P2a: the falsy guard — the gradient seam NEVER fires.
    let log = Log::new(Vec::new());
    run("uuid-1", false, gradient(true, true, vec![]), None, &log);
    assert_eq!(*log.borrow(), vec!["lookup".to_string()]);
}

#[test]
fn branch_implicit_empty_scheme() {
    // P2b: implicit mode → the EMPTY color scheme; isDarkMode is
    // IGNORED (the ternary sits inside the explicit guard).
    let log = Log::new(Vec::new());
    run("uuid-1", true, gradient(true, false, vec![]), None, &log);
    assert!(log.borrow().iter().any(|e| e == "colorScheme:"));
    assert!(log.borrow().iter().any(|e| e == "field:[\"\",{}]"));
}

#[test]
fn branch_explicit_dark() {
    // P2d: explicit + dark → "dark" VERBATIM.
    let log = Log::new(Vec::new());
    run(
        "uuid-1",
        true,
        gradient(true, true, vec![("--a", "1")]),
        None,
        &log,
    );
    assert!(log.borrow().iter().any(|e| e == "colorScheme:dark"));
    assert!(log
        .borrow()
        .iter()
        .any(|e| e == "field:[\"dark\",{\"--a\":\"1\"}]"));
}

#[test]
fn branch_explicit_light() {
    // P2e: explicit + !dark → "light" VERBATIM.
    let log = Log::new(Vec::new());
    run("uuid-1", true, gradient(false, true, vec![]), None, &log);
    assert!(log.borrow().iter().any(|e| e == "colorScheme:light"));
    assert!(log.borrow().iter().any(|e| e == "field:[\"light\",{}]"));
}

#[test]
fn branch_cache_hit_silence() {
    // P2f: the strict === cache hit — NO field write, NO
    // color-scheme write, NO setProperty.
    let hit = r#"["dark",{"--a":"1"}]"#;
    let log = Log::new(Vec::new());
    run(
        "uuid-1",
        true,
        gradient(true, true, vec![("--a", "1")]),
        Some(hit),
        &log,
    );
    assert_eq!(
        *log.borrow(),
        vec!["lookup".to_string(), "gradient:uuid-1".to_string(),]
    );
}

#[test]
fn branch_miss_applies_full_sequence() {
    // P2g: the miss — field, color-scheme, then setProperty per
    // entry in INSERTION order.
    let log = Log::new(Vec::new());
    run(
        "uuid-1",
        true,
        gradient(true, true, vec![("--x", "1"), ("--y", "2")]),
        Some(r#"["light",{}]"#),
        &log,
    );
    let tail: Vec<String> = log.borrow().iter().cloned().skip(2).collect();
    assert_eq!(
        tail,
        vec![
            "field:[\"dark\",{\"--x\":\"1\",\"--y\":\"2\"}]".to_string(),
            "colorScheme:dark".to_string(),
            "setProperty:--x=1".to_string(),
            "setProperty:--y=2".to_string(),
        ]
    );
}

#[test]
fn unit_null_field_never_matches() {
    // P2i: null === string is FALSE — the first call (field None)
    // always applies.
    let log = Log::new(Vec::new());
    run("uuid-1", true, gradient(true, true, vec![]), None, &log);
    assert!(log.borrow().iter().any(|e| e.starts_with("field:")));
}

#[test]
fn unit_json_shape_verbatim() {
    // P2c: the exact stringify shape — NO spaces, the array with
    // the empty scheme first.
    let log = Log::new(Vec::new());
    run(
        "uuid-1",
        true,
        gradient(false, false, vec![("--a", "1")]),
        None,
        &log,
    );
    assert!(log
        .borrow()
        .iter()
        .any(|e| e == "field:[\"\",{\"--a\":\"1\"}]"));
}

#[test]
fn unit_escape_rules() {
    // P2z/P2z2/P2z3: quote, backslash, the five shortcuts, the
    // \u00XX lowercase control escape, non-ASCII raw.
    let tricky = "a\"b\\c\nd\te\u{0001}\u{0007}é🎉";
    let log = Log::new(Vec::new());
    run(
        "uuid-1",
        true,
        gradient(false, false, vec![("--x", tricky)]),
        None,
        &log,
    );
    let expected = ref_applied("", &[("--x".to_string(), tricky.to_string())]);
    let field = log
        .borrow()
        .iter()
        .find(|e| e.starts_with("field:"))
        .map(|e| e.trim_start_matches("field:").to_string());
    assert_eq!(field, Some(expected));
    // Explicit literals inside (independent of the reference):
    let f = field.map(|s| s.to_string()).unwrap_or_default();
    assert!(f.contains("\\\""), "f={f}");
    assert!(f.contains("\\\\"), "f={f}");
    assert!(f.contains("\\n"), "f={f}");
    assert!(f.contains("\\t"), "f={f}");
    assert!(f.contains("\\u0001"), "f={f}");
    assert!(f.contains("\\u0007"), "f={f}");
    assert!(f.contains('é'), "f={f}");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The decision table over the reference implementation.
    let cases: Vec<(bool, bool, Vec<(&str, &str)>, Option<&str>)> = vec![
        (true, true, vec![("--a", "1")], None),
        (false, true, vec![], None),
        (true, false, vec![("--b", "2")], None),
        (
            false,
            false,
            vec![("--c", "3")],
            Some(r#"["light",{"--c":"3"}]"#),
        ),
    ];
    for (dark, explicit, palette, applied) in cases {
        let scheme = if explicit {
            if dark {
                "dark"
            } else {
                "light"
            }
        } else {
            ""
        };
        let expected_field = ref_applied(
            scheme,
            &palette
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect::<Vec<_>>(),
        );
        let log = Log::new(Vec::new());
        run(
            "uuid-1",
            true,
            gradient(dark, explicit, palette),
            applied,
            &log,
        );
        let field = log
            .borrow()
            .iter()
            .find(|e| e.starts_with("field:"))
            .map(|e| e.trim_start_matches("field:").to_string());
        let hit = applied == Some(expected_field.as_str());
        if hit {
            assert!(field.is_none(), "scheme={scheme}");
        } else {
            assert_eq!(field, Some(expected_field), "scheme={scheme}");
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P5: 1000 calls — the identical record per input.
    for i in 0..1000 {
        let dark = i % 2 == 0;
        let explicit = i % 3 == 0;
        let log1 = Log::new(Vec::new());
        let log2 = Log::new(Vec::new());
        let g = gradient(dark, explicit, vec![("--a", "1")]);
        run("uuid-1", true, g.clone(), None, &log1);
        run("uuid-1", true, g, None, &log2);
        assert_eq!(*log1.borrow(), *log2.borrow(), "i={i}");
    }
}

#[test]
fn security_no_surface() {
    // P6a/P6b: hostile values are inert DATA — quoted inside the
    // stringify, never interpreted.
    let hostile = "<script>alert(1)</script>";
    let log = Log::new(Vec::new());
    run(
        "uuid-1",
        true,
        gradient(false, false, vec![("--x", hostile)]),
        None,
        &log,
    );
    let field = log
        .borrow()
        .iter()
        .find(|e| e.starts_with("field:"))
        .map(|e| e.trim_start_matches("field:").to_string())
        .unwrap_or_default();
    assert!(field.contains(hostile), "field={field}");
}

#[test]
fn family_link_q2679_q2563_q2539() {
    // P4a/P4b/P4e: the workspace resolves through the CHAINED
    // B123 get_workspace_from_id (strict uuid find — the
    // gradient seam receives the SAME uuid); the field side pairs
    // with the Q2563 clear (null reset ≡ the None input); the
    // uuid VALUE is host-resolved (Q2539 :382 — NS row).
    let log = Log::new(Vec::new());
    run("uuid-42", true, gradient(true, true, vec![]), None, &log);
    assert!(log.borrow().iter().any(|e| e == "gradient:uuid-42"));
    // The strict-find leg: an EMPTY workspace list → the guard.
    let log2 = Log::new(Vec::new());
    run("uuid-42", false, gradient(true, true, vec![]), None, &log2);
    assert_eq!(log2.borrow().len(), 1);
}
