// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::zen::common::page;
    use crate::zen::common::ZenCommonActions;
    use crate::zen::common::{
        schedule_hide, spring_visual_duration, SpringProgressSample, TimerHandle,
        ToastHideCallback, ToastTimeoutStore,
    };

    #[test]
    fn test_get_current_urls() {
        let actions = ZenCommonActions;
        let (urls, is_multiple) = actions.get_current_urls();
        assert!(urls.is_empty());
        assert!(!is_multiple);
    }

    #[test]
    fn test_should_close_tab_on_back() {
        let actions = ZenCommonActions;
        assert!(actions.should_close_tab_on_back());
    }

    // B026 unit: Q0870 `page` (modulo wrap-around indexing).

    #[test]
    fn test_page_wraps_in_range() {
        let pages: Vec<String> = vec!["a".into(), "b".into(), "c".into()];
        assert_eq!(page(&pages, 0).map(String::as_str), Some("a"));
        assert_eq!(page(&pages, 2).map(String::as_str), Some("c"));
        // i >= len wraps: 3 % 3 = 0, 7 % 3 = 1.
        assert_eq!(page(&pages, 3).map(String::as_str), Some("a"));
        assert_eq!(page(&pages, 7).map(String::as_str), Some("b"));
    }

    #[test]
    fn test_page_negative_is_none() {
        let pages: Vec<String> = vec!["a".into(), "b".into()];
        // JS: -1 % 2 = -1 -> pages[-1] -> undefined (no negative keys).
        assert_eq!(page(&pages, -1), None);
        assert_eq!(page(&pages, -5).map(String::as_str), None);
    }

    #[test]
    fn test_page_empty_is_none() {
        let pages: Vec<String> = Vec::new();
        // JS: i % 0 = NaN -> pages[NaN] -> undefined; the model guards
        // the empty case before the modulo (no division by zero).
        assert_eq!(page(&pages, 0), None);
        assert_eq!(page(&pages, 5), None);
    }

    #[test]
    fn test_page_i64_min_even_length_resolves_to_zero() {
        let pages: Vec<String> = vec!["a".into(), "b".into()];
        // JS on f64: -2^63 % 2 = -0 and String(-0) === "0" -> pages[0];
        // Rust: i64::MIN % 2 = 0 -> pages[0]. Same index (pinned).
        assert_eq!(page(&pages, i64::MIN).map(String::as_str), Some("a"));
    }

    // B034 unit: Q0760 `scheduleHide` (ZenToasts.mjs:109-112).

    #[test]
    fn test_schedule_hide_clears_pending_timer_first() {
        // Pinned order: #clearTimer(messageId) runs BEFORE the setTimeout
        // dispatch (ZenToasts.mjs:110-111); the show() head comment
        // (:31-33) pins why: a pending auto-hide must not fire mid re-arm.
        let mut store = ToastTimeoutStore::new();
        let log = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
        let log_clear = std::rc::Rc::clone(&log);
        let log_set = std::rc::Rc::clone(&log);
        schedule_hide(
            &mut store,
            "m1",
            ToastHideCallback,
            2000.0,
            move |id| log_clear.borrow_mut().push(format!("clear:{id}")),
            move |_hide, _timeout| {
                log_set.borrow_mut().push("set".to_string());
                TimerHandle
            },
        );
        assert_eq!(
            *log.borrow(),
            vec!["clear:m1".to_string(), "set".to_string()]
        );
        assert_eq!(store.timeouts.get("m1"), Some(&TimerHandle));
    }

    #[test]
    fn test_schedule_hide_forwards_arguments_verbatim() {
        // message_id goes to clear_timer; timeout_ms goes verbatim to
        // set_timeout (no coercion: the JS number domain is f64).
        let mut store = ToastTimeoutStore::new();
        let seen_id = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
        let seen_timeout = std::rc::Rc::new(std::cell::RefCell::new(f64::NAN));
        let id_c = std::rc::Rc::clone(&seen_id);
        let timeout_c = std::rc::Rc::clone(&seen_timeout);
        schedule_hide(
            &mut store,
            "toast-42",
            ToastHideCallback,
            3500.5,
            move |id| *id_c.borrow_mut() = id.to_string(),
            move |_hide, timeout| {
                *timeout_c.borrow_mut() = timeout;
                TimerHandle
            },
        );
        assert_eq!(seen_id.borrow().as_str(), "toast-42");
        assert_eq!(*seen_timeout.borrow(), 3500.5);
    }

    #[test]
    fn test_schedule_hide_rearm_keeps_one_entry_per_message() {
        // The show() mouseout re-arm (:56-58) re-schedules under the same
        // message id: clear runs on every re-arm and the map keeps exactly
        // one entry per id (Map.set overwrites). TimerHandle is an opaque
        // unit carrier — entries are verified by count and key, not by
        // handle value (recorded limitation).
        let mut store = ToastTimeoutStore::new();
        let clears = std::rc::Rc::new(std::cell::RefCell::new(0usize));
        let sets = std::rc::Rc::new(std::cell::RefCell::new(0usize));
        for _ in 0..2 {
            let c = std::rc::Rc::clone(&clears);
            let s = std::rc::Rc::clone(&sets);
            schedule_hide(
                &mut store,
                "m1",
                ToastHideCallback,
                2000.0,
                move |_| *c.borrow_mut() += 1,
                move |_hide, _timeout| {
                    *s.borrow_mut() += 1;
                    TimerHandle
                },
            );
        }
        assert_eq!(*clears.borrow(), 2);
        assert_eq!(*sets.borrow(), 2);
        assert_eq!(store.timeouts.len(), 1);
        assert_eq!(store.timeouts.get("m1"), Some(&TimerHandle));
    }

    // B034 unit: Q0768 `springVisualDuration` (ZenUIManager.mjs:234-237).

    #[test]
    fn test_spring_visual_duration_nominal_scales_by_settle_ratio() {
        // settleRatio = springProgress(1000, bounce).duration / 1000;
        // return duration / settleRatio (literals pinned). 500 / 0.5 = 1000.
        let seen = std::rc::Rc::new(std::cell::RefCell::new(None::<(f64, f64)>));
        let seen_c = std::rc::Rc::clone(&seen);
        let result = spring_visual_duration(500.0, None, move |d, b| {
            *seen_c.borrow_mut() = Some((d, b));
            SpringProgressSample { duration: 500.0 }
        });
        assert_eq!(*seen.borrow(), Some((1000.0, 0.0)));
        assert_eq!(result, 1000.0);
    }

    #[test]
    fn test_spring_visual_duration_bounce_default_and_passthrough() {
        // bounce = 0 default -> None falls back to 0.0; Some(b) forwards
        // verbatim (default-parameter precedent: send_notify B006).
        let seen = std::rc::Rc::new(std::cell::RefCell::new(None::<(f64, f64)>));
        let seen_c = std::rc::Rc::clone(&seen);
        spring_visual_duration(100.0, None, move |d, b| {
            *seen_c.borrow_mut() = Some((d, b));
            SpringProgressSample { duration: 100.0 }
        });
        assert_eq!(*seen.borrow(), Some((1000.0, 0.0)));
        let seen2 = std::rc::Rc::new(std::cell::RefCell::new(None::<(f64, f64)>));
        let seen2_c = std::rc::Rc::clone(&seen2);
        spring_visual_duration(100.0, Some(0.7), move |d, b| {
            *seen2_c.borrow_mut() = Some((d, b));
            SpringProgressSample { duration: 100.0 }
        });
        assert_eq!(*seen2.borrow(), Some((1000.0, 0.7)));
    }

    #[test]
    fn test_spring_visual_duration_zero_settle_ratio_is_infinite() {
        // settleRatio = 0 / 1000 = 0 -> duration / 0 = +inf per IEEE,
        // exactly as the original JS (no throw, no panic path).
        let result =
            spring_visual_duration(500.0, None, |_d, _b| SpringProgressSample { duration: 0.0 });
        assert!(result.is_infinite());
        assert!(result.is_sign_positive());
    }

    #[test]
    fn test_spring_visual_duration_zero_over_zero_is_nan() {
        // 0 / 0 -> NaN (IEEE semantics, identical to the original).
        let result =
            spring_visual_duration(0.0, None, |_d, _b| SpringProgressSample { duration: 0.0 });
        assert!(result.is_nan());
    }
}
