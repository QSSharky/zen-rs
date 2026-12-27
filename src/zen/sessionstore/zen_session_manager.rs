// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::HashMap;

pub struct ZenSessionManager {
    sidebar_without_cloning: Option<HashMap<String, String>>,
}

impl ZenSessionManager {
    pub fn new() -> Self {
        Self {
            sidebar_without_cloning: None,
        }
    }

    pub fn get_cloned_spaces(&self) -> Vec<String> {
        // Mocked
        vec![]
    }

    pub async fn refresh_restored_tabs_state(&self, _window: &str, _session_store_internal: &str) {
        // Mocked
    }
}

/// Opaque carrier for the session-state object stored in the
/// `nsZenSidebarObject` private `#sidebar` slot
/// (`ZenSessionManager.sys.mjs:66`: `#sidebar = {};`).
///
/// The `identity` tag stands for JS reference identity of the stored
/// object; its shape (the session-state fields — spaces, pinned tabs, ...)
/// is unobserved at the `dataWithoutCloning` positions (the getter answers
/// the slot contents as-is, opaque). Model-level carrier: the tag is not an
/// original member — recorded (B013 `GlanceNode` precedent). The observed
/// initial value `{}` (an empty object) is not observable through these
/// getters — the slot always holds an object (the `set data` guard at
/// `:76-77` rejects non-objects), recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZenSidebarState {
    /// Model-level identity tag for the stored object's reference identity
    /// (not an observed member; recorded).
    pub identity: u64,
}

/// Carrier for `nsZenSidebarObject` (`ZenSessionManager.sys.mjs:65-77`),
/// the type of the session manager's `#sidebarObject` field (`:96`:
/// `#sidebarObject = new nsZenSidebarObject();`).
///
/// Observed member: the private `#sidebar` slot (`:66`). The class getters
/// (`data` `:68-70` — clones via `Cu.cloneInto`; `dataWithoutCloning`
/// `:72-74` — as-is) and the `data` setter (`:76-77`) are separate queue
/// positions; this carrier models the instance domain they read.
pub struct ZenSidebarObject {
    sidebar: ZenSidebarState,
}

impl ZenSidebarObject {
    /// Construct from the `#sidebar` slot contents (the injected value —
    /// the initial `{}` is an empty object whose shape is unobserved
    /// through these getters; recorded).
    #[must_use]
    pub const fn new(sidebar: ZenSidebarState) -> Self {
        Self { sidebar }
    }
}

/// Clean-room port: `dataWithoutCloning` getter (`dataWithoutCloning`, `ZenSessionManager.sys.mjs:72-74`, Q2056)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn data_without_cloning(sidebar_object: &ZenSidebarObject) -> ZenSidebarState {
    sidebar_object.sidebar
}

/// Clean-room port: `sidebarWithoutCloning` getter (`sidebarWithoutCloning`, `ZenSessionManager.sys.mjs:471-473`, Q2072)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn sidebar_without_cloning(sidebar_object: &ZenSidebarObject) -> ZenSidebarState {
    data_without_cloning(sidebar_object)
}

/// Clean-room port: `data` getter (`data`, `ZenSessionManager.sys.mjs:68-70`, Q2055). Original observation
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn data(
    sidebar_object: &ZenSidebarObject,
    clone_into: impl FnOnce(ZenSidebarState) -> ZenSidebarState,
) -> ZenSidebarState {
    clone_into(sidebar_object.sidebar)
}

/// Clean-room port: The `data` setter's input domain (`nsZenSidebarObject` `set data`, `ZenSessionManager.sys.mjs:76-81`, Q2057)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarDataValue {
    /// The guard's pass side: `typeof data === "object"` — written to the
    /// `#sidebar` slot.
    Object(ZenSidebarState),
    /// The guard's fail side: a non-object JS value — the original throws
    /// `Error("Sidebar data must be an object")`.
    NotObject,
}

/// The `data` setter's throw side (`ZenSessionManager.sys.mjs:78`),
/// modeled as a `Result` error — the unit itself never panics (the original
/// `throw new Error("Sidebar data must be an object")` becomes `Err`; the
/// observed message is the constant, pinned in tests).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SidebarDataTypeError;

impl SidebarDataTypeError {
    /// The observed error message (`:78`: `throw new Error("Sidebar data
    /// must be an object")`).
    #[must_use]
    pub const fn message(&self) -> &'static str {
        "Sidebar data must be an object"
    }
}

/// Clean-room port: `data` setter (`data`, `ZenSessionManager.sys.mjs:76-81`, Q2057). Original observation
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn set_data(
    sidebar_object: &mut ZenSidebarObject,
    data: SidebarDataValue,
) -> Result<(), SidebarDataTypeError> {
    match data {
        SidebarDataValue::Object(state) => {
            sidebar_object.sidebar = state;
            Ok(())
        }
        SidebarDataValue::NotObject => Err(SidebarDataTypeError),
    }
}

/// Fixed session-store file name (observed constant,
/// `ZenSessionManager.sys.mjs:49`).
const FILE_NAME: &str = "zen-sessions.jsonlz4";

/// Clean-room port of the private `storeFilePath` getter (`ZenSessionManager.sys.mjs:130-132`, Q2060)
/// details: archive/FUNCTIONS_modules_B055.md.
#[must_use]
pub fn store_file_path(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String {
    join(profile_dir, FILE_NAME)
}

/// Clean-room port of the private `backupFolderPath` getter (`ZenSessionManager.sys.mjs:134-136`, Q2061)
/// details: archive/FUNCTIONS_modules_B055.md.
#[must_use]
pub fn backup_folder_path(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String {
    join(profile_dir, "zen-sessions-backup")
}

/// Clean-room port of the private `debounceRegeneration` method (`ZenSessionManager.sys.mjs:651-653`, Q2080)
/// details: archive/FUNCTIONS_modules_B056.md.
pub fn debounce_regeneration(arm: impl FnOnce()) {
    arm()
}

// --- B326: tab-data predicate trio (Q2085/Q2086/Q2087) ---

/// Clean-room carrier for the collected tab-data object the trio
/// consumes (`ZenSessionManager.sys.mjs:766-812`, Q2085/Q2086/Q2087).
/// Host-extracted: every field the original reads in truthiness or
/// `==`-string position is pre-resolved here, so the three ports stay
/// pure boolean/string logic. Extraction contract, pinned by probe
/// b326_probe.js (32/32): (1) the four `bool`s are the JS truthiness
/// of `zenIsEmpty` (:767), `groupId` (:767), `zenSyncId` (:771, `!!`)
/// and `splitViewId` (:790-791, `!`) — falsy includes `0` and `""`
/// (probe `blank:about-home-split0`); (2) `entry_urls` mirrors the
/// `entries` array's `.url` fields in order (:781/:786): a missing or
/// falsy `entries` is the empty vec (the `|| []` at :781), and an
/// entry without a string `url` is `None` — every `==` against the
/// four literal URLs then fails identically (probe
/// `blank:url-undef`); (3) `zen_is_active_tab` is the truthiness of
/// `_zenIsActiveTab` (:811, `!!`). Non-array `entries` and non-object
/// entries are out of domain: collected session data always carries an
/// array of entry objects (the original throws on a `null` entry at
/// `entries[0].url`).
#[derive(Clone, Debug)]
pub struct TabDataParts {
    pub zen_is_empty: bool,
    pub group_id: bool,
    pub zen_sync_id: bool,
    pub split_view_id: bool,
    pub entry_urls: Vec<Option<String>>,
    pub zen_is_active_tab: bool,
}

/// Clean-room port: collect-keep decision for one tab (`shouldCollectTab`,
/// `ZenSessionManager.sys.mjs:766-772`, Q2085). The guard `!tabData ||
/// (zenIsEmpty && !groupId)` (:767) PRECEDES the gh-12152 line, so an
/// empty tab without a group is never collected even when it carries a
/// sync id (probe `collect:empty-guard`). A truthy `zenSyncId` then
/// short-circuits the blank check (gh-12152 comment :770, probe
/// `collect:notempty-syncid`); otherwise the tab must be non-blank per
/// `isBlankTabData`. The `Option` carries the original's `!tabData`
/// undefined/null leg — the consumer `:822` feeds it array elements
/// that may be missing. Quirks pinned by probe b326_probe.js (32/32).
#[must_use]
pub fn should_collect_tab(tab_data: Option<&TabDataParts>) -> bool {
    let Some(tab_data) = tab_data else {
        return false;
    };
    if tab_data.zen_is_empty && !tab_data.group_id {
        return false;
    }
    // See gh-12152.
    tab_data.zen_sync_id || !is_blank_tab_data(tab_data)
}

/// Clean-room port: stand-in tab probe (`isBlankTabData`,
/// `ZenSessionManager.sys.mjs:780-796`, Q2086). Empty `entries` is
/// blank BEFORE any url check (`!entries.length`, :783); the url
/// inspection runs ONLY for exactly one entry (`entries.length === 1`
/// STRICT at :784 — two or more entries are never blank even when the
/// first url is a stand-in, probe `blank:two-entries`). Within the
/// single entry, `about:blank` and `about:privatebrowsing` are blank
/// regardless of the split view, while `about:home` and `about:newtab`
/// require a falsy `splitViewId` (:789-792; probe
/// `blank:about-home-split`). A missing url (`None`) fails every `==`
/// comparison, so such an entry is NOT blank (probe
/// `blank:url-undef`). The original's `const aTabState = aTabData`
/// (:787) is an identity alias — `splitViewId` is read off the same
/// object. The comparisons are case-sensitive string equalities.
/// Quirks pinned by probe b326_probe.js (32/32).
#[must_use]
pub fn is_blank_tab_data(tab_data: &TabDataParts) -> bool {
    let entry_urls = &tab_data.entry_urls;
    if entry_urls.is_empty() {
        return true;
    }
    if entry_urls.len() != 1 {
        return false;
    }
    // Exactly one entry is guaranteed here; its url may be missing.
    match entry_urls[0].as_deref() {
        None => false,
        Some(entry_url) => {
            entry_url == "about:blank"
                || (entry_url == "about:home" && !tab_data.split_view_id)
                || (entry_url == "about:newtab" && !tab_data.split_view_id)
                || entry_url == "about:privatebrowsing"
        }
    }
}

/// Clean-room port: keep-the-better-copy decision (`isBetterTabData`,
/// `ZenSessionManager.sys.mjs:805-812`, Q2087; the gh-14004 comment
/// sits at :806). A blankness MISMATCH dominates everything: the
/// non-blank copy wins (`!candidateIsBlank`, :809) — a blank but
/// active candidate loses to a non-blank kept copy (probe
/// `better:candidate-blank-kept-nonblank`). With equal blankness only
/// the CANDIDATE's `_zenIsActiveTab` decides (:811); the kept copy's
/// own active flag is never read (probe `better:kept-flag-irrelevant`).
/// Both arguments are non-null at the consumer `:826` — the `!kept`
/// guard plus the `shouldCollectTab` filter at :822 exclude missing
/// data first — hence the plain references. Quirks pinned by probe
/// b326_probe.js (32/32).
#[must_use]
pub fn is_better_tab_data(candidate: &TabDataParts, kept: &TabDataParts) -> bool {
    // See gh-14004.
    let candidate_is_blank = is_blank_tab_data(candidate);
    if candidate_is_blank != is_blank_tab_data(kept) {
        return !candidate_is_blank;
    }
    candidate.zen_is_active_tab
}

// --- B328: restore-decision chain (Q2059/Q2066/Q2067/Q2075/Q2076) ---

/// The `LAST_BUILD_ID_PREF` constant (`ZenSessionManager.sys.mjs:51`),
/// VERBATIM: the pref key the build-id branch reads and writes.
const LAST_BUILD_ID_PREF: &str = "zen.session-store.last-build-id";

/// The `BROWSER_STARTUP_RESUME_SESSION` constant
/// (`ZenSessionManager.sys.mjs:54`), VERBATIM: the startup-page value
/// that means "resume the session" (compared with `!==` at :337).
const BROWSER_STARTUP_RESUME_SESSION: i64 = 3;

/// The log prefix literal (`ZenSessionManager.sys.mjs:126`), VERBATIM
/// with its trailing colon and NO trailing space: the first element of
/// every gated emit (probe `log:colon` / `log:no-join`).
const SESSION_LOG_PREFIX: &str = "ZenSessionManager:";

/// Clean-room carrier for the window-data object the OCW/FUT pair
/// consumes (`ZenSessionManager.sys.mjs:560-578`, Q2075/Q2076).
/// Host-extracted: only the two `pinned` truthiness fields and the
/// groups presence are modelled. Extraction contract, pinned by probe
/// b328_probe.js (47/47): (1) `tabs` is REQUIRED — at the :955
/// call-site the original assigns `newWindow.tabs` at :941 just
/// before, and at the :563 OCW guard an undefined `tabs` and an
/// empty one are BOTH falsy (the filter is unreachable behind the
/// guard), so the host maps undefined-tabs to the empty vec
/// (probe `ocw:undef-tabs` / `ocw:empty-tabs`); (2) `groups: Option`
/// models the `?.` hop at :576 — `None` stands for undefined AND
/// for a missing key (the original's `aWindow.groups = undefined`
/// assignment creates the key with undefined, probe
/// `ocw:groups-undef-key`; value semantics collapse both);
/// (3) `Some(vec![])` stays `Some(vec![])` after filtering — an
/// empty array is NOT undefined (probe `ocw:groups-empty`).
#[derive(Clone, Debug)]
pub struct WindowDataParts {
    pub tabs: Vec<WindowTabParts>,
    pub groups: Option<Vec<WindowGroupParts>>,
}

/// Clean-room carrier part: one tab of `WindowDataParts` — the only
/// field FUT reads is `pinned` (:575).
#[derive(Clone, Debug)]
pub struct WindowTabParts {
    pub pinned: bool,
}

/// Clean-room carrier part: one group of `WindowDataParts` — the only
/// field FUT reads is `pinned` (:576).
#[derive(Clone, Debug)]
pub struct WindowGroupParts {
    pub pinned: bool,
}

/// Clean-room port: the debug logger (`log`,
/// `ZenSessionManager.sys.mjs:123-129`, Q2059). `if (lazy.gShouldLog)
/// { console.debug("ZenSessionManager:", ...args); }` — the flag
/// guard, the VERBATIM prefix `ZenSessionManager:` (trailing colon,
/// no trailing space) and the SPREAD args in order, each as its own
/// element (probe `log:off` / `log:empty` / `log:order` /
/// `log:no-join`). SHAPE precedent: the Q2099 `zen_window_sync::log`
/// (same guard+prefix+spread structure) and the Q2635
/// `manager_getters::log`. `lazy.gShouldLog` is the host-side bool;
/// the console is the emit seam. NOTE: deliberately NOT flat
/// re-exported — the name collides at the zen:: glob level (the B121/
/// B172 precedent) with the common module's flat `log`
/// (pgo_training); canonical path
/// `zen::sessionstore::zen_session_manager::log`.
pub fn log(g_should_log: bool, args: &[&str], emit: impl FnOnce(Vec<String>)) {
    // JS: if (lazy.gShouldLog) {
    //       console.debug("ZenSessionManager:", ...args);
    //     }
    if g_should_log {
        // JS: the prefix literal — VERBATIM (trailing colon, no space).
        let mut payload = vec![SESSION_LOG_PREFIX.to_string()];
        // JS: `...args` — the spread preserves the argument order.
        payload.extend(args.iter().map(|&arg| arg.to_string()));
        emit(payload);
    }
}

/// Clean-room port: the restore-only-pinned decision
/// (`#shouldRestoreOnlyPinned` getter,
/// `ZenSessionManager.sys.mjs:318-340`, Q2066). The build-id compare
/// (:322, STRICT `!==`) DOMINATES: when the build id changed, the
/// getter LOGS first (:325-331, message VERBATIM, payload object with
/// the `buildId`/`lastBuildId` keys), then WRITES the pref (:332,
/// the NEW build id — not the old one), then answers false (:333) —
/// the startup pref and the private-browsing flag are NEVER read on
/// this branch (early return; the reads are pure, so the host
/// pre-reads are unobservable — probe
/// `srop:changed-startup-irrelevant`). Unchanged: `startupPage
/// !== 3 || permanentPrivateBrowsing` (:336-339) — the `||`
/// short-circuit hides the second read behind a true first operand
/// (again pure reads; probe `srop:equal-other-ppb`). Host-extracted:
/// `build_id` = `Services.appinfo.platformBuildID`, `last_build_id` =
/// `getStringPref(LAST_BUILD_ID_PREF, "")`, `startup_page` =
/// `getIntPref("browser.startup.page", 1)`, `permanent_private_browsing`
/// = `lazy.PrivateBrowsingUtils.permanentPrivateBrowsing` — all pure
/// reads. The `this.log` call is the `log_call` seam: it carries the
/// message and the payload as verbatim key-value pairs — the gShouldLog
/// GATE and the platform object serialization are the host's at
/// wiring time (clean-room cannot pin `console.debug` object
/// inspection; FINDINGS). `write_last_build_id` models the
/// `setStringPref(LAST_BUILD_ID_PREF, buildId)` side effect and
/// carries BOTH the pref key and the value, so the port names the
/// pref itself (:51 VERBATIM) and the tests pin it. Quirks pinned by
/// probe b328_probe.js (47/47).
pub fn should_restore_only_pinned(
    build_id: &str,
    last_build_id: &str,
    startup_page: i64,
    permanent_private_browsing: bool,
    log_call: impl FnOnce(&str, &[(&'static str, &str)]),
    write_last_build_id: impl FnOnce(&str, &str),
) -> bool {
    // JS: let buildIdChanged = buildId !== lastBuildId; (:322)
    if build_id != last_build_id {
        // JS: this.log("Build ID has changed...", {buildId, lastBuildId}); (:325-331)
        log_call(
            "Build ID has changed since last session, not restoring only pinned tabs",
            &[("buildId", build_id), ("lastBuildId", last_build_id)],
        );
        // JS: Services.prefs.setStringPref(LAST_BUILD_ID_PREF, buildId); (:332)
        write_last_build_id(LAST_BUILD_ID_PREF, build_id);
        // JS: return false; (:333)
        return false;
    }
    // JS: getIntPref("browser.startup.page", 1) !== 3 || permanentPrivateBrowsing (:336-339)
    startup_page != BROWSER_STARTUP_RESUME_SESSION || permanent_private_browsing
}

/// Clean-room port: the crash-restore decision
/// (`#shouldRestoreFromCrash` getter,
/// `ZenSessionManager.sys.mjs:342-347`, Q2067). The plain
/// conjunction `lazy.SessionStartup.previousSessionCrashed &&
/// Services.prefs.getBoolPref("browser.sessionstore.resume_from_crash")`
/// — both operands are pure reads, host-extracted as bools (the `&&`
/// short-circuit skips the pref read behind a false first operand,
/// unobservable). Sibling bond: onCrashCheckpoints (:432-433)
/// consumes BOTH getters in ONE condition (`#shouldRestoreOnlyPinned
/// && !#shouldRestoreFromCrash`) — the pair is the restore-decision
/// family; this port is the trivial half. Quirks pinned by probe
/// b328_probe.js (47/47): full truth table.
#[must_use]
pub fn should_restore_from_crash(
    previous_session_crashed: bool,
    resume_from_crash_pref: bool,
) -> bool {
    // JS: return previousSessionCrashed && resumeFromCrashPref; (:344-346)
    previous_session_crashed && resume_from_crash_pref
}

/// Clean-room port: the closed-window restore entry
/// (`onRestoringClosedWindow`,
/// `ZenSessionManager.sys.mjs:560-567`, Q2075). The guard
/// (`#shouldRestoreOnlyPinned && aWinData?.tabs?.length`, :563)
/// evaluates the getter FIRST — its side effects (log + pref write)
/// fire before this port's body, so the getter result is the
/// host-extracted `should_restore_only_pinned` bool (the host calls
/// the Q2066 port first, same order). The `?.` hops: a missing
/// window-data or an undefined `tabs` is falsy → skip (probe
/// `ocw:undef-win` / `ocw:undef-tabs`); an empty `tabs` (length 0)
/// is equally falsy (probe `ocw:empty-tabs`). On pass: the log
/// message VERBATIM (:564) THEN the filter (:565) — the order is
/// pinned (probe `ocw:one-pinned-seq`). The filter is the Q2076
/// port called directly (in-module, B326 precedent). See gh-12307
/// in the original's comment. Quirks pinned by probe b328_probe.js
/// (47/47).
pub fn on_restoring_closed_window(
    should_restore_only_pinned: bool,
    win_data: Option<&mut WindowDataParts>,
    log_call: impl FnOnce(&str),
) {
    // JS: if (this.#shouldRestoreOnlyPinned && aWinData?.tabs?.length) { (:563)
    if should_restore_only_pinned && win_data.as_ref().is_some_and(|w| !w.tabs.is_empty()) {
        // JS: this.log("Restoring only pinned tabs for closed window"); (:564)
        log_call("Restoring only pinned tabs for closed window");
        // JS: this.#filterUnpinnedTabs(aWinData); (:565)
        if let Some(w) = win_data {
            filter_unpinned_tabs(w);
        }
    }
}

/// Clean-room port: the unpinned-tab filter (`#filterUnpinnedTabs`,
/// `ZenSessionManager.sys.mjs:574-578`, Q2076). `aWindow.tabs =
/// aWindow.tabs.filter(tab => tab.pinned)` (:575) — NO `?.`: the
/// original THROWS on undefined tabs; both call sites guarantee
/// presence (:941 assigns before the :955 call; the :563 OCW guard
/// hides the empty/undefined case), hence the required carrier vec.
/// `aWindow.groups = aWindow.groups?.filter(group => group.pinned)`
/// (:576) — the `?.` hop: undefined groups short-circuits to
/// undefined and the assignment is a no-op (probe
/// `ocw:groups-undef-value`); an EMPTY groups array filters to
/// empty — staying an array, NOT undefined (probe
/// `ocw:groups-empty`). Stable order preserved (probe
/// `ocw:mixed-tabs`). The :955 call-site guard is the SROP flag
/// ALONE (no tabs check — tabs is assigned at :941). Quirks pinned
/// by probe b328_probe.js (47/47).
pub fn filter_unpinned_tabs(win_data: &mut WindowDataParts) {
    // JS: aWindow.tabs = aWindow.tabs.filter(tab => tab.pinned); (:575)
    win_data.tabs.retain(|tab| tab.pinned);
    // JS: aWindow.groups = aWindow.groups?.filter(group => group.pinned); (:576)
    if let Some(groups) = win_data.groups.as_mut() {
        groups.retain(|group| group.pinned);
    }
}

// --- B353: save/collect flow trio (Q2077/Q2088/Q2089) ---

/// Clean-room carrier for the window-state object the saveability
/// predicate reads (`ZenSessionManager.sys.mjs:585-592`, Q2077).
/// Host-extracted: the three flags are the JS truthiness of `isPopup`
/// (:587), `isTaskbarTab` (:588) and `isZenUnsynced` (:589) — falsy
/// includes `0` and `""` — and `spaces_len` is the `?.length` read of
/// `spaces` (:591): `None` is the nullish short-circuit (the optional
/// chain answers undefined and `!!undefined` is false), `Some(len)`
/// the array length. Non-array truthy `spaces` values are out of
/// domain: the save flow's window data carries the space list or
/// nullish. B351 `SkipProcessingProbe` precedent (host-extracted
/// flags, truthiness resolved host-side).
#[derive(Clone, Debug)]
pub struct WindowSaveableProbe {
    pub is_popup: bool,
    pub is_taskbar_tab: bool,
    pub is_zen_unsynced: bool,
    pub spaces_len: Option<usize>,
}

/// Clean-room port: saveability decision for one window-state object
/// (`isWindowSaveable`, `ZenSessionManager.sys.mjs:585-592`, Q2077).
/// The four legs AND left-to-right (:587-591): the three flag
/// negations, then `!!aWinData.spaces?.length` — the optional chain
/// short-circuits nullish `spaces` to undefined and the double
/// negation turns length `0` into false (the :590 comment
/// "Still starting up or already tearing down" documents the leg:
/// the space list must be non-empty while the window lives). The
/// consumer `saveState` (name-only — the B348 lesson) filters the
/// window list with it before the collect chain runs. Quirks pinned
/// by probe b353_probe.js (34/34, pins W1-W10).
#[must_use]
pub fn is_window_saveable(win_data: &WindowSaveableProbe) -> bool {
    // JS :587-591 — the four legs AND left-to-right; short-circuit
    // order preserved (the legs are pure reads, but the mirror keeps
    // the original evaluation order).
    !win_data.is_popup // JS: !aWinData.isPopup (:587)
        && !win_data.is_taskbar_tab // JS: && !aWinData.isTaskbarTab (:588)
        && !win_data.is_zen_unsynced // JS: && !aWinData.isZenUnsynced (:589)
        // JS: !!aWinData.spaces?.length (:591) — None is the nullish
        // short-circuit (!!undefined); Some(0) is the empty list.
        && win_data.spaces_len.is_some_and(|len| len != 0)
}

/// Clean-room carrier for one collected tab of the save-flow
/// grouping (`ZenSessionManager.sys.mjs:814-831`, Q2088). Two reads
/// of the SAME tab object folded into two members (the B351
/// `WorkspacesProbe` precedent): `zen_sync_id` is the RAW `zenSyncId`
/// value serving as the Map key (:825/:827 — `None` is the undefined
/// key; the empty string is a DISTINCT key from undefined, matching
/// the Map's SameValueZero equality), and `parts` feeds the
/// already-ported siblings `should_collect_tab` (Q2085) and
/// `is_better_tab_data` (Q2087) — the composition the original
/// performs at :822/:826 (name-only — the B348 lesson). The String
/// id shape follows the `new_tab_sync_id` port (ZenWindowSync, Q2103
/// — the sync-id template yields strings).
#[derive(Clone, Debug)]
pub struct CollectedTabParts {
    pub zen_sync_id: Option<String>,
    pub parts: TabDataParts,
}

/// Clean-room carrier for one window-state object of the save flow
/// (`aStateWindows`, `ZenSessionManager.sys.mjs:814-848`, Q2088/Q2089).
/// `tabs` models `window.tabs || []` (:821): `None` is the falsy leg
/// (undefined/null tabs — the empty iteration); the elements are
/// `Option` because the original's `!tabData` guard (:822) skips
/// missing elements — the faithful leg the Q2085 None carrier
/// exists for. The four opaque `u64` handles are the firstWindow
/// field reads of Q2089 (:844-847 — folders/splitViewData/groups/
/// spaces): the unit passes them through WITHOUT reading members
/// (the B350 `SpeedTextArgs` opaque precedent; the `ZenSidebarState`
/// identity-tag precedent); `None` is the absent-field (undefined)
/// leg.
#[derive(Clone, Debug)]
pub struct StateWindowParts {
    pub tabs: Option<Vec<Option<CollectedTabParts>>>,
    pub folders: Option<u64>,
    pub split_view_data: Option<u64>,
    pub groups: Option<u64>,
    pub spaces: Option<u64>,
}

/// Clean-room port: the sync-id grouping of the collect flow
/// (`collectUsedTabsFromWindows`, `ZenSessionManager.sys.mjs:814-831`,
/// Q2088). The Map (:815) groups by `zenSyncId` — JS Maps keep the
/// FIRST-insertion order and `set` on an existing key replaces the
/// value WITHOUT moving the position (:826-828), so the model is a
/// keys-vec plus a values-vec with position-preserving replacement.
/// The falsy-tabs leg (:821) iterates nothing; the undefined key
/// collides with every other undefined-key tab (probe C8/C9); the
/// cross-window dedup by sync id is the :817-820 comment's intent
/// (probe C10). Composition: `should_collect_tab` (Q2085) then
/// `is_better_tab_data` (Q2087) — name-only (the B348 lesson).
/// Quirks pinned by probe b353_probe.js (34/34, pins C1-C13).
#[must_use]
pub fn collect_used_tabs_from_windows(
    state_windows: &[StateWindowParts],
) -> Vec<CollectedTabParts> {
    // JS: const tabIdRelationMap = new Map(); (:815) — the keys
    // mirror the Map key order; the values mirror insertion order.
    let mut keys: Vec<Option<String>> = Vec::new();
    let mut kept: Vec<CollectedTabParts> = Vec::new();
    for window in state_windows {
        // JS: for (const tabData of window.tabs || []) (:821) — the
        // falsy-tabs leg iterates nothing.
        let tabs: &[Option<CollectedTabParts>] = window.tabs.as_deref().unwrap_or(&[]);
        for tab_entry in tabs {
            // JS: the missing-element leg of the :822 guard skips
            // first (the Q2085 None carrier).
            let Some(tab_data) = tab_entry else {
                continue;
            };
            // JS: if (!this.#shouldCollectTab(tabData)) { continue; }
            // (:822-824) — name-only sibling (Q2085).
            if !should_collect_tab(Some(&tab_data.parts)) {
                continue;
            }
            // JS: const kept = tabIdRelationMap.get(tabData.zenSyncId);
            // (:825) — the position scan stands in for the Map get;
            // the undefined key (None) equals only None.
            match keys.iter().position(|key| *key == tab_data.zen_sync_id) {
                // JS: if (!kept || this.#isBetterTabData(tabData, kept))
                // { tabIdRelationMap.set(tabData.zenSyncId, tabData); }
                // (:826-828) — the replacement KEEPS the
                // first-insertion position (probe C7).
                Some(pos) => {
                    if is_better_tab_data(&tab_data.parts, &kept[pos].parts) {
                        kept[pos] = tab_data.clone();
                    }
                }
                None => {
                    keys.push(tab_data.zen_sync_id.clone());
                    kept.push(tab_data.clone());
                }
            }
        }
    }
    // JS: return Array.from(tabIdRelationMap.values()); (:830) — the
    // insertion order rides out as the vec order.
    kept
}

/// Clean-room carrier for the sidebar-data object Q2089 populates
/// (`sidebarData`, `ZenSessionManager.sys.mjs:840-848`). Written-state:
/// the port mutates the carrier in place (the B325/B352 setter
/// precedent) — and the PARTIAL WRITE is observable: the tabs leg
/// assigns BEFORE the firstWindow reads (:841 before :844-847), so a
/// throwing call (empty windows) leaves `tabs` assigned and the four
/// fields at their PREVIOUS values (probe T2b/T7).
#[derive(Clone, Debug)]
pub struct SidebarDataParts {
    pub tabs: Vec<CollectedTabParts>,
    pub folders: Option<u64>,
    pub split_view_data: Option<u64>,
    pub groups: Option<u64>,
    pub spaces: Option<u64>,
}

/// Clean-room port: the tabs-and-first-window wiring of the save
/// flow (`collectTabsData`, `ZenSessionManager.sys.mjs:840-848`,
/// Q2089). The tabs leg composes the Q2088 port internally (:841 —
/// the B175 affinity); then `aStateWindows[0]` (:843) feeds the four
/// field assignments (:844-847). The EMPTY windows array makes
/// `firstWindow` undefined and the `firstWindow.folders` read THROWS
/// (TypeError) — AFTER the tabs assignment (the partial write, probe
/// T2/T2b); the Err unit stands for that throw leg (the B352
/// Result-seam precedent). Only the FIRST window is read for the four
/// fields (probe T5). Quirks pinned by probe b353_probe.js (34/34,
/// pins T1-T8). The unit Err is the mission's throw-seam shape (the
/// B352 Result-seam precedent): a custom Error type would diverge
/// from the JS TypeError modeling, hence the allow.
#[allow(clippy::result_unit_err)] // JS throw leg = unit Err (B352 precedent)
pub fn collect_tabs_data(
    sidebar_data: &mut SidebarDataParts,
    state_windows: &[StateWindowParts],
) -> Result<(), ()> {
    // JS: sidebarData.tabs = this.#collectUsedTabsFromWindows(aStateWindows); (:841)
    sidebar_data.tabs = collect_used_tabs_from_windows(state_windows);
    // JS: let firstWindow = aStateWindows[0]; (:843) — the empty
    // array yields undefined.
    let Some(first_window) = state_windows.first() else {
        // JS: TypeError at the :844 read — the tabs assignment above
        // already landed (the partial write, probe T2b).
        return Err(());
    };
    // JS: sidebarData.folders = firstWindow.folders; (:844)
    sidebar_data.folders = first_window.folders;
    // JS: sidebarData.splitViewData = firstWindow.splitViewData; (:845)
    sidebar_data.split_view_data = first_window.split_view_data;
    // JS: sidebarData.groups = firstWindow.groups; (:846)
    sidebar_data.groups = first_window.groups;
    // JS: sidebarData.spaces = firstWindow.spaces; (:847)
    sidebar_data.spaces = first_window.spaces;
    Ok(())
}

// --- B264: backup-order + collect-window + empty-session trio (Q2062/Q2084/Q2093) ---

/// VERBATIM backup-file literals (`ZenSessionManager.sys.mjs:140-141`):
/// the two base files every recovery-order answer starts with (fixed
/// order — clean first, recovery second).
const BACKUP_CLEAN_FILE: &str = "clean.jsonlz4";
const BACKUP_RECOVERY_FILE: &str = "recovery.baklz4";

/// The VERBATIM backup-file prefix (`ZenSessionManager.sys.mjs:143`):
/// `zen-sessions-` — with the DASH. Distinct from FILE_NAME
/// `"zen-sessions.jsonlz4"` (:49, with the DOT): a dot-file does NOT
/// match the dash prefix (probe `backup:dot-not-dash`).
const BACKUP_PREFIX: &str = "zen-sessions-";

/// Clean-room error carrier for the backup-folder read leg
/// (`IOUtils.getChildren` throw, `ZenSessionManager.sys.mjs:145-153`).
/// The catch at :151-153 DISCARDS the error (the comment "ignore errors
/// reading backup folder") — the unit stands for the thrown value (the
/// B352 Result-seam precedent); the port never inspects it, and the
/// tests pin the swallow (no panic, base list only).
pub struct BackupFolderReadError;

/// Clean-room port: the backup-file recovery order
/// (`#getBackupRecoveryOrder`, `ZenSessionManager.sys.mjs:138-156`,
/// Q2062). The base two files FIRST (:139-142, fixed order), then the
/// backup-folder children matching the prefix (:147, `startsWith` —
/// the prefix is `join(backup_folder, "zen-sessions-")` = a FULL path
/// and `IOUtils.getChildren` answers FULL paths — full-vs-full, probe
/// `backup:prefix-filter`), sorted ascending then REVERSED (:148-149,
/// the JS `sort()` + `reverse()` chain — descending among the
/// matches), APPENDED after the base (:150, `push(...files)`). The
/// catch (:151-153) SWALLOWS any throw: base list only. The `async`
/// marker is VESTIGIAL (the single await at :145; no promise
/// branching — the value semantics are what the callers observe; the
/// B262/B263 precedent). Host-extracted: `backup_folder` = the
/// `#backupFolderPath` getter value (the Q2061 port — a pure read,
/// order-unobservable; the B326 precedent). Quirks pinned by probe
/// b264_probe.js (23/23).
pub fn get_backup_recovery_order(
    backup_folder: &str,
    join: impl Fn(&str, &str) -> String,
    get_children: impl FnOnce(&str) -> Result<Vec<String>, BackupFolderReadError>,
) -> Vec<String> {
    // JS: let backupFiles = [PathUtils.join(folder, "clean.jsonlz4"),
    //                        PathUtils.join(folder, "recovery.baklz4")]; (:139-142)
    let mut backup_files = vec![
        join(backup_folder, BACKUP_CLEAN_FILE),
        join(backup_folder, BACKUP_RECOVERY_FILE),
    ];
    // JS: let prefix = PathUtils.join(this.#backupFolderPath, "zen-sessions-"); (:143)
    let prefix = join(backup_folder, BACKUP_PREFIX);
    // JS: try { let files = await IOUtils.getChildren(this.#backupFolderPath);
    // ... } catch { /* ignore errors reading backup folder */ } (:144-153)
    match get_children(backup_folder) {
        Ok(files) => {
            // JS: files.filter(file => file.startsWith(prefix)).sort().reverse();
            // (:146-149) — filter makes a NEW array; sort+reverse run on it.
            let mut matching: Vec<String> = files
                .into_iter()
                .filter(|file| file.starts_with(&prefix))
                .collect();
            // JS: `.sort()` — the default string order (UTF-16 code units;
            // the Rust byte order is identical for ASCII names — the
            // B389 recorded-shape precedent); `.reverse()` — in place.
            matching.sort();
            matching.reverse();
            // JS: backupFiles.push(...files); (:150) — the spread append.
            backup_files.extend(matching);
        }
        Err(_) => {
            // JS: /* ignore errors reading backup folder */ (:152)
        }
    }
    backup_files
}

/// Clean-room carrier for the collected sidebar-data object
/// (`sidebarData`, `ZenSessionManager.sys.mjs:749-758`). The
/// `lastCollected` stamp (:755) plus the Q2089 tabs-and-firstWindow
/// fields — the composition the original performs at :756. The `i64`
/// epoch-ms shape follows the B380 i64-epoch precedent (the JS
/// `Date.now()` float-millisecond domain collapses to i64 — the
/// recorded shape; the f64 alternative is recorded).
#[derive(Clone, Debug)]
pub struct CollectedSidebarData {
    /// `lastCollected` — the `Date.now()` stamp (:755).
    pub last_collected: i64,
    /// The tabs-and-firstWindow fields — the Q2089 carrier
    /// (`SidebarDataParts`), composed in-module (:756 — the B175/
    /// B326 affinity).
    pub parts: SidebarDataParts,
}

/// Clean-room port: the window-data collection of the save flow
/// (`#collectWindowData`, `ZenSessionManager.sys.mjs:749-758`,
/// Q2084). The order: the `Date.now()` stamp FIRST (:755), THEN the
/// tabs leg (:756 — the Q2089 `collect_tabs_data` port, name-only
/// in-module composition), THEN the assignment (:757). The EMPTY-
/// windows leg: `collect_tabs_data` THROWS (the Err unit — the :844
/// read on undefined firstWindow) and the assignment NEVER runs (the
/// throw propagates; probe `collect:empty-throws`). The assignment
/// `this.#sidebar = sidebarData` (:757) rides the setter chain
/// (:475-477 → :76-81): the set-data guard ALWAYS passes here (the
/// value is an object literal — the NotObject leg is unreachable on
/// this path; recorded), so the `store_sidebar` seam stands for the
/// whole chain (the Q2075 log_call seam precedent). The carrier is
/// LOCAL: on the Err leg it is dropped unstored (the Q2089 partial
/// write is unobservable outside). Quirks pinned by probe b264_probe.js
/// (23/23).
#[allow(clippy::result_unit_err)] // JS throw leg = unit Err (B352 precedent)
pub fn collect_window_data(
    state_windows: &[StateWindowParts],
    now: impl FnOnce() -> i64,
    store_sidebar: impl FnOnce(CollectedSidebarData),
) -> Result<(), ()> {
    // JS: sidebarData.lastCollected = Date.now(); (:755) — BEFORE the
    // tabs leg (:756); the stamp lands on the local carrier.
    let last_collected = now();
    // JS: let sidebarData = {}; (:753) — the empty object; the Q2089
    // carrier starts at its defaults (the Err leg never stores them).
    let mut parts = SidebarDataParts {
        tabs: Vec::new(),
        folders: None,
        split_view_data: None,
        groups: None,
        spaces: None,
    };
    // JS: this.#collectTabsData(sidebarData, aStateWindows); (:756) —
    // the name-only sibling (Q2089); the empty-windows throw
    // propagates and the assignment below NEVER runs.
    collect_tabs_data(&mut parts, state_windows)?;
    // JS: this.#sidebar = sidebarData; (:757) — the setter chain
    // (:475-477 → :76-81); the guard passes (object literal).
    store_sidebar(CollectedSidebarData {
        last_collected,
        parts,
    });
    Ok(())
}

/// Clean-room carrier for the `restoreWorkspacesFromSessionStore`
/// argument (`ZenSessionManager.sys.mjs:1064-1066`). The spaces leg:
/// workspace identity handles (`u64` — the pass-through precedent:
/// the unit reads NO members; the B350 `SpeedTextArgs` opaque /
/// `ZenSidebarState` identity-tag precedents — the spaces items are
/// workspace objects whose shape is unobserved at this position).
#[derive(Clone, Debug)]
pub struct EmptySessionRestorePayload {
    /// The spaces leg — the `|| []` falsy leg answers the EMPTY vec;
    /// a truthy value passes through by value.
    pub spaces: Vec<u64>,
}

/// Clean-room port: the empty-session restore (`onNewEmptySession`,
/// `ZenSessionManager.sys.mjs:1062-1070`, Q2093). The order: the log
/// FIRST (:1063 — the message VERBATIM; the gShouldLog GATE is the
/// host's at wiring time — the Q2066/Q2075 log_call seam precedent),
/// THEN the restore call (:1064-1066 — the payload built HERE: the
/// spaces leg `this.#sidebarWithoutCloning.spaces || []`), THEN
/// `onWindowRestored` LAST (:1069 — the :1067-1068 comment: "There
/// is no restore coming for this window..."). Host-extracted:
/// `spaces` = the `.spaces` field read off the slot contents (a pure
/// read — the B326 precedent); `None` stands for the falsy leg. The
/// `|| []` breadth quirk: JS falsy includes 0/""/false — out of the
/// realistic domain (the spaces key is an array or missing; the B263
/// SQ7 precedent — recorded, not modelled). An EMPTY ARRAY is
/// truthy — it passes through as itself (value-equal to the falsy
/// leg — recorded). Quirks pinned by probe b264_probe.js (23/23).
pub fn on_new_empty_session(
    log_call: impl FnOnce(&str),
    spaces: Option<Vec<u64>>,
    restore: impl FnOnce(EmptySessionRestorePayload),
    on_window_restored: impl FnOnce(),
) {
    // JS: this.log("Restoring empty session with Zen session data"); (:1063)
    log_call("Restoring empty session with Zen session data");
    // JS: aWindow.gZenWorkspaces.restoreWorkspacesFromSessionStore({
    //       spaces: this.#sidebarWithoutCloning.spaces || [],
    //     }); (:1064-1066) — the `||` fallback: falsy -> [].
    restore(EmptySessionRestorePayload {
        spaces: spaces.unwrap_or_default(),
    });
    // JS: aWindow.gZenWorkspaces.onWindowRestored(); (:1069)
    on_window_restored();
}
