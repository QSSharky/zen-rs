// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::collections::HashMap;

use rewritten_rust::zen::glance::{
    store_original_position, GlanceOriginalPosition, GlancePositionRecord,
    StoreOriginalPositionError,
};

/// Build the stored value object with the model-level tag.
fn position(identity: u64) -> GlanceOriginalPosition {
    GlanceOriginalPosition { identity }
}

/// Independent reference model: the `:697` map assignment over a model
/// `#glances` map keyed by the current glance id — `get(id)` then the
/// property write; the miss side is the recorded throw (the `false`
/// return). Distinct code path from the unit (a map lookup vs the
/// injected `Option` carrier).
struct ReferenceGlances {
    stored: HashMap<u64, Option<GlanceOriginalPosition>>,
    current_id: u64,
}

impl ReferenceGlances {
    fn store(&mut self, value: GlanceOriginalPosition) -> bool {
        match self.stored.get_mut(&self.current_id) {
            Some(slot) => {
                *slot = Some(value);
                true
            }
            None => false,
        }
    }
}

#[test]
fn unit_hit_stores_the_position() {
    // `:697`: the assignment lands on the entry the lookup yielded.
    let mut record = GlancePositionRecord::default();
    let result = store_original_position(Some(&mut record), position(7));
    assert_eq!(result, Ok(()));
    assert_eq!(record.original_position, Some(position(7)));
}

#[test]
fn unit_miss_is_the_typed_error_channel() {
    // The `:697` direct dereference: a missed `#glances.get` yields
    // `undefined` — the assignment throws a `TypeError`; the unit encodes
    // the throw as `Err` (the B007 channel precedent), never panics.
    let result = store_original_position(None, position(7));
    assert_eq!(result, Err(StoreOriginalPositionError));
}

#[test]
fn edge_pre_store_absence_is_none() {
    // The member's pre-store domain: `#registerGlance` (`:406-410`) never
    // assigns `originalPosition` — the carrier starts `None`.
    let record = GlancePositionRecord::default();
    assert_eq!(record.original_position, None);
}

#[test]
fn edge_overwrite_replaces_the_stored_value() {
    // The assignment is a plain property write (`:697`) — a second store
    // replaces the first value (identity tags distinguish the fresh
    // value objects).
    let mut record = GlancePositionRecord::default();
    assert_eq!(
        store_original_position(Some(&mut record), position(1)),
        Ok(())
    );
    assert_eq!(
        store_original_position(Some(&mut record), position(2)),
        Ok(())
    );
    assert_eq!(record.original_position, Some(position(2)));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over hit/miss × id extremes: the unit's success channel and
    // stored value equal the reference map assignment in every cell.
    for id in [0u64, u64::MAX] {
        for hit in [true, false] {
            let mut unit_record = GlancePositionRecord::default();
            let mut stored = HashMap::new();
            if hit {
                stored.insert(id, None);
            }
            let mut reference = ReferenceGlances {
                stored,
                current_id: id,
            };
            let unit = store_original_position(
                if hit { Some(&mut unit_record) } else { None },
                position(9),
            );
            let reference_stored = reference.store(position(9));
            assert_eq!(unit.is_ok(), reference_stored, "id={id} hit={hit}");
            if hit {
                let reference_value = reference.stored[&id];
                assert_eq!(reference_value, Some(position(9)));
                assert_eq!(unit_record.original_position, reference_value);
            }
        }
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carriers are a `u64` tag and an
    // `Option<GlanceOriginalPosition>`: payloads are not representable —
    // pinned by the type. The error channel carries no data (no message
    // fabricated — the `:697` engine message is unobserved). Nothing is
    // interpreted, no DOM, no command execution, no panic.
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let _ = payload; // labeled; the type domain pins the surface away.
        for identity in [0u64, u64::MAX] {
            let mut record = GlancePositionRecord::default();
            assert_eq!(
                store_original_position(Some(&mut record), position(identity)),
                Ok(())
            );
            assert_eq!(record.original_position, Some(position(identity)));
        }
        assert_eq!(
            store_original_position(None, position(u64::MAX)),
            Err(StoreOriginalPositionError)
        );
    }
}
