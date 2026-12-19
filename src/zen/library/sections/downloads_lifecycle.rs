// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the ZenLibraryDownloadsSection LIFECYCLE +
//! download-event + row-helper hooks (B320/B321):
//! Q1530/Q1539/Q1541/Q1543/Q1544 + Q1549/Q1554/Q1570.
//! Original: `src/zen/library/sections/ZenLibraryDownloadsSection.mjs`
//! (:95-102, :156-164, :170-179, :187-197, :199-203, :238-244,
//! :281-288, :488-499). The port lives in its OWN module and is
//! NOT glob-re-exported from sections/mod.rs — the B215/B167/
//! B179/B317 precedent: the names `disconnected_callback` /
//! `on_shown` collide with the zen::spaces glob (space_element.rs)
//! and the sections/spaces.rs names (the ambiguous glob would
//! break the EXISTING consumers — the B317 lesson 79 check),
//! `updated` collides with the sections/spaces.rs glob name,
//! `on_download_removed` shares its name with the widget.rs named
//! re-export, and `icon_url` collides with the zen::folders glob
//! (zen_folder.rs:463 — mod.rs:25 `pub use folders::*`). The full
//! module path is the reached one:
//! `zen::library::sections::downloads_lifecycle::*`.
//! (Q1528 connectedCallback is NOT here: the queue flags it
//! dom=yes — the `lazy.DownloadsCommon.getData(window, true)`
//! window read; deferred to a DOM-harness batch. Q1555
//! previewUrl has NO port here: its JS body is VERBATIM-IDENTICAL
//! to the widget Q1497 `#previewUrl` (ZenLibraryWidget.sys.mjs:580)
//! — the shared-port precedent (the clamp family: Q1770/Q1812/
//! Q1968 -> selector_ops.rs:62); the attribution test bin cites
//! the downloads line + imports the existing widget port.)

// --- Q1530: disconnectedCallback (ZenLibraryDownloadsSection.mjs:95) ---

/// Clean-room port: the element-disconnector
/// (`disconnectedCallback()` —
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:95-102`,
/// Q1530 — size 8): SIX legs in order — the super host-chained
/// base leg (the spaces_lifecycle.rs precedent) + the OPTIONAL
/// data chain (`this.#data?.removeView(this)` — None = the data
/// absent: the remove leg is SKIPPED) + the UNCONDITIONAL
/// `this.#data = null` write (the Q1698/Q1683 nullify-seam
/// precedent — fires EVEN when the data is absent) + the TWO
/// INDEPENDENT optional menu chains (`this.#menu?.hidePopup()`
/// and `this.#menu?.remove()` — each SKIPPED separately when the
/// menu is absent, both fired when present, the SAME handle rides
/// into both) + the UNCONDITIONAL `this.#menu = null` write.
/// QUIRKS (probe b320_probe.js 32/32 — Node v24 host-language
/// reimplementation): both nullify legs are unconditional in ALL
/// branches (probe DC2/DC5); the handles ride VERBATIM (DC4).
/// Legs: 3 (both absent) / 6 (both present) (probe DC1-DC7
/// witnesses).
#[allow(clippy::too_many_arguments)]
pub fn disconnected_callback(
    super_disconnected: impl FnOnce(),
    data: Option<u64>,
    remove_view: impl FnOnce(u64),
    nullify_data: impl FnOnce(),
    menu: Option<u64>,
    hide_popup: impl FnOnce(u64),
    remove_menu: impl FnOnce(u64),
    nullify_menu: impl FnOnce(),
) {
    // JS: super.disconnectedCallback(); — the base-class leg.
    super_disconnected();
    // JS: this.#data?.removeView(this); — the OPTIONAL chain: None
    //     skips ONLY this leg (the nullify leg is unconditional).
    if let Some(handle) = data {
        remove_view(handle);
    }
    // JS: this.#data = null; — the UNCONDITIONAL write.
    nullify_data();
    // JS: this.#menu?.hidePopup(); — the FIRST optional menu chain
    //     (independent of the remove chain).
    if let Some(handle) = menu {
        hide_popup(handle);
    }
    // JS: this.#menu?.remove(); — the SECOND optional menu chain
    //     (the SAME handle rides in — probe DC4).
    if let Some(handle) = menu {
        remove_menu(handle);
    }
    // JS: this.#menu = null; — the UNCONDITIONAL write.
    nullify_menu();
}

// --- Q1539: onDownloadAdded (ZenLibraryDownloadsSection.mjs:156) ---

/// Clean-room port: the download-adder (`onDownloadAdded(download,
/// { insertBefore } = {})` —
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:156-164`,
/// Q1539 — size 9): the list-position branch + the schedule tail —
/// (1) the `insertBefore ? this.#downloads.indexOf(insertBefore) :
/// -1` read: the falsy insertBefore (None — the option bag absent
/// OR the handle 0 — the falsy-handle convention) yields the -1
/// sentinel WITHOUT any search; (2) the branch: the sentinel (the
/// insertBefore absent OR present-but-NOT-found — the TWO JS cases
/// CONVERGE) pushes the download; a FOUND index splices it in
/// BEFORE that position; (3) the in-family `#scheduleUpdate()`
/// leg via seam (ALWAYS, AFTER the list op). QUIRKS (probe
/// b320_probe.js 32/32): the insertBefore 0 is FALSY -> the push
/// path even when the list HOLDS a 0 (probe DA4 — the JS truthiness
/// quirk); the download handle rides VERBATIM in both branches
/// (DA5); the schedule fires EXACTLY ONCE after the list op (DA6).
/// Legs: 2 (the list op + the schedule) (probe DA1-DA7 witnesses).
pub fn on_download_added(
    downloads: &[u64],
    download: u64,
    insert_before: Option<u64>,
    push_download: impl FnOnce(u64),
    splice_download: impl FnOnce(usize, u64),
    schedule_update: impl FnOnce(),
) {
    // JS: const index = insertBefore ? this.#downloads.indexOf(insertBefore) : -1;
    //     — the TRUTHINESS gate first: the falsy insertBefore (None
    //     OR the handle 0) skips the search entirely (probe DA4).
    let index = match insert_before {
        Some(handle) if handle != 0 => downloads.iter().position(|d| *d == handle),
        _ => None,
    };
    // JS: if (index === -1) { this.#downloads.push(download); }
    //     — the sentinel (absent OR not-found — the cases converge).
    match index {
        None => push_download(download),
        // JS: else { this.#downloads.splice(index, 0, download); }
        Some(found) => splice_download(found, download),
    }
    // JS: this.#scheduleUpdate(); — the in-family Q1542 DONE port
    //     via seam (schedule_update — downloads.rs:440).
    schedule_update();
}

// --- Q1541: onDownloadRemoved (ZenLibraryDownloadsSection.mjs:170) ---

/// Clean-room port: the download-remover (`onDownloadRemoved(download)`
/// — `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:170-179`,
/// Q1541 — size 10): the guarded splice + the menu-identity
/// branch + the schedule tail — (1) the `indexOf` read: the
/// download FOUND splices ONE element out; NOT found splices
/// NOTHING (the guard — no -1 splice); (2) the `this.#menuDownload
/// === download` STRICT-equality branch: on a match the OPTIONAL
/// `this.#menu?.hidePopup()` chain fires (None menu = the hide leg
/// is SKIPPED); the null menuDownload NEVER matches a handle (the
/// JS null === number is false — probe DR5: the 0 handle does NOT
/// match the null menuDownload); (3) the in-family
/// `#scheduleUpdate()` leg via seam (ALWAYS, in every branch).
/// QUIRKS (probe b320_probe.js 32/32): the splice is GUARDED
/// (DR2); the hide rides the menu handle VERBATIM on the match
/// only (DR3); the schedule is UNCONDITIONAL (DR6). Legs: 1-3
/// (probe DR1-DR7 witnesses).
pub fn on_download_removed(
    downloads: &[u64],
    download: u64,
    splice_download: impl FnOnce(usize),
    menu_download: Option<u64>,
    menu: Option<u64>,
    hide_popup: impl FnOnce(u64),
    schedule_update: impl FnOnce(),
) {
    // JS: const index = this.#downloads.indexOf(download);
    //     if (index !== -1) { this.#downloads.splice(index, 1); }
    //     — the GUARDED splice (the not-found case splices nothing).
    if let Some(index) = downloads.iter().position(|d| *d == download) {
        splice_download(index);
    }
    // JS: if (this.#menuDownload === download) { this.#menu?.hidePopup(); }
    //     — the STRICT equality (the null menuDownload never matches
    //     a handle — probe DR5) + the OPTIONAL hide chain.
    if menu_download == Some(download) {
        if let Some(handle) = menu {
            hide_popup(handle);
        }
    }
    // JS: this.#scheduleUpdate(); — the in-family leg (UNCONDITIONAL).
    schedule_update();
}

// --- Q1543: updated (ZenLibraryDownloadsSection.mjs:187) ---

/// Clean-room port: the update hook (`updated(changedProperties)` —
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:187-197`,
/// Q1543 — size 11): the super leg (the changedProperties carrier
/// rides VERBATIM into the host-chained base leg) + the refresh
/// sweep over the visible downloads IN ORDER — per download: the
/// `download.succeeded && !this.#refreshed.has(download)` double
/// gate (both predicates ride as read seams — the host state) ->
/// the `this.#refreshed.add(download)` write leg fires BEFORE the
/// refresh (the set membership SURVIVES a failed refresh — probe
/// UP6: no retry on the later hook runs) -> the `download.refresh()`
/// leg rides as a Result seam (the JS `.catch(console.error)` — the
/// B309 precedent: the Err arm feeds the console-error leg). QUIRKS
/// (probe b320_probe.js 32/32): the super fires FIRST (UP1); the
/// loop keeps the visible order (UP2); the add PRECEDES the refresh
/// (UP3); the failed download stays marked (UP6); the empty visible
/// list runs the super leg ONLY (UP7). Legs: 1 (the super) + 3 per
/// gated download (probe UP1-UP8 witnesses).
#[allow(clippy::too_many_arguments)]
pub fn updated(
    super_updated: impl FnOnce(u64),
    changed_properties: u64,
    visible: &[u64],
    is_succeeded: impl Fn(u64) -> bool,
    is_refreshed: impl Fn(u64) -> bool,
    mut add_refreshed: impl FnMut(u64),
    mut refresh: impl FnMut(u64) -> Result<(), String>,
    mut log_error: impl FnMut(String),
) {
    // JS: super.updated(changedProperties); — the base-class leg
    //     with the carrier VERBATIM.
    super_updated(changed_properties);
    // JS: for (const download of this.#visible) { — the IN-ORDER sweep.
    for download in visible {
        // JS: if (download.succeeded && !this.#refreshed.has(download)) {
        //     — the double gate (host-state predicates).
        if is_succeeded(*download) && !is_refreshed(*download) {
            // JS: this.#refreshed.add(download); — the write leg
            //     FIRST (the membership survives the failure — UP6).
            add_refreshed(*download);
            // JS: download.refresh().catch(console.error); — the
            //     Result seam; the Err arm = the console-error leg.
            if let Err(err) = refresh(*download) {
                log_error(err);
            }
        }
    }
}

// --- Q1544: onShown (ZenLibraryDownloadsSection.mjs:199) ---

/// Clean-room port: the shown hook (`onShown()` —
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:199-203`,
/// Q1544 — size 5): THREE legs in order — the `super.onShown()`
/// host-chained base leg + the `this.#refreshed = new WeakSet()`
/// rebuild (the write seam — the WeakSet identity is host-side;
/// the rebuild is UNGUARDED: a FRESH set on EVERY show — probe
/// OS2) + the `requestUpdate()` leg (the Q1527 family request
/// leg). NO gates — all three legs ALWAYS fire, in order. QUIRKS
/// (probe b320_probe.js 32/32): the order super -> rebuild ->
/// request (OS1); repeat-shows re-fire ALL legs (stateless — OS2).
/// Legs: 3 (probe OS1-OS3 witnesses).
pub fn on_shown(
    super_shown: impl FnOnce(),
    rebuild_refreshed: impl FnOnce(),
    request_update: impl FnOnce(),
) {
    // JS: super.onShown(); — the base-class leg.
    super_shown();
    // JS: this.#refreshed = new WeakSet(); — the UNGUARDED rebuild
    //     (the write seam — the host builds the fresh set).
    rebuild_refreshed();
    // JS: this.requestUpdate();
    request_update();
}

// --- Q1549: matchesQuery (ZenLibraryDownloadsSection.mjs:238) ---

/// Clean-room port: the search-query matcher (`#matchesQuery(download)`
/// — `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:238-244`,
/// Q1549 — size 7): the query lowercases port-side, then the
/// TWO-LEG OR — the in-family `#fileName` leg (the downloads.rs
/// Q1545 DONE port rides as a seam — consumer-ports-take-seams)
/// OR the `download.source.url` leg (host-extracted param). QUIRKS
/// (probe b321_probe.js 36/36 — Node v24 host-language
/// reimplementation): the Rust `to_lowercase`/`contains` mirror
/// the JS `toLowerCase`/`includes` (the empty query matches
/// EVERYTHING — `contains("")` is true, probe MQ4); the OR
/// SHORT-CIRCUITS (the url leg is SKIPPED when the name leg hits —
/// the param extraction is eager but the pure reads are
/// unobservable, MQ1); case-insensitive BOTH sides (MQ5). Legs:
/// 1-2 (probe MQ1-MQ7 witnesses).
pub fn matches_query(
    download: u64,
    search_query: &str,
    file_name: impl FnOnce(u64) -> String,
    source_url: &str,
) -> bool {
    // JS: const query = this.searchQuery.toLowerCase();
    let query = search_query.to_lowercase();
    // JS: return (
    //       this.#fileName(download).toLowerCase().includes(query) ||
    //       download.source.url.toLowerCase().includes(query)
    //     ); — the in-family fileName leg via seam + the url leg.
    file_name(download).to_lowercase().contains(&query)
        || source_url.to_lowercase().contains(&query)
}

// --- Q1554: iconUrl (ZenLibraryDownloadsSection.mjs:281) ---

/// Clean-room port: the row icon-URL builder (`#iconUrl(download)`
/// — `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:281-288`,
/// Q1554 — size 8): the FALSY-path guard (`!download.target.path` —
/// the host maps null/undefined/"" onto the EMPTY `&str` — the
/// widget Q1497 precedent: both falsy, the empty check faithful)
/// answers the VERBATIM unknown-icon literal; the present path
/// builds the template `moz-icon://{path}?size=32` + the
/// succeeded-conditional `&state=normal` suffix (the empty string
/// otherwise). QUIRKS (probe b321_probe.js 36/36): the empty AND
/// the null path both answer the unknown icon (probe IC1/IC2 —
/// the succeeded flag does NOT influence the guard branch); the
/// path rides VERBATIM into the template (IC5); "/" is truthy —
/// NOT the unknown icon (IC6). Legs: 1 (the guard) / 2 (the
/// template) (probe IC1-IC7 witnesses).
pub fn icon_url(target_path: &str, succeeded: bool) -> String {
    // JS: if (!download.target.path) {
    //       return "moz-icon://.unknown?size=32"; }
    if target_path.is_empty() {
        return "moz-icon://.unknown?size=32".to_string();
    }
    // JS: return `moz-icon://${download.target.path}?size=32${
    //       download.succeeded ? "&state=normal" : "" }`;
    let state = if succeeded { "&state=normal" } else { "" };
    format!("moz-icon://{}?size=32{}", target_path, state)
}

// --- Q1570: isActionShown (ZenLibraryDownloadsSection.mjs:488) ---

/// Clean-room port: the menu-action visibility switch
/// (`#isActionShown(action, download)` —
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:488-499`,
/// Q1570 — size 12, JSDoc `:483-487`): the THREE verbatim cases +
/// the DEFAULT — "pause" answers `!download.stopped`; "resume"
/// answers the `canceled && hasPartialData` CONJUNCTION (BOTH
/// fields); "unblock" delegates to the `lazy.isBlocked(download)`
/// host leg via seam (the handle rides VERBATIM); ANY other
/// action string answers TRUE (the JS default — the open/copy/
/// show family and the unknown alike). QUIRKS (probe b321_probe.js
/// 36/36): the isBlocked leg fires ONLY on the "unblock" branch
/// (probe IA5); the conjunction needs BOTH resume fields (IA2);
/// the default covers the empty action too (IA4). Legs: 1 (probe
/// IA1-IA6 witnesses).
pub fn is_action_shown(
    action: &str,
    download: u64,
    stopped: bool,
    canceled: bool,
    has_partial_data: bool,
    is_blocked: impl FnOnce(u64) -> bool,
) -> bool {
    // JS: switch (action) { case "pause": return !download.stopped;
    //     case "resume": return download.canceled &&
    //     download.hasPartialData; case "unblock":
    //     return lazy.isBlocked(download); default: return true; }
    match action {
        "pause" => !stopped,
        "resume" => canceled && has_partial_data,
        "unblock" => is_blocked(download),
        _ => true,
    }
}
