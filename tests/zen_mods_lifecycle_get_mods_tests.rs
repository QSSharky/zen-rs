// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getMods()` —
// `src/zen/mods/ZenMods.mjs:428` (Q2024 — size 28): the
// file-absent guard + the validity gate + the catch leg
// (reset-write + toast) + the QUIRK return vertical.
// Citation: ZenMods.mjs:428 — the queue row Q2024 (own line,
// exact, no range). Pins from probe b202_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::mods::{get_mods, ModsAnswer, ModsRead};
use std::cell::RefCell;

fn run_get_mods(
    order: &RefCell<Vec<String>>,
    data_file: &str,
    exists_answer: bool,
    read_verdict: ModsRead,
) -> ModsAnswer {
    get_mods(
        data_file,
        |path| {
            order.borrow_mut().push(format!("exists:{path}"));
            exists_answer
        },
        |path| {
            order.borrow_mut().push(format!("read:{path}"));
            read_verdict
        },
        |path| {
            order.borrow_mut().push(format!("write_empty:{path}"));
        },
        |id, timeout| {
            order.borrow_mut().push(format!("toast:{id}:{timeout}"));
        },
    )
}

fn reference_get_mods(
    order: &RefCell<Vec<String>>,
    data_file: &str,
    exists_answer: bool,
    read_verdict: ModsRead,
) -> ModsAnswer {
    // Independent test reference for the original body
    // (ZenMods.mjs:428-455): absent guard -> create + return {};
    // else read; the validity gate (null / non-object throws);
    // the catch resets the file + toasts «zen-themes-corrupted»
    // (timeout 8000); the return is what `mods` HOLDS.
    order.borrow_mut().push(format!("exists:{data_file}"));
    if !exists_answer {
        order.borrow_mut().push(format!("write_empty:{data_file}"));
        return ModsAnswer::Empty;
    }
    order.borrow_mut().push(format!("read:{data_file}"));
    match read_verdict {
        ModsRead::Object(handle) => ModsAnswer::Map(handle),
        ModsRead::Threw => {
            order.borrow_mut().push(format!("write_empty:{data_file}"));
            order
                .borrow_mut()
                .push("toast:zen-themes-corrupted:8000".to_string());
            ModsAnswer::Empty
        }
        ModsRead::Null => {
            order.borrow_mut().push(format!("write_empty:{data_file}"));
            order
                .borrow_mut()
                .push("toast:zen-themes-corrupted:8000".to_string());
            ModsAnswer::Null
        }
        ModsRead::NonObject(handle) => {
            order.borrow_mut().push(format!("write_empty:{data_file}"));
            order
                .borrow_mut()
                .push("toast:zen-themes-corrupted:8000".to_string());
            ModsAnswer::Invalid(handle)
        }
    }
}

#[test]
fn unit_reference_matrix() {
    // The port legs + answer equal the independent reference
    // (file/verdict/handle matrix).
    let cases = [
        ("zen-themes.json", false, ModsRead::Object(7)),
        ("f.json", true, ModsRead::Object(0)),
        ("d", true, ModsRead::Threw),
        ("d", true, ModsRead::Null),
        ("d", true, ModsRead::NonObject(u64::MAX)),
    ];
    for (data_file, exists_answer, verdict) in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_get_mods(&port, data_file, exists_answer, verdict);
        reference_get_mods(&reference, data_file, exists_answer, verdict);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn branch_absent() {
    // The file-absent branch: exists + write_empty, answer Empty
    // (probe P1 scenario a — 2 legs).
    let order = RefCell::new(Vec::new());
    let answer = run_get_mods(&order, "zen-themes.json", false, ModsRead::Object(7));
    assert_eq!(
        *order.borrow(),
        vec![
            "exists:zen-themes.json".to_string(),
            "write_empty:zen-themes.json".to_string(),
        ]
    );
    assert_eq!(answer, ModsAnswer::Empty);
}

#[test]
fn branch_valid() {
    // The valid-object branch: exists + read, answer Map(handle)
    // — NO catch legs (probe P1 scenario b — 2 legs).
    let order = RefCell::new(Vec::new());
    let answer = run_get_mods(&order, "f", true, ModsRead::Object(7));
    assert_eq!(
        *order.borrow(),
        vec!["exists:f".to_string(), "read:f".to_string()]
    );
    assert_eq!(answer, ModsAnswer::Map(7));
}

#[test]
fn branch_threw() {
    // The rejection branch: the QUIRK — `mods` KEEPS the initial
    // {} (the assignment never ran) — answer Empty, 4 legs
    // (probe P1 scenario c).
    let order = RefCell::new(Vec::new());
    let answer = run_get_mods(&order, "f", true, ModsRead::Threw);
    assert_eq!(order.borrow().len(), 4);
    assert_eq!(order.borrow()[2], "write_empty:f");
    assert_eq!(order.borrow()[3], "toast:zen-themes-corrupted:8000");
    assert_eq!(answer, ModsAnswer::Empty);
}

#[test]
fn branch_null() {
    // The null-resolve branch: the validity throw — the QUIRK —
    // the answer is Null, NOT Empty (probe P1 scenario d).
    let order = RefCell::new(Vec::new());
    let answer = run_get_mods(&order, "f", true, ModsRead::Null);
    assert_eq!(order.borrow().len(), 4);
    assert_eq!(answer, ModsAnswer::Null);
}

#[test]
fn branch_non_object() {
    // The non-object branch: the validity throw — the QUIRK —
    // the answer is Invalid(handle) verbatim (probe P1 scenario
    // e).
    let order = RefCell::new(Vec::new());
    let answer = run_get_mods(&order, "f", true, ModsRead::NonObject(9));
    assert_eq!(order.borrow().len(), 4);
    assert_eq!(answer, ModsAnswer::Invalid(9));
}

#[test]
fn toast_verbatim() {
    // The toast leg pin: «zen-themes-corrupted» + 8000 — the
    // port-owned VERBATIM literals (probe P1 toast witness).
    let order = RefCell::new(Vec::new());
    run_get_mods(&order, "f", true, ModsRead::Threw);
    assert_eq!(order.borrow()[3], "toast:zen-themes-corrupted:8000");
}

#[test]
fn return_quirk_vertical() {
    // The QUIRK vertical contrast: threw -> Empty (the initial {}
    // kept) vs null -> Null vs non-object -> Invalid — the three
    // throw paths return DIFFERENT shapes (probe P1 c/d/e).
    let t = RefCell::new(Vec::new());
    let n = RefCell::new(Vec::new());
    let o = RefCell::new(Vec::new());
    assert_eq!(
        run_get_mods(&t, "f", true, ModsRead::Threw),
        ModsAnswer::Empty
    );
    assert_eq!(
        run_get_mods(&n, "f", true, ModsRead::Null),
        ModsAnswer::Null
    );
    assert_eq!(
        run_get_mods(&o, "f", true, ModsRead::NonObject(3)),
        ModsAnswer::Invalid(3)
    );
}

#[test]
fn data_file_flows() {
    // The data_file rides EVERY leg verbatim (exists / read /
    // write_empty — the modsDataFile member read).
    let order = RefCell::new(Vec::new());
    run_get_mods(&order, "mods.json", false, ModsRead::Object(1));
    let legs = order.borrow();
    assert_eq!(legs[0], "exists:mods.json");
    assert_eq!(legs[1], "write_empty:mods.json");
}

#[test]
fn literal_leg_counts() {
    // The counts: 2 (absent) / 2 (valid) / 4 (the three throw
    // paths) — probe P1 leg-count witnesses.
    let absent = RefCell::new(Vec::new());
    run_get_mods(&absent, "f", false, ModsRead::Object(1));
    assert_eq!(absent.borrow().len(), 2);
    let valid = RefCell::new(Vec::new());
    run_get_mods(&valid, "f", true, ModsRead::Object(1));
    assert_eq!(valid.borrow().len(), 2);
    for verdict in [ModsRead::Threw, ModsRead::Null, ModsRead::NonObject(1)] {
        let order = RefCell::new(Vec::new());
        run_get_mods(&order, "f", true, verdict);
        assert_eq!(order.borrow().len(), 4);
    }
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the leg counts stable (no drift).
    for i in 0..1000u64 {
        let exists_answer = i % 2 == 0;
        let verdict = match i % 5 {
            0 => ModsRead::Object(i),
            1 => ModsRead::Threw,
            2 => ModsRead::Null,
            3 => ModsRead::NonObject(i),
            _ => ModsRead::Object(i + 1),
        };
        let order = RefCell::new(Vec::new());
        run_get_mods(&order, "f", exists_answer, verdict);
        let expect = if !exists_answer {
            2
        } else if matches!(verdict, ModsRead::Object(_)) {
            2
        } else {
            4
        };
        assert_eq!(order.borrow().len(), expect, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handle + a 4096-char data_file — the extremes flow
    // verbatim.
    let long = "z".repeat(4096);
    let order = RefCell::new(Vec::new());
    let answer = run_get_mods(&order, &long, true, ModsRead::NonObject(u64::MAX));
    assert_eq!(order.borrow()[1], format!("read:{long}"));
    assert_eq!(answer, ModsAnswer::Invalid(u64::MAX));
}
