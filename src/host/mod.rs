// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! Integration phase LAYER 2 — the host-side adapter layer
//! (decision 2026-12-21: headless-harness-first surface, layers 1-4,
//! per-layer pauses — `agent-docs/INTEGRATION.md` §1).
//!
//! The ported lib-crate keeps every DOM/ambient/IO/timer leg OUTSIDE
//! the ports as SEAMS (CONVENTIONS §2: `&dyn Fn` closures, carrier
//! structs, BARE host-extract flags). This module is the host side:
//! deterministic adapters that FILL those seams so the ports become
//! callable end-to-end (layer-4 harness feed first, browser surface
//! later). Adapters are integration code — they are NOT queue ports
//! (the queue flips only in the porting phase; B415 closed it).
//!
//! Adapter families mirror the layer-1 seam catalog (`INTEGRATION.md`
//! §2): timer legs (`clock` + the `clock_handle` self-reschedule
//! handle — family 1, INTEGRATION-8), closure seams over migration
//! items + the carrier/BARE host-extract from trace JSON values
//! (`migration_items` — the B6 host-side `children_of`, family 2),
//! the ZenGradientGenerator fact-resolvers + action recorder + panel
//! timer (`spaces` — family 3, INTEGRATION-3), the library-sections
//! dispatch recorder + date/download fact resolvers
//! (`library_sections` — family 4, INTEGRATION-4), the widget
//! ambient + l10n format facts (`library` — family 5,
//! INTEGRATION-5), the live-folders action log + charset facts
//! (`live_folders` — family 6, INTEGRATION-6), the catalog-tail
//! dispatch log + URL facts (`tail_seams` — family 7,
//! INTEGRATION-7), the layer-3 DOM groups 1-3 and 7-8 — the
//! element/attribute facts, the write styles, the event legs and
//! the query/remove long-tails (`dom_facts`, INTEGRATION-10/11/12/
//! 16/17), the layer-3 pref group 4 — the boolean-pref ambient
//! (`pref_facts`, INTEGRATION-13), the layer-3 console group 5 —
//! the console write log (`console_log`, INTEGRATION-14), the
//! layer-3 timer group 6 — the timer registration log
//! (`timer_log`, INTEGRATION-15), the layer-3 observer group 9 —
//! the Services.obs add/notify/remove log (`observer_log`,
//! INTEGRATION-18) and the layer-3 app group 10 — the app action
//! log (`app_log`, INTEGRATION-19/20), the layer-3 query domain
//! — the actor-transport query facts + fire log (`query_facts`,
//! INTEGRATION-21) and the layer-3 geometry domain — the
//! rects/heights read tables (`geometry_facts`, INTEGRATION-22)
//! and the layer-3 structure domain — the structure/flags read
//! tables (`structure_facts`, INTEGRATION-23) and the layer-4
//! equivalence engine — the trace-driven port comparison
//! (`equivalence`, INTEGRATION-25).

pub mod app_log;
pub mod clock;
pub mod clock_handle;
pub mod console_log;
pub mod dom_facts;
pub mod equivalence;
pub mod geometry_facts;
pub mod library;
pub mod library_sections;
pub mod live_folders;
pub mod migration_items;
pub mod observer_log;
pub mod pref_facts;
pub mod query_facts;
pub mod spaces;
pub mod structure_facts;
pub mod tail_seams;
pub mod timer_log;
