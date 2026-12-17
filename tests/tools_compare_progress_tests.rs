// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

//! Tests for `tools::compare_progress` — the name-based progress report.
//!
//! Covers `clean_js_text` (independent behavioral equivalence with the Python
//! tokenizer, verified against `compare_progress.py`), the comment-line tests,
//! `build_report` branch/denominator semantics, the text/JSON renderers,
//! `parse_args`, and `get_functions` on a fixture tree. Fixtures live in temp
//! directories; `src/` and `engine/` of the real repo are never touched.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rewritten_rust::tools::compare_progress::{
    build_report, clean_js_text, get_functions, is_comment, is_js_comment, js_func_regex,
    parse_args, queue_confirmed_counts, render_json, render_text_report, Branch,
};
use rewritten_rust::tools::ToolResult;

fn fixture_root(tag: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("rr_tools_compare_{tag}_{nanos}_{n}"));
    assert!(
        std::fs::create_dir_all(&dir).is_ok(),
        "fixture root {dir:?}"
    );
    dir
}

fn write_fixture(root: &PathBuf, rel: &str, content: &str) {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        assert!(
            std::fs::create_dir_all(parent).is_ok(),
            "create parent {parent:?}"
        );
    }
    assert!(std::fs::write(&path, content).is_ok(), "write {path:?}");
}

#[test]
fn unit_clean_js_text_strips_comments_preserves_newlines() {
    // Line comments: consumed up to (not including) the newline; the newline
    // itself is preserved so line numbers stay stable.
    assert_eq!(clean_js_text("a; // note\nb;"), "a; \nb;");
    // Block comments: content dropped, internal newlines preserved (the
    // license-header-swallow fix: block comments are consumed in one pass
    // before line comments can damage them).
    assert_eq!(clean_js_text("/* block\ncomment */ foo"), "\n foo");
    // Strings (incl. template literals) shield `//` and `/*` inside themselves.
    assert_eq!(
        clean_js_text("const u = \"http://x//y\";"),
        "const u = \"http://x//y\";"
    );
    assert_eq!(
        clean_js_text("const t = `a/*b*/c`;"),
        "const t = `a/*b*/c`;"
    );
    // Escape inside a string does not end it.
    assert_eq!(
        clean_js_text("const q = \"a\\\"b\"; // gone"),
        "const q = \"a\\\"b\"; "
    );
}

#[test]
fn unit_clean_js_text_edge_cases() {
    assert_eq!(clean_js_text(""), "");
    // Unterminated block comment: everything to EOF is consumed, no newline
    // was emitted because none appeared.
    assert_eq!(clean_js_text("code /* never closed"), "code ");
    // Trailing single `/` is not a comment start.
    assert_eq!(clean_js_text("a / b"), "a / b");
    // `//` at EOF still enters line mode and ends at EOF.
    assert_eq!(clean_js_text("x //"), "x ");
}

#[test]
fn unit_comment_line_tests_differ_on_hash_marker() {
    // The Rust branch keeps the `#` marker; the JS branch drops it because a
    // leading `#` in JS is a private class member (code, not a comment).
    assert!(is_comment("# hash comment"));
    assert!(!is_js_comment("# hash comment"));
    assert!(is_comment("// line"));
    assert!(is_js_comment("// line"));
    assert!(is_comment("/* block */"));
    assert!(is_js_comment("/* block */"));
    assert!(is_comment("---"));
    assert!(is_comment("==="));
    assert!(is_comment(">>>"));
    assert!(!is_comment("code = 1"));
    assert!(!is_js_comment("code = 1"));
    // Trimmed: leading whitespace does not matter.
    assert!(is_comment("   // indented"));
    assert!(is_js_comment("   // indented"));
}

#[test]
fn unit_build_report_branches() -> ToolResult<()> {
    let empty: HashSet<String> = HashSet::new();

    // Warning: no Rust functions but originals exist.
    let mut orig: HashSet<String> = HashSet::new();
    orig.insert("applyOrdering".to_string());
    let rep = build_report(&orig, &empty)?;
    assert_eq!(rep.branch, Branch::Warning);
    assert_eq!(rep.total_orig, 1);
    assert_eq!(rep.total_rew, 0);
    assert!((rep.progress - 0.0).abs() < 1e-9);

    // Congrats: progress == 100.
    let mut rew: HashSet<String> = HashSet::new();
    rew.insert("applyOrdering".to_string());
    let rep = build_report(&orig, &rew)?;
    assert_eq!(rep.branch, Branch::Congrats);
    assert!((rep.progress - 100.0).abs() < 1e-9);

    // Remaining: partial overlap.
    let mut orig2: HashSet<String> = HashSet::new();
    orig2.insert("alpha".to_string());
    orig2.insert("beta".to_string());
    let mut rew2: HashSet<String> = HashSet::new();
    rew2.insert("alpha".to_string());
    let rep = build_report(&orig2, &rew2)?;
    assert_eq!(rep.branch, Branch::Remaining);
    assert_eq!(rep.common, 1);
    assert_eq!(rep.remaining, 1);
    assert_eq!(rep.missing_sorted, vec!["beta".to_string()]);

    // Both empty: total_orig == 0 -> not Warning (guard `total_orig > 0`),
    // progress 0.0, Remaining branch.
    let rep = build_report(&empty, &empty)?;
    assert_eq!(rep.branch, Branch::Remaining);
    assert!((rep.progress - 0.0).abs() < 1e-9);
    Ok(())
}

#[test]
fn unit_build_report_canonical_matching() -> ToolResult<()> {
    // `applyOrdering` (original) vs `apply_ordering` (rewritten): different raw
    // names, same canonical -> canon match, not a direct match.
    let mut orig: HashSet<String> = HashSet::new();
    orig.insert("applyOrdering".to_string());
    let mut rew: HashSet<String> = HashSet::new();
    rew.insert("apply_ordering".to_string());
    let rep = build_report(&orig, &rew)?;
    assert_eq!(rep.common, 0, "raw intersection must be empty");
    assert_eq!(rep.common_canon, 1, "canonical intersection must match");
    // Denominator guard: `len(original_canon) or 1`.
    assert!((rep.progress_names - 100.0).abs() < 1e-9);

    // Denominator guard with empty originals: no division by zero.
    let empty: HashSet<String> = HashSet::new();
    let rep = build_report(&empty, &empty)?;
    assert!((rep.progress_names - 0.0).abs() < 1e-9);
    Ok(())
}

#[test]
fn unit_renderers_contain_contract_lines() -> ToolResult<()> {
    let mut orig: HashSet<String> = HashSet::new();
    orig.insert("applyOrdering".to_string());
    orig.insert("applyTabs".to_string());
    let mut rew: HashSet<String> = HashSet::new();
    rew.insert("apply_ordering".to_string());
    let rep = build_report(&orig, &rew)?;

    let text = render_text_report(&rep, 0);
    assert!(text.contains("Общее количество функций в оригинале: 2"));
    assert!(text.contains("Количество функций в Rust:           1"));

    // JSON mode: clean JSON-only output (the `--json` fix) — no header, no
    // trailing prose; the document starts with `{` and carries the counters
    // under the Python key names (`original`, `rewritten`, `progress`, ...).
    let json = render_json(&rep, 0);
    let trimmed = json.trim_start();
    assert!(
        trimmed.starts_with('{'),
        "json must start with '{{': {json:?}"
    );
    assert!(json.contains("\"original\": 2"), "json key check: {json:?}");
    assert!(
        json.contains("\"progress_names\":"),
        "json key check: {json:?}"
    );
    // No stray header text in JSON mode.
    assert!(!json.contains("--- Анализ прогресса переписывания ---"));
    Ok(())
}

#[test]
fn unit_parse_args_defaults_and_flags() {
    let argv: Vec<String> = Vec::new();
    if let Ok((original, rewritten, top, as_json)) = parse_args(&argv) {
        assert_eq!(original, "src");
        assert_eq!(rewritten, "rewritten-rust/src");
        assert_eq!(top, 0);
        assert!(!as_json);
    } else {
        assert!(false, "empty argv must parse to defaults");
    }

    let argv: Vec<String> = ["--original", "x/src", "--top", "5", "--json"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    if let Ok((original, _, top, as_json)) = parse_args(&argv) {
        assert_eq!(original, "x/src");
        assert_eq!(top, 5);
        assert!(as_json);
    } else {
        assert!(false, "valid argv must parse");
    }
}

#[test]
fn unit_parse_args_usage_errors() {
    // Missing value.
    let argv: Vec<String> = ["--top".to_string()].into();
    assert!(parse_args(&argv).is_err());
    // Invalid integer.
    let argv: Vec<String> = ["--top".to_string(), "abc".to_string()].into();
    assert!(parse_args(&argv).is_err());
    // Unrecognized argument.
    let argv: Vec<String> = ["--bogus".to_string()].into();
    assert!(parse_args(&argv).is_err());
}

#[test]
fn unit_get_functions_fixture_trees() -> ToolResult<()> {
    // A tiny fixture repo: one JS file with two functions (one filtered by the
    // >2-char rule), one Rust file, one excluded test file.
    let root = fixture_root("extract");
    write_fixture(
        &root,
        "src/app.mjs",
        "function applyOrdering() {}\nconst x = 1;\nfunction ab() {}\n",
    );
    write_fixture(
        &root,
        "rewritten-rust/src/lib.rs",
        "pub fn apply_ordering() {}\nfn helper() {}\n",
    );
    write_fixture(
        &root,
        "rewritten-rust/src/lib_tests.rs",
        "pub fn excluded_test_fn() {}\n",
    );

    // JS branch: `ab` is 2 chars -> filtered; `applyOrdering` kept.
    let js = get_functions(&root.join("src").to_string_lossy(), false)?;
    assert!(js.contains("applyOrdering"));
    assert!(!js.contains("ab"), "2-char names are filtered");
    assert!(!js.contains("excluded_test_fn"));

    // Rust branch: `_tests.rs` excluded.
    let rs = get_functions(
        &root.join("rewritten-rust").join("src").to_string_lossy(),
        true,
    )?;
    assert!(rs.contains("apply_ordering"));
    assert!(rs.contains("helper"));
    assert!(
        !rs.contains("excluded_test_fn"),
        "_tests.rs must be excluded"
    );

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn unit_js_func_regex_alt4_captures_hof_callbacks() -> ToolResult<()> {
    // FIX §5 regression (extractor bug, proven on the originals): brace-bodied
    // higher-order-call callbacks must be captured under the HOF method name
    // (capture group 4), including the two proven-missed shapes:
    // ZenLiveFoldersManager `filter` :501 (nested call closing the paren
    // before any `{`) and RssLiveFolder `filter` :68 (body opens with an
    // if-block). Alt 3 artifacts must survive unchanged.
    let rx = js_func_regex()?;
    let name_of = |src: &str| -> Option<String> {
        rx.captures(src).and_then(|caps| {
            (1..=4)
                .filter_map(|g| caps.get(g).map(|m| m.as_str()))
                .find(|g| !g.is_empty())
                .map(|g| g.to_string())
        })
    };

    // Mgr :501 shape: bare-ident arrow; the body's `makeCompositeId(...)`
    // closes the paren before any `{`, defeating alt 3.
    let mgr = "const newItems = items\n  .filter(item => {\n    const compositeId = this.#makeCompositeId(liveFolder.id, item.id);\n    return !existingItemIds.has(compositeId);\n  })\n";
    assert_eq!(name_of(mgr).as_deref(), Some("filter"));

    // Rss :68 shape: arrow callback whose body opens with an if-block.
    let rss = ".filter(item => {\n  if (!item.url || !item.date) {\n    return false;\n  }\n})";
    assert_eq!(name_of(rss).as_deref(), Some("filter"));

    // ZenSiteDataPanel :510 shape: function-expression callback.
    let urlbar = ".filter(function (key) {\n  return key != null;\n})";
    assert_eq!(name_of(urlbar).as_deref(), Some("filter"));
    // Named function expression (ZenPreloadedScripts callback style).
    assert_eq!(
        name_of(".filter(function keep(k) {\n  return k;\n})").as_deref(),
        Some("filter")
    );

    // Other HOF names and arrow forms.
    assert_eq!(
        name_of(".forEach((a, b) => {\n  go(a, b);\n})").as_deref(),
        Some("forEach")
    );
    assert_eq!(
        name_of(".map(async (x) => {\n  await f(x);\n})").as_deref(),
        Some("map")
    );
    assert_eq!(
        name_of(".map(async x => {\n  await f(x);\n})").as_deref(),
        Some("map")
    );
    assert_eq!(
        name_of(".reduce((acc, n) => {\n  return acc + n;\n}, 0)").as_deref(),
        Some("reduce")
    );

    // No brace-bodied callback -> no alt-4 match (and no alt-3 match either
    // since no `{` follows the call).
    assert!(name_of("obj.filter(x);").is_none());

    // Alt-3 artifact kept by design: addEventListener(...) { still matches
    // under the method name (pins the 44 artifact rows against silent loss).
    assert_eq!(
        name_of("el.addEventListener(\"click\", function () {\n  go();\n});").as_deref(),
        Some("addEventListener")
    );

    // Alt-2 deviation pin (Rust-only, documented): bare-ident arrow const.
    assert_eq!(
        name_of("const visitKey = visit => {\n  return visit.key;\n};").as_deref(),
        Some("visitKey")
    );
    Ok(())
}

#[test]
fn unit_get_functions_captures_hof_callback_names() -> ToolResult<()> {
    // FIX §5 end-to-end: a fixture JS file whose definitions are exactly two
    // brace-bodied HOF callbacks; both names must surface through
    // `get_functions` (group 4 feeds the first-non-empty-group logic and the
    // >2-char / standard / reserved filters).
    let root = fixture_root("hof");
    write_fixture(
        &root,
        "src/hof.mjs",
        "const items = getItems();\nconst kept = items\n  .filter(item => {\n    const id = makeId(item.id);\n    return id != null;\n  })\n  .map(function (item) {\n    return item.url;\n  });\n",
    );

    let js = get_functions(&root.join("src").to_string_lossy(), false)?;
    assert!(
        js.contains("filter"),
        "HOF arrow callback name must be captured"
    );
    assert!(
        js.contains("map"),
        "HOF function-expression callback name must be captured"
    );

    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn security_inert_payloads_do_not_panic() -> ToolResult<()> {
    // Inert labelled payloads through the JS cleaner and extractor paths.
    let payloads = [
        "; rm -rf /",
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "function `$(whoami)`() {}",
        "const x = \"| cat /etc/passwd |\"; // ; rm -rf /",
    ];
    for p in payloads {
        let _ = clean_js_text(p);
    }
    let root = fixture_root("payloads");
    write_fixture(
        &root,
        "src/payload.mjs",
        "function evil() { return \"<script>alert(1)</script>\"; }\n",
    );
    let js = get_functions(&root.join("src").to_string_lossy(), false)?;
    assert!(js.contains("evil"));
    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

// RETRO addendum (user directive 2026-12-15): the queue-confirmed section.
// `queue_confirmed_counts` reads `<rewritten>/../agent-docs/FUNCTION_QUEUE.md`
// and counts the `DONE` / `NOT_STARTED` table rows (status = 4th `|` field).
#[test]
fn unit_queue_confirmed_counts_reads_status_rows() {
    let root = fixture_root("queue_counts");
    write_fixture(
        &root,
        "rewritten-rust/agent-docs/FUNCTION_QUEUE.md",
        "# FUNCTION_QUEUE\n\n\
         ## Audited inventory\n\n\
         | id | name | status | original_path | line | lang | size |\n\
         |---|---|---|---|---|---|---|\n\
         | Q0001 | init | DONE | src/a.js | 12 | js | 83 |\n\
         | Q0002 | checkForUpdateClick | DONE | src/a.js | 47 | js | 7 |\n\
         | Q0003 | _initImportExport | NOT_STARTED | src/a.js | 96 | js | 12 |\n",
    );
    let rewritten = root.join("rewritten-rust").join("src");
    let counts = queue_confirmed_counts(&rewritten.to_string_lossy());
    assert_eq!(counts, Some((2, 1)), "DONE=2, NOT_STARTED=1");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn unit_queue_confirmed_counts_absent_or_empty_is_none() {
    // Absent queue => None (the text section is skipped).
    let root = fixture_root("queue_absent");
    let rewritten = root.join("rewritten-rust").join("src");
    assert_eq!(queue_confirmed_counts(&rewritten.to_string_lossy()), None);

    // Queue present but no status rows (header/separator only) => None.
    write_fixture(
        &root,
        "rewritten-rust/agent-docs/FUNCTION_QUEUE.md",
        "# FUNCTION_QUEUE\n\n| id | name | status |\n|---|---|---|\n",
    );
    assert_eq!(queue_confirmed_counts(&rewritten.to_string_lossy()), None);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn unit_get_functions_rust_side_excludes_tools_dir() -> ToolResult<()> {
    // FIX (user decision 2026-12-15): the Rust-side walk prunes `tools`
    // directories (rewriting infrastructure, not ports); the JS side still
    // scans them (the original `src/tools` counts toward `total_orig`).
    let root = fixture_root("tools_excl");
    write_fixture(&root, "src/zen/ported.rs", "pub fn ported_ok() {}\n");
    write_fixture(&root, "src/tools/helper.rs", "pub fn tool_only() {}\n");
    write_fixture(&root, "src/tools/widget.js", "function tool_js_seen() {}\n");
    let rs = get_functions(&root.join("src").to_string_lossy(), true)?;
    assert!(rs.contains("ported_ok"), "port-side fn counted");
    assert!(!rs.contains("tool_only"), "tools/ fn excluded on Rust side");
    let js = get_functions(&root.join("src").to_string_lossy(), false)?;
    assert!(
        js.contains("tool_js_seen"),
        "tools/ still scanned on JS side"
    );
    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn unit_attr_strip_mid_line_hash_does_not_hide_functions() -> ToolResult<()> {
    // FIX (B195, 2026-12-18) regression — extractor bug, proven on the
    // real tree: the old attr-strip pattern `"#[^\n]*\n"` matched ANY
    // mid-line `#` (port doc comments constantly mention `#field` names —
    // `` `#` `` private conventions included) and ate the rest of the line
    // INCLUDING the newline; the leftover `/// ` fragment then JOINED with
    // the next line. When that was an attribute (`#[must_use]`, itself
    // stripped) the join swallowed the `pub fn name(` signature into a
    // `///`-prefixed line the comment filter dropped: real functions went
    // invisible in the headline (proven: `new_tab_sync_id`,
    // zen_window_sync.rs:206 — B195 port; repo-wide quantification
    // 1038 → 1046 unique names: 8 revealed, 0 lost). The fix anchors the
    // strip to whole-line `#[...]` attributes — the form already proven in
    // `audit_functions::ATTR_STRIP_RE` — so mid-line `#` is left to the
    // per-line `is_comment` filter, which cannot join lines. This fixture
    // pins the exact B195 hazard shape end-to-end through `get_functions`.
    let root = fixture_root("attr_strip_hazard");
    write_fixture(
        &root,
        "src/zen/hazard.rs",
        "/// Port doc: the leading-`#` private convention is DROPPED.\n\
         /// The `#browserWindows` field is a CUSTOM iterable.\n\
         #[must_use]\n\
         pub fn hidden_fn(browser_windows: &[u64]) -> Option<&u64> {\n\
         \x20   browser_windows.first()\n\
         }\n\
         /// A second doc block, mid-line `#` again.\n\
         pub fn after_doc() -> u64 {\n\
         \x20   1\n\
         }\n",
    );
    let rs = get_functions(&root.join("src").to_string_lossy(), true)?;
    assert!(
        rs.contains("hidden_fn"),
        "mid-line `#` in a doc comment must NOT hide the following fn \
         (B195 attr-strip hazard)"
    );
    assert!(
        rs.contains("after_doc"),
        "the second hazard block must survive too"
    );
    let _ = std::fs::remove_dir_all(&root);
    Ok(())
}
