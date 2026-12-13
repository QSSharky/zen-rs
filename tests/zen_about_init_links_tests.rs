// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room port of `#initLinks` (Q0406). Original
// `src/zen/about/zen-about.js:153-171`: falsy releaseNotesURL guard —
// href set (:156-157) or releaseNotes.remove() (:158-160); content click
// listener (:161-170): closest("a[href]") guard + event.button != 0 guard
// (:164-167), preventDefault (:168), openLink(link.href) (:169 — composed
// via open_link B068). Consumer: constructor (:36). DOM elements and events
// are unported dependencies -> seams.
use rewritten_rust::zen::about::init_links;

struct FakeEvent {
    href: Option<String>,
    button: i32,
    prevented: bool,
}

type ListenerSlot = Rc<RefCell<Option<Box<dyn FnMut(&mut FakeEvent)>>>>;

fn witness() -> (Rc<RefCell<Vec<String>>>, ListenerSlot) {
    (
        Rc::new(RefCell::new(Vec::<String>::new())),
        Rc::new(RefCell::new(None)),
    )
}

fn seams(
    log: &Rc<RefCell<Vec<String>>>,
    slot: &ListenerSlot,
) -> (
    impl FnOnce(&mut (), &str),
    impl FnOnce(&mut ()),
    impl FnOnce(&mut (), Box<dyn FnMut(&mut FakeEvent) + 'static>),
    impl Fn(&FakeEvent) -> Option<String>,
    impl Fn(&FakeEvent) -> i32,
    impl Fn(&mut FakeEvent),
    impl Fn(&str, &str),
) {
    let l1 = log.clone();
    let l2 = log.clone();
    let l3 = log.clone();
    let l4 = log.clone();
    let l5 = log.clone();
    let parked = slot.clone();
    (
        move |_: &mut (), url: &str| l1.borrow_mut().push(format!("href_set:{url}")),
        move |_: &mut ()| l2.borrow_mut().push("release_notes_removed".to_string()),
        move |_: &mut (), callback: Box<dyn FnMut(&mut FakeEvent)>| {
            l3.borrow_mut().push("click_listener_added".to_string());
            *parked.borrow_mut() = Some(callback);
        },
        move |event: &FakeEvent| event.href.clone(),
        move |event: &FakeEvent| event.button,
        move |event: &mut FakeEvent| {
            event.prevented = true;
            l4.borrow_mut().push("prevent_default".to_string());
        },
        move |url: &str, target: &str| {
            l5.borrow_mut().push(format!("open:{target}:{url}"));
        },
    )
}

#[test]
fn unit_truthy_url_sets_href_no_remove() {
    let (log, slot) = witness();
    let (set_href, remove, add_click, closest, button, prevent, open) = seams(&log, &slot);
    let mut release_notes = ();
    let mut content = ();
    init_links(
        "https://zenbrowser.net/releases",
        &mut release_notes,
        set_href,
        remove,
        &mut content,
        add_click,
        closest,
        button,
        prevent,
        open,
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "href_set:https://zenbrowser.net/releases".to_string(),
            "click_listener_added".to_string(),
        ]
    );
    assert!(slot.borrow().is_some());
}

#[test]
fn unit_empty_url_removes_no_href() {
    let (log, slot) = witness();
    let (set_href, remove, add_click, closest, button, prevent, open) = seams(&log, &slot);
    // Falsy releaseNotesURL (:156 else-branch): the element is removed and
    // no href is ever set; the listener still registers (:161-170).
    let mut release_notes = ();
    let mut content = ();
    init_links(
        "",
        &mut release_notes,
        set_href,
        remove,
        &mut content,
        add_click,
        closest,
        button,
        prevent,
        open,
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "release_notes_removed".to_string(),
            "click_listener_added".to_string(),
        ]
    );
}

#[test]
fn contract_pinned_order_and_single_listener() {
    // Pinned: the release-notes branch (:154-160) precedes listener
    // registration (:161); exactly one listener; a left click on a link
    // runs preventDefault (:168) THEN openLink (:169) — order verbatim.
    let (log, slot) = witness();
    let (set_href, remove, add_click, closest, button, prevent, open) = seams(&log, &slot);
    let mut release_notes = ();
    let mut content = ();
    init_links(
        "zen://release-notes",
        &mut release_notes,
        set_href,
        remove,
        &mut content,
        add_click,
        closest,
        button,
        prevent,
        open,
    );
    let seq = log.borrow().clone();
    assert_eq!(seq.len(), 2); // branch + one listener, nothing else.
    let mut listener = slot.borrow_mut().take().expect("click listener");
    listener(&mut FakeEvent {
        href: None,
        button: 0,
        prevented: false,
    }); // default event: href None -> guard return (:165).
    assert_eq!(log.borrow().len(), 2); // no prevent/open without a link.
}

#[test]
fn edge_case_listener_guards_domain() {
    // Domain matrix (:164-167): link absent (closest -> null) OR button != 0
    // (left/middle/right/back/forward, negative codes) -> silent return;
    // link present + button == 0 -> full path.
    let cases: Vec<(Option<String>, i32, bool)> = vec![
        (None, 0, false),
        (None, 1, false),
        (None, 2, false),
        (None, 3, false),
        (None, -1, false),
        (Some("zen://x".to_string()), 1, false),
        (Some("zen://x".to_string()), 2, false),
        (Some("zen://x".to_string()), 3, false),
        (Some("zen://x".to_string()), 4, false),
        (Some("zen://x".to_string()), -1, false),
        (Some("zen://x".to_string()), 0, true),
    ];
    for (href, button_code, expect_open) in cases {
        let (log, slot) = witness();
        let (set_href, remove, add_click, closest, button, prevent, open) = seams(&log, &slot);
        let mut release_notes = ();
        let mut content = ();
        init_links(
            "u",
            &mut release_notes,
            set_href,
            remove,
            &mut content,
            add_click,
            closest,
            button,
            prevent,
            open,
        );
        let mut listener = slot.borrow_mut().take().expect("listener");
        let mut event = FakeEvent {
            href: href.clone(),
            button: button_code,
            prevented: false,
        };
        listener(&mut event);
        let seq = log.borrow().clone();
        if expect_open {
            assert_eq!(
                seq,
                vec![
                    "href_set:u".to_string(),
                    "click_listener_added".to_string(),
                    "prevent_default".to_string(),
                    "open:tab:zen://x".to_string(),
                ],
                "href {href:?} button {button_code}"
            );
            assert!(event.prevented);
        } else {
            assert_eq!(
                seq,
                vec!["href_set:u".to_string(), "click_listener_added".to_string()],
                "href {href:?} button {button_code}"
            );
            assert!(!event.prevented);
        }
    }
}

#[test]
fn no_state_deterministic() {
    // The registration keeps no state: firing the one listener 20 times
    // with the same event shape yields 20 identical blocks (the function
    // itself was called exactly once).
    let (log, slot) = witness();
    let (set_href, remove, add_click, closest, button, prevent, open) = seams(&log, &slot);
    let mut release_notes = ();
    let mut content = ();
    init_links(
        "u",
        &mut release_notes,
        set_href,
        remove,
        &mut content,
        add_click,
        closest,
        button,
        prevent,
        open,
    );
    let mut listener = slot.borrow_mut().take().expect("listener");
    for round in 0..20 {
        let mut event = FakeEvent {
            href: Some("zen://x".to_string()),
            button: 0,
            prevented: false,
        };
        listener(&mut event);
        assert!(event.prevented);
        assert_eq!(log.borrow().len(), 2 + (round + 1) * 2);
    }
    assert_eq!(
        log.borrow()
            .iter()
            .filter(|entry| *entry == "prevent_default")
            .count(),
        20
    );
}

#[test]
fn behavioral_family_open_link_composition() {
    // Family pin (Q0407): openLink(link.href) at :169 is composed via
    // open_link — an EMPTY href passes the :165 guard (the element exists;
    // link.href is a string) but open_link's falsy guard blocks the window
    // call; a non-empty href opens in "tab" verbatim.
    let (log, slot) = witness();
    let (set_href, remove, add_click, closest, button, prevent, open) = seams(&log, &slot);
    let mut release_notes = ();
    let mut content = ();
    init_links(
        "u",
        &mut release_notes,
        set_href,
        remove,
        &mut content,
        add_click,
        closest,
        button,
        prevent,
        open,
    );
    let mut listener = slot.borrow_mut().take().expect("listener");
    let mut empty = FakeEvent {
        href: Some(String::new()),
        button: 0,
        prevented: false,
    };
    listener(&mut empty);
    assert!(empty.prevented); // :168 runs regardless.
    assert!(!log.borrow().iter().any(|entry| entry.starts_with("open:")));
    let mut real = FakeEvent {
        href: Some("https://example.org/a?b=1".to_string()),
        button: 0,
        prevented: false,
    };
    listener(&mut real);
    assert!(log
        .borrow()
        .iter()
        .any(|entry| entry == "open:tab:https://example.org/a?b=1"));
}

#[test]
fn adversarial_payloads_verbatim_no_panic() {
    // Injection-style and unicode hrefs pass verbatim into the open seam
    // (no sanitizing in the port — host responsibility); no panics.
    let (log, slot) = witness();
    let (set_href, remove, add_click, closest, button, prevent, open) = seams(&log, &slot);
    let mut release_notes = ();
    let mut content = ();
    init_links(
        "u",
        &mut release_notes,
        set_href,
        remove,
        &mut content,
        add_click,
        closest,
        button,
        prevent,
        open,
    );
    let mut listener = slot.borrow_mut().take().expect("listener");
    let payloads: Vec<&str> = vec![
        "<script>alert(1)</script>",
        "0;--;DROP",
        "quote'\"`\\",
        "newline\n\ttab",
        "ünïcödé-привет",
        "\u{1F600}",
    ];
    for (i, payload) in payloads.iter().enumerate() {
        let mut event = FakeEvent {
            href: Some(payload.to_string()),
            button: 0,
            prevented: false,
        };
        listener(&mut event);
        assert!(event.prevented);
        // Per iteration the log grows by two entries: prevent_default then
        // the open witness at index 3 + i*2 (base 2 = href_set + listener).
        assert!(log.borrow()[3 + i * 2] == format!("open:tab:{payload}"));
    }
}
