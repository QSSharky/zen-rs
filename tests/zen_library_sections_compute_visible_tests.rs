//! B399 tests — `compute_visible` (Q1553, decision B5).
//! JS ground truth: probe b399_probe.js 15/15 (CV1–CV14b).
//! Независимая reference-модель (рекурсивный reverse-walk) против
//! порта — чистый Rust, без Node.

use std::cell::Cell;

use rewritten_rust::zen::library::sections::downloads::compute_visible;

/// Test row: generic opaque pass-through carrier — the port
/// NEVER inspects it; all legs ride the host seams.
#[derive(Clone, Debug, PartialEq)]
struct Row {
    id: &'static str,
    file_type: Option<&'static str>,
    end_time: f64,
}

fn rows() -> Vec<Row> {
    vec![
        Row {
            id: "a",
            file_type: Some("img"),
            end_time: 150.0,
        },
        Row {
            id: "b",
            file_type: Some("doc"),
            end_time: 50.0,
        },
        Row {
            id: "c",
            file_type: None,
            end_time: f64::NAN,
        },
    ]
}

fn call(limit: usize, query: &str, types: Vec<String>, cutoff: f64) -> Vec<String> {
    let dl = rows();
    let out = compute_visible(
        &dl,
        limit,
        query,
        || types,
        || cutoff,
        &|d: &Row| d.file_type.map(str::to_owned),
        &|d: &Row| d.end_time,
        &|d: &Row| d.id != "skip",
    );
    out.into_iter().map(|r| r.id.to_owned()).collect()
}

/// CV1 — reverse-order: без фильтров [c,b,a] (свежие первыми).
#[test]
fn reverse_order() {
    let dl = rows();
    let out = compute_visible(
        &dl,
        100,
        "",
        Vec::<String>::new,
        || 0.0,
        &|_: &Row| None,
        &|_: &Row| 0.0,
        &|_: &Row| true,
    );
    let ids: Vec<&str> = out.iter().map(|r| r.id).collect();
    assert_eq!(ids, ["c", "b", "a"]);
}

/// CV2 — types пуст -> file_type шов НЕ вызван (&& short-circuit).
#[test]
fn types_empty_short_circuits_file_type() {
    let dl = rows();
    let calls = Cell::new(0usize);
    let out = compute_visible(
        &dl,
        100,
        "",
        Vec::<String>::new,
        || 0.0,
        &|_: &Row| {
            calls.set(calls.get() + 1);
            None
        },
        &|_: &Row| 0.0,
        &|_: &Row| true,
    );
    assert_eq!(calls.get(), 0, "file_type шов не должен вызываться");
    assert_eq!(out.len(), 3);
}

/// CV3 — types непуст: include проходит / exclude skip; шов
/// вызван ПО РАЗУ на download.
#[test]
fn types_filter() {
    let dl = rows();
    let calls = Cell::new(0usize);
    let out = compute_visible(
        &dl,
        100,
        "",
        || vec!["img".to_owned()],
        || 0.0,
        &|d: &Row| {
            calls.set(calls.get() + 1);
            d.file_type.map(str::to_owned)
        },
        &|_: &Row| 0.0,
        &|_: &Row| true,
    );
    assert_eq!(calls.get(), 3);
    let ids: Vec<&str> = out.iter().map(|r| r.id).collect();
    // Reverse-order: c (None) skip, b (doc) skip, a (img) pass.
    assert_eq!(ids, ["a"]);
}

/// CV4 — fileType None + types непуст -> includes(undefined) =
/// false -> SKIP.
#[test]
fn file_type_none_skips() {
    let ids = call(100, "", vec!["doc".to_owned()], 0.0);
    assert_eq!(ids, ["b"], "только doc-запись проходит");
}

/// CV5 — cutoff=0 FALSY -> guard неактивен ( endTime=0/NaN
/// проходят).
#[test]
fn cutoff_zero_inactive() {
    let dl = rows(); // a:150, b:50, c:NaN
    let out = compute_visible(
        &dl,
        100,
        "",
        Vec::<String>::new,
        || 0.0,
        &|_: &Row| None,
        &|d: &Row| d.end_time,
        &|_: &Row| true,
    );
    assert_eq!(
        out.len(),
        3,
        "cutoff=0 — guard выключен, endTime не читается"
    );
}

/// CV6 — cutoff активен: endTime >= cutoff проходит; < skip;
/// NaN skip.
#[test]
fn cutoff_active_legs() {
    let ids = call(100, "", vec![], 100.0);
    assert_eq!(ids, ["a"], "a=150 >= 100; b=50 < 100; c=NaN skip");
}

/// CV7 — cutoff=NaN FALSY -> guard НЕАКТИВЕН (JS-truthiness).
#[test]
fn cutoff_nan_inactive() {
    let ids = call(100, "", vec![], f64::NAN);
    assert_eq!(ids, ["c", "b", "a"], "NaN falsy — guard выключен");
}

/// CV8 — cutoff=Infinity TRUTHY -> guard активен; конечный skip;
/// endTime=Infinity проходит.
#[test]
fn cutoff_infinity() {
    let dl = vec![
        Row {
            id: "fin",
            file_type: None,
            end_time: 1e9,
        },
        Row {
            id: "inf",
            file_type: None,
            end_time: f64::INFINITY,
        },
    ];
    let out = compute_visible(
        &dl,
        100,
        "",
        Vec::<String>::new,
        || f64::INFINITY,
        &|_: &Row| None,
        &|d: &Row| d.end_time,
        &|_: &Row| true,
    );
    let ids: Vec<&str> = out.iter().map(|r| r.id).collect();
    assert_eq!(
        ids,
        ["inf"],
        "1e9 < Infinity skip; Infinity >= Infinity pass"
    );
}

/// CV9 — пустой query -> matches_query шов НЕ вызван (||
/// short-circuit).
#[test]
fn empty_query_short_circuits_matches() {
    let dl = rows();
    let calls = Cell::new(0usize);
    let out = compute_visible(
        &dl,
        100,
        "",
        Vec::<String>::new,
        || 0.0,
        &|_: &Row| None,
        &|_: &Row| 0.0,
        &|_: &Row| {
            calls.set(calls.get() + 1);
            true
        },
    );
    assert_eq!(calls.get(), 0);
    assert_eq!(out.len(), 3);
}

/// CV10 — query непуст: matches_query вызван для дошедших;
/// false -> skip.
#[test]
fn query_filter() {
    let dl = vec![
        Row {
            id: "a",
            file_type: None,
            end_time: 0.0,
        },
        Row {
            id: "b",
            file_type: None,
            end_time: 0.0,
        },
    ];
    let out = compute_visible(
        &dl,
        100,
        "x",
        Vec::<String>::new,
        || 0.0,
        &|_: &Row| None,
        &|_: &Row| 0.0,
        &|d: &Row| d.id == "a",
    );
    let ids: Vec<&str> = out.iter().map(|r| r.id).collect();
    assert_eq!(ids, ["a"], "b не match'ится; reverse-order сохраняет a");
}

/// CV11 — limit PUSH-THEN-CHECK quirk: limit=0 -> 1 элемент;
/// -1 (usize MAX) -> 1; 1 -> 1; 2 -> 2 (reverse-order);
/// 100 -> все.
#[test]
fn limit_push_then_check_quirk() {
    let dl = vec![
        Row {
            id: "a",
            file_type: None,
            end_time: 0.0,
        },
        Row {
            id: "b",
            file_type: None,
            end_time: 0.0,
        },
        Row {
            id: "c",
            file_type: None,
            end_time: 0.0,
        },
    ];
    let run = |limit: usize| -> Vec<String> {
        compute_visible(
            &dl,
            limit,
            "",
            Vec::<String>::new,
            || 0.0,
            &|_: &Row| None,
            &|_: &Row| 0.0,
            &|_: &Row| true,
        )
        .into_iter()
        .map(|r| r.id.to_owned())
        .collect()
    };
    assert_eq!(run(0).len(), 1, "QUIRK: limit=0 -> один элемент");
    assert_eq!(run(1).len(), 1);
    let two = run(2);
    assert_eq!(two.len(), 2);
    assert_eq!(
        two,
        vec!["c".to_owned(), "b".to_owned()],
        "reverse-order при limit=2"
    );
    assert_eq!(run(100).len(), 3);
}

/// CV12 — guard-order: порядок швов по итерации file_type ->
/// end_time -> matches_query; skip по type = endTime/matches
/// НЕ вызываются.
#[test]
fn guard_order_and_call_counts() {
    let dl = vec![
        Row {
            id: "a",
            file_type: Some("img"),
            end_time: 150.0,
        },
        Row {
            id: "b",
            file_type: Some("doc"),
            end_time: 150.0,
        },
    ];
    let ft = Cell::new(0usize);
    let et = Cell::new(0usize);
    let mq = Cell::new(0usize);
    let out = compute_visible(
        &dl,
        100,
        "q",
        || vec!["img".to_owned()],
        || 100.0,
        &|d: &Row| {
            ft.set(ft.get() + 1);
            d.file_type.map(str::to_owned)
        },
        &|_: &Row| {
            et.set(et.get() + 1);
            150.0
        },
        &|_: &Row| {
            mq.set(mq.get() + 1);
            true
        },
    );
    assert_eq!(
        (ft.get(), et.get(), mq.get()),
        (2, 1, 1),
        "b skip по type; a проходит все три"
    );
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].id, "a");
}

/// CV12b — && SHORT-CIRCUIT end_time: cutoff falsy -> шов
/// endTime НЕ вызван НИ РАЗУ.
#[test]
fn cutoff_falsy_short_circuits_end_time() {
    let dl = rows();
    let et = Cell::new(0usize);
    let out = compute_visible(
        &dl,
        100,
        "",
        Vec::<String>::new,
        || 0.0,
        &|_: &Row| None,
        &|_: &Row| {
            et.set(et.get() + 1);
            0.0
        },
        &|_: &Row| true,
    );
    assert_eq!(et.get(), 0, "cutoff falsy — end_time шов не вызван");
    assert_eq!(out.len(), 3);
}

/// CV13 — пустой список: BARE-швы ВСЁ РАВНО вызваны ОДИН раз
/// (до цикла).
#[test]
fn empty_list_bare_seams_once() {
    let at = Cell::new(0usize);
    let wc = Cell::new(0usize);
    let out = compute_visible(
        &[] as &[Row],
        100,
        "",
        || {
            at.set(at.get() + 1);
            Vec::new()
        },
        || {
            wc.set(wc.get() + 1);
            0.0
        },
        &|_: &Row| None,
        &|_: &Row| 0.0,
        &|_: &Row| true,
    );
    assert_eq!(out.len(), 0);
    assert_eq!(
        (at.get(), wc.get()),
        (1, 1),
        "BARE-швы до цикла — ровно по одному вызову"
    );
}

/// CV14 — PURITY: 1000 прогонов идентичны + независимая
/// reference-модель (reverse while-walk, push-then-check —
/// другая форма, чем rev-итератор порта) на комбинациях.
#[test]
fn purity_and_reference_model() {
    // Reference-модель: reverse while-walk с JS-семантиками
    // (push-then-check; && / || short-circuit; NaN-ноги).
    fn ref_walk(
        dl: &[Row],
        limit: usize,
        types: &[String],
        cutoff: f64,
        query: &str,
    ) -> Vec<String> {
        let mut acc: Vec<String> = Vec::new();
        let mut i = dl.len();
        while i > 0 {
            i -= 1;
            let d = &dl[i];
            // type-guard (&& short-circuit)
            if !types.is_empty() && !types.iter().any(|t| d.file_type == Some(t.as_str())) {
                continue;
            }
            // cutoff-guard (&& short-circuit + NaN-ноги)
            let cutoff_truthy = cutoff != 0.0 && !cutoff.is_nan();
            if cutoff_truthy && !(d.end_time >= cutoff) {
                continue;
            }
            // query-guard (|| short-circuit)
            if query.is_empty() || d.id != "skip" {
                acc.push(d.id.to_owned());
                // PUSH-THEN-CHECK (QUIRK: limit=0 -> 1 элемент)
                if acc.len() >= limit {
                    break;
                }
            }
        }
        acc
    }

    let dl = rows();
    let type_sets: Vec<Vec<String>> = vec![vec![], vec!["img".to_owned()], vec!["doc".to_owned()]];
    let cutoffs = [0.0, 100.0, f64::NAN, f64::INFINITY];
    for types in &type_sets {
        for cutoff in cutoffs {
            for limit in [0usize, 1, 2, 100] {
                let expected = ref_walk(&dl, limit, types, cutoff, "q");
                let port = call(limit, "q", types.clone(), cutoff);
                assert_eq!(
                    port, expected,
                    "types={types:?} cutoff={cutoff} limit={limit}"
                );
            }
        }
    }

    // Purity: 1000 прогонов.
    let first = call(5, "q", vec!["img".to_owned()], 100.0);
    for _ in 0..1000 {
        assert_eq!(call(5, "q", vec!["img".to_owned()], 100.0), first);
    }
}
