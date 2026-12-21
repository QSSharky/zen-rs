// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Integration-phase LAYER 2 tests — adapter family 7: the CATALOG
// TAIL seams (src/host/tail_seams.rs — the five remaining catalog
// §2 files). The adapters SERVE recorded oracle facts (and the
// ambient-mutable observables) as the closures the ports take;
// these tests witness the wiring END-TO-END: adapter -> DONE port
// -> recorded/expected observable. Witness pins (the probe records
// in the port doc-comments — the mission canon): welcome next
// P3e/P6b/P7a (the +1 arithmetic, the negative-index None page);
// about the null-updater gates; select_emoji :256-257 (the
// unconditional state) + :259-261 (the close_on_select early
// return) + the :248-254 SVG guard (the chrome:// filter DROP,
// the converter ONCE — the P12 precedent); little_window R2
// (Math.round HALF-UP toward +∞: 42.5 -> 43 AND -2.5 -> -2) +
// the integral String() leg; migration P5 (the scheme gate),
// P11 (the PARSED href rides, NOT the input), CV5 (renamed
// appears ONLY as true — the differing title), CV6 (the
// truthiness skip) + the None-input leg. The CROSS-FAMILY
// composition: the
// family-2 MigrationItems::convert_with + the family-7 UrlFacts
// seam (the convert Q1972 walker).

use rewritten_rust::host::migration_items::MigrationItems;
use rewritten_rust::host::tail_seams::{DispatchLog, TailAction, UrlFacts};
use rewritten_rust::zen::about::{check_for_updates, start_download};
use rewritten_rust::zen::common::{select_emoji, EmojiPanel};
use rewritten_rust::zen::little_window::remember_window_size;
use rewritten_rust::zen::migration::utils::ConvertEntry;
use rewritten_rust::zen::welcome::next;
use serde_json::json;

// --- A. WELCOME NEXT (the commit ?.-chain) ----------------------------------

#[test]
fn welcome_next_commit_and_show() {
    // The hit leg: currentPage + commit BOTH present -> the commit
    // fires with the page handle + the content field; the show leg
    // fires with the PINNED +1 direction (P3e — the index
    // arithmetic rides the PORT, P6b).
    let log = DispatchLog::new();
    let commit = log.commit_seam();
    let pages = [10u64, 20];
    let mut shown: Vec<(i32, i32)> = Vec::new();
    next(&pages, 0, 77, Some(&commit), |index, direction| {
        shown.push((index, direction))
    });
    assert_eq!(
        log.actions(),
        vec![TailAction::Commit {
            page: 10,
            content: 77
        }],
        "the commit leg — the page handle + the content field"
    );
    assert_eq!(shown, vec![(1, 1)], "the show leg — the pinned +1");
}

#[test]
fn welcome_next_none_commit_noop() {
    // The `currentPage?.commit?.(content)` DOUBLE optional chain:
    // a None commit seam is a NO-OP — the show leg fires
    // REGARDLESS (the two ?.-legs are INDEPENDENT).
    let log = DispatchLog::new();
    let pages = [10u64, 20];
    let mut shown: Vec<(i32, i32)> = Vec::new();
    next(&pages, 0, 77, None, |index, direction| {
        shown.push((index, direction))
    });
    assert!(log.actions().is_empty(), "the null-commit leg — NO-OP");
    assert_eq!(shown, vec![(1, 1)], "the show leg fires REGARDLESS");
}

#[test]
fn welcome_next_negative_index() {
    // The negative index -> current_page None -> the commit leg
    // skips (the first ?.-link); the show leg STILL fires with
    // index + 1 = 0 (the arithmetic is the PORT's).
    let log = DispatchLog::new();
    let commit = log.commit_seam();
    let pages = [10u64, 20];
    let mut shown: Vec<(i32, i32)> = Vec::new();
    next(&pages, -1, 77, Some(&commit), |index, direction| {
        shown.push((index, direction))
    });
    assert!(log.actions().is_empty(), "the None page -> no commit");
    assert_eq!(shown, vec![(0, 1)], "the index arithmetic rides the PORT");
}

// --- B. ABOUT UPDATER LEGS (the null gates) ---------------------------------

#[test]
fn about_updater_gates() {
    // The `#updater?.check()` / `?.allow()` null gates: the None
    // legs are NO-OPs; the Some legs record IN ORDER.
    let log = DispatchLog::new();
    check_for_updates(None);
    start_download(None);
    assert!(log.actions().is_empty(), "the null updater gates — NO-OPs");
    let check = log.check_seam();
    let download = log.download_seam();
    check_for_updates(Some(&check));
    start_download(Some(&download));
    assert_eq!(
        log.actions(),
        vec![TailAction::Check, TailAction::StartDownload],
        "the two legs record in call order"
    );
}

// --- C. EMOJI PICKER CALLBACKS (the ?.-legs) --------------------------------

#[test]
fn emoji_select_dispatch() {
    // The :258/:262 ?.-legs BOTH fire (close_on_select=true) with
    // the RESOLVED value; the :256-257 state is UNCONDITIONAL.
    let log = DispatchLog::new();
    let sel = log.emoji_select_seam();
    let res = log.promise_resolve_seam();
    let state = select_emoji(
        Some("cat"),
        false,
        true,
        &EmojiPanel,
        |input| input.to_owned(),
        |_, _| {},
        |_, _, _| {},
        Some(&sel),
        Some(&res),
        |_| {},
    );
    assert!(state.has_selection, "the :256 state — unconditional");
    assert_eq!(
        state.last_selected_emoji.as_deref(),
        Some("cat"),
        "the :257 RESOLVED value"
    );
    assert_eq!(
        log.actions(),
        vec![
            TailAction::EmojiSelect {
                emoji: Some("cat".to_owned())
            },
            TailAction::EmojiResolve {
                emoji: Some("cat".to_owned())
            },
        ],
        "the close_on_select=true leg — both callbacks fire"
    );
}

#[test]
fn emoji_select_early_return() {
    // The :259-261 EARLY return (close_on_select=false): the
    // resolve leg + hide_popup are SKIPPED — but the state is
    // STILL returned (the on_select leg fired BEFORE the gate).
    let log = DispatchLog::new();
    let sel = log.emoji_select_seam();
    let res = log.promise_resolve_seam();
    let state = select_emoji(
        Some("cat"),
        false,
        false,
        &EmojiPanel,
        |input| input.to_owned(),
        |_, _| {},
        |_, _, _| {},
        Some(&sel),
        Some(&res),
        |_| {},
    );
    assert_eq!(
        log.actions(),
        vec![TailAction::EmojiSelect {
            emoji: Some("cat".to_owned())
        }],
        "the early return — the resolve leg SKIPPED"
    );
    assert!(state.has_selection, "the state is STILL returned");
}

#[test]
fn emoji_select_none_legs() {
    // Both callbacks None: the ?.-legs are NO-OPs; the state is
    // STILL returned (the writes are unconditional).
    let log = DispatchLog::new();
    let state = select_emoji(
        Some("cat"),
        false,
        true,
        &EmojiPanel,
        |input| input.to_owned(),
        |_, _| {},
        |_, _, _| {},
        None,
        None,
        |_| {},
    );
    assert!(log.actions().is_empty(), "the None seams — NO-OPs");
    assert!(state.has_selection);
    assert_eq!(state.last_selected_emoji.as_deref(), Some("cat"));
}

#[test]
fn emoji_svg_branch_and_chrome_exclusion() {
    // The :248-254 SVG guard: emojiAsSVG=true + a truthy
    // non-chrome emoji -> the converter runs EXACTLY ONCE (the
    // P12 precedent) and the resolved value is the data-url
    // template; the chrome:// filter DROPS the conversion (the
    // resolved value rides UNCONVERTED).
    let mut converted: Vec<String> = Vec::new();
    let log = DispatchLog::new();
    let sel = log.emoji_select_seam();
    let state = select_emoji(
        Some("cat"),
        true,
        false,
        &EmojiPanel,
        |input| {
            converted.push(input.to_owned());
            "QTJ0".to_owned()
        },
        |_, _| {},
        |_, _, _| {},
        Some(&sel),
        None,
        |_| {},
    );
    assert_eq!(converted, vec!["cat".to_owned()], "the converter ONCE");
    assert!(
        state
            .last_selected_emoji
            .as_deref()
            .is_some_and(|s| s.starts_with("data:image/svg+xml;base64,")),
        "the template VERBATIM (the port-side domain)"
    );
    let state2 = select_emoji(
        Some("chrome://x"),
        true,
        false,
        &EmojiPanel,
        |input| {
            converted.push(input.to_owned());
            String::new()
        },
        |_, _| {},
        |_, _, _| {},
        Some(&sel),
        None,
        |_| {},
    );
    assert_eq!(converted.len(), 1, "the chrome:// filter DROPS");
    assert_eq!(
        state2.last_selected_emoji.as_deref(),
        Some("chrome://x"),
        "the resolved rides UNCONVERTED"
    );
}

// --- D. LITTLE WINDOW XULSTORE (the rounding pins) ---------------------------

#[test]
fn little_window_round_asymmetry() {
    // R2: Math.round is HALF-UP (toward +∞): 42.5 -> 43 AND
    // -2.5 -> -2 (the ASYMMETRY — NOT -3); the width-then-height
    // loop order; the single-source literals ride both calls.
    let log = DispatchLog::new();
    let sv = log.set_value_seam();
    remember_window_size(&sv, 42.5, -2.5);
    let actions = log.actions();
    assert_eq!(actions.len(), 2, "the width-then-height loop");
    assert!(
        matches!(
            &actions[0],
            TailAction::SetValue { name, value, .. }
                if name.as_str() == "width" && value.as_str() == "43"
        ),
        "R2 — 42.5 rounds HALF-UP toward +∞"
    );
    assert!(
        matches!(
            &actions[1],
            TailAction::SetValue { name, value, .. }
                if name.as_str() == "height" && value.as_str() == "-2"
        ),
        "R2 — -2.5 rounds toward +∞ (NOT -3 — the asymmetry)"
    );
    let urls: Vec<&str> = actions
        .iter()
        .map(|action| match action {
            TailAction::SetValue { url, .. } => url.as_str(),
            _ => "",
        })
        .collect();
    assert_eq!(urls[0], urls[1], "the single-source literals");
}

#[test]
fn little_window_integral_strings() {
    // The integral leg: String() of an integer-valued number
    // carries NO decimal point ("100", not "100.0").
    let log = DispatchLog::new();
    let sv = log.set_value_seam();
    remember_window_size(&sv, 100.0, 200.0);
    let actions = log.actions();
    assert!(
        matches!(
            &actions[0],
            TailAction::SetValue { value, .. } if value.as_str() == "100"
        ),
        "the integral String() — no decimal point"
    );
    assert!(
        matches!(
            &actions[1],
            TailAction::SetValue { value, .. } if value.as_str() == "200"
        ),
        "the second leg"
    );
}

// --- E. MIGRATION URL FACTS (the cross-family composition) -------------------

#[test]
fn url_facts_href_passthrough() {
    // P11: the PARSED href rides the entry, NOT the input; the
    // CROSS-FAMILY composition — the family-2 MigrationItems
    // (children_of) + the family-7 UrlFacts (parse_url) through
    // the convert Q1972 walker.
    let trace = json!([
        "k0", {"id": "root", "title": "Root", "childrenIds": ["tab1"]},
        "k1", {"id": "tab1", "title": "Tab One", "parentID": "root",
               "data": {"tab": {"savedURL": "https://one.example/path?a=1",
                                 "savedTitle": "Saved One"}}},
    ]);
    let items = MigrationItems::from_pairs_array(&trace);
    let mut facts = UrlFacts::new();
    facts.record_parse_url(
        "https://one.example/path?a=1",
        Some(("https:", "https://one.example/")),
    );
    let entries = items.convert_with("root", &facts.parse_url_seam());
    assert_eq!(
        entries,
        vec![ConvertEntry::Tab {
            url: "https://one.example/".to_owned(),
            title: "Tab One".to_owned(),
            renamed: true,
        }],
        "P11 — the parsed href rides; CV5 — item.title PRESENT and \
         DIFFERENT from savedTitle -> the renamed key APPEARS as true"
    );
}

#[test]
fn url_facts_scheme_empty_and_absent_legs() {
    // P5: the non-importable scheme ("javascript:" — NOT in the
    // VERBATIM IMPORTABLE_SCHEMES domain) -> None -> skip; CV6:
    // the EMPTY savedURL trims to "" -> the miss leg -> skip;
    // the ABSENT savedURL -> the normalize_url None-input leg ->
    // skip. Only the recorded importable URL would ride.
    let trace = json!([
        "k0", {"id": "root", "title": "Root", "childrenIds": ["js", "empty", "absent"]},
        "k1", {"id": "js", "title": "JS", "parentID": "root",
               "data": {"tab": {"savedURL": "javascript:alert(1)"}}},
        "k2", {"id": "empty", "title": "Empty", "parentID": "root",
               "data": {"tab": {"savedURL": ""}}},
        "k3", {"id": "absent", "title": "Absent", "parentID": "root"},
    ]);
    let items = MigrationItems::from_pairs_array(&trace);
    let mut facts = UrlFacts::new();
    facts.record_parse_url(
        "javascript:alert(1)",
        Some(("javascript:", "javascript:alert(1)")),
    );
    let entries = items.convert_with("root", &facts.parse_url_seam());
    assert!(
        entries.is_empty(),
        "P5 scheme + CV6 empty + the None-input leg — all skip"
    );
}
