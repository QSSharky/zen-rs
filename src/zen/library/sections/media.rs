// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub struct ZenLibraryMediaSection {
    pub id: String,
    pub label: String,
}

impl ZenLibraryMediaSection {
    pub fn new() -> Self {
        Self {
            id: "media".to_string(),
            label: "library-media-section-title".to_string(),
        }
    }

    pub fn render(&self, library: &crate::zen::library::ZenLibrary) -> String {
        format!("<zen-library-media-section data-section=\"{}\" .library=\"{}\"></zen-library-media-section>", self.id, library.id)
    }
}

// --- Q1630: searchPlaceholderL10nId (ZenLibraryMediaSection.mjs:104) ---

/// Clean-room port: the media-section search-placeholder l10n id
/// (`get searchPlaceholderL10nId()`, `src/zen/library/sections/ZenLibraryMediaSection.mjs:104-106`,
/// Q1630 — size 3). ZERO-SEAM literal getter: the body IS the
/// literal «library-media-search-placeholder» — port-owned
/// VERBATIM (probe L1); no host state, no arguments (probe L4);
/// PURE (probe P-L). FAMILY: the third of the THREE pairwise-
/// DISTINCT same-name placeholders (downloads Q1531 + search
/// Q1657 — their own binaries; probe L3 — the B168 lesson).
#[must_use]
pub fn search_placeholder_l10n_id() -> String {
    // JS: return "library-media-search-placeholder";
    "library-media-search-placeholder".to_string()
}

// --- Q1635: get #enabled (ZenLibraryMediaSection.mjs:147) ---

/// The observed media-section enabled pref key — SHARED with the
/// Q1636 `enable` setter direction below (the ONE literal source —
/// the B173 PREF_NAME-sharing precedent; dots NOT underscores —
/// probe P-T2). Module-private: both directions live in THIS
/// module, so no cross-module sharing is needed.
const ENABLED_PREF: &str = "zen.library.media.enabled";

/// Clean-room port: the media-section enabled getter
/// (`get #enabled()`, `src/zen/library/sections/ZenLibraryMediaSection.mjs:147-149`,
/// Q1635 — size 3). ONE hop: `Services.prefs.getBoolPref(ENABLED_PREF, false)`
/// — the dotted key + the default `false` are port-owned literals
/// (probe E1/E5); the host answer passes back VERBATIM (probe E2 —
/// no coercion, no clamping). The leading-`#` private convention
/// is DROPPED by the port (the `_isOwner` B171 precedent). FAMILY:
/// the Q1636 `enable` setter direction in THIS module writes the
/// SAME key literal (probe E4 round-trip); the unrelated
/// `share::enabled` port (Q2304/Q2994's home) is a DIFFERENT
/// position — the parent level keeps `zen::enabled` bound to
/// share via the B176 explicit glob-shadow (zen/mod.rs NOTE).
#[must_use]
pub fn enabled(get_bool_pref: impl FnOnce(&str, bool) -> bool) -> bool {
    // JS: return Services.prefs.getBoolPref(ENABLED_PREF, false);
    get_bool_pref(ENABLED_PREF, false)
}

// --- Q1636: #enable (ZenLibraryMediaSection.mjs:151) ---

/// Clean-room port: the media-section enable setter
/// (`#enable()`, `src/zen/library/sections/ZenLibraryMediaSection.mjs:151-153`,
/// Q1636 — size 3). ONE hop: `Services.prefs.setBoolPref(ENABLED_PREF, true)`
/// — the SAME shared key literal (the module-private const above —
/// one source, structural sharing) with the value `true` VERBATIM
/// (probe E3 — no arguments, NO return: the JS expression evaluates
/// to undefined → `()`); the round-trip enable→enabled answers
/// true (probe E4).
pub fn enable(set_bool_pref: impl FnOnce(&str, bool)) {
    // JS: Services.prefs.setBoolPref(ENABLED_PREF, true);
    set_bool_pref(ENABLED_PREF, true);
}

// --- Q1631: filterTitleL10nId (ZenLibraryMediaSection.mjs:108) ---

/// Clean-room port: the media-section filter-title l10n id
/// (`get filterTitleL10nId()`,
/// `src/zen/library/sections/ZenLibraryMediaSection.mjs:108-110`,
/// Q1631 — size 3). ZERO-SEAM literal getter: the body IS the
/// literal «library-media-filter-title» — port-owned VERBATIM
/// (probe L2); no host state, no arguments (probe L4); PURE.
/// FAMILY: the filter-title set (the B168/B173 lesson —
/// pairwise-DISTINCT literals, probe L3): the downloads Q1469
/// («library-downloads-filter-title»), the history Q1598
/// («library-history-filter-title»), the search port, this media
/// one — their own binaries; the sections-level glob re-export is
/// NOT touched (the canonical name already lives in the downloads
/// module — the full module path is the reached one, the
/// B169/B173/B174 precedent).
#[must_use]
pub fn filter_title_l10n_id() -> String {
    // JS: return "library-media-filter-title";
    "library-media-filter-title".to_string()
}

// --- Q1633: onFiltersChanged (ZenLibraryMediaSection.mjs:128) ---

/// Clean-room port: the media-section filters-changed handler
/// (`onFiltersChanged()`,
/// `src/zen/library/sections/ZenLibraryMediaSection.mjs:128-130`,
/// Q1633 — size 3): `this.requestUpdate();` — ONE render-schedule
/// dispatch per filters change, NO return value (probe P3 — the JS
/// expression evaluates to undefined → `()`). The `requestUpdate`
/// member belongs to the MozLitElement base (host-side render
/// scheduling); injected as the seam (the B177 `on_download_changed`
/// precedent). SHAPE-TWIN of the boosts search-changed handler
/// (Q1513 — dispatch-only; probe twin pin). FAMILY: the
/// on_filters_changed collision set — the base empty hook (Q1662 —
/// `search.rs`), the downloads limit-reset variant (Q1535 — B190),
/// this media dispatch-only variant, the history complex override
/// (Q1603 — recorded, not modelled); the sections-level glob
/// re-export stays the base hook (the B174/B189/B190 explicit-
/// shadow convention — UNCHANGED).
pub fn on_filters_changed(request_update: &dyn Fn()) {
    // JS: this.requestUpdate();
    request_update();
}

// --- B347: the render chain quintet (decision 6 — QUESTIONS.md:205) ---
//
// Solution 6: the lit-html template = data-contract — the render port
// builds the port-owned descriptor (tag/attrs/children), the HOST wires
// lit-html. The descriptor type `RenderNode` is the B343 anchor
// (downloads.rs:1079 — the FIRST tag/attrs/children descriptor in the
// repo), REUSED here via the sibling-module reference (the B344/B346
// style — the family shares one descriptor shape). WHITESPACE RULE (the
// B343 precedent): template whitespace text nodes are NOT modelled.
// The quintet composes the media render chain: kind_for (Q1627) feeds
// the scan grid; render (Q1629) is the section template; filter_groups
// (Q1632) + shown (Q1651) are the filter/search data legs; render_items
// (Q1652) is the items template. DENSE CLUSTER (policy A — one module,
// homogeneous family). The queue dom/ffi flags lied for THREE modules
// in a row (B346/B347 step-0 finding) — every head was recon-verified
// against the source before the design.

use crate::zen::library::sections::downloads::RenderNode;
use crate::zen::library::sections::search::{is_filter_active, FilterGroup, FilterOption};
use crate::zen::library::zen_library_utils::{can_draw_thumbnail, media_kind_of};
use std::collections::HashMap;
use std::collections::HashSet;

// --- Q1627: kindFor (ZenLibraryMediaSection.mjs:44) ---

/// Clean-room port: the grid-kind classifier (`kindFor(fileName)`,
/// `src/zen/library/sections/ZenLibraryMediaSection.mjs:44-53`,
/// Q1627 — size 10, top-level function): maps the media kind to how the
/// grid SHOWS the file — THREE legs. Leg (1) — `kind === "video"`
/// (:46-48 — the kind passes through VERBATIM; probe KF1). Leg (2) —
/// `kind === "image"` (:49-51 — the canDrawThumbnail split: drawable →
/// «image», NOT drawable → «file» — the thumbnail-ineligible leg; probe
/// KF2/KF3). Leg (3) — EVERYTHING ELSE answers `null` (:52 — the QUIRK:
/// «audio» is DROPPED (probe KF4) — the grid shows only video/image/
/// file; a null kind likewise (probe KF5/KF6)). COMPOSITION (not a
/// seam): the two DONE utils `media_kind_of` (Q1446-era,
/// zen_library_utils.rs:213) + `can_draw_thumbnail` (Q1448, :262) are
/// called DIRECTLY in-crate (the `file_group_of` → `media_kind_of`
/// precedent) — their `(file_name, mime_lookup, cache)` shape rides
/// through: the seam arrives as `impl Fn` (NOT FnOnce) and is passed by
/// REFERENCE-shaped closure to both legs (the one sniffing function
/// serves both — the JS lazy pair shares its internal cache the same
/// way). LAZY-EVAL quirk pinned: canDrawThumbnail is consulted ONLY on
/// the image leg (probe KF5 — the call count stays 0 for the null kind).
/// The leading semantics are PURE over the seam+cache (the cache is
/// caller-owned — the B040-era convention).
#[must_use]
pub fn kind_for(
    file_name: Option<&str>,
    mime_lookup: impl Fn(&str) -> Option<String>,
    cache: &mut HashMap<String, String>,
) -> Option<&'static str> {
    // JS: const kind = lazy.mediaKindOf(fileName);
    let kind = media_kind_of(file_name, |name| mime_lookup(name), cache);
    // JS: if (kind === "video") { return "video"; }
    if kind == Some("video") {
        return Some("video");
    }
    // JS: if (kind === "image") {
    //       return lazy.canDrawThumbnail(fileName) ? "image" : "file";
    //     }
    if kind == Some("image") {
        // JS: lazy.canDrawThumbnail(fileName) ? "image" : "file"
        return if can_draw_thumbnail(file_name, |name| mime_lookup(name), cache) {
            Some("image")
        } else {
            Some("file")
        };
    }
    // JS: return null; — the QUIRK: «audio»/null kinds answer None
    // (the grid shows only video/image/file — probe KF4/KF5).
    None
}

// --- Q1629: render (ZenLibraryMediaSection.mjs:94) ---

/// The render result carrier (decision 6 — the B343 ButtonRender /
/// B344 FilterChipRender precedent: the descriptor tree + the recorded
/// binding data). The `.library=${library}` PROPERTY binding (:99 — the
/// lit-html property syntax, NOT an attribute) rides as the recorded
/// `library_id` — the B238 opaque-identity precedent: the port carries
/// the identity, the HOST wires the real library object into the
/// property. The id is read from the `ZenLibrary` struct parameter
/// (zen_library.rs:11 — `pub id`); probe R4/R5 pin the recording (the
/// binding NEVER rides as an attr).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaSectionRender {
    /// The descriptor tree (the single section element — void).
    pub node: RenderNode,
    /// The recorded `.library` binding identity (the host-extracted
    /// library id — the object itself stays host-side).
    pub library_id: String,
}

/// Clean-room port: the section template (`static render(library)`,
/// `src/zen/library/sections/ZenLibraryMediaSection.mjs:94-102`,
/// Q1629 — size 9, STATIC): the ONE element `zen-library-media-section`
/// with the two STATIC attrs in TEMPLATE order (class FIRST —
/// «zen-library-section», data-section SECOND — «media»; both literals
/// VERBATIM — the B227 precedent; probe R1/R2/R6) + the void children
/// (probe R3). The `.library=${library}` PROPERTY binding (:99) rides
/// as the recorded `library_id` (the [`MediaSectionRender`] carrier —
/// the B238 opaque-identity precedent; probe R4/R5). FAMILY: the
/// sections-level `static render` set (boosts Q1509 / downloads Q1527 /
/// history Q1588 / search Q1680 / spaces Q1715+Q1769 — all NOT
/// started); the pre-existing SCAFFOLD impl-method `render`
/// (media.rs:19 — the String shape, B041 era) is KEPT UNTOUCHED (the
/// B346 stub-keep precedent — the real port is the free function, the
/// scaffold stays); the free-function name `render` is glob-SAFE (no
/// module-level `render` in sections — the siblings' renders are
/// impl-methods, which do not participate in globs; verified at design
/// time). The leading-`static` convention is DROPPED by the port (the
/// B171 precedent). PURE — the library is read by reference.
#[must_use]
pub fn render(library: &crate::zen::library::ZenLibrary) -> MediaSectionRender {
    MediaSectionRender {
        node: RenderNode::Element {
            // JS: <zen-library-media-section
            tag: "zen-library-media-section",
            // JS: class="zen-library-section"
            //     data-section="media"
            attrs: vec![
                ("class", "zen-library-section".to_string()),
                ("data-section", "media".to_string()),
            ],
            // JS: ></zen-library-media-section> — void (children empty)
            children: vec![],
        },
        // JS: .library=${library} — the PROPERTY binding; the port
        // records the identity (the B238 opaque-handle precedent), the
        // host wires the object.
        library_id: library.id.clone(),
    }
}

// --- Q1632: filterGroups (ZenLibraryMediaSection.mjs:112) ---

/// Clean-room port: the filter-groups getter (`get filterGroups()`,
/// `src/zen/library/sections/ZenLibraryMediaSection.mjs:112-126`,
/// Q1632 — size 15): the guard chain then the ONE folder group. Guard —
/// `!this.#enabled || this.#scanned.length < 2` (:113-115 — the QUIRK:
/// a scan of ONE folder answers NO groups (the length must reach 2 —
/// probe FG2/FG3)). Otherwise ONE group (:116-125 — id «folder» +
/// titleL10nId «library-media-filter-folders» VERBATIM — probe FG4;
/// the options map each scanned path to {id: path, label:
/// PathUtils.filename(path)} — the id VERBATIM, the label via the
/// filename seam; probe FG5). CARRIER REUSE (AS-IS — the B344
/// convention): [`FilterGroup`] + [`FilterOption`] (search.rs — the
/// JSDoc-contract shapes); the JS object carries NO `exclusive` key
/// (:117-124 — undefined rides as `None`; probe FG6) and the options
/// carry no l10n/icon/disabled (all `None`). SEAM: `filename_of` —
/// PathUtils.filename is NOT ported (the semantics of unported
/// dependencies are never fabricated — the host wires the basename);
/// `impl Fn(&str) -> String` (one call per path — the map shape).
/// HOST-EXTRACT: `enabled` (the DONE getter Q1635 composes host-side —
/// the B344 has_groups precedent) + `scanned` (the scan results — the
/// Q1642 producer is out-of-cluster). COLLISION: the canonical
/// `filter_groups` name is bound to the search base stub (Q1659 —
/// search.rs:112, the empty getter) via the sections-level explicit
/// shadow (the B174/B346 convention — the binding is UNCHANGED; this
/// override is reached via its FULL module path). The getter convention
/// is DROPPED by the port (a plain function — the B344 getter-port
/// precedent). PURE over the inputs.
#[must_use]
pub fn filter_groups(
    enabled: bool,
    scanned: &[String],
    filename_of: impl Fn(&str) -> String,
) -> Vec<FilterGroup> {
    // JS: if (!this.#enabled || this.#scanned.length < 2) { return []; }
    // (the QUIRK: one folder is NOT enough — probe FG2)
    if !enabled || scanned.len() < 2 {
        return Vec::new();
    }
    // JS: return [{
    //       id: "folder",
    //       titleL10nId: "library-media-filter-folders",
    //       options: this.#scanned.map(path => ({
    //         id: path,
    //         label: PathUtils.filename(path),
    //       })),
    //     }];
    vec![FilterGroup {
        id: "folder".to_string(),
        title_l10n_id: "library-media-filter-folders".to_string(),
        // JS: (no exclusive key — undefined rides as None — probe FG6)
        exclusive: None,
        options: scanned
            .iter()
            .map(|path| FilterOption {
                // JS: id: path — VERBATIM
                id: path.clone(),
                // JS: (no l10nId key — undefined)
                l10n_id: None,
                // JS: label: PathUtils.filename(path) — the seam
                label: Some(filename_of(path)),
                // JS: (no icon/disabled keys — undefined)
                icon: None,
                disabled: None,
            })
            .collect(),
    }]
}

// --- Q1651: #shown (ZenLibraryMediaSection.mjs:424) ---

/// The minimal items carrier (the B021/B040 minimal-carrier precedent —
/// ONLY the fields the port READS: `item.name` + `item.folder`; the
/// full JS item shape is host-side). The producer (`#fillGrid`/
/// `scanFolders` family) is out-of-cluster — the host builds the
/// carrier from its own state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaItem {
    /// `item.name` — the display name (the query leg lowercases it).
    pub name: String,
    /// `item.folder` — the owning scanned folder path.
    pub folder: String,
}

/// Clean-room port: the shown-items getter (`get #shown()`,
/// `src/zen/library/sections/ZenLibraryMediaSection.mjs:424-434`,
/// Q1651 — size 11): what the grid shows once the folder filter AND
/// the search query have their say. Leg (1) — the folders list: the
/// scanned paths WITH an active folder filter (:425-427 —
/// `isFilterActive("folder", path)` — the DONE base port Q1635 called
/// DIRECTLY in-crate — the `file_group_of` → `media_kind_of` precedent;
/// NOT a seam). Leg (2) — the query: `searchQuery.trim().toLowerCase()`
/// (:428 — host-extracted `search_query`; the downloads_lifecycle.rs:273
/// precedent). Leg (3) — the filter (:429-433 — BOTH pass-through
/// legs: `!folders.length` passes the folder leg (the QUIRK: an active
/// filter for a NON-scanned folder leaves folders EMPTY → the leg is
/// INERT — probe SH4) and `!query` passes the name leg (whitespace-only
/// query trims to "" → inert — probe SH5); the name match is a
/// case-insensitive SUBSTRING (`toLowerCase().includes` — probe SH3).
/// CARRIER: [`MediaItem`] (minimal — the B021/B040 precedent). SEAM
/// LIMITS (recorded — the B343 precedent): `trim`/`to_lowercase` are
/// the Rust Unicode shapes (the JS trim/toLowerCase edge differences
/// ride host-side). PURE over the inputs. The leading-`#` private
/// convention is DROPPED by the port (the B171 precedent).
#[must_use]
pub fn shown(
    scanned: &[String],
    items: &[MediaItem],
    search_query: &str,
    active_filters: &HashSet<String>,
) -> Vec<MediaItem> {
    // JS: const folders = this.#scanned.filter(path =>
    //       this.isFilterActive("folder", path));
    let folders: Vec<&str> = scanned
        .iter()
        .map(String::as_str)
        .filter(|path| is_filter_active(active_filters, "folder", path))
        .collect();
    // JS: const query = this.searchQuery.trim().toLowerCase();
    let query = search_query.trim().to_lowercase();
    // JS: return this.items.filter(item =>
    //       (!folders.length || folders.includes(item.folder)) &&
    //       (!query || item.name.toLowerCase().includes(query)));
    items
        .iter()
        .filter(|item| {
            (folders.is_empty() || folders.contains(&item.folder.as_str()))
                && (query.is_empty() || item.name.to_lowercase().contains(&query))
        })
        .cloned()
        .collect()
}

// --- Q1652: renderItems (ZenLibraryMediaSection.mjs:436) ---

/// Clean-room port: the items template (`renderItems()`,
/// `src/zen/library/sections/ZenLibraryMediaSection.mjs:436-455`,
/// Q1652 — size 20, SYNC, PUBLIC): the FOUR-branch items template.
/// Branch (1) — `!this.#enabled` (:437-439 — the opt-in leg: the
/// `#renderOptIn()` sibling rides as the seam — Q1654 NOT ported (the
/// skeleton+opt-in-card template — complex); the B346 render_empty
/// leg precedent; probe IT1/IT6 — the branch fires FIRST). Branch (2) —
/// `this.loading` (:440-448 — the loading div: BOTH attrs in template
/// order — class «zen-library-empty» + data-l10n-id
/// «library-media-loading»; probe IT2/IT5). Branch (3) — `!shown.length`
/// (:450-454 — the empty div: the SAME class + «library-media-empty»;
/// probe IT3). Branch (4) — the grid (:455 — div «zen-library-media-
/// grid», class ONLY, void — the `#fillGrid` fill is host-side; probe
/// IT4). HOST-EXTRACT: `enabled` + `loading` (the state reads — the
/// B344 has_groups precedent) + `shown_len` (the [`shown`] getter
/// composes host-side; the template reads ONLY the length — probe IT8).
/// RETURN: ONE [`RenderNode`] ALWAYS (every branch is a single
/// template — CONTRAST the history Q1626 render_items whose JS yields
/// null|html|repeat-array → Option carrier; here NO Option is needed).
/// WHITESPACE RULE (B343): the template whitespace is NOT modelled.
/// COLLISION: the `render_items` name joins the set (search base stub
/// Q1660 + history override Q1626 — B346); the sections-level binding
/// stays the search base stub (the existing explicit shadow — the
/// B174/B189/B190/B346 convention — UNCHANGED); this override is
/// reached via its FULL module path. PURE over the inputs.
#[must_use]
pub fn render_items(
    enabled: bool,
    loading: bool,
    shown_len: usize,
    render_opt_in: impl FnOnce() -> RenderNode,
) -> RenderNode {
    // JS: if (!this.#enabled) { return this.#renderOptIn(); }
    // (the seam — Q1654 not ported; the B346 leg precedent)
    if !enabled {
        return render_opt_in();
    }
    // JS: if (this.loading) { return html`
    //       <div class="zen-library-empty"
    //         data-l10n-id="library-media-loading"></div>`; }
    if loading {
        return RenderNode::Element {
            tag: "div",
            attrs: vec![
                ("class", "zen-library-empty".to_string()),
                ("data-l10n-id", "library-media-loading".to_string()),
            ],
            children: vec![],
        };
    }
    // JS: const shown = this.#shown;
    //     if (!shown.length) { return html`
    //       <div class="zen-library-empty" data-l10n-id="library-media-empty"></div>`; }
    if shown_len == 0 {
        return RenderNode::Element {
            tag: "div",
            attrs: vec![
                ("class", "zen-library-empty".to_string()),
                ("data-l10n-id", "library-media-empty".to_string()),
            ],
            children: vec![],
        };
    }
    // JS: return html`<div class="zen-library-media-grid"></div>`;
    // (the grid is VOID — the #fillGrid fill is host-side)
    RenderNode::Element {
        tag: "div",
        attrs: vec![("class", "zen-library-media-grid".to_string())],
        children: vec![],
    }
}
