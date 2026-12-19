// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B376 (2026-12-20): backs queue Q2306 shareFolder — original
// ZenShareManager.mjs:83-88; Q2307 shareSplitView — :90-100;
// Q2312 showCreateError — :176-190; Q2338 importGradientColor
// — :783-789. Ground truth: probe b376_probe.js 27/27 (pins
// F1-F6, S1-S7, E1-E7, G1-G5). The share family shares this
// bin (the delegation-chain cluster — one module). C/E stand-ins
// are String (the host owns the color + error types).
#![forbid(unsafe_code)]

use rewritten_rust::zen::share::serialize_ops::SerializedTab;
use rewritten_rust::zen::share::serialize_ops::SplitGroupTab;
use rewritten_rust::zen::share::share_ops::import_gradient_color;
use rewritten_rust::zen::share::share_ops::share_folder;
use rewritten_rust::zen::share::share_ops::share_split_view;
use rewritten_rust::zen::share::share_ops::show_create_error;
use std::cell::RefCell;

// --- shareFolder (Q2306, :83-88) ---

/// F1: is_zen_folder false — the guard fires: NO legs at all.
#[test]
fn folder_guard_no_legs() {
    let items = RefCell::new(0usize);
    let copy = RefCell::new(0usize);
    {
        let items = &items;
        let copy = &copy;
        share_folder(
            7,
            false,
            None,
            |_f, _p| {
                *items.borrow_mut() += 1;
                Vec::new()
            },
            |_item| *copy.borrow_mut() += 1,
        );
    }
    assert_eq!((*items.borrow(), *copy.borrow()), (0, 0));
}

/// F2: serialize_items fires with (folder, false) — the
/// VERBATIM false literal (the {pinned: false} content).
#[test]
fn folder_items_false_literal() {
    let seen: RefCell<Vec<(u64, bool)>> = RefCell::new(Vec::new());
    {
        let seen = &seen;
        share_folder(
            7,
            true,
            Some("lbl".to_string()),
            |f, p| {
                seen.borrow_mut().push((f, p));
                Vec::new()
            },
            |_item| {},
        );
    }
    assert_eq!(*seen.borrow(), vec![(7u64, false)]);
}

/// F3: label None — «Folder» fallback (the delegated
/// truthiness — the B233 contract witness).
#[test]
fn folder_label_fallback() {
    let names: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let names = &names;
        share_folder(
            7,
            true,
            None,
            |_f, _p| Vec::new(),
            |item| names.borrow_mut().push(item.name.clone()),
        );
    }
    assert_eq!(*names.borrow(), vec!["Folder".to_string()]);
}

/// F4: label «MyFolder» — rides through (delegation witness).
#[test]
fn folder_label_rides() {
    let names: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let names = &names;
        share_folder(
            7,
            true,
            Some("MyFolder".to_string()),
            |_f, _p| Vec::new(),
            |item| names.borrow_mut().push(item.name.clone()),
        );
    }
    assert_eq!(*names.borrow(), vec!["MyFolder".to_string()]);
}

/// F5: create_and_copy_link receives the folder item —
/// EXACTLY ONCE (kind folder).
#[test]
fn folder_copy_link_once() {
    let kinds: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let kinds = &kinds;
        share_folder(
            7,
            true,
            Some("l".to_string()),
            |_f, _p| Vec::new(),
            |item| kinds.borrow_mut().push(item.kind.to_string()),
        );
    }
    assert_eq!(*kinds.borrow(), vec!["folder".to_string()]);
}

/// F6: order — serialize (the items leg) BEFORE the copy link
/// (JS statement order: serializeFolder is the createAndCopyLink
/// argument).
#[test]
fn folder_serialize_before_copy() {
    let order: RefCell<Vec<usize>> = RefCell::new(Vec::new());
    {
        let order = &order;
        share_folder(
            7,
            true,
            Some("l".to_string()),
            |_f, _p| {
                order.borrow_mut().push(1);
                Vec::new()
            },
            |_item| order.borrow_mut().push(2),
        );
    }
    assert_eq!(*order.borrow(), vec![1, 2]);
}

/// F7: serialize_items fires EXACTLY ONCE (single delegation).
#[test]
fn folder_items_once() {
    let items = RefCell::new(0usize);
    {
        let items = &items;
        share_folder(
            7,
            true,
            None,
            |_f, _p| {
                *items.borrow_mut() += 1;
                Vec::new()
            },
            |_item| {},
        );
    }
    assert_eq!(*items.borrow(), 1);
}

// --- shareSplitView (Q2307, :90-100) ---

/// S1: group None — EARLY return: NO leg runs (the attribute
/// read never happens — optional chaining short-circuit).
#[test]
fn split_null_group_no_legs() {
    let attr = RefCell::new(0usize);
    let copy = RefCell::new(0usize);
    {
        let attr = &attr;
        let copy = &copy;
        share_split_view(
            None,
            |_h, _a| {
                *attr.borrow_mut() += 1;
                true
            },
            Vec::new(),
            8,
            |_h, _p| None,
            |_item| *copy.borrow_mut() += 1,
            |_c, _m| "err".to_string(),
            |_e| {},
        );
    }
    assert_eq!((*attr.borrow(), *copy.borrow()), (0, 0));
}

/// S2: attribute false — early return (the delegate NEVER
/// runs: serialize_tab silent).
#[test]
fn split_attr_false_early() {
    let tabs = RefCell::new(0usize);
    {
        let tabs = &tabs;
        share_split_view(
            Some(5),
            |_h, _a| false,
            vec![
                SplitGroupTab {
                    handle: 1,
                    pinned: false,
                },
                SplitGroupTab {
                    handle: 2,
                    pinned: false,
                },
            ],
            8,
            |_h, _p| {
                *tabs.borrow_mut() += 1;
                None
            },
            |_item| {},
            |_c, _m| "err".to_string(),
            |_e| {},
        );
    }
    assert_eq!(*tabs.borrow(), 0);
}

/// S3: attribute true + 2 kept tabs — item Some → copy link
/// fires with the splitView item; error legs SILENT.
#[test]
fn split_two_tabs_copy() {
    let kinds: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let errs = RefCell::new(0usize);
    {
        let kinds = &kinds;
        let errs = &errs;
        share_split_view(
            Some(5),
            |_h, a| a == "split-view-group",
            vec![
                SplitGroupTab {
                    handle: 1,
                    pinned: false,
                },
                SplitGroupTab {
                    handle: 2,
                    pinned: true,
                },
            ],
            8,
            |h, p| {
                Some(SerializedTab {
                    kind: "tab",
                    url: "u".to_string(),
                    label: None,
                    image: None,
                    is_pinned: p,
                })
            },
            |item| kinds.borrow_mut().push(item.kind.to_string()),
            |_c, _m| {
                *errs.borrow_mut() += 1;
                "err".to_string()
            },
            |_e| *errs.borrow_mut() += 1,
        );
    }
    assert_eq!(*kinds.borrow(), vec!["splitView".to_string()]);
    assert_eq!(*errs.borrow(), 0);
}

/// S4: kept < 2 (one tab) — item null → error leg:
/// new_share_error("empty", "nothing to share") VERBATIM +
/// show_create_error; copy link SILENT.
#[test]
fn split_one_tab_error_leg() {
    let ne_args: RefCell<Vec<(String, String)>> = RefCell::new(Vec::new());
    let shown: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let copy = RefCell::new(0usize);
    {
        let ne_args = &ne_args;
        let shown = &shown;
        let copy = &copy;
        share_split_view(
            Some(5),
            |_h, a| a == "split-view-group",
            vec![SplitGroupTab {
                handle: 1,
                pinned: false,
            }],
            8,
            |_h, _p| None,
            |_item| *copy.borrow_mut() += 1,
            |c, m| {
                ne_args.borrow_mut().push((c.to_string(), m.to_string()));
                format!("{c}:{m}")
            },
            |e| shown.borrow_mut().push(e),
        );
    }
    assert_eq!(
        *ne_args.borrow(),
        vec![("empty".to_string(), "nothing to share".to_string())]
    );
    assert_eq!(*shown.borrow(), vec!["empty:nothing to share".to_string()]);
    assert_eq!(*copy.borrow(), 0);
}

/// S5: EMPTY tabs — item null → error branch (nothing to
/// share).
#[test]
fn split_empty_tabs_error() {
    let errs = RefCell::new(0usize);
    {
        let errs = &errs;
        share_split_view(
            Some(5),
            |_h, a| a == "split-view-group",
            Vec::new(),
            8,
            |_h, _p| None,
            |_item| {},
            |_c, _m| "err".to_string(),
            |_e| *errs.borrow_mut() += 1,
        );
    }
    assert_eq!(*errs.borrow(), 1);
}

/// S6: the guard literal «split-view-group» rides EXACTLY (the
/// B314 precedent — literal IN port).
#[test]
fn split_guard_literal() {
    let attrs: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let attrs = &attrs;
        share_split_view(
            Some(5),
            |_h, a| {
                attrs.borrow_mut().push(a.to_string());
                false
            },
            Vec::new(),
            8,
            |_h, _p| None,
            |_item| {},
            |_c, _m| "err".to_string(),
            |_e| {},
        );
    }
    assert_eq!(*attrs.borrow(), vec!["split-view-group".to_string()]);
}

/// S7: the zen-empty-tab filter — an empty tab is dropped
/// BEFORE serialize_tab (the delegate filter order).
#[test]
fn split_empty_tab_filtered() {
    let seen: RefCell<Vec<u64>> = RefCell::new(Vec::new());
    {
        let seen = &seen;
        share_split_view(
            Some(5),
            |h, a| {
                if a == "split-view-group" {
                    return true;
                }
                a == "zen-empty-tab" && h == 1
            },
            vec![
                SplitGroupTab {
                    handle: 1,
                    pinned: false,
                },
                SplitGroupTab {
                    handle: 2,
                    pinned: false,
                },
            ],
            8,
            |h, _p| {
                seen.borrow_mut().push(h);
                Some(SerializedTab {
                    kind: "tab",
                    url: "u".to_string(),
                    label: None,
                    image: None,
                    is_pinned: false,
                })
            },
            |_item| {},
            |_c, _m| "err".to_string(),
            |_e| {},
        );
    }
    assert_eq!(*seen.borrow(), vec![2u64]);
}

/// S8: max_tabs slice — 3 kept tabs, max_tabs 2 → the item
/// carries 2 (the delegate slice clamp — B233 contract).
#[test]
fn split_max_tabs_slice() {
    let counts: RefCell<Vec<usize>> = RefCell::new(Vec::new());
    {
        let counts = &counts;
        share_split_view(
            Some(5),
            |_h, a| a == "split-view-group",
            vec![
                SplitGroupTab {
                    handle: 1,
                    pinned: false,
                },
                SplitGroupTab {
                    handle: 2,
                    pinned: false,
                },
                SplitGroupTab {
                    handle: 3,
                    pinned: false,
                },
            ],
            2,
            |_h, _p| {
                Some(SerializedTab {
                    kind: "tab",
                    url: "u".to_string(),
                    label: None,
                    image: None,
                    is_pinned: false,
                })
            },
            |item| counts.borrow_mut().push(item.tabs.len()),
            |_c, _m| "err".to_string(),
            |_e| {},
        );
    }
    assert_eq!(*counts.borrow(), vec![2usize]);
}

// --- showCreateError (Q2312, :176-190) ---

/// E1: console prefix VERBATIM + the error object rides.
#[test]
fn error_console_prefix() {
    let err = "empty".to_string();
    let prefix: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let rode: RefCell<Vec<bool>> = RefCell::new(Vec::new());
    {
        let prefix = &prefix;
        let rode = &rode;
        show_create_error(
            &err,
            |_e| Some("empty".to_string()),
            |p, e| {
                prefix.borrow_mut().push(p.to_string());
                rode.borrow_mut().push(e == &err);
            },
            |_t, _d, _timeout| {},
        );
    }
    assert_eq!(
        *prefix.borrow(),
        vec!["ZenShare: could not create share:".to_string()]
    );
    assert_eq!(*rode.borrow(), vec![true]);
}

/// E2: all five description arms VERBATIM (loop — one test).
#[test]
fn error_five_arms_verbatim() {
    let arms: Vec<(&str, &str)> = vec![
        ("auth", "zen-share-error-auth-description"),
        ("too-large", "zen-share-error-too-large-description"),
        ("rate-limited", "zen-share-error-rate-limited-description"),
        ("network", "zen-share-error-network-description"),
        ("empty", "zen-share-error-empty-description"),
    ];
    for (code, expected) in arms {
        let desc: RefCell<Vec<String>> = RefCell::new(Vec::new());
        {
            let desc = &desc;
            show_create_error(
                &code.to_string(),
                |_e| Some(code.to_string()),
                |_p, _e| {},
                |_t, d, _timeout| desc.borrow_mut().push(d.to_string()),
            );
        }
        assert_eq!(*desc.borrow(), vec![expected.to_string()], "arm {code}");
    }
}

/// E3: UNKNOWN code → fallback «zen-share-error-server-
/// description» (the || miss leg).
#[test]
fn error_unknown_fallback() {
    let desc: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let desc = &desc;
        show_create_error(
            &"bogus".to_string(),
            |_e| Some("bogus".to_string()),
            |_p, _e| {},
            |_t, d, _timeout| desc.borrow_mut().push(d.to_string()),
        );
    }
    assert_eq!(
        *desc.borrow(),
        vec!["zen-share-error-server-description".to_string()]
    );
}

/// E4: code None (undefined) → fallback (the || undefined leg).
#[test]
fn error_undefined_fallback() {
    let desc: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let desc = &desc;
        show_create_error(
            &"err".to_string(),
            |_e| None,
            |_p, _e| {},
            |_t, d, _timeout| desc.borrow_mut().push(d.to_string()),
        );
    }
    assert_eq!(
        *desc.borrow(),
        vec!["zen-share-error-server-description".to_string()]
    );
}

/// E5: showToast literals VERBATIM + timeout 6000.
#[test]
fn error_toast_verbatim() {
    let args: RefCell<Vec<(String, String, i64)>> = RefCell::new(Vec::new());
    {
        let args = &args;
        show_create_error(
            &"empty".to_string(),
            |_e| Some("empty".to_string()),
            |_p, _e| {},
            |t, d, timeout| {
                args.borrow_mut()
                    .push((t.to_string(), d.to_string(), timeout))
            },
        );
    }
    assert_eq!(
        *args.borrow(),
        vec![(
            "zen-share-error-toast".to_string(),
            "zen-share-error-empty-description".to_string(),
            6000i64
        )]
    );
}

/// E6: order — console BEFORE toast (JS statement order).
#[test]
fn error_console_before_toast() {
    let order: RefCell<Vec<usize>> = RefCell::new(Vec::new());
    {
        let order = &order;
        show_create_error(
            &"empty".to_string(),
            |_e| Some("empty".to_string()),
            |_p, _e| order.borrow_mut().push(1),
            |_t, _d, _timeout| order.borrow_mut().push(2),
        );
    }
    assert_eq!(*order.borrow(), vec![1, 2]);
}

/// E7: get_error_code fires EXACTLY ONCE (single lookup read).
#[test]
fn error_code_read_once() {
    let reads = RefCell::new(0usize);
    {
        let reads = &reads;
        show_create_error(
            &"empty".to_string(),
            |_e| {
                *reads.borrow_mut() += 1;
                Some("empty".to_string())
            },
            |_p, _e| {},
            |_t, _d, _timeout| {},
        );
    }
    assert_eq!(*reads.borrow(), 1);
}

// --- importGradientColor (Q2338, :783-789) ---

/// G1: is_custom false — IDENTITY: the same value rides back;
/// get_components NEVER runs; rebuild NEVER runs.
#[test]
fn gradient_identity_same_value() {
    let color = "orig".to_string();
    let comp = RefCell::new(0usize);
    let reb = RefCell::new(0usize);
    let out;
    {
        let comp = &comp;
        let reb = &reb;
        out = import_gradient_color(
            color.clone(),
            false,
            |_c| {
                *comp.borrow_mut() += 1;
                ["1".to_string(), "2".to_string(), "3".to_string()]
            },
            |c, _css| {
                *reb.borrow_mut() += 1;
                c
            },
        );
    }
    assert_eq!(out, "orig".to_string());
    assert_eq!((*comp.borrow(), *reb.borrow()), (0, 0));
}

/// G2: is_custom true — rebuild fires with (color,
/// "rgb(1, 2, 3)") — the template VERBATIM.
#[test]
fn gradient_rebuild_css() {
    let color = "orig".to_string();
    let css_seen: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let css_seen = &css_seen;
        let out = import_gradient_color(
            color,
            true,
            |_c| ["1".to_string(), "2".to_string(), "3".to_string()],
            |c, css| {
                css_seen.borrow_mut().push(css.clone());
                format!("{c}|{css}")
            },
        );
        assert_eq!(out, "orig|rgb(1, 2, 3)".to_string());
    }
    assert_eq!(*css_seen.borrow(), vec!["rgb(1, 2, 3)".to_string()]);
}

/// G3: the template VERBATIM — «rgb(» + r + «, » + g + «, » +
/// b + «)» (the B115 precedent — distinct components).
#[test]
fn gradient_template_verbatim() {
    let out = import_gradient_color(
        String::new(),
        true,
        |_c| ["10".to_string(), "20".to_string(), "30".to_string()],
        |_c, css| css,
    );
    assert_eq!(out, "rgb(10, 20, 30)".to_string());
}

/// G4: non-numeric components pass through verbatim (the ${}
/// stringification rides the host seam — strings in, strings
/// out).
#[test]
fn gradient_string_components() {
    let out = import_gradient_color(
        String::new(),
        true,
        |_c| ["a".to_string(), "b".to_string(), "c".to_string()],
        |_c, css| css,
    );
    assert_eq!(out, "rgb(a, b, c)".to_string());
}

/// G5: the custom-leg return REPLACES the value (the spread
/// stand-in: the rebuild result is the output).
#[test]
fn gradient_spread_replaces() {
    let out = import_gradient_color(
        "kind-grad".to_string(),
        true,
        |_c| ["1".to_string(), "2".to_string(), "3".to_string()],
        |c, css| format!("{c}|{css}"),
    );
    assert_eq!(out, "kind-grad|rgb(1, 2, 3)".to_string());
}

/// G6: the custom leg — get_components fires EXACTLY ONCE with
/// the color reference.
#[test]
fn gradient_components_once_custom() {
    let reads = RefCell::new(0usize);
    {
        let reads = &reads;
        let _out = import_gradient_color(
            "c".to_string(),
            true,
            |_c| {
                *reads.borrow_mut() += 1;
                ["1".to_string(), "2".to_string(), "3".to_string()]
            },
            |c, _css| c,
        );
    }
    assert_eq!(*reads.borrow(), 1);
}

/// G7: the identity leg — the moved value rides back UNTOUCHED
/// (no rebuild, no components — the same String).
#[test]
fn gradient_identity_untouched() {
    let out = import_gradient_color(
        "untouched".to_string(),
        false,
        |_c| ["0".to_string(), "0".to_string(), "0".to_string()],
        |c, _css| c,
    );
    assert_eq!(out, "untouched".to_string());
}
