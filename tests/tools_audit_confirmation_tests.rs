// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

//! End-to-end tests for the post-B060 confirmation cascade in
//! `tools::audit_functions` (user criteria «DONE только подтверждённые» +
//! T=0.6): R1 ambient `.d.ts` never DONE, R2 empty-original mirrors DONE,
//! R3 all-stub counterparts demote (mock marker / no-op / micro body /
//! declaration-only), R4 test-origin citations confirm and colliding names
//! confirm via a unique body-similarity winner >= 0.60 (ties confirm
//! nothing). Plus the sort/batch plan: module grouping, batch labels
//! assigned at iteration time (never pre-assigned; column stays "-").
//!
//! Fixture pattern mirrors `tools_audit_collision_guard_tests.rs`: minimal
//! `--root` fixture in a temp dir (removed on drop), the real tool runs
//! against it, the regenerated queue is parsed.

use std::path::Path;
use std::path::PathBuf;

use rewritten_rust::tools::audit_functions::run_audit_functions;

/// Removes the fixture temp tree on every exit path (Drop cannot fail).
struct TempRoot(PathBuf);

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Minimal repo fixture: `<dir>/src/zen/demo`, `<dir>/rewritten-rust/src/zen/demo`,
/// `<dir>/rewritten-rust/agent-docs/FUNCTION_QUEUE.md`.
fn fixture(name: &str) -> (TempRoot, PathBuf) {
    let dir = std::env::temp_dir().join(format!(
        "audit-cascade-{}-{}-{}",
        name,
        std::process::id(),
        uuid::Uuid::new_v4()
    ));
    for sub in [
        "src/zen/demo",
        "rewritten-rust/src/zen/demo",
        "rewritten-rust/agent-docs",
    ] {
        std::fs::create_dir_all(dir.join(sub)).expect("create fixture dirs");
    }
    std::fs::write(
        dir.join("rewritten-rust/agent-docs/FUNCTION_QUEUE.md"),
        "# fixture queue\n\n",
    )
    .expect("write fixture queue");
    let root = dir.clone();
    (TempRoot(dir), root)
}

fn write_js_file(root: &Path, dir: &str, file: &str, content: &str) {
    let full = root.join("src").join(dir).join(file);
    if let Some(parent) = full.parent() {
        std::fs::create_dir_all(parent).expect("create js fixture dir");
    }
    std::fs::write(full, content).expect("write js fixture");
}

fn write_rs_file(root: &Path, dir: &str, file: &str, content: &str) {
    let full = root.join("rewritten-rust").join("src").join(dir).join(file);
    if let Some(parent) = full.parent() {
        std::fs::create_dir_all(parent).expect("create rs fixture dir");
    }
    std::fs::write(full, content).expect("write rs fixture");
}

fn write_test_file(root: &Path, file: &str, content: &str) {
    let tests = root.join("rewritten-rust").join("tests");
    std::fs::create_dir_all(&tests).expect("create tests dir");
    std::fs::write(tests.join(file), content).expect("write test fixture");
}

/// Runs the tool against the fixture and returns the regenerated queue text.
fn run_tool(root: &Path) -> String {
    let argv = vec!["--root".to_string(), root.to_str().unwrap().to_string()];
    let code = run_audit_functions(&argv).unwrap_or_else(|e| panic!("audit failed: {e}"));
    assert_eq!(code, 0, "audit exit code");
    std::fs::read_to_string(root.join("rewritten-rust/agent-docs/FUNCTION_QUEUE.md"))
        .expect("read regenerated queue")
}

/// Audited-inventory rows as (id, name, status, original_path,
/// rewritten_path, inference).
fn rows(queue: &str) -> Vec<(String, String, String, String, String, String)> {
    queue
        .lines()
        .filter(|l| l.starts_with("| Q"))
        .map(|l| {
            let c: Vec<&str> = l.split('|').map(str::trim).collect();
            assert_eq!(c.len(), 29, "queue row column count");
            (
                c[1].to_string(),
                c[2].to_string(),
                c[3].to_string(),
                c[4].to_string(),
                c[19].to_string(),
                c[22].to_string(),
            )
        })
        .collect()
}

/// Sorted-queue rows as (sort, id, batch). Sorted-queue lines start with the
/// sort number (`| 1 | Q0001 | ...`), so the row filter is the id column.
fn sorted_rows(queue: &str) -> Vec<(String, String, String)> {
    let mut in_section = false;
    let mut out = Vec::new();
    for line in queue.lines() {
        if line.starts_with("## Sorted queue") {
            in_section = true;
            continue;
        }
        if !in_section || !line.starts_with("| ") {
            continue;
        }
        let c: Vec<&str> = line.split('|').map(str::trim).collect();
        if c.len() == 12 && c[2].starts_with('Q') {
            out.push((c[1].to_string(), c[2].to_string(), c[9].to_string()));
        }
    }
    out
}

/// Substance JS body with >= 4 distinct tokens (not an R2 mirror).
fn substance_js(fname: &str) -> String {
    format!(
        "// line 1\n// line 2\nexport function {fname}() {{\n  return alphaBetaGammaDelta();\n}}\n"
    )
}

// ---------------------------------------------------------------- R1

#[test]
fn e2e_r1_ambient_dts_excluded_from_queue() {
    // User decision 2026-12-18: ambient `.d.ts` declarations (zen/@types) are
    // not queue units — excluded from inventory and sorted queue entirely,
    // even when a name-matching rewrite exists. R1 (ambient never DONE)
    // remains an internal guard, invisible in the output.
    let (_fx, root) = fixture("r1-ambient");
    write_js_file(
        &root,
        "zen/demo",
        "Ambient.d.ts",
        "// Ambient types fixture.\nfunction ambientDemo(path: string): string | null;\n",
    );
    write_rs_file(
        &root,
        "zen/demo",
        "lib.rs",
        "pub fn ambient_demo() -> i32 {\n    1\n}\n",
    );
    let queue = run_tool(&root);
    let rows = rows(&queue);
    assert_eq!(
        rows.len(),
        0,
        "the ambient row must be excluded from the queue"
    );
    assert!(
        !queue.contains("ambientDemo"),
        "no ambient declaration may leak into the queue tables"
    );
    assert!(
        queue.contains("EXCLUDED from the queue by user decision 2026-12-18"),
        "status line must record the exclusion"
    );
    assert!(
        queue.contains("`DONE=0`"),
        "status line must report zero DONE"
    );
    assert!(sorted_rows(&queue).is_empty(), "sorted queue must be empty");
}

// ---------------------------------------------------------------- R2

#[test]
fn e2e_r2_empty_original_mirror_done() {
    // R2: an empty (comment-only) original with a name match is a legitimate
    // mirror -> DONE, even though the counterpart body is a no-op (stub
    // filters do not apply: there are no tokens to compare).
    let (_fx, root) = fixture("r2-mirror");
    write_js_file(
        &root,
        "zen/demo",
        "Empty.mjs",
        "export function emptyDemo() {\n  // nothing to port here\n}\n",
    );
    write_rs_file(&root, "zen/demo", "lib.rs", "pub fn empty_demo() {}\n");
    let queue = run_tool(&root);
    let rows = rows(&queue);
    assert_eq!(rows.len(), 1);
    let (id, _name, status, _orig, rewritten, reason) = &rows[0];
    assert_eq!(status, "DONE", "{id}: empty-original mirror confirms");
    assert_eq!(
        rewritten, "rewritten-rust/src/zen/demo/lib.rs:1",
        "{id}: mirror attribution"
    );
    assert!(reason.contains("empty-original-mirror"), "{id}: {reason}");
}

// ---------------------------------------------------------------- R3

#[test]
fn e2e_r3_noop_stub_demoted() {
    // R3: a real original (substance) whose only counterpart is a no-op
    // (empty body) demotes to NOT_STARTED.
    let (_fx, root) = fixture("r3-noop");
    write_js_file(&root, "zen/demo", "Noop.mjs", &substance_js("noopDemo"));
    write_rs_file(
        &root,
        "zen/demo",
        "lib.rs",
        "pub fn noop_demo() -> i32 {}\n",
    );
    let queue = run_tool(&root);
    let rows = rows(&queue);
    assert_eq!(rows.len(), 1);
    let (id, _name, status, _orig, rewritten, reason) = &rows[0];
    assert_eq!(status, "NOT_STARTED", "{id}: no-op counterpart demotes");
    assert_eq!(rewritten, "-");
    assert!(reason.contains("stub-body"), "{id}: {reason}");
}

#[test]
fn e2e_r3_mocked_marker_demoted_and_control_done() {
    // R3: a `// Mocked` line marker inside the counterpart body demotes the
    // row; the identical function WITHOUT the marker stays DONE (control —
    // the marker, not the body shape, drives the demotion).
    let (_fx, root) = fixture("r3-marker");
    write_js_file(&root, "zen/demo", "Mocked.mjs", &substance_js("mockedDemo"));
    write_js_file(&root, "zen/demo", "Clean.mjs", &substance_js("cleanDemo"));
    write_rs_file(
        &root,
        "zen/demo",
        "lib.rs",
        "pub fn mocked_demo() -> i32 {\n    // Mocked\n    alpha_beta_gamma_delta()\n}\npub fn clean_demo() -> i32 {\n    alpha_beta_gamma_delta()\n}\n",
    );
    let queue = run_tool(&root);
    let rows = rows(&queue);
    assert_eq!(rows.len(), 2);
    let mocked = rows.iter().find(|r| r.1 == "mockedDemo").unwrap();
    let clean = rows.iter().find(|r| r.1 == "cleanDemo").unwrap();
    assert_eq!(
        mocked.2, "NOT_STARTED",
        "{}: mocked counterpart demotes",
        mocked.0
    );
    assert!(mocked.5.contains("stub-body"), "{}: {}", mocked.0, mocked.5);
    assert_eq!(
        clean.2, "DONE",
        "{}: unmarked counterpart stays DONE",
        clean.0
    );
    assert!(
        clean.5.contains("canonical-name-match"),
        "{}: {}",
        clean.0,
        clean.5
    );
}

#[test]
fn e2e_r3_micro_stub_demoted_and_control_done() {
    // R3: a real original (>= 4 substance tokens) whose counterpart is a
    // micro constant body (<= 3 tokens, similarity < 0.2) demotes; the
    // compact-but-similar port stays DONE (control).
    let (_fx, root) = fixture("r3-micro");
    write_js_file(&root, "zen/demo", "Micro.mjs", &substance_js("microDemo"));
    write_js_file(
        &root,
        "zen/demo",
        "Compact.mjs",
        &substance_js("compactDemo"),
    );
    write_rs_file(
        &root,
        "zen/demo",
        "lib.rs",
        "pub fn micro_demo() -> i32 {\n    0\n}\npub fn compact_demo() -> i32 {\n    alpha_beta_gamma_delta()\n}\n",
    );
    let queue = run_tool(&root);
    let rows = rows(&queue);
    assert_eq!(rows.len(), 2);
    let micro = rows.iter().find(|r| r.1 == "microDemo").unwrap();
    let compact = rows.iter().find(|r| r.1 == "compactDemo").unwrap();
    assert_eq!(
        micro.2, "NOT_STARTED",
        "{}: micro constant counterpart demotes",
        micro.0
    );
    assert!(micro.5.contains("stub-body"), "{}: {}", micro.0, micro.5);
    assert_eq!(
        compact.2, "DONE",
        "{}: similar compact port stays DONE",
        compact.0
    );
}

#[test]
fn e2e_r3_declaration_only_demoted() {
    // R3: a real original whose only counterpart is a trait declaration
    // (no impl body) demotes with the declaration-only reason.
    let (_fx, root) = fixture("r3-decl");
    write_js_file(&root, "zen/demo", "Decl.mjs", &substance_js("declDemo"));
    write_rs_file(
        &root,
        "zen/demo",
        "lib.rs",
        "pub trait DemoTrait {\n    fn decl_demo();\n}\n",
    );
    let queue = run_tool(&root);
    let rows = rows(&queue);
    assert_eq!(rows.len(), 1);
    let (id, _name, status, _orig, _rewritten, reason) = &rows[0];
    assert_eq!(status, "NOT_STARTED", "{id}: declaration-only demotes");
    assert!(reason.contains("declaration-only"), "{id}: {reason}");
}

// ---------------------------------------------------------------- R4

#[test]
fn e2e_r4_citation_confirms_collision_row() {
    // R4a: two originals share a colliding name; a test file cites ONE of
    // them (file:line in a comment) and imports the canonical name -> the
    // cited row confirms DONE, the uncited row with a dissimilar body stays
    // NOT_STARTED.
    let (_fx, root) = fixture("r4-citation");
    write_js_file(
        &root,
        "zen/demo",
        "CollideA.mjs",
        "// line 1\n// line 2\nexport function collideDemo() {\n  return alphaBeta();\n}\n",
    );
    write_js_file(
        &root,
        "zen/demo",
        "CollideB.mjs",
        "// line 1\n// line 2\nexport function collideDemo() {\n  return zetaEtaTheta();\n}\n",
    );
    write_rs_file(
        &root,
        "zen/demo",
        "lib.rs",
        "pub fn collide_demo() -> i32 {\n    alpha_beta_gamma_delta()\n}\n",
    );
    write_test_file(
        &root,
        "zen_demo_collide_tests.rs",
        "// Observed contract (CollideA.mjs:3-5).\nuse rewritten_rust::zen::demo::collide_demo;\n\n#[test]\nfn t() {\n    assert_eq!(rewritten_rust::zen::demo::collide_demo(), 1);\n}\n",
    );
    let queue = run_tool(&root);
    let rows = rows(&queue);
    assert_eq!(rows.len(), 2);
    let a = rows
        .iter()
        .find(|r| r.3.contains("CollideA.mjs"))
        .expect("CollideA row");
    let b = rows
        .iter()
        .find(|r| r.3.contains("CollideB.mjs"))
        .expect("CollideB row");
    assert_eq!(a.2, "DONE", "{}: citation confirms", a.0);
    assert!(a.5.contains("test-citation"), "{}: {}", a.0, a.5);
    assert_eq!(b.2, "NOT_STARTED", "{}: uncited row stays", b.0);
    assert!(b.5.contains("canonical-name-collision"), "{}: {}", b.0, b.5);
}

#[test]
fn e2e_r4_sim_winner_confirms_collision() {
    // R4b: colliding names, no citations; the original whose body is most
    // similar to the rewrite (>= 0.60, unique winner) confirms DONE, the
    // dissimilar sibling stays NOT_STARTED.
    let (_fx, root) = fixture("r4-sim");
    write_js_file(
        &root,
        "zen/demo",
        "CollideA.mjs",
        "// line 1\n// line 2\nexport function collideDemo() {\n  return alphaBetaGammaDelta();\n}\n",
    );
    write_js_file(
        &root,
        "zen/demo",
        "CollideB.mjs",
        "// line 1\n// line 2\nexport function collideDemo() {\n  return zetaEtaTheta();\n}\n",
    );
    write_rs_file(
        &root,
        "zen/demo",
        "lib.rs",
        "pub fn collide_demo() -> i32 {\n    alpha_beta_gamma_delta()\n}\n",
    );
    let queue = run_tool(&root);
    let rows = rows(&queue);
    assert_eq!(rows.len(), 2);
    let a = rows
        .iter()
        .find(|r| r.3.contains("CollideA.mjs"))
        .expect("CollideA row");
    let b = rows
        .iter()
        .find(|r| r.3.contains("CollideB.mjs"))
        .expect("CollideB row");
    assert_eq!(a.2, "DONE", "{}: unique body-sim winner confirms", a.0);
    assert!(
        a.5.contains("canonical-name-collision-resolved"),
        "{}: {}",
        a.0,
        a.5
    );
    assert!(
        a.5.contains("0.86"),
        "{}: sim value must render, got: {}",
        a.0,
        a.5
    );
    assert_eq!(b.2, "NOT_STARTED", "{}: dissimilar sibling stays", b.0);
    assert!(
        b.5.contains("another original"),
        "{}: non-winner reason must say so, got: {}",
        b.0,
        b.5
    );
}

#[test]
fn e2e_r4_sim_tie_blocks_confirmation() {
    // R4c: colliding names with IDENTICAL bodies tie at the max similarity;
    // attribution is unclear, so NEITHER row confirms.
    let (_fx, root) = fixture("r4-tie");
    let body = "// line 1\n// line 2\nexport function collideDemo() {\n  return alphaBetaGammaDelta();\n}\n";
    write_js_file(&root, "zen/demo", "CollideA.mjs", body);
    write_js_file(&root, "zen/demo", "CollideB.mjs", body);
    write_rs_file(
        &root,
        "zen/demo",
        "lib.rs",
        "pub fn collide_demo() -> i32 {\n    alpha_beta_gamma_delta()\n}\n",
    );
    let queue = run_tool(&root);
    let rows = rows(&queue);
    assert_eq!(rows.len(), 2);
    for (id, _name, status, _orig, rewritten, reason) in &rows {
        assert_eq!(
            status, "NOT_STARTED",
            "{id}: a tied max similarity confirms nothing"
        );
        assert_eq!(rewritten, "-");
        assert!(reason.contains("tied max body-sim"), "{id}: {reason}");
    }
}

// ------------------------------------------------- sort + batch plan

#[test]
fn e2e_module_grouped_sort_order() {
    // Sort variant C: rows group by module (directory under `src/`,
    // alphabetical); `zen/demo` precedes `zen/other`.
    let (_fx, root) = fixture("sort-module");
    write_js_file(
        &root,
        "zen/demo",
        "Demo.mjs",
        "export function demoOnly() {\n  return 1;\n}\n",
    );
    write_js_file(
        &root,
        "zen/other",
        "Other.mjs",
        "export function otherOnly() {\n  return 2;\n}\n",
    );
    let queue = run_tool(&root);
    let sorted = sorted_rows(&queue);
    assert_eq!(sorted.len(), 2);
    assert_eq!(sorted[0].1, "Q0001", "demo module sorts first");
    assert_eq!(sorted[0].0, "1", "first sorted position");
    assert_eq!(
        sorted[0].2, "-",
        "batch label stays '-' until a batch opens"
    );
    assert_eq!(sorted[1].1, "Q0002", "other module sorts second");
    assert_eq!(sorted[1].0, "2", "second sorted position");
}

#[test]
fn e2e_batch_labels_iteration_time() {
    // Batch labels are assigned at iteration time (user decision
    // 2026-12-18): the audit never pre-numbers batches — every NOT STARTED
    // row keeps "-" until a human opens a batch; sort positions enumerate
    // the sorted rows 1..N.
    let (_fx, root) = fixture("batch-tiny");
    for n in 0..12 {
        let fname = format!("tinyDemo{n:02}");
        write_js_file(
            &root,
            "zen/demo",
            &format!("Tiny{n:02}.mjs"),
            &format!("export function {fname}() {{\n  return 1;\n}}\n"),
        );
    }
    let queue = run_tool(&root);
    let sorted = sorted_rows(&queue);
    assert_eq!(sorted.len(), 12);
    for (i, (sort, _id, batch)) in sorted.iter().enumerate() {
        assert_eq!(sort, &(i + 1).to_string(), "row {i}: sort position");
        assert_eq!(batch, "-", "row {i}: batch label must stay '-'");
    }
}

#[test]
fn e2e_medium_rows_no_batch_preassignment() {
    // Medium rows: no similarity clustering anymore — batch stays "-" and
    // sort positions stay sequential (user decision 2026-12-18).
    let (_fx, root) = fixture("batch-medium");
    let line_a = "    this.alpha.value += 1;\n";
    let line_c = "    kilo.mike.mike += 9;\n";
    let mut body_a = String::new();
    let mut body_b = String::new();
    let mut body_c = String::new();
    for _ in 0..20 {
        body_a.push_str(line_a);
        body_c.push_str(line_c);
    }
    for _ in 0..19 {
        body_b.push_str(line_a);
    }
    body_b.push_str("    this.zeta.value += 1;\n");
    write_js_file(
        &root,
        "zen/demo",
        "MediumA.mjs",
        &format!("export function mediumDemoA() {{\n{body_a}}}\n"),
    );
    write_js_file(
        &root,
        "zen/demo",
        "MediumB.mjs",
        &format!("export function mediumDemoB() {{\n{body_b}}}\n"),
    );
    write_js_file(
        &root,
        "zen/demo",
        "MediumC.mjs",
        &format!("export function mediumDemoC() {{\n{body_c}}}\n"),
    );
    let queue = run_tool(&root);
    let sorted = sorted_rows(&queue);
    assert_eq!(sorted.len(), 3);
    for (i, (sort, _id, batch)) in sorted.iter().enumerate() {
        assert_eq!(sort, &(i + 1).to_string(), "row {i}: sort position");
        assert_eq!(batch, "-", "row {i}: batch label must stay '-'");
    }
}

#[test]
fn e2e_complex_rows_no_batch_preassignment() {
    // Complex rows: one-per-batch pre-numbering removed (user decision
    // 2026-12-18); batch stays "-", sort positions sequential.
    let (_fx, root) = fixture("batch-complex");
    write_js_file(
        &root,
        "zen/demo",
        "ComplexA.mjs",
        "export function complexDemoA() {\n  const s = Services.obs;\n}\n",
    );
    write_js_file(
        &root,
        "zen/demo",
        "ComplexB.mjs",
        "export function complexDemoB() {\n  const s = Services.prefs;\n}\n",
    );
    let queue = run_tool(&root);
    let sorted = sorted_rows(&queue);
    assert_eq!(sorted.len(), 2);
    for (i, (sort, _id, batch)) in sorted.iter().enumerate() {
        assert_eq!(sort, &(i + 1).to_string(), "row {i}: sort position");
        assert_eq!(batch, "-", "row {i}: batch label must stay '-'");
    }
}
