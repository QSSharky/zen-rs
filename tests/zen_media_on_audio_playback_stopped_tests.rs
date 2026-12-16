// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onAudioPlaybackStopped()` —
// `src/zen/media/ZenMediaController.sys.mjs:542` (Q1935): the
// controller-level mute-state sweep over the card collection. Pins
// from probe b110_probe.js P1 (Node v24 host-language
// reimplementation with recording harness; NOT original-code runs).
use rewritten_rust::zen::media::on_audio_playback_stopped;
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_insertion_order() {
    // P1a: the sweep visits every card in the collection's insertion
    // order (Map values() order — the slice mirrors it).
    let h = Harness::default();
    let cards = [1_u64, 2, 3];
    on_audio_playback_stopped(&cards, |c| h.log.borrow_mut().push(format!("mute:{c}")));
    assert_eq!(
        *h.log.borrow(),
        vec![
            "mute:1".to_string(),
            "mute:2".to_string(),
            "mute:3".to_string()
        ]
    );
}

#[test]
fn edge_empty_collection_noop() {
    // P1b: the empty collection — zero seam calls.
    let h = Harness::default();
    on_audio_playback_stopped(&[], |_| panic!("seam fired on empty"));
    assert!(h.log.borrow().is_empty());
}

#[test]
fn unit_seam_fires_per_card_exactly_once() {
    // Every card gets EXACTLY one updateMuteState call (the loop
    // body count witness — `Cell` for the Copy counter: the seam is
    // `impl Fn`).
    let h = Harness::default();
    let cards = [10_u64, 20, 30, 40];
    let calls = std::cell::Cell::new(0_usize);
    on_audio_playback_stopped(&cards, |c| {
        calls.set(calls.get() + 1);
        h.log.borrow_mut().push(format!("mute:{c}"))
    });
    assert_eq!(calls.get(), 4);
}

#[test]
fn unit_single_card() {
    // A one-card collection: the single call.
    let h = Harness::default();
    on_audio_playback_stopped(&[7_u64], |c| h.log.borrow_mut().push(format!("mute:{c}")));
    assert_eq!(*h.log.borrow(), vec!["mute:7".to_string()]);
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated identical calls — identical logs (the unit is
    // stateless; the collection is caller-side).
    let h = Harness::default();
    let cards = [1_u64, 2];
    on_audio_playback_stopped(&cards, |c| h.log.borrow_mut().push(format!("mute:{c}")));
    let first = h.log.borrow().clone();
    on_audio_playback_stopped(&cards, |c| h.log.borrow_mut().push(format!("mute:{c}")));
    assert_eq!(h.log.borrow().len(), first.len() * 2);
    assert_eq!(h.log.borrow()[0], h.log.borrow()[2]);
}

#[test]
fn family_controller_vs_card_level() {
    // The family pin: this CONTROLLER-level sweep delegates per card
    // (the Q1918 card-level `update_mute_state` owns the attribute
    // toggle) — the seam here receives the card handle ONLY.
    let h = Harness::default();
    let cards = [1_u64];
    on_audio_playback_stopped(&cards, |c| h.log.borrow_mut().push(format!("delegate:{c}")));
    assert_eq!(*h.log.borrow(), vec!["delegate:1".to_string()]);
}

#[test]
fn security_no_surface() {
    // The domain is &[u64] + one Fn seam: no injection surface; the
    // sweep is total (no panic path); determinism holds.
    let h = Harness::default();
    let cards = [u64::MAX, 0, 1];
    on_audio_playback_stopped(&cards, |c| h.log.borrow_mut().push(format!("mute:{c}")));
    assert_eq!(h.log.borrow().len(), 3);
}
