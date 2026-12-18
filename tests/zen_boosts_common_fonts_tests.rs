// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `common_fonts` —
// `src/zen/boosts/ZenBoostsEditor.mjs:356` (Q0463 — size 66, SYNC,
// dom-flag NO): the curated font-grid data — the TWENTY slots (the
// PURE DATA getter; the house data-port pattern). Pins from probe
// b293_probe.js H1 (the data boundaries: slot 1 SINGLE, the length
// pattern, the verbatim rows, the generic tails) + the consumer
// witnesses live in zen_boosts_init_fonts_tests.rs (the B293 pair).

use rewritten_rust::zen::boosts::editor_ops::common_fonts;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы чистоты
// (data-порт — ноги не нужны; purity_x1000 на полном составе).
#[path = "common/mod.rs"]
mod harness;
#[allow(unused_imports)]
use harness::purity_x1000;

// The FULL length pattern — VERBATIM from the source (1/5/5/5/5/5/5/
// 4/4/5/5/5/5/5/5/5/3/5/5/4 — the Charter/Baskerville/Hoefler/
// Palatino/Chalkboard/Apple Chancery/Luminari rows are FIVE).
const LENGTHS: [usize; 20] = [1, 5, 5, 5, 5, 5, 5, 4, 4, 5, 5, 5, 5, 5, 5, 5, 3, 5, 5, 4];

// The SIX generic families — the GENERIC_FONT_LABELS keys domain
// (the static :440-447; the port const mirrors it).
const GENERICS: [&str; 6] = [
    "system-ui",
    "sans-serif",
    "serif",
    "monospace",
    "cursive",
    "fantasy",
];

// H1a — the slot count: TWENTY (the buttonCount cap domain).
#[test]
fn unit_slot_count() {
    assert_eq!(common_fonts().len(), 20);
}

// H1b — slot 1: SINGLE entry (the «system-ui» slot — the boundary:
// the only ONE-element slot).
#[test]
fn unit_slot1_single() {
    assert_eq!(common_fonts()[0], vec!["system-ui"]);
}

// H1c — the slot LENGTHS verbatim (the pattern pins the row shape:
// the SIX-element tail rows 15-16, the THREE-element Papyrus, the
// FOUR-element Courier/Times/... rows).
#[test]
fn behavioral_slot_lengths() {
    let fonts = common_fonts();
    let lengths: Vec<usize> = fonts.iter().map(|slot| slot.len()).collect();
    assert_eq!(lengths, LENGTHS.to_vec());
}

// H1d — the VERBATIM rows (the boundary witnesses: the Courier row
// = 4 entries; Papyrus = 3; Wingdings = 4; the Helvetica head/tail).
#[test]
fn behavioral_verbatim_rows() {
    let fonts = common_fonts();
    assert_eq!(
        fonts[7],
        vec!["Courier", "Courier New", "Liberation Mono", "monospace"]
    );
    assert_eq!(fonts[16], vec!["Papyrus", "Segoe Script", "cursive"]);
    assert_eq!(
        fonts[19],
        vec!["Wingdings", "Dingbats", "Symbola", "fantasy"]
    );
    assert_eq!(fonts[1][0], "Helvetica Neue");
    assert_eq!(fonts[1][4], "sans-serif");
}

// H1e — the GENERIC tails: every slot's LAST entry is a generic
// family (the doc :350-355 semantics — the slot always renders in
// the intended style).
#[test]
fn behavioral_generic_tails() {
    let fonts = common_fonts();
    for (idx, slot) in fonts.iter().enumerate() {
        let tail = slot[slot.len() - 1];
        assert!(
            GENERICS.contains(&tail),
            "slot {idx} tail {tail} not generic"
        );
    }
}

// H1f — the INTENDED-FIRST semantics: the first entries of the
// distinctive rows (the doc :351-352 — the intended font FIRST).
#[test]
fn behavioral_intended_first() {
    let fonts = common_fonts();
    assert_eq!(fonts[2][0], "Avenir");
    assert_eq!(fonts[3][0], "Futura");
    assert_eq!(fonts[4][0], "DIN Alternate");
    assert_eq!(fonts[6][0], "PT Mono");
    assert_eq!(fonts[13][0], "Chalkboard");
}

// H1g — the PURITY: ×1000 — the content identical every call (the
// JS getter returns a FRESH array per call; the port mirrors the
// content stability — the Vec equality IS the content witness).
#[test]
fn purity_1000_content_stable() {
    let first = purity_x1000(common_fonts);
    assert_eq!(first.len(), 20);
    assert_eq!(first[0], vec!["system-ui"]);
    let lengths: Vec<usize> = first.iter().map(|slot| slot.len()).collect();
    assert_eq!(lengths, LENGTHS.to_vec());
}
