// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `setPinnedUrl(aTab, aUrl, aImage)` —
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1330` (Q2137 — size
// 8): the log template leg + the setPinnedInitialState delegation
// leg (the entry object — port-side data contract). Citation:
// ZenWindowSync.sys.mjs:1330 — the queue row Q2137 (own line,
// exact, no range). Pins from probe b237_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::sessionstore::{set_pinned_url, PinnedEntry};
use std::cell::RefCell;

struct UrlEnv {
    tab_id: u64,
    static_label: Option<String>,
    url: String,
    image: Option<u64>,
}

fn run_spu(
    order: &RefCell<Vec<String>>,
    env: &UrlEnv,
    delegation_out: &RefCell<Option<(u64, PinnedEntry, Option<u64>)>>,
) {
    set_pinned_url(
        env.tab_id,
        env.static_label.clone(),
        &env.url,
        env.image,
        |message| {
            order.borrow_mut().push(format!("log:{message}"));
        },
        |tab_id, entry, image| {
            order.borrow_mut().push(format!(
                "setPinned:{tab_id}:{}:{}:{}",
                entry.url,
                match &entry.title {
                    Some(title) => title.clone(),
                    None => "undef".to_string(),
                },
                match image {
                    Some(image) => image.to_string(),
                    None => "undef".to_string(),
                },
            ));
            *delegation_out.borrow_mut() = Some((tab_id, entry.clone(), image));
        },
    );
}

fn reference_spu(order: &RefCell<Vec<String>>, env: &UrlEnv) {
    // Independent test reference for the original body
    // (ZenWindowSync.sys.mjs:1330-1337): the log template + the
    // delegation leg; the entry { url, title } — port-side.
    order
        .borrow_mut()
        .push(format!("log:Setting pinned url for tab {}", env.tab_id));
    order.borrow_mut().push(format!(
        "setPinned:{}:{}:{}:{}",
        env.tab_id,
        env.url,
        match &env.static_label {
            Some(label) => label.clone(),
            None => "undef".to_string(),
        },
        match env.image {
            Some(image) => image.to_string(),
            None => "undef".to_string(),
        },
    ));
}

#[test]
fn unit_reference_matrix() {
    // The port legs + the delegation payload equal the independent
    // reference (plain / undefined-fields arms).
    let cases = [
        UrlEnv {
            tab_id: 42,
            static_label: Some("Label".to_string()),
            url: "https://a".to_string(),
            image: Some(7),
        },
        UrlEnv {
            tab_id: 9,
            static_label: None,
            url: "https://b".to_string(),
            image: None,
        },
        UrlEnv {
            tab_id: u64::MAX,
            static_label: Some(String::new()),
            url: String::new(),
            image: Some(u64::MAX),
        },
    ];
    for env in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        let delegation = RefCell::new(None);
        run_spu(&port, &env, &delegation);
        reference_spu(&reference, &env);
        assert_eq!(*port.borrow(), *reference.borrow());
        let (tab_id, entry, image) = delegation.borrow().clone().unwrap_or((
            0,
            PinnedEntry {
                url: String::new(),
                title: None,
            },
            None,
        ));
        assert_eq!(tab_id, env.tab_id);
        assert_eq!(entry.url, env.url);
        assert_eq!(entry.title, env.static_label);
        assert_eq!(image, env.image);
    }
}

#[test]
fn verbatim_template_pin() {
    // The VERBATIM template «Setting pinned url for tab ${id}» —
    // the prefix + the trailing number (probe P1 template
    // witness).
    let order = RefCell::new(Vec::new());
    let delegation = RefCell::new(None);
    run_spu(
        &order,
        &UrlEnv {
            tab_id: 42,
            static_label: Some("L".to_string()),
            url: "u".to_string(),
            image: None,
        },
        &delegation,
    );
    assert_eq!(order.borrow()[0], "log:Setting pinned url for tab 42");
}

#[test]
fn leg_order_log_first() {
    // The log leg fires BEFORE the delegation leg (the JS order —
    // probe P1 order witness).
    let order = RefCell::new(Vec::new());
    let delegation = RefCell::new(None);
    run_spu(
        &order,
        &UrlEnv {
            tab_id: 1,
            static_label: None,
            url: "u".to_string(),
            image: None,
        },
        &delegation,
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 2);
    assert!(legs[0].starts_with("log:"));
    assert!(legs[1].starts_with("setPinned:"));
}

#[test]
fn entry_payload_pin() {
    // The delegation payload: the entry { url, title } mirrors the
    // plain reads (url verbatim; zenStaticLabel → title; undefined
    // → None) + the image handle (probe P1 delegation witness).
    let order = RefCell::new(Vec::new());
    let delegation = RefCell::new(None);
    run_spu(
        &order,
        &UrlEnv {
            tab_id: 42,
            static_label: Some("Label".to_string()),
            url: "https://a".to_string(),
            image: Some(7),
        },
        &delegation,
    );
    assert_eq!(order.borrow()[1], "setPinned:42:https://a:Label:7");
}

#[test]
fn undefined_fields_mirror() {
    // The JS undefined fields (zenStaticLabel / aImage) → None →
    // the leg shows «undef» (probe P2 witness).
    let order = RefCell::new(Vec::new());
    let delegation = RefCell::new(None);
    run_spu(
        &order,
        &UrlEnv {
            tab_id: 9,
            static_label: None,
            url: "https://b".to_string(),
            image: None,
        },
        &delegation,
    );
    assert_eq!(order.borrow()[1], "setPinned:9:https://b:undef:undef");
}

#[test]
fn empty_url_no_guard() {
    // NO url guard in this function (the JS has none here — the
    // TRUTHINESS guards live in serialize_tab B233): the empty url
    // flows verbatim into the entry.
    let order = RefCell::new(Vec::new());
    let delegation = RefCell::new(None);
    run_spu(
        &order,
        &UrlEnv {
            tab_id: 1,
            static_label: None,
            url: String::new(),
            image: None,
        },
        &delegation,
    );
    assert_eq!(order.borrow()[1], "setPinned:1::undef:undef");
}

#[test]
fn literal_leg_counts() {
    // The counts: ALWAYS 2 legs (log + delegation) — no window
    // legs (the delegation is a single call).
    let plain = RefCell::new(Vec::new());
    let delegation = RefCell::new(None);
    run_spu(
        &plain,
        &UrlEnv {
            tab_id: 1,
            static_label: None,
            url: "u".to_string(),
            image: None,
        },
        &delegation,
    );
    assert_eq!(plain.borrow().len(), 2);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let delegation = RefCell::new(None);
        let env = UrlEnv {
            tab_id: i,
            static_label: if i % 2 == 0 {
                Some(format!("L{i}"))
            } else {
                None
            },
            url: format!("https://{i}"),
            image: if i % 3 == 0 { None } else { Some(i) },
        };
        run_spu(&order, &env, &delegation);
        assert_eq!(order.borrow().len(), 2, "iteration {i}");
        assert_eq!(
            order.borrow()[0],
            format!("log:Setting pinned url for tab {i}"),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX id + a 4096-char url/label flow verbatim.
    let long = "z".repeat(4096);
    let order = RefCell::new(Vec::new());
    let delegation = RefCell::new(None);
    run_spu(
        &order,
        &UrlEnv {
            tab_id: u64::MAX,
            static_label: Some(long.clone()),
            url: long.clone(),
            image: Some(u64::MAX),
        },
        &delegation,
    );
    let legs = order.borrow();
    assert_eq!(
        legs[0],
        format!("log:Setting pinned url for tab {}", u64::MAX)
    );
    assert!(legs[1].ends_with(&format!(":{}", u64::MAX)));
    assert!(legs[1].contains(&long));
}
