// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#resetForNextRun()` —
// `src/zen/boosts/ZenZapDissolve.sys.mjs:567` (Q0644 — size 28, SYNC):
// the GL-cleanup twin of tearDown (Q0645 — the B258 initialize twin
// precedent). Pins from probe b262_probe.js R1–R8 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::reset_for_next_run;
use std::cell::RefCell;

const GL: u64 = 31;
const TEX: u64 = 41;
const BUF: u64 = 42;
const RAF: u64 = 51;
const COMPLETE: u64 = 61;

fn run(
    webgl: Option<u64>,
    texture: Option<u64>,
    buffer: Option<u64>,
    raf_id: Option<u64>,
    on_complete: Option<u64>,
    log: &RefCell<Vec<String>>,
) {
    reset_for_next_run(
        webgl,
        texture,
        buffer,
        raf_id,
        on_complete,
        |gl, tex| log.borrow_mut().push(format!("deleteTexture:{gl}:{tex}")),
        || log.borrow_mut().push("textureNull".to_string()),
        |gl, buf| log.borrow_mut().push(format!("deleteBuffer:{gl}:{buf}")),
        || log.borrow_mut().push("bufferNull".to_string()),
        |gl| log.borrow_mut().push(format!("clear:{gl}")),
        |v| log.borrow_mut().push(format!("hasTriggered:{v}")),
        |v| log.borrow_mut().push(format!("animStart:{v}")),
        |id| log.borrow_mut().push(format!("cancel:{id}")),
        || log.borrow_mut().push("rafIdNull".to_string()),
        || log.borrow_mut().push("onComplete".to_string()),
        || log.borrow_mut().push("onCompleteNull".to_string()),
    );
}

fn full() -> (
    Option<u64>,
    Option<u64>,
    Option<u64>,
    Option<u64>,
    Option<u64>,
) {
    (Some(GL), Some(TEX), Some(BUF), Some(RAF), Some(COMPLETE))
}

#[test]
fn unit_full_leg_chain() {
    // R1: the FULL ELEVEN-leg happy chain — the GL block (delete +
    // null pairs ×2 + clear) then the six tail legs in source order.
    let log = RefCell::new(Vec::<String>::new());
    let (w, t, b, r, c) = full();
    run(w, t, b, r, c, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "deleteTexture:31:41".to_string(),
            "textureNull".to_string(),
            "deleteBuffer:31:42".to_string(),
            "bufferNull".to_string(),
            "clear:31".to_string(),
            "hasTriggered:false".to_string(),
            "animStart:-1".to_string(),
            "cancel:51".to_string(),
            "rafIdNull".to_string(),
            "onComplete".to_string(),
            "onCompleteNull".to_string(),
        ]
    );
}

#[test]
fn unit_gl_null_skips_block() {
    // R2: webgl None — the GL block SKIPS entirely (5 legs), the six
    // tail legs STILL RUN.
    let log = RefCell::new(Vec::<String>::new());
    let (_, t, b, r, c) = full();
    run(None, t, b, r, c, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "hasTriggered:false".to_string(),
            "animStart:-1".to_string(),
            "cancel:51".to_string(),
            "rafIdNull".to_string(),
            "onComplete".to_string(),
            "onCompleteNull".to_string(),
        ]
    );
}

#[test]
fn unit_handles_guard_independently() {
    // R3/R4: texture and buffer guard INDEPENDENTLY — one null skips
    // only its own pair.
    let log = RefCell::new(Vec::<String>::new());
    let (w, _, b, r, c) = full();
    run(w, None, b, r, c, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "deleteBuffer:31:42".to_string(),
            "bufferNull".to_string(),
            "clear:31".to_string(),
            "hasTriggered:false".to_string(),
            "animStart:-1".to_string(),
            "cancel:51".to_string(),
            "rafIdNull".to_string(),
            "onComplete".to_string(),
            "onCompleteNull".to_string(),
        ]
    );
    let log = RefCell::new(Vec::<String>::new());
    let (w, t, _, r, c) = full();
    run(w, t, None, r, c, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "deleteTexture:31:41".to_string(),
            "textureNull".to_string(),
            "clear:31".to_string(),
            "hasTriggered:false".to_string(),
            "animStart:-1".to_string(),
            "cancel:51".to_string(),
            "rafIdNull".to_string(),
            "onComplete".to_string(),
            "onCompleteNull".to_string(),
        ]
    );
}

#[test]
fn unit_raf_guard_skips_pair() {
    // R5: raf_id None — the truthiness guard SKIPS BOTH the cancel
    // and the null-write legs; the tail ends at onCompleteNull.
    let log = RefCell::new(Vec::<String>::new());
    let (w, t, b, _, c) = full();
    run(w, t, b, None, c, &log);
    let legs = log.borrow();
    assert!(!legs.iter().any(|l| l.starts_with("cancel")));
    assert!(!legs.iter().any(|l| l == "rafIdNull"));
    assert_eq!(legs.last().expect("legs present"), "onCompleteNull");
}

#[test]
fn unit_on_complete_absent() {
    // R6: on_complete None — the call + null-write legs SKIP; the
    // tail ends at rafIdNull.
    let log = RefCell::new(Vec::<String>::new());
    let (w, t, b, r, _) = full();
    run(w, t, b, r, None, &log);
    let legs = log.borrow();
    assert!(!legs.iter().any(|l| l == "onComplete"));
    assert!(!legs.iter().any(|l| l == "onCompleteNull"));
    assert_eq!(legs.last().expect("legs present"), "rafIdNull");
}

#[test]
fn unit_constants_verbatim() {
    // R7: the CONSTANT values ride VERBATIM — hasTriggered false,
    // animStart -1 (f64 Display «-1»); clear carries ONLY the gl
    // handle (COLOR_BUFFER_BIT ENCAPSULATED — the B260 precedent).
    let log = RefCell::new(Vec::<String>::new());
    let (w, t, b, r, c) = full();
    run(w, t, b, r, c, &log);
    let legs = log.borrow();
    assert_eq!(legs[4], "clear:31");
    assert_eq!(legs[5], "hasTriggered:false");
    assert_eq!(legs[6], "animStart:-1");
}

#[test]
fn purity_1000_presence_matrix() {
    // R8 / purity x1000: the presence matrix (5 handles × 2 states)
    // matches the independent reference — stable answers, no drift.
    for i in 0..1000 {
        let webgl = if i % 2 == 0 { Some(GL) } else { None };
        let texture = if (i * 3) % 2 == 0 { Some(TEX) } else { None };
        let buffer = if (i * 5) % 2 == 0 { Some(BUF) } else { None };
        let raf_id = if (i * 7) % 2 == 0 { Some(RAF) } else { None };
        let on_complete = if (i * 11) % 2 == 0 {
            Some(COMPLETE)
        } else {
            None
        };
        let log = RefCell::new(Vec::<String>::new());
        run(webgl, texture, buffer, raf_id, on_complete, &log);
        // Independent reference:
        let mut want = Vec::<String>::new();
        if let Some(gl) = webgl {
            if let Some(tex) = texture {
                want.push(format!("deleteTexture:{gl}:{tex}"));
                want.push("textureNull".to_string());
            }
            if let Some(buf) = buffer {
                want.push(format!("deleteBuffer:{gl}:{buf}"));
                want.push("bufferNull".to_string());
            }
            want.push(format!("clear:{gl}"));
        }
        want.push("hasTriggered:false".to_string());
        want.push("animStart:-1".to_string());
        if let Some(id) = raf_id {
            want.push(format!("cancel:{id}"));
            want.push("rafIdNull".to_string());
        }
        if on_complete.is_some() {
            want.push("onComplete".to_string());
            want.push("onCompleteNull".to_string());
        }
        assert_eq!(*log.borrow(), want, "case {i}");
    }
}
