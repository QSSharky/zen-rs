// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#draw(time)` —
// `src/zen/boosts/ZenZapDissolve.sys.mjs:461` (Q0638 — size 20, SYNC):
// the useProgram-first leg; the STRICT === -1 guard with the
// READ-AFTER-WRITE quirk (the first-frame elapsed is ALWAYS 0); the
// STRICT > duration guard with the EARLY RETURN; the «u_ElapsedTime»
// literal via the Q0627 DONE set_uniform1f port DIRECT; the drawArrays
// 0 literal; the final requestDraw via the Q0636 DONE request_draw
// port DIRECT (the discarded handle). Pins from probe b260_probe.js
// D1–D11 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::boosts::{draw, UniformLocation};
use std::cell::RefCell;

fn run(start: f64, time: f64, duration: f64, count: u32, log: &RefCell<Vec<String>>) {
    draw(
        31,
        32,
        start,
        time,
        duration,
        count,
        |gl, program| log.borrow_mut().push(format!("useProgram:{gl}:{program}")),
        |gl| log.borrow_mut().push(format!("clear:{gl}")),
        |t| log.borrow_mut().push(format!("startTime:{t}")),
        || log.borrow_mut().push("reset".to_string()),
        |name| {
            log.borrow_mut().push(format!("uniformName:{name}"));
            UniformLocation
        },
        |_loc, v| log.borrow_mut().push(format!("uniform1f:{v}")),
        |gl, first, cnt| {
            log.borrow_mut()
                .push(format!("drawArrays:{gl}:{first}:{cnt}"))
        },
        |_t| {},
        |callback| {
            log.borrow_mut().push("schedule".to_string());
            // the wrapper passthrough is the B255 request_draw territory —
            // the callback is parked, not fired here.
            let _ = callback;
            0
        },
    );
}

#[test]
fn unit_use_program_first() {
    // D1: the useProgram leg comes FIRST (gl + program).
    let log = RefCell::new(Vec::<String>::new());
    run(500.0, 1000.0, 2000.0, 100, &log);
    assert_eq!(log.borrow()[0], "useProgram:31:32");
}

#[test]
fn unit_guard_writes_time_and_elapsed_zero() {
    // D2/D2b: the STRICT === -1 guard writes `time`; the READ-AFTER-WRITE
    // quirk — elapsed = time - time = 0 (NOT time + 1); the uniform
    // carries 0.
    let log = RefCell::new(Vec::<String>::new());
    run(-1.0, 1000.0, 2000.0, 100, &log);
    let legs = log.borrow();
    assert_eq!(legs[1], "startTime:1000");
    assert_eq!(legs[4], "uniform1f:0");
}

#[test]
fn unit_no_write_when_start_set() {
    // D2c/D2d: the start !== -1 → NO write leg, elapsed = time - start;
    // the STRICT === — -0.999 does NOT fire the guard. The leg order:
    // useProgram → clear → the TWO uniform legs → drawArrays → schedule
    // (the JS: gl.clear BEFORE setUniform1f).
    let log = RefCell::new(Vec::<String>::new());
    run(500.0, 1000.0, 2000.0, 100, &log);
    let legs = log.borrow();
    assert!(!legs.iter().any(|l| l.starts_with("startTime")));
    assert_eq!(legs[1], "clear:31");
    assert_eq!(legs[2], "uniformName:u_ElapsedTime");
    assert_eq!(legs[3], "uniform1f:500");
    let log = RefCell::new(Vec::<String>::new());
    run(-0.999, 1000.0, 2000.0, 100, &log);
    assert!(!log.borrow().iter().any(|l| l.starts_with("startTime")));
}

#[test]
fn unit_overrun_reset_and_return() {
    // D3/D4: the elapsed > duration → the reset leg + EARLY RETURN — no
    // tail legs (no clear/uniform/drawArrays/schedule).
    let log = RefCell::new(Vec::<String>::new());
    run(2000.0, 3000.0, 500.0, 100, &log);
    assert_eq!(
        *log.borrow(),
        vec!["useProgram:31:32".to_string(), "reset".to_string()]
    );
}

#[test]
fn unit_boundary_eq_duration_continues() {
    // D5: the STRICT > boundary — elapsed == duration → FALSE → the
    // continue path (schedule LAST).
    let log = RefCell::new(Vec::<String>::new());
    run(2500.0, 3000.0, 500.0, 100, &log);
    assert_eq!(log.borrow().last().expect("legs present"), "schedule");
    // D5b: the guard + boundary together — the first-frame elapsed 0 ≤
    // duration → continue.
    let log = RefCell::new(Vec::<String>::new());
    run(-1.0, 500.0, 500.0, 100, &log);
    assert_eq!(log.borrow().last().expect("legs present"), "schedule");
}

#[test]
fn unit_full_happy_order() {
    // D6/D7/D8: the «u_ElapsedTime» literal VERBATIM (via the DONE
    // set_uniform1f port — the TWO uniform legs AFTER the clear leg —
    // the JS: gl.clear BEFORE setUniform1f); the drawArrays 0 literal +
    // count; the schedule LAST (the handle discarded); the FULL order.
    let log = RefCell::new(Vec::<String>::new());
    run(500.0, 1000.0, 2000.0, 7, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "useProgram:31:32".to_string(),
            "clear:31".to_string(),
            "uniformName:u_ElapsedTime".to_string(),
            "uniform1f:500".to_string(),
            "drawArrays:31:0:7".to_string(),
            "schedule".to_string(),
        ]
    );
}

#[test]
fn purity_1000_guard_matrix() {
    // D10/D11 / purity x1000: the guard matrix × the NaN spread match
    // the independent reference — stable answers, no drift.
    for i in 0..1000 {
        let start = [-1.0, 500.0, 1500.0, 2000.0, -0.999][i % 5];
        let time = if i % 11 == 0 {
            f64::NAN
        } else {
            (i % 3000) as f64
        };
        let duration = (i % 700) as f64;
        let log = RefCell::new(Vec::<String>::new());
        run(start, time, duration, (i % 50) as u32, &log);
        // Independent reference (the probe D11 model) — the
        // read-after-write: the guard case reads the WRITTEN field
        // (time - time — NaN for NaN/±Inf time, NOT 0); the formula
        // covers the whole spread.
        let guard = start == -1.0;
        let start_ref = if guard { time } else { start };
        let elapsed = time - start_ref;
        let over = elapsed > duration; // NaN > x → false (JS agreement)
        let mut want = vec!["useProgram:31:32".to_string()];
        if guard {
            want.push(format!("startTime:{time}"));
        }
        if over {
            want.push("reset".to_string());
        } else {
            // JS order: clear AFTER the guard, uniform via set_uniform1f
            // (the TWO legs), drawArrays, schedule.
            want.push("clear:31".to_string());
            want.push("uniformName:u_ElapsedTime".to_string());
            want.push(format!("uniform1f:{elapsed}"));
            want.push(format!("drawArrays:31:0:{}", i % 50));
            want.push("schedule".to_string());
        }
        assert_eq!(*log.borrow(), want, "case {i}");
    }
}
