// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get options()` —
// `src/zen/live-folders/providers/GithubLiveFolder.sys.mjs:318-374`
// (Q1881 — size 57): the GitHub live-folder settings menu.
// Citation: GithubLiveFolder.sys.mjs:318 — the queue row Q1881
// (own line, exact, no range). Decision B7 (morning review
// 2026-12-20): NON-FLAT export (the `options` glob-collision trio
// Q1831/Q1893/Q1881 — access via the full module path), the
// serde_json::Value menu carrier (BTreeMap key-order differential
// RECORDED), the localeCompare seam (host-side sorting) + the
// Set-union insertion-order. Pins from probe b398_probe.js OP1-OP14
// (Node host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::live_folders::github_provider::options;
use serde_json::Value;
use std::cell::Cell;

// --- harness ---------------------------------------------------------------

/// The deterministic codepoint comparator (the probe detSort twin —
/// the host-side localeCompare stand-in; ASCII repos — code-unit
/// order = codepoint order).
fn det_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.cmp(b)
}

/// The default sort seam (deterministic codepoint sort).
fn det_seam(list: &[String]) -> Vec<String> {
    let mut v = list.to_vec();
    v.sort_by(|a, b| det_cmp(a, b));
    v
}

/// The REVERSE sort seam (the probe OP3 twin — proves the port
/// NEVER sorts itself: the output order = the seam-output).
fn rev_seam(list: &[String]) -> Vec<String> {
    let mut v = list.to_vec();
    v.sort_by(|a, b| det_cmp(b, a));
    v
}

fn s(x: &str) -> String {
    x.to_string()
}

fn run(
    folder_type: &str,
    author_me: Option<bool>,
    assigned_me: Option<bool>,
    review_requested: Option<bool>,
    include_drafts: Option<bool>,
    repos: &[&str],
    repo_excludes: &[&str],
) -> Vec<Value> {
    let repos: Vec<String> = repos.iter().map(|r| s(r)).collect();
    let repo_excludes: Vec<String> = repo_excludes.iter().map(|r| s(r)).collect();
    options(
        folder_type,
        author_me,
        assigned_me,
        review_requested,
        include_drafts,
        &repos,
        &repo_excludes,
        det_seam,
    )
}

/// The checkbox entries of the filter leg (the `options` array minus
/// the separator/note legs).
fn checkboxes(filter: &Value) -> Vec<&Value> {
    filter
        .get("options")
        .and_then(Value::as_array)
        .expect("filter options leg is an array")
        .iter()
        .filter(|o| o.get("type").and_then(Value::as_str) == Some("checkbox"))
        .collect()
}

fn str_at(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .expect("string member")
        .to_string()
}

fn bool_at(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).expect("boolean member")
}

// --- the IN-TEST reference (an independent model of the JS body) ---

fn ref_options(
    folder_type: &str,
    author_me: Option<bool>,
    assigned_me: Option<bool>,
    review_requested: Option<bool>,
    include_drafts: Option<bool>,
    repos: &[String],
    repo_excludes: &[String],
) -> Vec<Value> {
    // The union — receiver-first + contains-dedup (the Set.union
    // insertion-order, written HERE independently).
    let mut union: Vec<String> = Vec::new();
    for r in repos {
        if !union.iter().any(|u| u == r) {
            union.push(r.clone());
        }
    }
    for r in repo_excludes {
        if !union.iter().any(|u| u == r) {
            union.push(r.clone());
        }
    }
    union.sort_by(|a, b| det_cmp(a, b));
    let mut repo_options: Vec<Value> = Vec::new();
    for r in &union {
        let mut entry = serde_json::Map::new();
        entry.insert(
            "l10nId".into(),
            Value::String("zen-live-folder-github-option-repo".into()),
        );
        entry.insert(
            "l10nArgs".into(),
            Value::Object(
                std::iter::once(("repo".to_string(), Value::String(r.clone()))).collect(),
            ),
        );
        entry.insert("key".into(), Value::String("repoExclude".into()));
        entry.insert("value".into(), Value::String(r.clone()));
        entry.insert("type".into(), Value::String("checkbox".into()));
        entry.insert(
            "checked".into(),
            Value::Bool(!repo_excludes.iter().any(|e| e == r)),
        );
        repo_options.push(Value::Object(entry));
    }
    if !repo_options.is_empty() {
        repo_options.push(Value::Object(
            std::iter::once(("type".to_string(), Value::String("separator".into()))).collect(),
        ));
    }
    repo_options.push(Value::Object(
        [
            (
                "l10nId".to_string(),
                Value::String("zen-live-folder-github-option-repo-list-note".into()),
            ),
            ("disabled".to_string(), Value::Bool(true)),
        ]
        .into_iter()
        .collect(),
    ));
    let disabled = repo_options.len() < 4;
    let mut top = Vec::new();
    for (id, key, checked, hidden) in [
        (
            "zen-live-folder-github-option-author-self",
            "authorMe",
            author_me.unwrap_or(false),
            None,
        ),
        (
            "zen-live-folder-github-option-assigned-self",
            "assignedMe",
            assigned_me.unwrap_or(true),
            None,
        ),
        (
            "zen-live-folder-github-option-review-requested",
            "reviewRequested",
            review_requested.unwrap_or(false),
            Some(folder_type == "issues"),
        ),
        (
            "zen-live-folder-github-option-include-drafts",
            "includeDrafts",
            include_drafts.unwrap_or(true),
            Some(folder_type != "pull-requests"),
        ),
    ] {
        let mut e = serde_json::Map::new();
        e.insert("l10nId".into(), Value::String(id.into()));
        e.insert("key".into(), Value::String(key.into()));
        e.insert("checked".into(), Value::Bool(checked));
        if let Some(h) = hidden {
            e.insert("hidden".into(), Value::Bool(h));
        }
        top.push(Value::Object(e));
    }
    top.push(Value::Object(
        std::iter::once(("type".to_string(), Value::String("separator".into()))).collect(),
    ));
    let mut filter = serde_json::Map::new();
    filter.insert(
        "l10nId".into(),
        Value::String("zen-live-folder-github-option-repo-filter".into()),
    );
    filter.insert("key".into(), Value::String("repoExclude".into()));
    filter.insert("options".into(), Value::Array(repo_options));
    filter.insert("disabled".into(), Value::Bool(disabled));
    top.push(Value::Object(filter));
    top
}

fn ref_run(
    folder_type: &str,
    author_me: Option<bool>,
    assigned_me: Option<bool>,
    review_requested: Option<bool>,
    include_drafts: Option<bool>,
    repos: &[&str],
    repo_excludes: &[&str],
) -> Vec<Value> {
    ref_options(
        folder_type,
        author_me,
        assigned_me,
        review_requested,
        include_drafts,
        &repos.iter().map(|r| s(r)).collect::<Vec<String>>(),
        &repo_excludes.iter().map(|r| s(r)).collect::<Vec<String>>(),
    )
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_union_insertion_order() {
    // OP1/OP2: the union = repos FIRST (insertion order, dedup),
    // then the fresh repo_excludes — witnessed through the seam
    // capture (the port hands the seam the union).
    let repos = vec![s("zeta"), s("alpha")];
    let repo_excludes = vec![s("beta"), s("alpha")]; // alpha — дубликат
    let mut captured: Vec<String> = Vec::new();
    options(
        "issues",
        None,
        None,
        None,
        None,
        &repos,
        &repo_excludes,
        |list: &[String]| {
            captured = list.to_vec();
            det_seam(list)
        },
    );
    assert_eq!(captured, vec![s("zeta"), s("alpha"), s("beta")]);
}

#[test]
fn unit_seam_once_and_output_order() {
    // OP3 + the exactly-one-call pin: the REVERSE seam — the output
    // order = the seam-output (the port NEVER sorts itself); the
    // seam runs EXACTLY ONCE (the Cell counter).
    let calls = Cell::new(0);
    let out = options(
        "issues",
        None,
        None,
        None,
        None,
        &[s("b"), s("a"), s("c")],
        &[],
        |list: &[String]| {
            calls.set(calls.get() + 1);
            rev_seam(list)
        },
    );
    assert_eq!(calls.get(), 1);
    let values: Vec<String> = checkboxes(&out[5])
        .iter()
        .map(|o| str_at(o, "value"))
        .collect();
    assert_eq!(values, vec![s("c"), s("b"), s("a")]);
}

#[test]
fn unit_checked_legs() {
    // OP2/OP11: checked = !excluded.has(repo) against the ORIGINAL
    // excluded slice — repos-only TRUE; the intersection FALSE; the
    // excluded-only repo ENTERS the union (checked FALSE).
    let out = run(
        "issues",
        None,
        None,
        None,
        None,
        &["a", "shared"],
        &["shared", "excl"],
    );
    let cbs = checkboxes(&out[5]);
    let values: Vec<String> = cbs.iter().map(|o| str_at(o, "value")).collect();
    assert_eq!(values.len(), 3); // dedup: shared ОДИН раз
    for cb in &cbs {
        let v = str_at(cb, "value");
        let expected = v == "a";
        assert_eq!(bool_at(cb, "checked"), expected, "checked for {v}");
    }
    // excluded-only (empty repos):
    let out2 = run("issues", None, None, None, None, &[], &["excl-only"]);
    let cbs2 = checkboxes(&out2[5]);
    assert_eq!(cbs2.len(), 1);
    assert_eq!(str_at(cbs2[0], "value"), "excl-only");
    assert!(!bool_at(cbs2[0], "checked"));
}

#[test]
fn unit_empty_union_note_only() {
    // OP4: the empty union -> repoOptions = [note] ONLY (the
    // length-guard drops the separator); filter disabled = 1 < 4.
    let out = run("issues", None, None, None, None, &[], &[]);
    let opts = out[5]
        .get("options")
        .and_then(Value::as_array)
        .expect("options");
    assert_eq!(opts.len(), 1);
    assert_eq!(
        str_at(&opts[0], "l10nId"),
        "zen-live-folder-github-option-repo-list-note"
    );
    assert!(bool_at(&opts[0], "disabled"));
    assert!(bool_at(&out[5], "disabled"));
}

#[test]
fn unit_verbatim_four_boundary() {
    // OP5: the VERBATIM < 4 threshold — n=1 -> 3 entries (note +
    // checkbox + separator) DISABLED; n=2 -> 4 entries ENABLED.
    let d1 = run("issues", None, None, None, None, &["only"], &[]);
    let opts1 = d1[5]
        .get("options")
        .and_then(Value::as_array)
        .expect("options");
    assert_eq!(opts1.len(), 3);
    assert!(bool_at(&d1[5], "disabled"));
    let d2 = run("issues", None, None, None, None, &["a", "b"], &[]);
    let opts2 = d2[5]
        .get("options")
        .and_then(Value::as_array)
        .expect("options");
    assert_eq!(opts2.len(), 4);
    assert!(!bool_at(&d2[5], "disabled"));
}

#[test]
fn unit_nullish_defaults() {
    // OP6: authorMe None->false / assignedMe None->TRUE /
    // reviewRequested None->false / includeDrafts None->TRUE;
    // Some(x) passes through.
    let a = run("issues", None, None, None, None, &[], &[]);
    assert!(!bool_at(&a[0], "checked"));
    assert!(bool_at(&a[1], "checked"));
    assert!(!bool_at(&a[2], "checked"));
    assert!(bool_at(&a[3], "checked"));
    let b = run(
        "issues",
        Some(true),
        Some(false),
        Some(true),
        Some(false),
        &[],
        &[],
    );
    assert!(bool_at(&b[0], "checked"));
    assert!(!bool_at(&b[1], "checked"));
    assert!(bool_at(&b[2], "checked"));
    assert!(!bool_at(&b[3], "checked"));
}

#[test]
fn unit_hidden_legs() {
    // OP7: reviewRequested hidden = (type === "issues");
    // includeDrafts hidden = (type !== "pull-requests"); author/
    // assigned — NO hidden key AT ALL (the key-presence
    // differential).
    let issues = run("issues", None, None, None, None, &[], &[]);
    assert!(bool_at(&issues[2], "hidden"));
    assert!(bool_at(&issues[3], "hidden"));
    let pr = run("pull-requests", None, None, None, None, &[], &[]);
    assert!(!bool_at(&pr[2], "hidden"));
    assert!(!bool_at(&pr[3], "hidden"));
    let other = run("json-api", None, None, None, None, &[], &[]);
    assert!(!bool_at(&other[2], "hidden"));
    assert!(bool_at(&other[3], "hidden"));
    assert!(issues[0].get("hidden").is_none());
    assert!(issues[1].get("hidden").is_none());
}

#[test]
fn unit_entry_shapes() {
    // OP8/OP9: the separator = {type} ONLY (no key/l10nId); the
    // note = {l10nId, disabled:true} (no key); the checkbox entry —
    // ALL 6 members + l10nArgs {repo} + value = repo.
    let out = run("issues", None, None, None, None, &["x"], &[]);
    let opts = out[5]
        .get("options")
        .and_then(Value::as_array)
        .expect("options");
    let cb = &opts[0];
    assert_eq!(str_at(cb, "l10nId"), "zen-live-folder-github-option-repo");
    assert_eq!(str_at(cb.get("l10nArgs").expect("l10nArgs"), "repo"), "x");
    assert_eq!(str_at(cb, "key"), "repoExclude");
    assert_eq!(str_at(cb, "value"), "x");
    assert_eq!(str_at(cb, "type"), "checkbox");
    assert!(bool_at(cb, "checked"));
    let sep = &opts[1];
    assert_eq!(str_at(sep, "type"), "separator");
    assert!(sep.get("key").is_none());
    assert!(sep.get("l10nId").is_none());
    let note = &opts[2];
    assert_eq!(
        str_at(note, "l10nId"),
        "zen-live-folder-github-option-repo-list-note"
    );
    assert!(bool_at(note, "disabled"));
    assert!(note.get("key").is_none());
}

#[test]
fn unit_toplevel_order() {
    // OP10/OP12: EXACTLY 6 top-level entries — authorMe /
    // assignedMe / reviewRequested / includeDrafts / separator /
    // repoExclude(filter); the 4 VERBATIM l10nIds.
    let out = run("issues", None, None, None, None, &[], &[]);
    assert_eq!(out.len(), 6);
    assert_eq!(str_at(&out[0], "key"), "authorMe");
    assert_eq!(str_at(&out[1], "key"), "assignedMe");
    assert_eq!(str_at(&out[2], "key"), "reviewRequested");
    assert_eq!(str_at(&out[3], "key"), "includeDrafts");
    assert_eq!(str_at(&out[4], "type"), "separator");
    assert!(out[4].get("key").is_none());
    assert_eq!(str_at(&out[5], "key"), "repoExclude");
    assert_eq!(
        str_at(&out[0], "l10nId"),
        "zen-live-folder-github-option-author-self"
    );
    assert_eq!(
        str_at(&out[1], "l10nId"),
        "zen-live-folder-github-option-assigned-self"
    );
    assert_eq!(
        str_at(&out[2], "l10nId"),
        "zen-live-folder-github-option-review-requested"
    );
    assert_eq!(
        str_at(&out[3], "l10nId"),
        "zen-live-folder-github-option-include-drafts"
    );
    assert_eq!(
        str_at(&out[5], "l10nId"),
        "zen-live-folder-github-option-repo-filter"
    );
    assert!(out[5].get("options").is_some());
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every input combination matches the independent
    // reference — stable answers, no drift (the i%2/i%3/i%5/i%7
    // spread covers the branches + the union/dedup legs).
    for i in 0..1000 {
        let folder_type = if i % 3 == 0 {
            "issues"
        } else if i % 3 == 1 {
            "pull-requests"
        } else {
            "json-api"
        };
        let repos: Vec<&str> = if i % 2 == 0 {
            vec!["zeta", "alpha"]
        } else {
            vec!["beta"]
        };
        let excludes: Vec<&str> = if i % 5 == 0 {
            vec!["alpha", "gamma"]
        } else {
            vec![]
        };
        let (am, asm, rr, id) = match i % 7 {
            0 => (None, None, None, None),
            1 => (Some(true), None, None, Some(false)),
            2 => (None, Some(false), Some(true), None),
            3 => (Some(false), Some(true), Some(false), Some(true)),
            4 => (None, None, Some(true), Some(true)),
            5 => (Some(true), Some(true), None, Some(false)),
            _ => (None, Some(false), None, None),
        };
        let actual = run(folder_type, am, asm, rr, id, &repos, &excludes);
        let expect = ref_run(folder_type, am, asm, rr, id, &repos, &excludes);
        assert_eq!(actual, expect, "case {i}");
    }
}
