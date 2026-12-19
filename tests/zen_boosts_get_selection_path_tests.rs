// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `get_selection_path` —
// src/zen/boosts/ZenSelectorComponent.sys.mjs:598 (Q0600 — size 197):
// the selector-path builder — the PARENT port materialising the SKIP §8
// lambda cluster (B258 decision: Q0602/Q0603/Q0604/Q0605 inline;
// Q0601 cssescape — the css_escape seam; the DONE callees build Q0606 +
// findBestExactSelector Q0607 — BARE seams, B255/B285). Pins from
// probe b306_probe.js U1a-U10 (39/39; Node v24 host-language
// reimplementation with deterministic mocks; PER-SITE read model —
// the B294 H6 precedent).
// Attribution: the canonical name getSelectionPath is NON-UNIQUE on
// the original side (x4: the :598 definition + the :222/:312/:578 call
// sites); this test carries the R4 citation edge (the file:line token
// above — indivisible — + the canonical import segment below).

use std::cell::RefCell;

use rewritten_rust::zen::boosts::get_selection_path;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног + чистоты.
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

// --- Mock-DOM: узлы с handle 0 = null-сентинел (§3) -----------------------

struct MockNode {
    tag: String,
    id: String,
    classes: Vec<String>,
    parent: u64,
    children: Vec<u64>,
}

struct MockDom {
    nodes: Vec<MockNode>,
    log: RefCell<Vec<String>>,
    qsa_oracle: Vec<(String, usize)>,
}

impl MockDom {
    fn new() -> Self {
        Self {
            // handle 0 — null-сентинел (falsy element — §3).
            nodes: vec![MockNode {
                tag: String::new(),
                id: String::new(),
                classes: vec![],
                parent: 0,
                children: vec![],
            }],
            log: new_leg_log(),
            qsa_oracle: vec![],
        }
    }

    fn add(&mut self, tag: &str, id: &str, classes: &[&str], parent: u64) -> u64 {
        self.nodes.push(MockNode {
            tag: tag.to_string(),
            id: id.to_string(),
            classes: classes.iter().map(|c| c.to_string()).collect(),
            parent,
            children: vec![],
        });
        (self.nodes.len() - 1) as u64
    }

    fn set_children(&mut self, handle: u64, children: Vec<u64>) {
        self.nodes[handle as usize].children = children;
    }

    fn set_qsa(&mut self, selector: &str, count: usize) {
        self.qsa_oracle.push((selector.to_string(), count));
    }

    fn count(&self, key: &str) -> usize {
        self.log
            .borrow()
            .iter()
            .filter(|l| l.starts_with(key))
            .count()
    }

    fn count_eq(&self, line: &str) -> usize {
        self.log
            .borrow()
            .iter()
            .filter(|l| l.as_str() == line)
            .count()
    }

    fn get_tag_name(&self, h: u64) -> String {
        self.log.borrow_mut().push(format!("tag:{h}"));
        self.nodes
            .get(h as usize)
            .map(|n| n.tag.clone())
            .unwrap_or_default()
    }

    fn get_id(&self, h: u64) -> String {
        self.log.borrow_mut().push(format!("id:{h}"));
        self.nodes
            .get(h as usize)
            .map(|n| n.id.clone())
            .unwrap_or_default()
    }

    fn get_class_list(&self, h: u64) -> Vec<String> {
        self.log.borrow_mut().push(format!("classList:{h}"));
        self.nodes
            .get(h as usize)
            .map(|n| n.classes.clone())
            .unwrap_or_default()
    }

    fn get_parent_node(&self, h: u64) -> u64 {
        self.log.borrow_mut().push(format!("parent:{h}"));
        self.nodes.get(h as usize).map(|n| n.parent).unwrap_or(0)
    }

    fn get_children(&self, h: u64) -> Vec<u64> {
        self.log.borrow_mut().push(format!("children:{h}"));
        self.nodes
            .get(h as usize)
            .map(|n| n.children.clone())
            .unwrap_or_default()
    }

    fn css_escape(&self, s: &str) -> String {
        self.log.borrow_mut().push(format!("esc:{s}"));
        format!("E({s})")
    }

    fn qsa_count(&self, doc: u64, s: &str) -> usize {
        let _ = doc;
        self.log.borrow_mut().push(format!("qsa:{s}"));
        self.qsa_oracle
            .iter()
            .find(|(k, _)| k == s)
            .map(|(_, v)| *v)
            .unwrap_or(0)
    }

    fn find_best_witness(&self, e: u64, d: u64) -> Option<String> {
        self.log.borrow_mut().push(format!("findBest:{e}:{d}"));
        Some("FB-path".to_string())
    }
}

/// Стандартное дерево пробы: html > body > section#sect >
/// div#container.box > [p0, p1#target.a.b, p2]. Возвращает (dom,
/// document=html, p1-handle).
fn std_tree() -> (MockDom, u64, u64) {
    let mut dom = MockDom::new();
    let html = dom.add("html", "", &[], 0);
    let body = dom.add("body", "", &[], html);
    let sect = dom.add("section", "sect", &[], body);
    let container = dom.add("div", "container", &["box"], sect);
    let p0 = dom.add("p", "", &[], container);
    let p1 = dom.add("p", "target", &["a", "b"], container);
    let p2 = dom.add("p", "", &[], container);
    dom.set_children(html, vec![body]);
    dom.set_children(body, vec![sect]);
    dom.set_children(sect, vec![container]);
    dom.set_children(container, vec![p0, p1, p2]);
    (dom, html, p1)
}

const TB_STD: &str = "section#E(sect) > div#E(container).E(box):first-child";

/// Швы порта через mock-DOM (порядок аргументов = сигнатура порта).
macro_rules! run_with {
    ($dom:expr, $doc:expr, $idx:expr, $sel:expr) => {
        get_selection_path(
            $doc,
            $idx,
            $sel,
            |h| $dom.get_tag_name(h),
            |h| $dom.get_id(h),
            |h| $dom.get_class_list(h),
            |h| $dom.get_parent_node(h),
            |h| $dom.get_children(h),
            |s| $dom.css_escape(s),
            |d, s| $dom.qsa_count(d, s),
            |arr| {
                arr.iter()
                    .rev()
                    .map(String::as_str)
                    .collect::<Vec<&str>>()
                    .join("")
            },
            |e, d| $dom.find_best_witness(e, d),
        )
    };
}

// T1 (U1a/U1b) — head guard: null-selected → None; tag-чтений НОЛЬ.
#[test]
fn unit_head_guard_null() {
    let (dom, html, _) = std_tree();
    let r = run_with!(dom, html, 4, 0);
    assert_eq!(r, None);
    assert_eq!(dom.count("tag:"), 0);
}

// T2 (U1c/U1d) — head guard: body → None; tagName ×1 (short-circuit :607).
#[test]
fn unit_head_guard_body() {
    let (dom, html, _) = std_tree();
    let r = run_with!(dom, html, 4, 2);
    assert_eq!(r, None);
    assert_eq!(dom.count_eq("tag:2"), 1);
}

// T3 (U1e/U1f) — head guard: html → None; tagName ×2 (:607 + :609).
#[test]
fn unit_head_guard_html() {
    let (dom, html, _) = std_tree();
    let r = run_with!(dom, html, 4, 1);
    assert_eq!(r, None);
    assert_eq!(dom.count_eq("tag:1"), 2);
}

// T4 (U2a/U2b) — case 0 → findBest-шейв: witness (element, document) ×1;
// passthrough "FB-path".
#[test]
fn behavioral_case0_find_best_witness() {
    let (dom, html, p1) = std_tree();
    let r = run_with!(dom, html, 0, p1);
    assert_eq!(r, Some("FB-path".to_string()));
    assert_legs(&dom.log, &["tag:6", "tag:6", "findBest:6:1"]);
}

// T5 (U2c/U2d) — unknown index (8) → default → findBest ×1.
#[test]
fn behavioral_unknown_index_default() {
    let (dom, html, p1) = std_tree();
    let r = run_with!(dom, html, 8, p1);
    assert_eq!(r, Some("FB-path".to_string()));
    assert_eq!(dom.count("findBest:"), 1);
}

// T6 (U3a/U3b) — case 1: parent-traverse путь + qsa-нога (CONST tempBuild).
#[test]
fn behavioral_case1_parent_traverse() {
    let (mut dom, html, p1) = std_tree();
    dom.set_qsa(TB_STD, 1);
    let r = run_with!(dom, html, 1, p1);
    assert_eq!(r, Some(TB_STD.to_string()));
    assert_eq!(dom.count("qsa:"), 1);
    assert_eq!(dom.count_eq(&format!("qsa:{TB_STD}")), 1);
}

// T7 (U3c) — case 1 при body-родителе → None.
#[test]
fn behavioral_case1_body_parent_null() {
    let (dom, html, _) = std_tree();
    let r = run_with!(dom, html, 1, 3);
    assert_eq!(r, None);
}

// T8 (U4a) — case 2: ident(spec 2) + « > » + ident(parent, 0).
#[test]
fn behavioral_case2_type_path() {
    let (dom, html, p1) = std_tree();
    let r = run_with!(dom, html, 2, p1);
    assert_eq!(r, Some("div#E(container).E(box) > p".to_string()));
}

// T9 (U4b) — case 3: ident(parent, 2) — НЕ 0 (квирк specifity).
#[test]
fn behavioral_case3_same_parent_type() {
    let (dom, html, p1) = std_tree();
    let r = run_with!(dom, html, 3, p1);
    assert_eq!(r, Some("div > p".to_string()));
}

// T10 (U4c) — case 4: только tag.
#[test]
fn behavioral_case4_tag_only() {
    let (dom, html, p1) = std_tree();
    let r = run_with!(dom, html, 4, p1);
    assert_eq!(r, Some("p".to_string()));
}

// T11 (U5a) — case 5: ident(parent, 2).
#[test]
fn behavioral_case5_parent_type() {
    let (dom, html, p1) = std_tree();
    let r = run_with!(dom, html, 5, p1);
    assert_eq!(r, Some("div".to_string()));
}

// T12 (U5b) — case 6: «*» + « > » + traverse-хвост.
#[test]
fn behavioral_case6_wildcard_traverse() {
    let (mut dom, html, p1) = std_tree();
    dom.set_qsa(TB_STD, 0);
    let r = run_with!(dom, html, 6, p1);
    assert_eq!(r, Some(format!("{TB_STD} > *")));
}

// T13 (U4d) — case 7: ident(spec 1) — id да, classes нет.
#[test]
fn behavioral_case7_id_path() {
    let (dom, html, p1) = std_tree();
    let r = run_with!(dom, html, 7, p1);
    assert_eq!(r, Some("p#E(target)".to_string()));
}

// T14 (U6a/U6b) — nthChild-квирк: элемент ВНЕ children + пустые children
// → index 0 === length 0 → «:last-child»; parent-чтения per-site ×4.
#[test]
fn behavioral_nth_child_stray_quirk() {
    let mut dom = MockDom::new();
    let top = dom.add("top", "", &[], 0);
    let root2 = dom.add("root2", "", &[], top);
    let mid2 = dom.add("mid2", "", &[], root2);
    let leaf = dom.add("leaf", "", &[], mid2);
    dom.set_children(top, vec![root2]);
    dom.set_children(root2, vec![]); // mid2 ВНЕ → index 0
    dom.set_children(mid2, vec![leaf]);
    let r = run_with!(dom, top, 1, leaf);
    assert_eq!(r, Some("root2 > mid2:last-child".to_string()));
    assert_eq!(dom.count_eq("parent:3"), 4);
}

// T15 (U7a-U7h) — specifity short-circuits + per-site read counts.
#[test]
fn behavioral_ident_specificity_shortcircuit() {
    // spec 2 (case 4): id/classList НЕ читаются.
    let (dom, html, p1) = std_tree();
    let r = run_with!(dom, html, 4, p1);
    assert_eq!(r, Some("p".to_string()));
    assert_eq!(dom.count("id:"), 0);
    assert_eq!(dom.count("classList:"), 0);
    // spec 1 (case 7): classList НЕ читается.
    let (dom, html, p1) = std_tree();
    let r = run_with!(dom, html, 7, p1);
    assert_eq!(r, Some("p#E(target)".to_string()));
    assert_eq!(dom.count("classList:"), 0);
    // spec 0 (case 1): id ×4 (container ×2 + sect ×2 — id «sect» ИСТИННО);
    // tag ×10; esc ×3.
    let (mut dom, html, p1) = std_tree();
    dom.set_qsa(TB_STD, 1);
    run_with!(dom, html, 1, p1);
    assert_eq!(dom.count("id:"), 4);
    assert_eq!(dom.count("tag:"), 10);
    assert_eq!(dom.count("esc:"), 3);
}

// T16 (U8a-U8d) — traverse-луп: tempBuild CONST (qsa ×2 одинаковый);
// подъём до невалидного родителя; per-site parent-чтения ×6/×3.
#[test]
fn behavioral_loop_climb_const() {
    let mut dom = MockDom::new();
    let html2 = dom.add("html", "", &[], 0);
    let body2 = dom.add("body", "", &[], html2);
    let sect2 = dom.add("section", "sect2", &[], body2);
    let cont2 = dom.add("div", "cont2", &[], sect2);
    let p2 = dom.add("p", "", &[], cont2);
    dom.set_children(html2, vec![body2]);
    dom.set_children(body2, vec![sect2]);
    dom.set_children(sect2, vec![cont2]);
    dom.set_children(cont2, vec![p2]);
    let tb_deep = "section#E(sect2) > div#E(cont2):first-child";
    dom.set_qsa(tb_deep, 2);
    let r = run_with!(dom, html2, 1, p2);
    assert_eq!(
        r,
        Some("body:first-child > section#E(sect2) > div#E(cont2):first-child".to_string())
    );
    assert_eq!(dom.count("qsa:"), 2);
    assert_eq!(dom.count_eq(&format!("qsa:{tb_deep}")), 2);
    assert_eq!(dom.count_eq("parent:4"), 6);
    assert_eq!(dom.count_eq("parent:3"), 3);
}

// T17 (U9a/U9b) — leading-separator квирк: [ident, « > », ""] reversed →
// « > ident» (ghost: tag "" — валиден, не body/html).
#[test]
fn behavioral_leading_separator() {
    let mut dom = MockDom::new();
    let html2 = dom.add("html", "", &[], 0);
    let body2 = dom.add("body", "", &[], html2);
    let ghost = dom.add("", "", &[], body2);
    let target = dom.add("b", "", &[], ghost);
    dom.set_children(html2, vec![body2]);
    dom.set_children(body2, vec![ghost]);
    dom.set_children(ghost, vec![target]);
    let r = run_with!(dom, html2, 2, target);
    assert_eq!(r, Some(" > b".to_string()));
}

// T18 (U10) — PURITY: матрица ×1000 — идентичные результат + ноги.
#[test]
fn purity_1000_full_sequence() {
    let (legs, result) = purity_x1000(|| {
        let (mut dom, html, p1) = std_tree();
        dom.set_qsa(TB_STD, 1);
        let r = run_with!(dom, html, 1, p1);
        (dom.log.into_inner(), r)
    });
    // Полная цепь case-1: tag ×10 + parent ×5 + children ×1 + id ×4 +
    // classList ×4 + esc ×3 + qsa ×1 = 28.
    assert_eq!(legs.len(), 28);
    assert_eq!(legs[0], "tag:6");
    assert_eq!(
        legs.last().map(String::as_str),
        Some(format!("qsa:{TB_STD}").as_str())
    );
    assert_eq!(result, Some(TB_STD.to_string()));
}
