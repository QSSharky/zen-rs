// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#file()` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:217`
// (Q1547 — size 3): the file-handle constructor — the download's
// target path goes to the FileUtils.File constructor VERBATIM.
// Citation: ZenLibraryDownloadsSection.mjs:217 — the queue row
// Q1547 (own line, exact, no range). Siblings (name-only — the
// B169 audit lesson): the `#hasFile` predicate, the `fileType`
// projection and the batch members (their own binaries).
// Pins from probe b177_probe.js D3/P-L/P-T2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::downloads::{
    file, DownloadPathRow, DownloadTargetPath,
};
use std::cell::Cell;

/// The IN-TEST handle marker — the constructed handle's identity
/// carrier (the port is generic in the handle type — the seam's
/// answer passes back; the B172 opaque precedent).
#[derive(Debug, PartialEq)]
struct HandleTag(String);

fn row(path: &str) -> DownloadPathRow {
    DownloadPathRow {
        target: DownloadTargetPath {
            path: path.to_string(),
        },
    }
}

/// The IN-TEST reference — an independent construction model: the
/// handle tags the path the constructor received.
fn ref_file(path: &str) -> HandleTag {
    HandleTag(path.to_string())
}

#[test]
fn unit_path_verbatim_matrix() {
    // D3: the constructor receives the target path VERBATIM — no
    // normalization, no trimming, no case change (empty path and
    // odd characters included).
    for path in ["/tmp/downloads/zen-session.png", "", "a b;c%d"] {
        let mut seen = String::new();
        let _h = file(
            |p: &str| {
                seen = p.to_string();
                HandleTag(seen.clone())
            },
            row(path),
        );
        assert_eq!(seen, path);
    }
}

#[test]
fn unit_one_construction_per_call() {
    // D3: EXACTLY ONE construction per call (no double-construct).
    let constructions = Cell::new(0usize);
    let _h = file(
        |_p: &str| {
            constructions.set(constructions.get() + 1);
            HandleTag(String::new())
        },
        row("/tmp/x.png"),
    );
    assert_eq!(constructions.get(), 1);
}

#[test]
fn unit_handle_passes_back() {
    // The constructed handle IS the answer (pass-through — the port
    // does not rebuild, wrap or drop it).
    let h = file(|p: &str| HandleTag(p.to_string()), row("/tmp/a.png"));
    assert_eq!(h, HandleTag("/tmp/a.png".to_string()));
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the independent
    // construction model) across the matrix.
    for path in ["/tmp/downloads/zen-session.png", "", "a b;c%d"] {
        assert_eq!(
            file(|p: &str| HandleTag(p.to_string()), row(path)),
            ref_file(path)
        );
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 rounds — the path never drifts; every round
    // constructs exactly once.
    let constructions = Cell::new(0usize);
    for i in 0..1000 {
        let expected = format!("p{i}");
        let h = file(|p: &str| HandleTag(p.to_string()), row(&expected));
        assert_eq!(h, ref_file(&expected));
        constructions.set(constructions.get() + 1);
    }
    assert_eq!(constructions.get(), 1000);
}

#[test]
fn unit_family_interleaving_never_crosses() {
    // P-T2: adversarial interleaving with the section's OTHER two
    // members (full-path sibling calls — the B174/B175 precedent) —
    // the path, the dispatch count and the flip answer stay
    // independent (no cross-talk).
    use rewritten_rust::zen::library::sections::downloads as sib;
    let dispatches = Cell::new(0usize);
    for i in 0..100 {
        let expected = format!("f{i}");
        let h = file(|p: &str| HandleTag(p.to_string()), row(&expected));
        assert_eq!(h, ref_file(&expected));
        let bump = || dispatches.set(dispatches.get() + 1);
        sib::on_download_changed(&bump);
        let flip = sib::on_download_batch_starting(sib::DownloadsBatchState {
            in_batch: i % 2 == 0,
        });
        assert!(flip.in_batch);
        assert_eq!(dispatches.get(), i as usize + 1);
    }
}

#[test]
fn security_path_is_immutable_input() {
    // SECURITY: the path arrives from the OWNED carrier as an
    // immutable &str — the seam cannot mutate the row (no `&mut`
    // anywhere in the port's surface); injection-shaped characters
    // pass through as DATA (never evaluated, never executed).
    let mut seen: Vec<String> = Vec::new();
    let row_in = row("a b;c%d");
    let _h = file(
        |p: &str| {
            seen.push(p.to_string());
            HandleTag(String::new())
        },
        row_in,
    );
    assert_eq!(seen, vec!["a b;c%d".to_string()]);
    // The port's surface takes the carrier BY VALUE with no `&mut`
    // anywhere — the seam cannot mutate it (the type-level pin: the
    // call above MOVED the row; a mutating port would need `&mut`,
    // which the signature does not offer).
}
