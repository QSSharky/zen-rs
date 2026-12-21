// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! Integration phase LAYER 3 — the GEOMETRY facts adapter
//! (INTEGRATION-22): the geometry/structure READS — the
//! `getBoundingClientRect` and the
//! `window.windowUtils.getBoundsWithoutFlushing` decompositions
//! (the rects/heights the boost-editor dot positions, the
//! folder height-shifts and the scroll-to-tab legs read). The
//! group series continues; this file is the SEPARATE domain file
//! (the dom_facts/query_facts precedents — the geometry reads are
//! NOT the DOM facts and NOT the query answers).
//!
//! The geometry legs ride the ports as `impl Fn` seams (the census
//! class — INTEGRATION.md §4); the shapes are VERIFIED at the
//! DONE-port call sites (the INTEGRATION-6 lesson — the seam shape
//! rides the PORT; the scope check: the getBoundingClientRect
//! owners beginTabLanding Q1745 (library/sections/spaces.rs:335 —
//! the (width, height) PAIR form) + updateCircleRadius Q0495 /
//! setSecondaryDotPos Q0494 / updateAllVisuals Q0521 / updateDot
//! Q0493 / setDotPos Q0492 / shuffleBoost Q0517 (boosts/
//! editor_ops.rs) + handleMouseMove Q0596 / showHighlight Q0584
//! (boosts/selector_ops.rs — the (left, top, width, height) FULL
//! form x6 + the FnMut OPTION form x1), the
//! getBoundsWithoutFlushing owners anchorScrollToTab Q2553 /
//! showScrollToTab Q2553 (spaces/space_element.rs — the AMBIENT
//! ()-pair form; show_scroll_to_tab PASSES the seam
//! through the Q2553 direct chain), openGlanceForSearch Q1301
//! (glance/manager_lifecycle.rs:2507 — the FULL B226 quadruple) +
//! measureCollapsedShift Q1178 / calculateHeightShift Q1179 /
//! animateGroupMove Q1196 / styleCleanup Q1202 (folders/
//! folders_ops.rs — the HEIGHT extract x4) — ALL DONE).
//!
//! The TUPLE ORDERS ride the PORT docs VERBATIM (the port-side
//! decompositions of the JS shapes — the SAME JS method, the
//! DIFFERENT decompositions per port family; the orders are
//! recorded, NOT unified). The bounding-rect FULL form = the
//! DOMRect 4-tuple (LEFT, TOP, WIDTH, HEIGHT) — the
//! update_circle_radius port doc (the probe C4 quirk: cx takes
//! rect.WIDTH only — NO rect.left). The bounding-rect PAIR form =
//! (WIDTH, HEIGHT) — the begin_tab_landing port doc (the
//! truthiness guard: ZERO is falsy -> None). The bounds FULL form
//! = the B226 quadruple (TOP, LEFT, WIDTH, HEIGHT) — the
//! open_glance_for_search port doc (the B226 precedent — the
//! order DIFFERS from the bounding-rect full form). The bounds
//! AMBIENT pair form = (TOP, BOTTOM) — the anchor_scroll_to_tab
//! port doc (the receiver `this` is host-captured — the ()-form
//! carries NO handle).
//!
//! The STYLE: ONE fact-table type (the ElementFacts/QueryFacts
//! precedent — the reads only, NO log; the dom_facts separate-
//! tables precedent — each decomposition keeps its OWN table
//! because the decompositions carry DIFFERENT data).
//!
//! The MISS domains CONVERGE (the dom_facts precedent — the
//! unrecorded key reads the same as the recorded-zero one): an
//! unrecorded handle reads the zero rect (0.0, 0.0, 0.0, 0.0) /
//! the 0.0 height / the (0.0, 0.0) pairs; the OPTION form reads
//! None (the null-element leg — the show_highlight probe S3
//! semantics); a miss is a trace gap the layer-4 oracle comparison
//! catches. The f64 domain is the FLOAT-DUST territory (the
//! libm-ulp precedent — the recorded values ride AS-GIVEN; the
//! tests pin the RUST values; divergences recorded NOT fixed).

use std::collections::BTreeMap;

/// The recorded geometry facts: the bounding-rect table (the
/// handle -> the DOMRect 4-tuple (LEFT, TOP, WIDTH, HEIGHT) pairs
/// — the `getBoundingClientRect` domain), the bounds-height table
/// (the handle -> the height f64 — the
/// `getBoundsWithoutFlushing(...).height` extract domain), the
/// bounds-rect table (the handle -> the B226 quadruple (TOP,
/// LEFT, WIDTH, HEIGHT) — the `getBoundsWithoutFlushing` FULL
/// domain) and the bounds ambient pair (the (TOP, BOTTOM) pair of
/// the host-captured receiver — the ()-form domain). The keys ride
/// VERBATIM (the handles are the opaque u64 domain); the re-record
/// REPLACES.
#[derive(Debug, Clone, Default)]
pub struct GeometryFacts {
    bounding_rects: BTreeMap<u64, (f64, f64, f64, f64)>,
    bounds_heights: BTreeMap<u64, f64>,
    bounds_rects: BTreeMap<u64, (f64, f64, f64, f64)>,
    bounds_this_pair: Option<(f64, f64)>,
}

impl GeometryFacts {
    /// An empty fact table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record the oracle `getBoundingClientRect` answer (the handle
    /// plus the DOMRect 4-tuple components — the LEFT, TOP, WIDTH,
    /// HEIGHT order per the port doc; the re-record REPLACES).
    pub fn record_bounding_rect(
        &mut self,
        handle: u64,
        left: f64,
        top: f64,
        width: f64,
        height: f64,
    ) {
        self.bounding_rects
            .insert(handle, (left, top, width, height));
    }

    /// Record the oracle `getBoundsWithoutFlushing(...).height`
    /// answer (the handle + the height; the re-record REPLACES).
    pub fn record_bounds_height(&mut self, handle: u64, height: f64) {
        self.bounds_heights.insert(handle, height);
    }

    /// Record the oracle `getBoundsWithoutFlushing` FULL answer
    /// (the handle + the B226 quadruple components — the TOP,
    /// LEFT, WIDTH, HEIGHT order per the port doc; the re-record
    /// REPLACES).
    pub fn record_bounds_rect(
        &mut self,
        handle: u64,
        top: f64,
        left: f64,
        width: f64,
        height: f64,
    ) {
        self.bounds_rects.insert(handle, (top, left, width, height));
    }

    /// Record the oracle ambient-receiver answer (the TOP + the
    /// BOTTOM of the host-captured receiver — the ()-form domain;
    /// the re-record REPLACES).
    pub fn record_bounds_this_pair(&mut self, top: f64, bottom: f64) {
        self.bounds_this_pair = Some((top, bottom));
    }

    /// The `get_bounding_rect` seam — the FULL form (the
    /// `impl FnOnce(u64) -> (f64, f64, f64, f64)` — the DOMRect
    /// 4-tuple (LEFT, TOP, WIDTH, HEIGHT); the x6 boost-editor /
    /// selector-ops owners). An UNRECORDED handle yields the zero
    /// rect — the RECORDED default (a miss is a trace gap).
    #[must_use = "the seam closure"]
    pub fn bounding_rect_seam(&self) -> impl Fn(u64) -> (f64, f64, f64, f64) + '_ {
        |handle| {
            self.bounding_rects
                .get(&handle)
                .copied()
                .unwrap_or((0.0, 0.0, 0.0, 0.0))
        }
    }

    /// The `get_bounding_rect` seam — the PAIR form (the
    /// `impl FnOnce(u64) -> (f64, f64)` — the (WIDTH, HEIGHT)
    /// extraction — library/sections/spaces.rs:335
    /// begin_tab_landing Q1745; the truthiness guard reads the
    /// pair — ZERO is falsy). An UNRECORDED handle yields (0.0,
    /// 0.0) — the RECORDED default (the guard falsifies — the same
    /// leg as the recorded-zero one).
    #[must_use = "the seam closure"]
    pub fn bounding_rect_pair_seam(&self) -> impl Fn(u64) -> (f64, f64) + '_ {
        |handle| match self.bounding_rects.get(&handle) {
            Some(rect) => (rect.2, rect.3),
            None => (0.0, 0.0),
        }
    }

    /// The `get_bounding_rect` seam — the OPTION form (the
    /// `impl FnMut(u64) -> Option<(f64, f64, f64, f64)>` —
    /// boosts/selector_ops.rs:795 show_highlight; the None = the
    /// NULL element — the probe S3 semantics; the `impl Fn`
    /// closure satisfies the port-side FnMut bound). An UNRECORDED
    /// handle yields None — the RECORDED default.
    #[must_use = "the seam closure"]
    pub fn bounding_rect_option_seam(&self) -> impl Fn(u64) -> Option<(f64, f64, f64, f64)> + '_ {
        |handle| self.bounding_rects.get(&handle).copied()
    }

    /// The `get_bounds_without_flushing` seam — the HEIGHT form
    /// (the `impl Fn(u64) -> f64` — the
    /// `getBoundsWithoutFlushing(...).height` extract; the x4
    /// folders_ops owners). An UNRECORDED handle yields 0.0 — the
    /// RECORDED default.
    #[must_use = "the seam closure"]
    pub fn bounds_height_seam(&self) -> impl Fn(u64) -> f64 + '_ {
        |handle| self.bounds_heights.get(&handle).copied().unwrap_or(0.0)
    }

    /// The `get_bounds_without_flushing` seam — the FULL form (the
    /// `impl FnOnce(u64) -> (f64, f64, f64, f64)` — the B226
    /// quadruple (TOP, LEFT, WIDTH, HEIGHT) —
    /// glance/manager_lifecycle.rs:2507 open_glance_for_search
    /// Q1301). An UNRECORDED handle yields the zero quadruple —
    /// the RECORDED default.
    #[must_use = "the seam closure"]
    pub fn bounds_rect_seam(&self) -> impl Fn(u64) -> (f64, f64, f64, f64) + '_ {
        |handle| {
            self.bounds_rects
                .get(&handle)
                .copied()
                .unwrap_or((0.0, 0.0, 0.0, 0.0))
        }
    }

    /// The `get_bounds_without_flushing` seam — the AMBIENT pair
    /// form (the `impl FnOnce() -> (f64, f64)` — the (TOP, BOTTOM)
    /// of the host-captured receiver — spaces/space_element.rs
    /// anchor_scroll_to_tab Q2553 + show_scroll_to_tab Q2553 (the
    /// direct chain passthrough); the ()-form carries NO handle).
    /// An UNRECORDED receiver yields (0.0, 0.0) — the RECORDED
    /// default.
    #[must_use = "the seam closure"]
    pub fn bounds_this_pair_seam(&self) -> impl Fn() -> (f64, f64) + '_ {
        || self.bounds_this_pair.unwrap_or((0.0, 0.0))
    }
}
