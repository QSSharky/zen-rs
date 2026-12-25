// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `installMod()` —
// `src/zen/mods/ZenMods.mjs:636` (Q2037 — size 24): the
// NEVER-THROWS full-body try/catch + the preferences falsy
// guard + the download guard-throw ride. Citation: ZenMods.mjs:636
// — the queue row Q2037 (own line, exact, no range). Pins from
// probe b203_probe.js P2 (Node v24 host-language
// reimplementation; NOT original-code runs). Complexity 24 > 20 —
// PER-BRANCH unit tests on every branch (the GOAL §3 rule).
use rewritten_rust::zen::mods::install_mod;
use std::cell::RefCell;

const MOD_ID: &str = "theme-x";
const STYLE_URL: &str = "https://example.com/style.css";
const README_URL: &str = "https://example.com/README.md";
const PREFS_URL: &str = "https://example.com/prefs.json";
const ROOT: &str = "/root/zen-mods";
const MOD_PATH: &str = "/root/zen-mods/theme-x";

/// The port run — the download answers ride in order (the last
/// answer repeats when the script runs dry).
#[allow(clippy::too_many_arguments)]
fn run_install(
    order: &RefCell<Vec<String>>,
    mod_id: &str,
    style: &str,
    readme: &str,
    prefs: Option<&str>,
    root: &str,
    make_dir: Result<(), String>,
    downloads: Vec<Result<(), String>>,
) {
    let cell = RefCell::new(downloads);
    install_mod(
        mod_id,
        style,
        readme,
        prefs,
        root,
        |a, b| {
            order.borrow_mut().push(format!("join:{a}/{b}"));
            format!("{a}/{b}")
        },
        move |p| {
            order.borrow_mut().push(format!("make_dir:{p}"));
            make_dir
        },
        |u, p| {
            order.borrow_mut().push(format!("download:{u}:{p}"));
            let mut answers = cell.borrow_mut();
            if answers.is_empty() {
                Ok(())
            } else {
                answers.remove(0)
            }
        },
        |msg, id, detail| {
            order
                .borrow_mut()
                .push(format!("error:{msg}|{id}|{detail}"));
        },
    );
}

/// Independent test reference for the original body
/// (ZenMods.mjs:636-659): the WHOLE body sits in the try — the
/// modPath join + makeDirectory + the style/readme downloads +
/// the guarded preferences download (the falsy guard: undefined
/// AND "" skip); the catch owns EVERY throw (NEVER-THROWS — the
/// CONVENTIONS §9 line) and logs the VERBATIM template + mod.id +
/// the stringified detail.
#[allow(clippy::too_many_arguments)]
fn reference_install(
    order: &RefCell<Vec<String>>,
    mod_id: &str,
    style: &str,
    readme: &str,
    prefs: Option<&str>,
    root: &str,
    make_dir: Result<(), String>,
    downloads: Vec<Result<(), String>>,
) {
    let mut answers = downloads;
    let mut failed: Option<String> = None;
    let mod_path = {
        order.borrow_mut().push(format!("join:{root}/{mod_id}"));
        format!("{root}/{mod_id}")
    };
    if failed.is_none() {
        order.borrow_mut().push(format!("make_dir:{mod_path}"));
        failed = make_dir.err();
    }
    if failed.is_none() {
        let target = {
            order
                .borrow_mut()
                .push(format!("join:{mod_path}/chrome.css"));
            format!("{mod_path}/chrome.css")
        };
        order
            .borrow_mut()
            .push(format!("download:{style}:{target}"));
        failed = if answers.is_empty() {
            Ok(())
        } else {
            answers.remove(0)
        }
        .err();
    }
    if failed.is_none() {
        let target = {
            order
                .borrow_mut()
                .push(format!("join:{mod_path}/readme.md"));
            format!("{mod_path}/readme.md")
        };
        order
            .borrow_mut()
            .push(format!("download:{readme}:{target}"));
        failed = if answers.is_empty() {
            Ok(())
        } else {
            answers.remove(0)
        }
        .err();
    }
    if failed.is_none() {
        // the falsy guard — None AND "" skip the leg.
        if let Some(p) = prefs {
            if !p.is_empty() {
                let target = {
                    order
                        .borrow_mut()
                        .push(format!("join:{mod_path}/preferences.json"));
                    format!("{mod_path}/preferences.json")
                };
                order.borrow_mut().push(format!("download:{p}:{target}"));
                failed = if answers.is_empty() {
                    Ok(())
                } else {
                    answers.remove(0)
                }
                .err();
            }
        }
    }
    if let Some(detail) = failed {
        order.borrow_mut().push(format!(
            "error:[ZenMods]: Error installing mod|{mod_id}|{detail}"
        ));
    }
}

fn assert_matrix(
    mod_id: &str,
    style: &str,
    readme: &str,
    prefs: Option<&str>,
    make_dir: Result<(), String>,
    downloads: Vec<Result<(), String>>,
) {
    let port_order = RefCell::new(Vec::new());
    run_install(
        &port_order,
        mod_id,
        style,
        readme,
        prefs,
        ROOT,
        make_dir.clone(),
        downloads.clone(),
    );
    let ref_order = RefCell::new(Vec::new());
    reference_install(
        &ref_order, mod_id, style, readme, prefs, ROOT, make_dir, downloads,
    );
    assert_eq!(*port_order.borrow(), *ref_order.borrow(), "leg mismatch");
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (prefs /
    // failure matrix).
    let ok = Ok(());
    let boom = Err("EACCES".to_string());
    assert_matrix(
        MOD_ID,
        STYLE_URL,
        README_URL,
        Some(PREFS_URL),
        ok.clone(),
        vec![ok.clone(), ok.clone(), ok.clone()],
    );
    assert_matrix(
        MOD_ID,
        STYLE_URL,
        README_URL,
        None,
        ok.clone(),
        vec![ok.clone(), ok.clone()],
    );
    assert_matrix(
        MOD_ID,
        STYLE_URL,
        README_URL,
        Some(""),
        ok.clone(),
        vec![ok.clone(), ok.clone()],
    );
    assert_matrix(
        MOD_ID,
        STYLE_URL,
        README_URL,
        Some(PREFS_URL),
        boom.clone(),
        vec![],
    );
    assert_matrix(
        MOD_ID,
        STYLE_URL,
        README_URL,
        Some(PREFS_URL),
        ok.clone(),
        vec![boom.clone()],
    );
    assert_matrix(
        MOD_ID,
        STYLE_URL,
        README_URL,
        Some(PREFS_URL),
        ok.clone(),
        vec![ok.clone(), boom.clone()],
    );
}

#[test]
fn branch_happy_path_leg_order() {
    // JS :638-655 — the happy path WITH preferences: the join +
    // make_dir + the THREE downloads in the VERBATIM order (the
    // asset names «chrome.css» / «readme.md» / «preferences.json»
    // pin the joins).
    let order = RefCell::new(Vec::new());
    let ok = Ok(());
    run_install(
        &order,
        MOD_ID,
        STYLE_URL,
        README_URL,
        Some(PREFS_URL),
        ROOT,
        ok.clone(),
        vec![ok.clone(), ok.clone(), ok.clone()],
    );
    assert_eq!(
        *order.borrow(),
        vec![
            format!("join:{ROOT}/{MOD_ID}"),
            format!("make_dir:{MOD_PATH}"),
            format!("join:{MOD_PATH}/chrome.css"),
            format!("download:{STYLE_URL}:{MOD_PATH}/chrome.css"),
            format!("join:{MOD_PATH}/readme.md"),
            format!("download:{README_URL}:{MOD_PATH}/readme.md"),
            format!("join:{MOD_PATH}/preferences.json"),
            format!("download:{PREFS_URL}:{MOD_PATH}/preferences.json"),
        ]
    );
}

#[test]
fn branch_preferences_falsy_guard() {
    // JS :650 — the falsy guard: None (undefined/null) AND Some("")
    // (the empty string is FALSY — the B238 truthiness family) BOTH
    // skip the preferences leg; a non-empty string downloads.
    let ok = Ok(());
    let order_none = RefCell::new(Vec::new());
    run_install(
        &order_none,
        MOD_ID,
        STYLE_URL,
        README_URL,
        None,
        ROOT,
        ok.clone(),
        vec![ok.clone(), ok.clone()],
    );
    let legs = order_none.borrow();
    assert_eq!(legs.len(), 6);
    assert!(!legs.iter().any(|l| l.contains("preferences.json")));

    let order_empty = RefCell::new(Vec::new());
    run_install(
        &order_empty,
        MOD_ID,
        STYLE_URL,
        README_URL,
        Some(""),
        ROOT,
        ok.clone(),
        vec![ok.clone(), ok.clone()],
    );
    let legs = order_empty.borrow();
    assert_eq!(legs.len(), 6);
    assert!(!legs.iter().any(|l| l.contains("preferences.json")));

    let order_some = RefCell::new(Vec::new());
    run_install(
        &order_some,
        MOD_ID,
        STYLE_URL,
        README_URL,
        Some(PREFS_URL),
        ROOT,
        ok.clone(),
        vec![ok.clone(), ok.clone(), ok.clone()],
    );
    assert!(order_some
        .borrow()
        .iter()
        .any(|l| l.contains("preferences.json")));
}

#[test]
fn branch_make_directory_throw() {
    // JS :639 + :656-658 — the makeDirectory rejection rides the
    // catch: the VERBATIM template + mod.id + the stringified
    // detail; NEVER-THROWS (the port returns ()).
    let order = RefCell::new(Vec::new());
    run_install(
        &order,
        MOD_ID,
        STYLE_URL,
        README_URL,
        Some(PREFS_URL),
        ROOT,
        Err("EACCES".to_string()),
        vec![],
    );
    assert_eq!(
        *order.borrow(),
        vec![
            format!("join:{ROOT}/{MOD_ID}"),
            format!("make_dir:{MOD_PATH}"),
            format!("error:[ZenMods]: Error installing mod|{MOD_ID}|EACCES"),
        ]
    );
}

#[test]
fn branch_download_guard_throw_stops_the_sequence() {
    // JS :641-648 + :656-658 — the style download GUARD-THROWS
    // (the Q2016 non-HTTPS Error escapes the download seam) — the
    // catch owns it; the readme/preferences legs NEVER run.
    let order = RefCell::new(Vec::new());
    run_install(
        &order,
        MOD_ID,
        STYLE_URL,
        README_URL,
        Some(PREFS_URL),
        ROOT,
        Ok(()),
        vec![Err(
            "[ZenMods]: Refusing non-HTTPS mod asset URL: https://evil.example/a.css".to_string(),
        )],
    );
    assert_eq!(
        *order.borrow(),
        vec![
            format!("join:{ROOT}/{MOD_ID}"),
            format!("make_dir:{MOD_PATH}"),
            format!("join:{MOD_PATH}/chrome.css"),
            format!("download:{STYLE_URL}:{MOD_PATH}/chrome.css"),
            format!("error:[ZenMods]: Error installing mod|{MOD_ID}|[ZenMods]: Refusing non-HTTPS mod asset URL: https://evil.example/a.css"),
        ]
    );
}

#[test]
fn branch_readme_throw_skips_preferences() {
    // JS :645-655 — the readme download throws — the catch owns
    // it; the guarded preferences leg NEVER runs (the sequence
    // stops at the throw).
    let order = RefCell::new(Vec::new());
    run_install(
        &order,
        MOD_ID,
        STYLE_URL,
        README_URL,
        Some(PREFS_URL),
        ROOT,
        Ok(()),
        vec![Ok(()), Err("EIO".to_string())],
    );
    assert_eq!(
        *order.borrow(),
        vec![
            format!("join:{ROOT}/{MOD_ID}"),
            format!("make_dir:{MOD_PATH}"),
            format!("join:{MOD_PATH}/chrome.css"),
            format!("download:{STYLE_URL}:{MOD_PATH}/chrome.css"),
            format!("join:{MOD_PATH}/readme.md"),
            format!("download:{README_URL}:{MOD_PATH}/readme.md"),
            format!("error:[ZenMods]: Error installing mod|{MOD_ID}|EIO"),
        ]
    );
}

#[test]
fn branch_never_throws_shape() {
    // JS :637/:656-658 — the NEVER-THROWS shape (the CONVENTIONS
    // §9 line, B202): EVERY failure path returns () WITHOUT a
    // panic — the catch owns all (the assertions above pin the
    // legs; this test pins the absence of ANY leg beyond the
    // catch log when the whole sequence succeeds).
    let order = RefCell::new(Vec::new());
    let ok = Ok(());
    run_install(
        &order,
        MOD_ID,
        STYLE_URL,
        README_URL,
        Some(PREFS_URL),
        ROOT,
        ok.clone(),
        vec![ok.clone(), ok.clone(), ok.clone()],
    );
    let legs = order.borrow();
    assert!(!legs.iter().any(|l| l.starts_with("error:")));
    assert_eq!(legs.len(), 8);
}
