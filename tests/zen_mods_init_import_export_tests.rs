// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::mods::init_import_export;

type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn get_element_handle(
    log: &Log,
    import_result: Option<String>,
    export_result: Option<String>,
) -> impl FnMut(&str) -> Option<String> {
    let l = log.clone();
    move |id: &str| {
        l.borrow_mut().push(format!("get:{id}"));
        if id == "zenThemeMarketplaceImport" {
            import_result.clone()
        } else {
            export_result.clone()
        }
    }
}

fn import_listener_handle(log: &Log) -> impl FnMut(String, &str) {
    let l = log.clone();
    move |button: String, event: &str| {
        l.borrow_mut()
            .push(format!("listen_import:{button}:{event}"))
    }
}

fn export_listener_handle(log: &Log) -> impl FnMut(String, &str) {
    let l = log.clone();
    move |button: String, event: &str| {
        l.borrow_mut()
            .push(format!("listen_export:{button}:{event}"))
    }
}

fn reference_init_import_export(
    log: &mut Vec<String>,
    import_btn: Option<&str>,
    export_btn: Option<&str>,
) {
    // Independent test reference for the observed contract
    // `_initImportExport() { const importButton =
    // document.getElementById("zenThemeMarketplaceImport"); const
    // exportButton = document.getElementById("zenThemeMarketplaceExport");
    // if (importButton) {...} if (exportButton) {...} }`
    // (zen-settings.js:96-107): BOTH lookups happen first (import id,
    // then export id — the verbatim literals), then each truthy button
    // registers a click listener (the literal "click") — import before
    // export.
    log.push("get:zenThemeMarketplaceImport".to_string());
    log.push("get:zenThemeMarketplaceExport".to_string());
    if let Some(b) = import_btn {
        log.push(format!("listen_import:{b}:click"));
    }
    if let Some(b) = export_btn {
        log.push(format!("listen_export:{b}:click"));
    }
}

#[test]
fn unit_both_present_registers_both_listeners() {
    // Observed contract (zen-settings.js:96-107, Q0003): both element
    // lookups happen first (import id, then export id — the verbatim
    // literals :97-98), then each truthy button registers a click
    // listener (:100-106 — the literal "click"); the bound handlers
    // (_importThemes/_exportThemes, Q0012/Q0014 — unported, separate
    // batches) are host-side via the register handles. The log IS the
    // witness: the expected sequence appears exactly once, in order.
    let log = new_log();
    init_import_export(
        get_element_handle(
            &log,
            Some("import-button".to_string()),
            Some("export-button".to_string()),
        ),
        import_listener_handle(&log),
        export_listener_handle(&log),
    );
    assert_eq!(
        log.borrow().as_slice(),
        [
            "get:zenThemeMarketplaceImport",
            "get:zenThemeMarketplaceExport",
            "listen_import:import-button:click",
            "listen_export:export-button:click",
        ]
    );
}

#[test]
fn contract_pinned_literals_and_lookup_order() {
    // Pin the verbatim strings the unit owns: the element ids
    // "zenThemeMarketplaceImport" (:97) and "zenThemeMarketplaceExport"
    // (:98), the event literal "click" (:101/:105), and the order —
    // BOTH lookups before EITHER registration (:97-98 before :100-106);
    // the button token reaches its register handle verbatim.
    let log = new_log();
    init_import_export(
        get_element_handle(&log, Some("  spaced-button  ".to_string()), None),
        import_listener_handle(&log),
        export_listener_handle(&log),
    );
    assert_eq!(
        log.borrow().as_slice(),
        [
            "get:zenThemeMarketplaceImport",
            "get:zenThemeMarketplaceExport",
            "listen_import:  spaced-button  :click",
        ]
    );
}

#[test]
fn edge_case_presence_domain_vs_reference() {
    // Witness domain: presence combinations (import × export ×
    // Some/None) crossed with the button-token domain (empty/ASCII/
    // unicode/emoji/long/control): every combination compared against
    // the independent reference model on the log sequence.
    let long_button = "x".repeat(1000);
    let import_options: Vec<Option<String>> = vec![
        None,
        Some("".to_string()),
        Some("zen-button-a".to_string()),
        Some(long_button.clone()),
        Some("мод-юникод-тест".to_string()),
        Some("🦀emoji-button".to_string()),
    ];
    let export_options: Vec<Option<String>> = vec![
        None,
        Some("".to_string()),
        Some("zen-button-b".to_string()),
        Some("tab\there".to_string()),
    ];
    for import_btn in &import_options {
        for export_btn in &export_options {
            let log = new_log();
            init_import_export(
                get_element_handle(&log, import_btn.clone(), export_btn.clone()),
                import_listener_handle(&log),
                export_listener_handle(&log),
            );
            let mut expected_log = Vec::new();
            reference_init_import_export(
                &mut expected_log,
                import_btn.as_deref(),
                export_btn.as_deref(),
            );
            assert_eq!(log.borrow().as_slice(), expected_log.as_slice());
        }
    }
}

#[test]
fn no_state_deterministic() {
    // No hidden state: repeated calls each perform the full lookup →
    // guard → register sequence — no memoization (the
    // __hasInitializedEvents latch lives in init(), :22-24, host-side),
    // no batching, no carry-over between calls.
    let log = new_log();
    for _ in 0..3 {
        init_import_export(
            get_element_handle(&log, Some("btn".to_string()), Some("btn".to_string())),
            import_listener_handle(&log),
            export_listener_handle(&log),
        );
    }
    assert_eq!(
        log.borrow().as_slice(),
        [
            "get:zenThemeMarketplaceImport",
            "get:zenThemeMarketplaceExport",
            "listen_import:btn:click",
            "listen_export:btn:click",
            "get:zenThemeMarketplaceImport",
            "get:zenThemeMarketplaceExport",
            "listen_import:btn:click",
            "listen_export:btn:click",
            "get:zenThemeMarketplaceImport",
            "get:zenThemeMarketplaceExport",
            "listen_import:btn:click",
            "listen_export:btn:click",
        ]
    );
}

#[test]
fn behavioral_consumer_init_call_site_witness() {
    // Independent witness (distinct code path): init() calls the member
    // once (:32 — `this._initImportExport();`); the DOM lookups, the
    // addEventListener mechanism and the bound handlers (_importThemes
    // Q0012 / _exportThemes Q0014 — unported) are host-side; the unit
    // sees only the ids, the guards and the "click" literal.
    let log = new_log();
    init_import_export(
        get_element_handle(
            &log,
            Some("import-candidate-32".to_string()),
            Some("export-candidate-32".to_string()),
        ),
        import_listener_handle(&log),
        export_listener_handle(&log),
    );
    assert_eq!(
        log.borrow().as_slice(),
        [
            "get:zenThemeMarketplaceImport",
            "get:zenThemeMarketplaceExport",
            "listen_import:import-candidate-32:click",
            "listen_export:export-candidate-32:click",
        ]
    );
}

#[test]
fn family_pin_symmetric_two_button_shape() {
    // Family pin: the two buttons share the IDENTICAL shape — lookup →
    // truthy guard → register click (only the id literal, the register
    // handle and the order differ: import precedes export); contrast
    // the guarded-closure shape of checkForUpdateClick (:47-53, B062)
    // and the sibling init-helper _initDisableAll (:109, Q0004 —
    // unported, observation only).
    let log = new_log();
    init_import_export(
        get_element_handle(&log, Some("imp".to_string()), None),
        import_listener_handle(&log),
        export_listener_handle(&log),
    );
    assert_eq!(
        log.borrow().as_slice(),
        [
            "get:zenThemeMarketplaceImport",
            "get:zenThemeMarketplaceExport",
            "listen_import:imp:click",
        ]
    );
}

#[test]
fn adversarial_payloads_verbatim_no_panic() {
    // Security: adversarial button tokens are DATA recorded verbatim —
    // the unit performs no parsing, escaping, normalization or
    // interpolation; the three owned literals never vary; no DOM, no
    // FFI, no string interpretation, no panic on any input.
    let payloads = [
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "; rm -rf /",
        "\" OR 1=1 --",
        "../../etc/passwd",
        "\u{0}nul\u{0}",
        "\u{200B}zwsp",
    ];
    for payload in payloads {
        let log = new_log();
        init_import_export(
            get_element_handle(&log, Some(payload.to_string()), Some(payload.to_string())),
            import_listener_handle(&log),
            export_listener_handle(&log),
        );
        let expected_import = format!("listen_import:{payload}:click");
        let expected_export = format!("listen_export:{payload}:click");
        assert_eq!(
            log.borrow().as_slice(),
            [
                "get:zenThemeMarketplaceImport",
                "get:zenThemeMarketplaceExport",
                expected_import.as_str(),
                expected_export.as_str(),
            ]
        );
    }
}
