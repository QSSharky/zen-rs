// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B375 (2026-12-20): backs queue Q2273 refreshShortcutRow —
// original ZenSettingsShortcuts.mjs:354-363; Q2285 removeShortcut
// — :611-617; Q2286 resetShortcut — :618-631; Q2288
// openExtensionShortcuts — :648-654. Ground truth: probe
// b375_probe.js 23/23 (pins R1-R5, M1-M5, X1-X7, O1-O5). The
// shortcut-action family shares this bin (the family-cluster
// precedent — one module, the #shortcutsWindow/lazy/buildShortcuts
// legs). W/S are opaque stand-ins (String — the host owns the
// window + shortcut types).
#![forbid(unsafe_code)]

use rewritten_rust::zen::settings::shortcuts_ops::open_extension_shortcuts;
use rewritten_rust::zen::settings::shortcuts_ops::refresh_shortcut_row;
use rewritten_rust::zen::settings::shortcuts_ops::remove_shortcut;
use rewritten_rust::zen::settings::shortcuts_ops::reset_shortcut;
use std::cell::RefCell;

// --- refreshShortcutRow (Q2273, :354-363) ---

/// R1: win null — getShortcut NEVER runs, update NEVER runs.
#[test]
fn refresh_null_window_no_legs() {
    let g = RefCell::new(0usize);
    let u = RefCell::new(0usize);
    {
        let g = &g;
        let u = &u;
        refresh_shortcut_row::<String, String>(
            None,
            "row-1",
            |_w, _r| {
                *g.borrow_mut() += 1;
                None
            },
            |_r, _s| {
                *u.borrow_mut() += 1;
            },
        );
    }
    assert_eq!(*g.borrow(), 0);
    assert_eq!(*u.borrow(), 0);
}

/// R2: win + Some(shortcut) — update fires with (row_id, Some).
#[test]
fn refresh_update_with_shortcut() {
    let win = "win1".to_string();
    let upd: RefCell<Vec<(String, Option<String>)>> = RefCell::new(Vec::new());
    {
        let upd = &upd;
        refresh_shortcut_row(
            Some(&win),
            "row-7",
            |w, r| Some(format!("{w}:{r}:sc")),
            |r, s| upd.borrow_mut().push((r.to_string(), s.map(|x| x))),
        );
    }
    assert_eq!(
        *upd.borrow(),
        vec![("row-7".to_string(), Some("win1:row-7:sc".to_string()))]
    );
}

/// R3: win + getShortcut answers None — update STILL fires
/// with the None (the :359-361 direct arg-pass — faithfulness).
#[test]
fn refresh_null_result_still_updates() {
    let win = "win1".to_string();
    let upd: RefCell<Vec<(String, Option<String>)>> = RefCell::new(Vec::new());
    {
        let upd = &upd;
        refresh_shortcut_row(
            Some(&win),
            "row-7",
            |_w, _r| None,
            |r, s| upd.borrow_mut().push((r.to_string(), s)),
        );
    }
    assert_eq!(*upd.borrow(), vec![("row-7".to_string(), None)]);
}

/// R4: the row_id rides to getShortcut (the dataset.id arg).
#[test]
fn refresh_row_id_to_get_shortcut() {
    let win = "win1".to_string();
    let seen: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let seen = &seen;
        refresh_shortcut_row::<String, String>(
            Some(&win),
            "row-9",
            |_w, r| {
                seen.borrow_mut().push(r.to_string());
                None
            },
            |_r, _s| {},
        );
    }
    assert_eq!(*seen.borrow(), vec!["row-9".to_string()]);
}

/// R5: getShortcut receives the win ITSELF (identity pass).
#[test]
fn refresh_win_identity_to_get_shortcut() {
    let win = "win-5".to_string();
    let seen: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let seen = &seen;
        refresh_shortcut_row::<String, String>(
            Some(&win),
            "r",
            |w, _r| {
                seen.borrow_mut().push(w.clone());
                None
            },
            |_r, _s| {},
        );
    }
    assert_eq!(*seen.borrow(), vec!["win-5".to_string()]);
}

/// The update seam receives the row_id (the settings primitive
/// convention — the host maps id -> element if needed).
#[test]
fn refresh_row_id_to_update() {
    let win = "win1".to_string();
    let seen: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let seen = &seen;
        refresh_shortcut_row::<String, String>(
            Some(&win),
            "row-3",
            |_w, _r| Some("sc".to_string()),
            |r, _s| seen.borrow_mut().push(r.to_string()),
        );
    }
    assert_eq!(*seen.borrow(), vec!["row-3".to_string()]);
}

/// getShortcut fires EXACTLY ONCE per call (the :360 single read).
#[test]
fn refresh_get_called_once() {
    let win = "win1".to_string();
    let g = RefCell::new(0usize);
    {
        let g = &g;
        refresh_shortcut_row::<String, String>(
            Some(&win),
            "r",
            |_w, _r| {
                *g.borrow_mut() += 1;
                None
            },
            |_r, _s| {},
        );
    }
    assert_eq!(*g.borrow(), 1);
}

// --- removeShortcut (Q2285, :611-617) ---

/// M1: id truthy — clearKey THEN build (the :613-614 order).
#[test]
fn remove_truthy_id_clears_then_builds() {
    let calls: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let calls = &calls;
        remove_shortcut(
            "sc-1",
            |_id| calls.borrow_mut().push("clear".to_string()),
            || calls.borrow_mut().push("build".to_string()),
        );
    }
    assert_eq!(
        *calls.borrow(),
        vec!["clear".to_string(), "build".to_string()]
    );
}

/// M2: id EMPTY STRING — falsy (:612) — BOTH legs skip.
#[test]
fn remove_empty_id_skips() {
    let c = RefCell::new(0usize);
    let b = RefCell::new(0usize);
    {
        let c = &c;
        let b = &b;
        remove_shortcut("", |_| *c.borrow_mut() += 1, || *b.borrow_mut() += 1);
    }
    assert_eq!(*c.borrow(), 0);
    assert_eq!(*b.borrow(), 0);
}

/// M5: clearKey receives the id (arg capture).
#[test]
fn remove_id_to_clear_key() {
    let seen: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let seen = &seen;
        remove_shortcut("sc-3", |id| seen.borrow_mut().push(id.to_string()), || {});
    }
    assert_eq!(*seen.borrow(), vec!["sc-3".to_string()]);
}

/// M4: the await rides on the seam — the sync order is the
/// statement order (clear → build), no promise interleaving.
#[test]
fn remove_sync_order_witness() {
    let order: RefCell<Vec<usize>> = RefCell::new(Vec::new());
    {
        let order = &order;
        remove_shortcut(
            "sc-2",
            |_| order.borrow_mut().push(1),
            || order.borrow_mut().push(2),
        );
    }
    assert_eq!(*order.borrow(), vec![1, 2]);
}

/// build fires EXACTLY ONCE per truthy call.
#[test]
fn remove_build_fires_once() {
    let b = RefCell::new(0usize);
    {
        let b = &b;
        remove_shortcut("sc-4", |_| {}, || *b.borrow_mut() += 1);
    }
    assert_eq!(*b.borrow(), 1);
}

/// clearKey fires EXACTLY ONCE per truthy call.
#[test]
fn remove_clear_fires_once() {
    let c = RefCell::new(0usize);
    {
        let c = &c;
        remove_shortcut("sc-5", |_| *c.borrow_mut() += 1, || {});
    }
    assert_eq!(*c.borrow(), 1);
}

/// A single-character id is truthy — both legs fire.
#[test]
fn remove_single_char_id_fires() {
    let c = RefCell::new(0usize);
    let b = RefCell::new(0usize);
    {
        let c = &c;
        let b = &b;
        remove_shortcut("x", |_| *c.borrow_mut() += 1, || *b.borrow_mut() += 1);
    }
    assert_eq!((*c.borrow(), *b.borrow()), (1, 1));
}

// --- resetShortcut (Q2286, :618-631) ---

/// X1: win null — EARLY return (:619-622): NO leg runs.
#[test]
fn reset_null_window_early_return() {
    let g = RefCell::new(0usize);
    let r = RefCell::new(0usize);
    let k = RefCell::new(0usize);
    let b = RefCell::new(0usize);
    {
        let g = &g;
        let r = &r;
        let k = &k;
        let b = &b;
        reset_shortcut::<String, String>(
            None,
            "sc-1",
            |_w, _id| {
                *g.borrow_mut() += 1;
                None
            },
            |_id, _s| {
                *r.borrow_mut() += 1;
                false
            },
            |_| *k.borrow_mut() += 1,
            || *b.borrow_mut() += 1,
        );
    }
    assert_eq!(
        (*g.borrow(), *r.borrow(), *k.borrow(), *b.borrow()),
        (0, 0, 0, 0)
    );
}

/// X2: shortcut NULL — !shortcut TRUE → resolve SHORT-CIRCUITED
/// (never runs); resetKey FIRES; build fires.
#[test]
fn reset_null_shortcut_resets_no_resolve() {
    let win = "win1".to_string();
    let resolved = RefCell::new(0usize);
    let k = RefCell::new(0usize);
    let b = RefCell::new(0usize);
    {
        let resolved = &resolved;
        let k = &k;
        let b = &b;
        reset_shortcut(
            Some(&win),
            "sc-1",
            |_w, _id| -> Option<String> { None },
            |_id, _s| {
                *resolved.borrow_mut() += 1;
                true
            },
            |_| *k.borrow_mut() += 1,
            || *b.borrow_mut() += 1,
        );
    }
    assert_eq!(*resolved.borrow(), 0);
    assert_eq!(*k.borrow(), 1);
    assert_eq!(*b.borrow(), 1);
}

/// X3: shortcut + resolve TRUE — resetKey fires + build.
#[test]
fn reset_conflict_true_resets() {
    let win = "win1".to_string();
    let k = RefCell::new(0usize);
    let b = RefCell::new(0usize);
    {
        let k = &k;
        let b = &b;
        reset_shortcut(
            Some(&win),
            "sc-1",
            |_w, _id| Some("def".to_string()),
            |_id, _s| true,
            |_| *k.borrow_mut() += 1,
            || *b.borrow_mut() += 1,
        );
    }
    assert_eq!((*k.borrow(), *b.borrow()), (1, 1));
}

/// X4: shortcut + resolve FALSE — resetKey does NOT fire; build
/// STILL fires (the :630 await is OUTSIDE the if).
#[test]
fn reset_conflict_false_no_reset_builds() {
    let win = "win1".to_string();
    let k = RefCell::new(0usize);
    let b = RefCell::new(0usize);
    {
        let k = &k;
        let b = &b;
        reset_shortcut(
            Some(&win),
            "sc-1",
            |_w, _id| Some("def".to_string()),
            |_id, _s| false,
            |_| *k.borrow_mut() += 1,
            || *b.borrow_mut() += 1,
        );
    }
    assert_eq!((*k.borrow(), *b.borrow()), (0, 1));
}

/// X6: resolve receives (id, shortcut) — arg capture.
#[test]
fn reset_resolve_args() {
    let win = "win1".to_string();
    let args: RefCell<Vec<(String, String)>> = RefCell::new(Vec::new());
    {
        let args = &args;
        reset_shortcut(
            Some(&win),
            "sc-9",
            |_w, _id| Some("def-sc".to_string()),
            |id, s| {
                args.borrow_mut().push((id.to_string(), s.clone()));
                false
            },
            |_| {},
            || {},
        );
    }
    assert_eq!(
        *args.borrow(),
        vec![("sc-9".to_string(), "def-sc".to_string())]
    );
}

/// X7: order — get_default → resolve → resetKey → build.
#[test]
fn reset_full_order() {
    let win = "win1".to_string();
    let calls: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let calls = &calls;
        reset_shortcut(
            Some(&win),
            "sc-1",
            |_w, _id| {
                calls.borrow_mut().push("get".to_string());
                Some("def".to_string())
            },
            |_id, _s| {
                calls.borrow_mut().push("resolve".to_string());
                true
            },
            |_| calls.borrow_mut().push("reset".to_string()),
            || calls.borrow_mut().push("build".to_string()),
        );
    }
    assert_eq!(
        *calls.borrow(),
        vec![
            "get".to_string(),
            "resolve".to_string(),
            "reset".to_string(),
            "build".to_string()
        ]
    );
}

/// X8: get_default receives (win, id) — arg capture.
#[test]
fn reset_get_default_args() {
    let win = "win1".to_string();
    let args: RefCell<Vec<(String, String)>> = RefCell::new(Vec::new());
    {
        let args = &args;
        reset_shortcut(
            Some(&win),
            "sc-2",
            |w, id| -> Option<String> {
                args.borrow_mut().push((w.clone(), id.to_string()));
                None
            },
            |_id, _s| true,
            |_| {},
            || {},
        );
    }
    assert_eq!(
        *args.borrow(),
        vec![("win1".to_string(), "sc-2".to_string())]
    );
}

/// X5: build is UNCONDITIONAL after the win guard — fires in
/// BOTH the resolve-true and resolve-false branches.
#[test]
fn reset_build_unconditional_both_branches() {
    let win = "win1".to_string();
    let b_true = RefCell::new(0usize);
    let b_false = RefCell::new(0usize);
    {
        let b_true = &b_true;
        reset_shortcut(
            Some(&win),
            "sc-1",
            |_w, _id| Some("def".to_string()),
            |_id, _s| true,
            |_| {},
            || *b_true.borrow_mut() += 1,
        );
    }
    {
        let b_false = &b_false;
        reset_shortcut(
            Some(&win),
            "sc-1",
            |_w, _id| Some("def".to_string()),
            |_id, _s| false,
            |_| {},
            || *b_false.borrow_mut() += 1,
        );
    }
    assert_eq!((*b_true.borrow(), *b_false.borrow()), (1, 1));
}

// --- openExtensionShortcuts (Q2288, :648-654) ---

/// O1: win null — NOTHING (both legs skip).
#[test]
fn open_null_window_no_legs() {
    let f = RefCell::new(0usize);
    let o = RefCell::new(0usize);
    {
        let f = &f;
        let o = &o;
        open_extension_shortcuts::<String>(
            None,
            |_w| *f.borrow_mut() += 1,
            |_w, _l| *o.borrow_mut() += 1,
        );
    }
    assert_eq!((*f.borrow(), *o.borrow()), (0, 0));
}

/// O2: win — focus BEFORE openAddonsMgr (the :651-652 order).
#[test]
fn open_focus_before_addons() {
    let win = "win1".to_string();
    let calls: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let calls = &calls;
        open_extension_shortcuts(
            Some(&win),
            |_w| calls.borrow_mut().push("focus".to_string()),
            |_w, _l| calls.borrow_mut().push("open".to_string()),
        );
    }
    assert_eq!(
        *calls.borrow(),
        vec!["focus".to_string(), "open".to_string()]
    );
}

/// O3: the literal "addons://shortcuts/shortcuts" VERBATIM
/// (the :652 arg — B115 capture).
#[test]
fn open_literal_verbatim() {
    let win = "win1".to_string();
    let seen: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let seen = &seen;
        open_extension_shortcuts::<String>(
            Some(&win),
            |_| {},
            |_w, l| seen.borrow_mut().push(l.to_string()),
        );
    }
    assert_eq!(
        *seen.borrow(),
        vec!["addons://shortcuts/shortcuts".to_string()]
    );
}

/// O4: focus receives the win ITSELF (identity pass).
#[test]
fn open_win_to_focus() {
    let win = "win-5".to_string();
    let seen: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let seen = &seen;
        open_extension_shortcuts(
            Some(&win),
            |w| seen.borrow_mut().push(w.clone()),
            |_w, _l| {},
        );
    }
    assert_eq!(*seen.borrow(), vec!["win-5".to_string()]);
}

/// O5: openAddonsMgr receives the win (the BrowserAddonUI leg —
/// host seam carries the win).
#[test]
fn open_win_to_addons_mgr() {
    let win = "win-6".to_string();
    let seen: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let seen = &seen;
        open_extension_shortcuts(
            Some(&win),
            |_| {},
            |w, _l| seen.borrow_mut().push(w.clone()),
        );
    }
    assert_eq!(*seen.borrow(), vec!["win-6".to_string()]);
}

/// Each seam fires EXACTLY ONCE per win-present call.
#[test]
fn open_single_calls_each_seam() {
    let win = "win1".to_string();
    let f = RefCell::new(0usize);
    let o = RefCell::new(0usize);
    {
        let f = &f;
        let o = &o;
        open_extension_shortcuts(
            Some(&win),
            |_| *f.borrow_mut() += 1,
            |_w, _l| *o.borrow_mut() += 1,
        );
    }
    assert_eq!((*f.borrow(), *o.borrow()), (1, 1));
}

/// BOTH legs receive the SAME win (identity consistency — the
/// :651-652 legs read the same #shortcutsWindow).
#[test]
fn open_same_win_to_both_legs() {
    let win = "win-9".to_string();
    let fw: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let ow: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let fw = &fw;
        let ow = &ow;
        open_extension_shortcuts(
            Some(&win),
            |w| fw.borrow_mut().push(w.clone()),
            |w, _l| ow.borrow_mut().push(w.clone()),
        );
    }
    assert_eq!(*fw.borrow(), *ow.borrow());
    assert_eq!(*fw.borrow(), vec!["win-9".to_string()]);
}
