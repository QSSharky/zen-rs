// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The GITHUB-PROVIDER family wirings —
//! src/zen/live-folders/providers/GithubLiveFolder.sys.mjs (437
//! lines): the GitHub live-folder provider subclass. Slice 1
//! (INTEGRATION-177): THREE pub ports — the family DONE-tier
//! (fetchItems Q1876 / buildSearchOptions Q1880 / options Q1881;
//! the SIX NS rows stay layer 5, UNTOUCHED: map Q1877 — the inline
//! arrow inside fetchItems / parsePullRequests Q1878 / parseIssues
//! Q1879 / onOptionTrigger Q1882 / onActionButtonClick Q1883 /
//! serialize Q1884). The ports live in
//! src/zen/live_folders/github_provider.rs (:65/:231 — 381 lines) +
//! the ONE base-stub position (src/zen/live_folders/live_folder.rs
//! :31). The SIBLING families: the base class (ZenLiveFolder —
//! b175, live_folder_* keys) + the MANAGER side
//! (ZenLiveFoldersManager — b163, zen_live_folders_* keys) + the
//! RSS sibling (RssLiveFolder — b176, rss_provider_* keys); the
//! witness bins SHARE the zen_live_folders_* bin prefix. The wire
//! prefix github_provider_* is FREE (verified against the registry
//! — no collision).
//!
//! The leg conventions: legs EMPTY for fetch_items (the stub — no
//! seams — the throw precedes every statement) and
//! build_search_options (the PURE data-builder — no arguments carry
//! a callback, no carrier to touch); the options port carries the
//! ONE SEAM (the localeCompare stand-in — decision B7: the
//! host-side sorting): the wire supplies the deterministic
//! codepoint sort (the witness-bin det_seam twin — ASCII repos:
//! the code-unit order = the codepoint order) and RECORDS the seam
//! input — the leg "sort_input:<union>" (the Set-union INSERTION
//! order — receiver-first + contains-dedup; the seam runs EXACTLY
//! ONCE, the port NEVER sorts itself).
//!
//! The RESULT conventions: fetch_items = {"error": message} (the
//! Err side — the message rides VERBATIM, 13 bytes; the Ok side
//! UNREACHABLE at the stub position); build_search_options = the
//! query-string array (the PR+!isJsonApi leg: ONE param per query;
//! the issues/json-api leg: the SINGLE string with the OR join);
//! options = the 6-entry settings menu (the 4 checkbox entries +
//! the top-level separator + the repo-filter entry; the filter
//! options = the checkbox entries + the LENGTH-GUARD separator +
//! the note; the < 4 threshold).
//!
//! The HOST-SIDE stands: the state values ride HOST-EXTRACTED facts
//! (None = the undefined leg — the ?? defaults are PORT-side:
//! author false / assigned TRUE / review false / drafts TRUE); the
//! localeCompare is host-side (the seam stand-in = the
//! deterministic codepoint sort); the GitHub API territory
//! (fetchItems :33-122 / parsePullRequests :124 / parseIssues :213 /
//! onOptionTrigger :376 / onActionButtonClick :407 / serialize :425)
//! is host-side — NOT ported (the NS rows, layer 5).
//!
//! The QUIRKS (RECORDED, not fixed): (1) the CANONICAL-NAME
//! COLLISION — the queue row fetchItems Q1876 attributes BY NAME to
//! the BASE-STUB port (live_folder.rs :31 — the Q1825 position);
//! the real provider behavior (the GitHub API fetch + the parse
//! pipeline) is host-territory and recorded, NOT fabricated — the
//! stub contract is the unconditional Err "Unimplemented" (13
//! bytes, the zero-sized error); the map row Q1877 (JS :75) is the
//! inline arrow INSIDE fetchItems (the name-collision family);
//! (2) the ARGUMENT-ORDER differential — build_search_options takes
//! include_drafts BEFORE the author/assigned/review legs; options
//! takes them AFTER (the port signatures — the trace call objects
//! mirror each signature; the JS reads the same state keys in a
//! different order); (3) build_search_options — the EMPTY-OR-JOIN
//! quirk (the non-PR leg with zero enabled queries answers the
//! single string with the empty parens; the PR+!isJsonApi leg
//! answers the EMPTY ARRAY); the draft:false leg pushes AFTER
//! sort:updated-desc but BEFORE the -repo: tokens; the
//! repo-excludes truthiness leg (repo && repo.trim(): the empty/
//! whitespace-only skip; the TRIM inside the token); the type
//! TERNARY (everything except "pull-requests" -> is:issue);
//! (4) options — NON-FLAT (github_provider::options — the glob-
//! collision trio: the base Q1831 stub + the rss_provider Q1893 +
//! the github Q1881); the Set-union INSERTION order
//! (receiver-first + contains-dedup — probe OP1); the checked leg
//! reads the ORIGINAL excluded slice (NOT the union — probe
//! OP2/OP11); the LENGTH-GUARD separator (the empty union -> NO
//! separator — probe OP4); the VERBATIM < 4 threshold (probe OP5 —
//! the JS comment :370: 1 repo + separator + note = 3 < 4); the
//! key-presence differential (author/assigned carry NO hidden key —
//! probe OP7); the hidden-leg ternary directions DIFFER (review
//! === "issues"; drafts !== "pull-requests"); the Map key order =
//! ALPHABETIC (the BTreeMap — no preserve_order; the JS
//! construction order is NOT observable through the Value carrier —
//! recorded).
//!
//! The witness contract — the TWO family bins (they ARE the
//! contract table): build_search_options 9 (the P1-P13 pins) +
//! github_options 10 (the OP1-OP14 pins) — 19 tests; the
//! fetch_items stub position SHARES the family fetch_items bin (the
//! canonical-name collision — the shared bin pins the stub
//! contract). The generator pins the replica against the bins (82
//! pin checks transcribed from the bin tests) and the emitted cells
//! cross-check it (23 — the observables: the result + the leg
//! order; TOTAL 105 checks).

use crate::zen::live_folders::github_provider::options;
use crate::zen::live_folders::{build_search_options, fetch_items};

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};

use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

/// The Q1876 fetch_items wiring (the base-stub position,
/// live_folder.rs:31): the stub contract is the UNCONDITIONAL Err —
/// the message rides VERBATIM ("Unimplemented", 13 bytes); the Ok
/// side is UNREACHABLE (the bin family-pin records the sisters'
/// names: the real GitHub fetchers are host-territory). Legs EMPTY
/// (no seams — the throw precedes every statement).
pub(in crate::host::equivalence) fn wire_github_provider_fetch_items(spec: &TraceSpec) -> Verdict {
    let invocations: u64 = serde_json::from_value(spec.call["invocations"].clone())
        .expect("the github_provider traces carry the invocations count");
    let mut message = String::new();
    for _ in 0..invocations {
        // the Ok side is UNREACHABLE at the stub position
        // (bin-pinned) — the stub has no return path; only the
        // Err side carries the verbatim message.
        if let Err(e) = fetch_items() {
            message = e.message().to_owned();
        }
    }
    let result = serde_json::json!({"error": message});
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1880 build_search_options wiring (github_provider.rs:65):
/// the GitHub search-query builder — the type TERNARY + the VERBATIM
/// base tokens + the draft leg (PR + Some(false)) + the repo-
/// excludes truthiness leg (the TRIM inside the token) + the
/// enabled-options filter (the array order) + the PR+!isJsonApi
/// ONE-param-per-query leg vs the issues/json-api SINGLE-string OR
/// join (the EMPTY-OR-JOIN quirk). Legs EMPTY (pure builder).
pub(in crate::host::equivalence) fn wire_github_provider_build_search_options(
    spec: &TraceSpec,
) -> Verdict {
    let folder_type: String = serde_json::from_value(spec.call["folder_type"].clone())
        .expect("the github_provider traces carry the folder_type operand");
    let is_json_api: bool = serde_json::from_value(spec.call["is_json_api"].clone())
        .expect("the github_provider traces carry the is_json_api operand");
    let include_drafts: Option<bool> = serde_json::from_value(spec.call["include_drafts"].clone())
        .expect("the github_provider traces carry the include_drafts operand");
    let author_me: Option<bool> = serde_json::from_value(spec.call["author_me"].clone())
        .expect("the github_provider traces carry the author_me operand");
    let assigned_me: Option<bool> = serde_json::from_value(spec.call["assigned_me"].clone())
        .expect("the github_provider traces carry the assigned_me operand");
    let review_requested: Option<bool> =
        serde_json::from_value(spec.call["review_requested"].clone())
            .expect("the github_provider traces carry the review_requested operand");
    let repo_excludes: Vec<String> = serde_json::from_value(spec.call["repo_excludes"].clone())
        .expect("the github_provider traces carry the repo_excludes operand");
    let out = build_search_options(
        &folder_type,
        is_json_api,
        include_drafts,
        author_me,
        assigned_me,
        review_requested,
        &repo_excludes,
    );
    let result = Value::Array(out.into_iter().map(Value::String).collect());
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1881 options wiring (github_provider.rs:231 — NON-FLAT via
/// the module path; the flat `options` name belongs to the base
/// Q1831 stub + the rss_provider Q1893 sibling — the glob-
/// collision trio): the 6-entry settings menu. The ONE SEAM: the
/// wire supplies the deterministic codepoint sort (the witness-bin
/// det_seam twin) and RECORDS the seam input — the leg
/// "sort_input:<union>" (the Set-union INSERTION order — the
/// receiver-first + contains-dedup; the seam runs EXACTLY ONCE; the
/// port NEVER sorts itself — the output order = the seam-output).
pub(in crate::host::equivalence) fn wire_github_provider_options(spec: &TraceSpec) -> Verdict {
    let folder_type: String = serde_json::from_value(spec.call["folder_type"].clone())
        .expect("the github_provider traces carry the folder_type operand");
    let author_me: Option<bool> = serde_json::from_value(spec.call["author_me"].clone())
        .expect("the github_provider traces carry the author_me operand");
    let assigned_me: Option<bool> = serde_json::from_value(spec.call["assigned_me"].clone())
        .expect("the github_provider traces carry the assigned_me operand");
    let review_requested: Option<bool> =
        serde_json::from_value(spec.call["review_requested"].clone())
            .expect("the github_provider traces carry the review_requested operand");
    let include_drafts: Option<bool> = serde_json::from_value(spec.call["include_drafts"].clone())
        .expect("the github_provider traces carry the include_drafts operand");
    let repos: Vec<String> = serde_json::from_value(spec.call["repos"].clone())
        .expect("the github_provider traces carry the repos operand");
    let repo_excludes: Vec<String> = serde_json::from_value(spec.call["repo_excludes"].clone())
        .expect("the github_provider traces carry the repo_excludes operand");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let out = options(
        &folder_type,
        author_me,
        assigned_me,
        review_requested,
        include_drafts,
        &repos,
        &repo_excludes,
        {
            let l = legs.clone();
            move |list: &[String]| {
                // the seam leg: the union rides into the seam in the
                // INSERTION order (the receiver-first +
                // contains-dedup — probe OP1); the seam runs
                // EXACTLY ONCE (probe OP13).
                l.borrow_mut()
                    .push(format!("sort_input:{}", list.join(",")));
                // the deterministic codepoint stand-in (the
                // witness-bin det_seam twin — the host
                // localeCompare stand-in; ASCII repos: the
                // code-unit order = the codepoint order).
                let mut v: Vec<String> = list.to_vec();
                v.sort();
                v
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Array(out)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
