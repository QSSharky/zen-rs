// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::BTreeMap;

// ---------------------------------------------------------------------------
// B355 (2026-12-19): RssLiveFolder options-конструирования — квинтет
// Q1888 _buildRadioOption / Q1889 _buildItemLimitOptions /
// Q1891 _buildTimeRangeOptions / Q1893 options / Q1898 serialize
// (src/zen/live-folders/providers/RssLiveFolder.sys.mjs). Clean-room;
// no original code copied.
// ---------------------------------------------------------------------------

/// The radio-option record carrier (Q1888) — the JS object shape
/// `{type, key, value, l10nId, l10nArgs, checked}`. `type_` is the
/// VERBATIM `"radio"` literal (the port owns it); `l10n_args`
/// mirrors the JS `l10nArgs` object domain (single numeric key in
/// the current family — the all-time entry carries NONE → None).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadioOption {
    /// JS `type` — VERBATIM `"radio"`.
    pub type_: &'static str,
    /// JS `key` (the state key the option writes).
    pub key: String,
    /// JS `value` (the numeric option value).
    pub value: i64,
    /// JS `l10nId` (the localization id).
    pub l10n_id: String,
    /// JS `l10nArgs` (the numeric args object; None = absent).
    pub l10n_args: Option<BTreeMap<String, i64>>,
    /// JS `checked: this.state[key] === value` — the STRICT ===
    /// leg (the state value is host-extracted; the === is
    /// PORT-side: Some(v)==v true / None==v false / Some(0)==0
    /// true — probe R3-R5).
    pub checked: bool,
}

/// The nested-option enum (the options-getter list members) — the
/// JS heterogeneous nested shapes: a radio record OR the
/// `{type: "separator"}` divider (the time-range list only —
/// probe W3/W4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiveFolderOption {
    /// The radio record (Q1888 output).
    Radio(RadioOption),
    /// JS `{ type: "separator" }` — the divider record.
    Separator,
}

/// The settings-option carrier (Q1893) — the top-level list shape
/// `{l10nId, key, options?}` — DISJOINT from the nested radio
/// shape (the feedURL entry carries NO options leg → None —
/// probe O2/O8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsOption {
    /// JS `l10nId`.
    pub l10n_id: String,
    /// JS `key`.
    pub key: String,
    /// JS `options` (the nested list; None = the feedURL leg).
    pub options: Option<Vec<LiveFolderOption>>,
}

/// The serialized-state wrapper carrier (Q1898) — the JS
/// `{state: this.state}` envelope. The state itself rides as an
/// OPAQUE host handle (the duck-typed state object — the host
/// domain; the port WRAPS, never inspects — probe S6/S7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RssSerializedState {
    /// JS `state` — the opaque host handle (identity pass-through).
    pub state: u64,
}

/// HOUR_MS — `RssLiveFolder.sys.mjs:133` VERBATIM
/// (`60 * 60 * 1000` = 3600000).
const HOUR_MS: i64 = 60 * 60 * 1000;

/// DAY_MS — `RssLiveFolder.sys.mjs:134` VERBATIM
/// (`24 * HOUR_MS` = 86400000).
const DAY_MS: i64 = 24 * HOUR_MS;

/// Clean-room port: `#_buildRadioOption({key, value, l10nId,
/// l10nArgs})` (`src/zen/live-folders/providers/RssLiveFolder
/// .sys.mjs:109-118`, Q1888 — size 10): the radio RECORD builder
/// — the type leg is the PORT-OWNED VERBATIM `"radio"` (:111) +
/// the key/value/l10nId/l10nArgs fields travel VERBATIM (:112-115)
/// plus the `checked: this.state[key] === value` leg (:116 — the
/// STRICT ===: the state value is HOST-EXTRACTED (the dynamic-key
/// read is host-side), the === itself is PORT-side — Some(v)==v
/// true / None==v false / Some(0)==0 true; probe R3-R5/R10). The
/// leading-`_` private convention is DROPPED (B171). Quirks pinned
/// by probe b355_probe.js (52/52, pins R1-R10).
#[must_use]
pub fn build_radio_option(
    key: &str,
    value: i64,
    l10n_id: &str,
    l10n_args: Option<BTreeMap<String, i64>>,
    state_value: Option<i64>,
) -> RadioOption {
    RadioOption {
        // JS :111 — type: "radio" (VERBATIM literal).
        type_: "radio",
        // JS :112 — key (verbatim travel).
        key: key.to_string(),
        // JS :113 — value (verbatim travel).
        value,
        // JS :114 — l10nId (verbatim travel).
        l10n_id: l10n_id.to_string(),
        // JS :115 — l10nArgs (the absent leg = None; probe R7).
        l10n_args,
        // JS :116 — checked: this.state[key] === value (STRICT
        // ===; the state read is host-extracted — probe R3-R5).
        checked: state_value == Some(value),
    }
}

/// Clean-room port: `#_buildItemLimitOptions()`
/// (`src/zen/live-folders/providers/RssLiveFolder.sys.mjs:120-130`,
/// Q1889 — size 11): the items-limit options — the PORT-OWNED
/// entries list `[5, 10, 25, 50]` IN ORDER (:121) + the VERBATIM
/// l10n id `zen-live-folder-rss-option-item-limit-num` (:126) +
/// the `{limit: entry}` args (:127) + the key `maxItems` (:124);
/// the COMPOSITION with the in-batch sibling build_radio_option
/// (the B175 affinity — the sibling call is the port's own, probe
/// L7). `max_items` = the HOST-EXTRACTED `state.maxItems` (the
/// constructor default `?? 10` is host-side — the None leg = the
/// undefined state; probe L4/L5). The leading-`_` convention is
/// DROPPED (B171). Quirks pinned by probe b355_probe.js (52/52,
/// pins L1-L9).
#[must_use]
pub fn build_item_limit_options(max_items: Option<i64>) -> Vec<LiveFolderOption> {
    // JS :121 — const entries = [5, 10, 25, 50] (VERBATIM list).
    const ENTRIES: [i64; 4] = [5, 10, 25, 50];
    ENTRIES
        .iter()
        .map(|entry| {
            LiveFolderOption::Radio(build_radio_option(
                // JS :124 — key: "maxItems" (VERBATIM).
                "maxItems",
                // JS :125 — value: entry.
                *entry,
                // JS :126 — l10nId VERBATIM.
                "zen-live-folder-rss-option-item-limit-num",
                // JS :127 — l10nArgs: { limit: entry }.
                Some(BTreeMap::from([("limit".to_string(), *entry)])),
                // JS :116 — the checked state read (host-extracted).
                max_items,
            ))
        })
        .collect()
}

/// Clean-room port: `#_buildTimeRangeOptions()`
/// (`src/zen/live-folders/providers/RssLiveFolder.sys.mjs:132-164`,
/// Q1891 — size 33, COMPLEX: the family continuation — one
/// complex per session): the time-range options — HOUR_MS/DAY_MS
/// (:133-134 VERBATIM arithmetic) + the ALL-TIME entry FIRST
/// (value 0 :147, the id `zen-live-folder-time-range-all-time`
/// :148, NO l10nArgs leg — :145-149) + the SEPARATOR at index 1
/// (`{type: "separator"}` — :150) + the entries `[1h, 6h, 12h,
/// 24h, 3d]` (:136-142) with the isDays branch (`"days" in
/// entry` — :152: the DAYS leg carries the id
/// `zen-live-folder-time-range-days` + `{days}` args; the HOURS
/// leg the id `...hours` + `{hours}` args — :157-160). `time_range`
/// = the HOST-EXTRACTED `state.timeRange`. The leading-`_`
/// convention is DROPPED (B171). Per-branch tests (complexity >20:
/// branch_hours/branch_days). Quirks pinned by probe b355_probe.js
/// (52/52, pins T1-T11).
#[must_use]
pub fn build_time_range_options(time_range: Option<i64>) -> Vec<LiveFolderOption> {
    let mut out: Vec<LiveFolderOption> = vec![
        // JS :145-149 — the ALL-TIME entry FIRST: value 0 (:147),
        // NO l10nArgs (the absent leg = None — probe T2).
        LiveFolderOption::Radio(build_radio_option(
            "timeRange",
            0,
            "zen-live-folder-time-range-all-time",
            None,
            time_range,
        )),
        // JS :150 — the SEPARATOR ({type: "separator"}).
        LiveFolderOption::Separator,
    ];
    // JS :136-142 — the entries [(isDays, label, ms)]; the ms
    // arithmetic mirrors :137-141 VERBATIM (1h/6h/12h/24h via
    // HOUR_MS; 3d via DAY_MS). JS :137 writes `1 * HOUR_MS`; the
    // *1 factor is a no-op — carried as HOUR_MS (the clippy
    // no-effect lint; the VALUE is identical).
    const ENTRIES: [(bool, i64, i64); 5] = [
        (false, 1, HOUR_MS),
        (false, 6, 6 * HOUR_MS),
        (false, 12, 12 * HOUR_MS),
        (false, 24, 24 * HOUR_MS),
        (true, 3, 3 * DAY_MS),
    ];
    for (is_days, label, ms) in ENTRIES {
        // JS :152 — const isDays = "days" in entry; :157-160 —
        // the branch: the DAYS id + {days} args vs the HOURS id
        // + {hours} args.
        let (l10n_id, args) = if is_days {
            (
                "zen-live-folder-time-range-days",
                BTreeMap::from([("days".to_string(), label)]),
            )
        } else {
            (
                "zen-live-folder-time-range-hours",
                BTreeMap::from([("hours".to_string(), label)]),
            )
        };
        out.push(LiveFolderOption::Radio(build_radio_option(
            // JS :155 — key: "timeRange" (VERBATIM).
            "timeRange",
            // JS :156 — value: entry.ms.
            ms,
            l10n_id,
            // JS :160 — l10nArgs (the branch object).
            Some(args),
            // JS :116 — the checked state read (host-extracted).
            time_range,
        )));
    }
    out
}

/// Clean-room port: `get options()`
/// (`src/zen/live-folders/providers/RssLiveFolder.sys.mjs:166-183`,
/// Q1893 — size 18): the 3-entry settings list — the feedURL
/// entry `{l10nId: zen-live-folder-rss-option-feed-url, key:
/// feedURL}` with NO options leg (:168-171 → None) + the
/// item-limit entry (key `maxItems`, COMPOSES the in-batch sibling
/// build_item_limit_options — :172-176) + the time-range entry
/// (key `timeRange`, COMPOSES build_time_range_options —
/// :177-181). The ids are PORT-OWNED VERBATIM. The state values
/// ride HOST-EXTRACTED (max_items/time_range). NAME NOTE: the
/// port keeps the CANONICAL `options` — the queue-head sibling
/// Q1831 (base provider) + the stub live_folder.rs:40 own the
/// flat name (the Divergent-family rule); this port is NOT
/// flat-exported (the on_tab_ungrouped precedent) — access via
/// `rss_provider::options`. The R4 citation (test cites
/// RssLiveFolder.sys.mjs:166) attributes the row; the B190
/// cross-file guard protects the Q1831/Q1881 siblings. Quirks
/// pinned by probe b355_probe.js (52/52, pins O1-O8).
#[must_use]
pub fn options(max_items: Option<i64>, time_range: Option<i64>) -> Vec<SettingsOption> {
    vec![
        // JS :168-171 — the feedURL entry (NO options leg).
        SettingsOption {
            l10n_id: "zen-live-folder-rss-option-feed-url".to_string(),
            key: "feedURL".to_string(),
            options: None,
        },
        // JS :172-176 — the item-limit entry (composition).
        SettingsOption {
            l10n_id: "zen-live-folder-rss-option-item-limit".to_string(),
            key: "maxItems".to_string(),
            options: Some(build_item_limit_options(max_items)),
        },
        // JS :177-181 — the time-range entry (composition).
        SettingsOption {
            l10n_id: "zen-live-folder-rss-option-time-range".to_string(),
            key: "timeRange".to_string(),
            options: Some(build_time_range_options(time_range)),
        },
    ]
}

/// Clean-room port: `serialize()`
/// (`src/zen/live-folders/providers/RssLiveFolder.sys.mjs:311-315`,
/// Q1898 — size 5): the `{state: this.state}` ENVELOPE — the
/// identity pass-through of the opaque host state handle (the
/// port WRAPS, never inspects — probe S6/S7). NAME NOTE: the
/// canonical `serialize` — the queue-head sibling Q1884 (Github
/// provider :425 — a DIFFERENT body: the spread + repos/options
/// legs) keeps the future flat claim; this port is flat-exported
/// (the name is unique crate-wide) and the R4 citation (test
/// cites RssLiveFolder.sys.mjs:311) attributes THIS row; the B190
/// guard protects the Q1884 sibling. Quirks pinned by probe
/// b355_probe.js (52/52, pins S1-S7).
#[must_use]
pub fn serialize(state: u64) -> RssSerializedState {
    // JS :312-314 — return { state: this.state } (the envelope;
    // the state is the opaque host handle — identity).
    RssSerializedState { state }
}
