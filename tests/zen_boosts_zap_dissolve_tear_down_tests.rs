// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `tearDown()` —
// `src/zen/boosts/ZenZapDissolve.sys.mjs:599` (Q0645 — size 37, SYNC):
// the GL-cleanup twin of reset_for_next_run (Q0644 — the B258
// initialize twin precedent). CANONICAL import path — the boosts-level
// flat re-export stays OFF (the name is carried by THREE modules:
// ZenSelectorComponent Q0587 + zap_overlay_ops Q0659 + this — the
// initialize B258 precedent). Pins from probe b262_probe.js T1–T10
// (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::zap_dissolve::tear_down;
use std::cell::RefCell;

const GL: u64 = 31;
const TEX: u64 = 41;
const BUF: u64 = 42;
const PROG: u64 = 43;
const WIN: u64 = 71;
const RAF: u64 = 51;
const CONTENT: u64 = 81;
const LOSE: u64 = 91;
const DOC: u64 = 11;

fn run(
    webgl: Option<u64>,
    texture: Option<u64>,
    buffer: Option<u64>,
    program: Option<u64>,
    window: Option<u64>,
    raf_id: Option<u64>,
    content: Option<u64>,
    lose_ctx: Option<u64>,
    remove_throws: bool,
    log: &RefCell<Vec<String>>,
) {
    tear_down(
        webgl,
        texture,
        buffer,
        program,
        window,
        raf_id,
        content,
        DOC,
        |gl, tex| log.borrow_mut().push(format!("deleteTexture:{gl}:{tex}")),
        || log.borrow_mut().push("textureNull".to_string()),
        |gl, buf| log.borrow_mut().push(format!("deleteBuffer:{gl}:{buf}")),
        || log.borrow_mut().push("bufferNull".to_string()),
        |gl, prog| log.borrow_mut().push(format!("deleteProgram:{gl}:{prog}")),
        || log.borrow_mut().push("programNull".to_string()),
        |gl, literal| {
            log.borrow_mut()
                .push(format!("getExtension:{gl}:{literal}"));
            lose_ctx
        },
        |lose| log.borrow_mut().push(format!("loseContext:{lose}")),
        |win, raf| match raf {
            Some(id) => log.borrow_mut().push(format!("cancel:{win}:{id}")),
            None => log.borrow_mut().push(format!("cancel:{win}:null")),
        },
        || log.borrow_mut().push("rafIdNull".to_string()),
        |doc, cont| {
            log.borrow_mut().push(format!("removeContent:{doc}:{cont}"));
            if remove_throws {
                Err("boom".to_string())
            } else {
                Ok(())
            }
        },
        || log.borrow_mut().push("contentNull".to_string()),
        |v| log.borrow_mut().push(format!("initialized:{v}")),
    );
}

fn full() -> [Option<u64>; 7] {
    [
        Some(GL),
        Some(TEX),
        Some(BUF),
        Some(PROG),
        Some(WIN),
        Some(RAF),
        Some(CONTENT),
    ]
}

#[test]
fn unit_full_leg_chain() {
    // T1: the FULL THIRTEEN-leg happy chain — the GL block (delete +
    // null pairs ×3 + getExtension + loseContext) then the five tail
    // legs; T8 witnessed: NO clear leg anywhere in the list (the twin
    // divergence — Q0644 has it).
    let log = RefCell::new(Vec::<String>::new());
    let f = full();
    run(
        f[0],
        f[1],
        f[2],
        f[3],
        f[4],
        f[5],
        f[6],
        Some(LOSE),
        false,
        &log,
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "deleteTexture:31:41".to_string(),
            "textureNull".to_string(),
            "deleteBuffer:31:42".to_string(),
            "bufferNull".to_string(),
            "deleteProgram:31:43".to_string(),
            "programNull".to_string(),
            "getExtension:31:WEBGL_lose_context".to_string(),
            "loseContext:91".to_string(),
            "cancel:71:51".to_string(),
            "rafIdNull".to_string(),
            "removeContent:11:81".to_string(),
            "contentNull".to_string(),
            "initialized:false".to_string(),
        ]
    );
}

#[test]
fn unit_gl_null_skips_block() {
    // T2: webgl None — the GL block SKIPS entirely (7 legs), the five
    // tail legs STILL RUN.
    let log = RefCell::new(Vec::<String>::new());
    let f = full();
    run(
        None,
        f[1],
        f[2],
        f[3],
        f[4],
        f[5],
        f[6],
        Some(LOSE),
        false,
        &log,
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "cancel:71:51".to_string(),
            "rafIdNull".to_string(),
            "removeContent:11:81".to_string(),
            "contentNull".to_string(),
            "initialized:false".to_string(),
        ]
    );
}

#[test]
fn unit_lose_context_optional_chain() {
    // T3/T9: the ?. optional chain — get_extension returning None
    // SKIPS loseContext (the block CONTINUES); the literal
    // «WEBGL_lose_context» rides VERBATIM into the seam (the
    // set_uniform1f B260 literal precedent).
    let log = RefCell::new(Vec::<String>::new());
    let f = full();
    run(f[0], f[1], f[2], f[3], f[4], f[5], f[6], None, false, &log);
    let legs = log.borrow();
    assert!(!legs.iter().any(|l| l.starts_with("loseContext")));
    assert_eq!(legs[6], "getExtension:31:WEBGL_lose_context");
    assert_eq!(legs[7], "cancel:71:51");
}

#[test]
fn unit_window_guard_and_unconditional_null() {
    // T4/T5: the LOOSE window != null guard — window None SKIPS the
    // cancel BUT rafIdNull rides UNCONDITIONALLY (the Q0644
    // asymmetry witness); window present + raf_id None — the cancel
    // fires WITH null (the #rafId rides AS-IS — no guard).
    let log = RefCell::new(Vec::<String>::new());
    let f = full();
    run(
        f[0],
        f[1],
        f[2],
        f[3],
        None,
        f[5],
        f[6],
        Some(LOSE),
        false,
        &log,
    );
    let legs = log.borrow();
    assert!(!legs.iter().any(|l| l.starts_with("cancel")));
    // GL block = 8 legs (deleteTexture/texNull/deleteBuffer/bufNull/
    // deleteProgram/progNull/getExtension/loseContext) → the
    // unconditional null-write at index 8.
    assert_eq!(legs[8], "rafIdNull");
    let log = RefCell::new(Vec::<String>::new());
    run(
        f[0],
        f[1],
        f[2],
        f[3],
        f[4],
        None,
        f[6],
        Some(LOSE),
        false,
        &log,
    );
    let legs = log.borrow();
    assert_eq!(legs[8], "cancel:71:null");
    assert_eq!(legs[9], "rafIdNull");
}

#[test]
fn unit_content_guards() {
    // T6: content None — the remove leg SKIPS, contentNull rides
    // UNCONDITIONALLY (second-to-last leg).
    let log = RefCell::new(Vec::<String>::new());
    let f = full();
    run(
        f[0],
        f[1],
        f[2],
        f[3],
        f[4],
        f[5],
        None,
        Some(LOSE),
        false,
        &log,
    );
    let legs = log.borrow();
    assert!(!legs.iter().any(|l| l.starts_with("removeContent")));
    assert_eq!(legs[legs.len() - 2], "contentNull");
    assert_eq!(legs[legs.len() - 1], "initialized:false");
}

#[test]
fn unit_silent_catch() {
    // T7: the remove seam returns Err — the EMPTY catch swallows it
    // SILENTLY (the Q3166 precedent — the exception travels AS DATA);
    // the call was ATTEMPTED (the leg logged), the tail legs STILL
    // RUN. (The probe model simulated throw-before-call; the port's
    // seam-is-called form is the faithful JS shape — the call happens,
    // then the exception is caught.)
    let log = RefCell::new(Vec::<String>::new());
    let f = full();
    run(
        f[0],
        f[1],
        f[2],
        f[3],
        f[4],
        f[5],
        f[6],
        Some(LOSE),
        true,
        &log,
    );
    let legs = log.borrow();
    assert!(legs.iter().any(|l| l == "removeContent:11:81"));
    assert_eq!(legs[legs.len() - 2], "contentNull");
    assert_eq!(legs[legs.len() - 1], "initialized:false");
}

#[test]
fn purity_1000_matrix() {
    // T8/T10 / purity x1000: the presence + throws matrix matches the
    // independent reference — stable answers, no drift. T8: the
    // reference NEVER contains a clear leg (the twin divergence);
    // the throws flag does NOT change the observable log (the empty
    // catch — the call is attempted either way).
    for i in 0..1000 {
        let webgl = if i % 2 == 0 { Some(GL) } else { None };
        let texture = if (i * 3) % 2 == 0 { Some(TEX) } else { None };
        let buffer = if (i * 5) % 2 == 0 { Some(BUF) } else { None };
        let program = if (i * 7) % 2 == 0 { Some(PROG) } else { None };
        let lose_ctx = if (i * 11) % 2 == 0 { Some(LOSE) } else { None };
        let window = if (i * 13) % 2 == 0 { Some(WIN) } else { None };
        let raf_id = if (i * 17) % 2 == 0 { Some(RAF) } else { None };
        let content = if (i * 19) % 2 == 0 {
            Some(CONTENT)
        } else {
            None
        };
        let remove_throws = i % 4 == 0;
        let log = RefCell::new(Vec::<String>::new());
        run(
            webgl,
            texture,
            buffer,
            program,
            window,
            raf_id,
            content,
            lose_ctx,
            remove_throws,
            &log,
        );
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
            if let Some(prog) = program {
                want.push(format!("deleteProgram:{gl}:{prog}"));
                want.push("programNull".to_string());
            }
            want.push(format!("getExtension:{gl}:WEBGL_lose_context"));
            if let Some(lose) = lose_ctx {
                want.push(format!("loseContext:{lose}"));
            }
        }
        if let Some(win) = window {
            match raf_id {
                Some(id) => want.push(format!("cancel:{win}:{id}")),
                None => want.push(format!("cancel:{win}:null")),
            }
        }
        want.push("rafIdNull".to_string());
        if let Some(cont) = content {
            want.push(format!("removeContent:{DOC}:{cont}"));
        }
        want.push("contentNull".to_string());
        want.push("initialized:false".to_string());
        assert_eq!(*log.borrow(), want, "case {i}");
    }
}
