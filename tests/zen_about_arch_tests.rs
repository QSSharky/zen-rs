// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

// Clean-room port of the private getter `arch` (Q0397). Original
// `src/zen/about/zen-about.js:50-56`: Services.sysinfo.get("arch") ->
// ["x86", "x86-64"].includes(arch) ? (is64Bit ? "64-bit" : "32-bit") : arch.
// Consumers: #initVersion l10n args (:81) and buildInfo (:117). The Services
// FFI read is an unported dependency -> seam; the is64Bit read is passed as
// a bool value (house style: B069 init_updater moz_updater).
use rewritten_rust::zen::about::arch;

fn reference_arch(sysinfo: &str, is_64_bit: bool) -> String {
    // Independent reference mirroring :50-56; JS Array.includes is a
    // case-sensitive exact match; the x86 family maps to bit labels.
    if sysinfo == "x86" || sysinfo == "x86-64" {
        if is_64_bit {
            "64-bit".to_string()
        } else {
            "32-bit".to_string()
        }
    } else {
        sysinfo.to_string()
    }
}

fn sysinfo_seam(value: &str, calls: &Rc<Cell<usize>>) -> impl FnOnce() -> String {
    // Witness seam: counts reads, returns the value verbatim.
    let value = value.to_string();
    let calls = calls.clone();
    move || {
        calls.set(calls.get() + 1);
        value
    }
}

fn log() -> Rc<RefCell<Vec<String>>> {
    Rc::new(RefCell::new(Vec::<String>::new()))
}

#[test]
fn unit_x86_family_bit_branches() {
    // :52-53: the x86 family maps through is64Bit to the bit labels.
    let calls = Rc::new(Cell::new(0));
    assert_eq!(arch(sysinfo_seam("x86-64", &calls), true), "64-bit");
    assert_eq!(arch(sysinfo_seam("x86-64", &calls), false), "32-bit");
    assert_eq!(arch(sysinfo_seam("x86", &calls), true), "64-bit");
    assert_eq!(arch(sysinfo_seam("x86", &calls), false), "32-bit");
    assert_eq!(calls.get(), 4);
}

#[test]
fn unit_other_arch_passthrough() {
    // :55: non-family values return verbatim; is_64_bit is irrelevant there.
    let calls = Rc::new(Cell::new(0));
    for value in ["aarch64", "arm", "ARM64", "mips", "sparc", ""] {
        assert_eq!(arch(sysinfo_seam(value, &calls), true), value);
        assert_eq!(arch(sysinfo_seam(value, &calls), false), value);
    }
    assert_eq!(calls.get(), 12);
}

#[test]
fn contract_pinned_literals_and_order() {
    // Pinned: the sysinfo read happens exactly once per call BEFORE the
    // branch; the family list ["x86", "x86-64"] and the bit labels "64-bit"/
    // "32-bit" are verbatim; the family check is exact — "x86-64x"/"x86-32"/
    // case variants never match (:52, JS includes semantics).
    let calls = Rc::new(Cell::new(0));
    assert_eq!(arch(sysinfo_seam("x86-64", &calls), true), "64-bit");
    assert_eq!(calls.get(), 1);
    assert_eq!(arch(sysinfo_seam("x86", &calls), false), "32-bit");
    assert_eq!(calls.get(), 2);
    assert_eq!(arch(sysinfo_seam("x86-64x", &calls), true), "x86-64x");
    assert_eq!(arch(sysinfo_seam("x86-32", &calls), true), "x86-32");
    assert_eq!(arch(sysinfo_seam("X86", &calls), true), "X86");
    assert_eq!(calls.get(), 5);
}

#[test]
fn edge_case_domain_vs_reference() {
    // Domain: the x86 family (case-sensitive) x is_64_bit vs the independent
    // reference; every other value (empties, case traps, unicode, injection,
    // huge) passes through verbatim.
    let values = [
        "x86",
        "x86-64",
        "X86",
        "X86-64",
        "x86_64",
        "x86-32",
        "aarch64",
        "arm",
        "ARM64",
        "",
        " x86",
        "x86 ",
        "64-bit",
        "32-bit",
        "ünïcödé",
        "\u{1F600}",
        "<script>alert(1)</script>",
    ];
    let long = "x".repeat(10_000);
    for value in values.iter().chain(std::iter::once(&long.as_str())) {
        for is_64_bit in [false, true] {
            let calls = Rc::new(Cell::new(0));
            let mine = arch(sysinfo_seam(value, &calls), is_64_bit);
            let expected = reference_arch(value, is_64_bit);
            assert_eq!(mine, expected, "value {value:?} is_64_bit {is_64_bit}");
            assert_eq!(calls.get(), 1);
        }
    }
}

#[test]
fn no_state_deterministic() {
    // The getter keeps no state: 50 independent reads give the same result;
    // the seam fires exactly once per read.
    let calls = Rc::new(Cell::new(0));
    let mut results = Vec::new();
    for _ in 0..50 {
        results.push(arch(sysinfo_seam("x86-64", &calls), true));
    }
    assert!(results.iter().all(|r| r == "64-bit"));
    assert_eq!(calls.get(), 50);
}

#[test]
fn behavioral_consumers_witness() {
    // Consumers: :81 (#initVersion l10n args `arch: this.#arch`) and :117
    // (buildInfo line `... (${this.#arch})`). The host embeds the value
    // verbatim; the port only produces it.
    let witness_log = log();
    let calls = Rc::new(Cell::new(0));
    let family = arch(sysinfo_seam("x86-64", &calls), true);
    assert_eq!(family, "64-bit");
    witness_log.borrow_mut().push(format!("args.arch={family}"));
    let other = arch(sysinfo_seam("aarch64", &calls), true);
    assert_eq!(other, "aarch64");
    // :117 template: `${appinfo.name} ${version_display} (${arch})`.
    let line = format!("Zen 142 ({other})");
    assert_eq!(line, "Zen 142 (aarch64)");
    assert_eq!(*witness_log.borrow(), vec!["args.arch=64-bit".to_string()]);
    assert_eq!(calls.get(), 2);
}

#[test]
fn adversarial_payloads_and_seam_panic() {
    // Injection-style/unicode/huge payloads pass through verbatim (they are
    // not in the x86 family); a throwing sysinfo seam propagates — JS has no
    // try/catch at :50-56.
    use std::panic::{catch_unwind, AssertUnwindSafe};

    let calls = Rc::new(Cell::new(0));
    let mut payloads: Vec<String> = vec![
        "<script>alert(1)</script>".to_string(),
        "0;--;DROP".to_string(),
        "quote'\"`\\".to_string(),
        "newline\n\ttab".to_string(),
        "ünïcödé-привет".to_string(),
        "\u{1F600}".to_string(),
    ];
    payloads.push("x".repeat(10_000));
    for payload in &payloads {
        let result = arch(sysinfo_seam(payload, &calls), true);
        assert_eq!(result, *payload);
    }
    assert_eq!(calls.get(), payloads.len());
    let throwing_seam = || -> String {
        panic!("Services.sysinfo.get threw");
    };
    let caught = catch_unwind(AssertUnwindSafe(move || arch(throwing_seam, true)));
    assert!(caught.is_err());
}
