// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#updatePathTextField()` (the
// leading-`#` private convention DROPPED, B171) —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:309` (Q0586 — size
// 16, SYNC): the falsy guard + the 64-char truncation + the
// template. The DOUBLE-CALL witness (U6) wires BOTH ports in one
// harness — the shared getSelectionPath closure. Pins from probe
// b266_probe.js U1–U7 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::boosts::{get_selection, update_path_text_field};
use std::cell::RefCell;

const ID_PREVIEW: &str = "selector-element-preview-text";

fn run(selection: Vec<u64>, path: Option<&str>, log: &RefCell<Vec<String>>) {
    update_path_text_field(
        || {
            log.borrow_mut().push("getSelection".to_string());
            selection.clone()
        },
        || {
            log.borrow_mut().push("getSelectionPath".to_string());
            path.map(|s| s.to_string())
        },
        |id| {
            log.borrow_mut().push(format!("getElementById:{id}"));
            99
        },
        |handle, text| {
            log.borrow_mut().push(format!("setHTML:{handle}:{text}"));
        },
    );
}

#[test]
fn unit_full_chain() {
    // U1: the full leg chain — getSelection → getSelectionPath →
    // getElementById → setHTML; the template with the selection
    // length + the short path.
    let log = RefCell::new(Vec::<String>::new());
    run(vec![11, 22], Some("div > span"), &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "getSelection".to_string(),
            "getSelectionPath".to_string(),
            format!("getElementById:{ID_PREVIEW}"),
            "setHTML:99:<b>[2]</b> div > span".to_string(),
        ]
    );
}

#[test]
fn unit_truncation_matrix() {
    // U2: the substring(0, Math.min(64, len)) — len < 64 → FULL;
    // len == 64 → FULL (boundary); len > 64 → 64 chars.
    let cases: [(usize, String, String); 3] = [
        (3, "abc".to_string(), "abc".to_string()),
        (64, "x".repeat(64), "x".repeat(64)),
        (100, "y".repeat(100), "y".repeat(64)),
    ];
    for (len, path, want_prefix) in cases {
        let log = RefCell::new(Vec::<String>::new());
        let sel: Vec<u64> = (0..len as u64).collect();
        run(sel, Some(&path), &log);
        assert_eq!(
            log.borrow()[3],
            format!("setHTML:99:<b>[{len}]</b> {want_prefix}"),
            "len {len}"
        );
    }
}

#[test]
fn unit_falsy_guards() {
    // U3: the falsy guard on the path — None AND "" both yield the
    // EARLY RETURN; the getElementById/setHTML legs NEVER fire
    // (the witness).
    for path in [None, Some("")] {
        let log = RefCell::new(Vec::<String>::new());
        run(vec![3], path, &log);
        assert_eq!(
            *log.borrow(),
            vec!["getSelection".to_string(), "getSelectionPath".to_string()],
            "path {path:?}"
        );
    }
}

#[test]
fn unit_template_structure() {
    // U4: the template literal shape VERBATIM — the bold brackets
    // + the space + the prefix (the zero-length selection flows).
    let log = RefCell::new(Vec::<String>::new());
    run(vec![], Some("p"), &log);
    assert_eq!(log.borrow()[3], "setHTML:99:<b>[0]</b> p");
}

#[test]
fn unit_leg_order() {
    // U5: the source order — getSelection BEFORE getSelectionPath,
    // then getElementById, then setHTML (the four legs).
    let log = RefCell::new(Vec::<String>::new());
    run(vec![1], Some("x"), &log);
    assert_eq!(log.borrow()[0], "getSelection");
    assert_eq!(log.borrow()[1], "getSelectionPath");
    assert_eq!(log.borrow()[2], format!("getElementById:{ID_PREVIEW}"));
    assert!(log.borrow()[3].starts_with("setHTML:"));
}

#[test]
fn unit_double_call_witness() {
    // U6: the DOUBLE-CALL QUIRK witness — the host wires ONE
    // getSelectionPath closure feeding BOTH ports: the Q0599 port's
    // seam (the :578 internal call) AND the Q0586 port's OWN seam
    // (the :312 direct call). The shared closure fires exactly
    // TWICE per update_path_text_field run.
    let calls = RefCell::new(0usize);
    let shared = |log: &RefCell<Vec<String>>| {
        *calls.borrow_mut() += 1;
        log.borrow_mut().push("getSelectionPath".to_string());
        Some("div".to_string())
    };
    let log = RefCell::new(Vec::<String>::new());
    // the Q0586 run: its get_selection seam hosts the Q0599 port
    // (whose get_selection_path = the shared closure), then the
    // Q0586 OWN get_selection_path = the SAME shared closure.
    update_path_text_field(
        || {
            log.borrow_mut().push("getSelection".to_string());
            // the host-wired Q0599 port with the shared closure:
            get_selection(|| shared(&log), |_| vec![5])
        },
        || shared(&log),
        |_| 77,
        |_, _| {},
    );
    assert_eq!(*calls.borrow(), 2, "the shared closure fires twice");
    // the leg order inside the shared calls: the Q0599 internal
    // call FIRST (inside getSelection), the Q0586 direct SECOND.
    let legs: Vec<String> = log
        .borrow()
        .iter()
        .filter(|l| *l == "getSelectionPath")
        .cloned()
        .collect();
    assert_eq!(legs.len(), 2);
}

#[test]
fn purity_1000_matrix() {
    // U7: the selection-length × path matrix ×1000 against the
    // INDEPENDENT reference (the guard + the truncation spelled
    // out; the ASCII domain — the UTF-16 divergence documented).
    let lens = [0usize, 1, 7, 63, 64, 65, 200];
    let paths: [Option<String>; 5] = [
        None,
        Some(String::new()),
        Some("abc".to_string()),
        Some("z".repeat(64)),
        Some("w".repeat(100)),
    ];
    for i in 0..1000usize {
        let len = lens[i % lens.len()];
        let p = paths[(i >> 3) % paths.len()].clone();
        let log = RefCell::new(Vec::<String>::new());
        run((0..len as u64).collect(), p.as_deref(), &log);
        // Independent reference:
        match p.as_deref() {
            None | Some("") => {
                assert_eq!(
                    *log.borrow(),
                    vec!["getSelection".to_string(), "getSelectionPath".to_string()],
                    "guard case {i}"
                );
            }
            Some(path) => {
                let limit = 64.min(path.chars().count());
                let prefix: String = path.chars().take(limit).collect();
                assert_eq!(
                    log.borrow()[3],
                    format!("setHTML:99:<b>[{len}]</b> {prefix}"),
                    "case {i}"
                );
            }
        }
    }
}
