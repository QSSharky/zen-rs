// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room port of the getter `buildInfo` (Q0402). Original
// `src/zen/about/zen-about.js:115-122` (JSDoc :112-114): four lines joined
// with "\n" — appinfo.name + version display + (arch); "Firefox " + zen
// firefox version; "Build ID " + appBuildID; sysinfo name + version.
// Consumer: copyBuildInfo :125 (family B069 copy_build_info takes the
// resolved &str). The FFI reads (appinfo/sysinfo/AppConstants) are host-side
// values here (house style B069/B071: values in, FFI seams at the boundary);
// arch arrives resolved from arch() (B071).
use rewritten_rust::zen::about::{arch, build_info, copy_build_info};

fn reference_info(
    app_name: &str,
    version_display: &str,
    firefox_version: &str,
    arch: &str,
    app_build_id: &str,
    sysinfo_name: &str,
    sysinfo_version: &str,
) -> String {
    // Independent reference mirroring :116-121: same four templates, same
    // order, same "\n" join; no escaping anywhere.
    let line1 = format!("{app_name} {version_display} ({arch})");
    let line2 = format!("Firefox {firefox_version}");
    let line3 = format!("Build ID {app_build_id}");
    let line4 = format!("{sysinfo_name} {sysinfo_version}");
    format!("{line1}\n{line2}\n{line3}\n{line4}")
}

fn sample() -> [&'static str; 7] {
    [
        "Zen",
        "1.25.0",
        "142.0.1",
        "x86-64",
        "20261029120000",
        "Linux",
        "6.1.0",
    ]
}

#[test]
fn unit_full_line_order_and_literals() {
    // :116-121: exactly four lines, in order, joined with "\n"; the
    // "Firefox " / "Build ID " prefixes and the parens around arch are
    // verbatim.
    let s = sample();
    let result = build_info(s[0], s[1], s[2], s[3], s[4], s[5], s[6]);
    let lines: Vec<&str> = result.split('\n').collect();
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[0], "Zen 1.25.0 (x86-64)");
    assert_eq!(lines[1], "Firefox 142.0.1");
    assert_eq!(lines[2], "Build ID 20261029120000");
    assert_eq!(lines[3], "Linux 6.1.0");
    // The raw join uses exactly three separators — no trailing newline.
    assert_eq!(result.matches('\n').count(), 3);
    assert!(!result.ends_with('\n'));
}

#[test]
fn contract_pinned_literals_and_positions() {
    // Pinned: each value lands in its own template slot (:117-120); a
    // sentinel per argument proves positions; prefixes/punctuation are
    // verbatim literals.
    let result = build_info("A1", "B2", "C3", "D4", "E5", "F6", "G7");
    let lines: Vec<&str> = result.split('\n').collect();
    assert_eq!(lines[0], "A1 B2 (D4)");
    assert_eq!(lines[1], "Firefox C3");
    assert_eq!(lines[2], "Build ID E5");
    assert_eq!(lines[3], "F6 G7");
    // :121 join("\n") — CRLF never appears (the separator is exactly "\n").
    assert!(!result.contains("\r\n"));
}

#[test]
fn edge_case_domain_vs_reference() {
    // Domain: empties, single spaces, unicode, injection, huge values and
    // newline-bearing payloads vs the independent reference. JS template
    // literals and join do NOT escape — the port matches (no escaping).
    let values: Vec<String> = vec![
        "".to_string(),
        " ".to_string(),
        "  ".to_string(),
        "Zen".to_string(),
        "0".to_string(),
        "привет-ünïcödé".to_string(),
        "\u{1F600}".to_string(),
        "<script>alert(1)</script>".to_string(),
        "newline\n\ttab".to_string(),
        "x".repeat(10_000),
    ];
    for (i, first) in values.iter().enumerate() {
        for (j, second) in values.iter().enumerate() {
            let args = [
                first.clone(),
                second.clone(),
                first.clone(),
                second.clone(),
                first.clone(),
                second.clone(),
                first.clone(),
            ];
            let mine = build_info(
                &args[0], &args[1], &args[2], &args[3], &args[4], &args[5], &args[6],
            );
            let expected = reference_info(
                &args[0], &args[1], &args[2], &args[3], &args[4], &args[5], &args[6],
            );
            assert_eq!(mine, expected, "i={i} j={j}");
        }
    }
}

#[test]
fn no_state_deterministic() {
    // The getter keeps no state: 50 independent reads give the same result.
    let s = sample();
    let expected = build_info(s[0], s[1], s[2], s[3], s[4], s[5], s[6]);
    for _ in 0..50 {
        let result = build_info(s[0], s[1], s[2], s[3], s[4], s[5], s[6]);
        assert_eq!(result, expected);
    }
}

#[test]
fn behavioral_consumers_family_witness() {
    // Consumer :125: copyBuildInfo copies this.buildInfo — family pin with
    // B069 copy_build_info(&str): the copied string is exactly the getter
    // output, verbatim (no re-wrapping, no trimming).
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let l1 = log.clone();
    let copy_string = move |text: &str| {
        l1.borrow_mut().push(text.to_string());
    };
    // H = bool (house style B069): the hint state is recorded, not the
    // variable itself.
    let hint_log = Rc::new(RefCell::new(Vec::<bool>::new()));
    let h1 = hint_log.clone();
    let set_hint_hidden = move |_: &mut bool, hidden: bool| {
        h1.borrow_mut().push(hidden);
    };
    let clear_timer = || {};
    let arm_timeout = |_: u64, _: Box<dyn FnOnce() + 'static>| {};
    let info = build_info(
        "Zen",
        "1.25.0",
        "142",
        "x86-64",
        "20261029120000",
        "Linux",
        "6.1",
    );
    copy_build_info(
        &info,
        true,
        copy_string,
        set_hint_hidden,
        clear_timer,
        arm_timeout,
    );
    assert_eq!(
        *log.borrow(),
        vec!["Zen 1.25.0 (x86-64)\nFirefox 142\nBuild ID 20261029120000\nLinux 6.1".to_string()]
    );
    assert_eq!(*hint_log.borrow(), vec![false]);
}

#[test]
fn arch_family_integration() {
    // Family: the arch parameter is fed by arch() (B071, :50-56) — the
    // x86 family maps through is64Bit to the bit labels; non-family values
    // pass through; :117 shows the resolved value in parens.
    let x64 = arch(|| "x86-64".to_string(), true);
    assert_eq!(x64, "64-bit");
    let line = build_info(
        "Zen",
        "1.25.0",
        "142",
        &x64,
        "20261029120000",
        "Linux",
        "6.1",
    )
    .lines()
    .next()
    .expect("line")
    .to_string();
    assert_eq!(line, "Zen 1.25.0 (64-bit)");
    let aarch = arch(|| "aarch64".to_string(), false);
    let line2 = build_info(
        "Zen",
        "1.25.0",
        "142",
        &aarch,
        "20261029120000",
        "Linux",
        "6.1",
    )
    .lines()
    .next()
    .expect("line")
    .to_string();
    assert_eq!(line2, "Zen 1.25.0 (aarch64)");
}

#[test]
fn adversarial_payloads_verbatim_no_escaping() {
    // Injection-style/unicode/huge payloads pass through verbatim into
    // their slots — a newline-bearing payload splits lines exactly as the
    // JS join would (no escaping, no filtering).
    let payloads: Vec<String> = vec![
        "<script>alert(1)</script>".to_string(),
        "0;--;DROP".to_string(),
        "quote'\"`\\".to_string(),
        "java\nscript:x".to_string(),
        "\u{0000}\u{1F600}".to_string(),
        "x".repeat(10_000),
    ];
    for payload in &payloads {
        let result = build_info(payload, "v", "f", "a", "b", "n", "ver");
        let expected = reference_info(payload, "v", "f", "a", "b", "n", "ver");
        assert_eq!(result, expected, "payload {payload:?}");
        // The payload itself survives byte-for-byte in the output.
        assert!(result.contains(payload.as_str()));
    }
    // Line-count quirk pinned: an embedded newline in line 1 adds one line.
    let split = build_info("a\nb", "v", "f", "a", "b", "n", "ver");
    assert_eq!(split.lines().count(), 5);
}
