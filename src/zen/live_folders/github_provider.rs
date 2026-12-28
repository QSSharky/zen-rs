// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the GithubLiveFolder provider family (batches
//! B394 + B398): `#buildSearchOptions` (queue Q1880,
//! `src/zen/live-folders/providers/GithubLiveFolder.sys.mjs:261-316`,
//! size 56) — the GitHub search-query builder — AND `get options`
//! (Q1881 s57@318 — PORTED B398, decision B7 утренний разбор
//! 2026-12-20: the THREE open design questions of the QUESTIONS
//! B394 record are RESOLVED — (1) NON-FLAT export (the `options`
//! canonical name COLLIDES at the zen::live_folders glob level with
//! the live_folder stub Q1831 + the DONE rss_provider Q1893 — the
//! B355 non-flat precedent; access via `github_provider::options`);
//! (2) the menu carrier = serde_json::Value (the homogeneous JSON
//! tree); (3) localeCompare = the SEAM (host-side sorting) + the
//! Set-union = insertion-order). The family sibling:
//! `onOptionTrigger` (Q1882 s30@376 — REJECTED by body triage: the
//! option.getAttribute/hasAttribute DOM reads + the super delegation
//! + refresh/requestSave).

use serde_json::{Map, Value};

/// Clean-room port: the GitHub search-query builder
/// (`#buildSearchOptions()` —
/// `src/zen/live-folders/providers/GithubLiveFolder.sys.mjs:261-316`,
/// Q1880 — size 56, SYNC, PRIVATE method — the leading-`#` marker
/// DROPS in the Rust name (B171 precedent); PURE logic — the state
/// carrier rides host-extract params, NO FFI/DOM — the dom/ffi=no
/// queue flags HOLD, verified by body triage). DOMAIN (RECORDED —
/// QUESTIONS B394): (1) the state fields ride SEVEN host-extract
/// params (`folder_type`/`is_json_api` + the five options members —
/// the `??` defaults ride INSIDE the port); the non-boolean falsy
/// legs (0/""/NaN — JS `??` passes them through) are
/// UNREPRESENTABLE in the `Option<bool>` domain (host-conducted: the
/// options come from the settings storage, realistically
/// bool|undefined); (2) `repoExcludes` is a JS Set — the port rides
/// `&[String]` (the iteration order = the insertion order — the Set
/// semantics ride host-side; RECORD); (3) the real caller `:73`
/// (the provider fetch leg — `const queries =
/// this.#buildSearchOptions();` — name-only citation, B348). QUIRKS
/// (probe
/// b394_probe.js 14/14 — Node host-language reimplementation):
/// (1) the type TERNARY — everything except «pull-requests» ->
/// «is:issue» (probe P10 — including «custom»); (2) the draft leg
/// (`:269-274` — PR + `!(includeDrafts ?? true)` -> «draft:false»
/// pushed AFTER «sort:updated-desc» and BEFORE the `-repo:` legs —
/// the push ORDER — probes P4/P4b/P5/P11); (3) the repo filter
/// (`:291-297` — the `repo && repo.trim()` truthiness filter
/// (the empty/whitespace-only skip) + the TRIM inside the `-repo:`
/// token — probes P6/P12); (4) the enabled-options filter (the
/// array order: author, assignee, review-requested — probe P9);
/// (5) the PR + !isJsonApi leg -> ONE searchParam per query (probe
/// P2); the issues/json-api leg -> the SINGLE string with the
/// `(OR join)` (probes P1/P3); (6) the EMPTY-OR-JOIN quirk: the
/// non-PR leg with zero enabled options -> «base ()» (the join of
/// the empty array — probe P7) vs the PR+!isJsonApi leg -> the
/// EMPTY ARRAY (the loop pushes nothing — probe P8); (7) the
/// VERBATIM tokens «is:open»/«archived:false»/«sort:updated-desc»/
/// «draft:false»/«author:@me»/«assignee:@me»/«user-review-
/// requested:@me» (B315 house style — data verbatim).
#[must_use]
pub fn build_search_options(
    folder_type: &str,
    is_json_api: bool,
    include_drafts: Option<bool>,
    author_me: Option<bool>,
    assigned_me: Option<bool>,
    review_requested: Option<bool>,
    repo_excludes: &[String],
) -> Vec<String> {
    // JS :262-267 — const baseQuery = [this.state.type ===
    //     "pull-requests" ? "is:pr" : "is:issue", "is:open",
    //     "archived:false", "sort:updated-desc"]; — the type
    //     TERNARY + the three VERBATIM tokens.
    let mut base_query: Vec<String> = vec![
        if folder_type == "pull-requests" {
            "is:pr"
        } else {
            "is:issue"
        }
        .to_string(),
        "is:open".to_string(),
        "archived:false".to_string(),
        "sort:updated-desc".to_string(),
    ];
    // JS :269-274 — if (this.state.type === "pull-requests" &&
    //     !(this.state.options.includeDrafts ?? true)) {
    //     baseQuery.push("draft:false"); } — the draft leg (the ??
    //     default rides INSIDE the port; the push order: AFTER
    //     «sort:updated-desc», BEFORE the `-repo:` legs).
    if folder_type == "pull-requests" && !include_drafts.unwrap_or(true) {
        base_query.push("draft:false".to_string());
    }
    // JS :276-289 — const options = [{value: "author:@me", enabled:
    //     this.state.options.authorMe ?? false}, {value:
    //     "assignee:@me", enabled: this.state.options.assignedMe ??
    //     true}, {value: "user-review-requested:@me", enabled:
    //     this.state.options.reviewRequested ?? false}]; — the
    //     enabled flags with the ?? defaults (the array order
    //     decides the query order).
    let options: [(&str, bool); 3] = [
        ("author:@me", author_me.unwrap_or(false)),
        ("assignee:@me", assigned_me.unwrap_or(true)),
        (
            "user-review-requested:@me",
            review_requested.unwrap_or(false),
        ),
    ];
    // JS :291-297 — const excluded = this.state.options.repoExcludes;
    //     for (const repo of excluded) { if (repo && repo.trim()) {
    //     baseQuery.push(`-repo:${repo.trim()}`); } } — the repo
    //     filter (the `repo && repo.trim()` truthiness: the
    //     empty/whitespace-only skip; the TRIM inside the token).
    for repo in repo_excludes {
        if !repo.is_empty() && !repo.trim().is_empty() {
            base_query.push(format!("-repo:{}", repo.trim()));
        }
    }
    // JS :299-304 — const queries = []; for (const option of options)
    //     { if (option.enabled) { queries.push(option.value); } } —
    //     the enabled-options filter (the array order).
    let mut queries: Vec<&str> = Vec::new();
    for (value, enabled) in &options {
        if *enabled {
            queries.push(*value);
        }
    }
    // JS :306-313 — const searchParams = []; if (this.state.type ===
    //     "pull-requests" && !this.state.isJsonApi) { for (const
    //     query of queries) { searchParams.push(`${baseQuery.join(" ")}
    //     ${query}`); } return searchParams; } — the PR + !isJsonApi
    //     leg: ONE searchParam per query (the EMPTY-queries leg
    //     answers the EMPTY ARRAY — the loop pushes nothing).
    if folder_type == "pull-requests" && !is_json_api {
        let mut search_params: Vec<String> = Vec::new();
        for query in &queries {
            search_params.push(format!("{} {}", base_query.join(" "), query));
        }
        return search_params;
    }
    // JS :315-316 — return [`${baseQuery.join(" ")}
    //     (${queries.join(" OR ")})`]; — the issues/json-api leg: the
    //     SINGLE string with the (OR join) — the EMPTY-OR-JOIN quirk
    //     («base ()» for the empty queries).
    vec![format!(
        "{} ({})",
        base_query.join(" "),
        queries.join(" OR ")
    )]
}

// --- B398: `get options` (decision B7, morning review 2026-12-20)
// --- — the GitHub live-folder settings menu (the THIRD `options`
// --- name in the family — NON-FLAT across the board).

/// The menu-entry object builder (B398) — a Vec of (key, value)
/// pairs into a serde_json::Map (the sync/model.rs house pattern —
/// Map::new + insert). The JS CONSTRUCTION order rides the helper
/// argument order, but the Map itself is the serde_json default
/// (NO preserve_order feature — Cargo.toml `serde_json = "1.0"`):
/// the OUTPUT key order = ALPHABETIC (BTreeMap) — the JS
/// construction order is NOT observable through the Value carrier
/// (decision B7 — the homogeneous JSON tree; a JSON object is
/// unordered by spec — the ARRAY order (Vec) is the meaningful
/// one). PRIVATE helper — no glob-collision surface.
fn menu_obj(entries: Vec<(&str, Value)>) -> Value {
    let mut map = Map::new();
    for (key, value) in entries {
        map.insert((*key).to_string(), value);
    }
    Value::Object(map)
}

/// Clean-room port: the GitHub live-folder settings menu
/// (`get options()` —
/// `src/zen/live-folders/providers/GithubLiveFolder.sys.mjs:318-374`,
/// Q1881 — size 57, SYNC, GETTER — the queue line OWN). DECISION B7
/// (утренний разбор 2026-12-20 — the QUESTIONS B394 three open
/// design questions RESOLVED): (1) NON-FLAT export — the `options`
/// canonical name COLLIDES at the zen::live_folders glob level with
/// the live_folder stub `options` (Q1831) + the DONE rss_provider
/// `options` (Q1893) — the B355 precedent: access via
/// `github_provider::options` (no flat re-export); (2) the menu
/// carrier = serde_json::Value (the homogeneous JSON tree — the
/// BTreeMap key-order differential RECORDED in menu_obj);
/// (3) localeCompare = the SEAM (`sort_repos: impl FnOnce(&[String])
/// -> Vec<String>` — the host-side sorting; the port NEVER sorts
/// itself; EXACTLY ONE UNCONDITIONAL call — probe OP13: the JS
/// sort METHOD runs even for a 1-element union (the comparator is
/// not called for <2 elements)); the Set-union = INSERTION-ORDER
/// port-side (the receiver `repos` first with the contains-dedup,
/// then the fresh `repo_excludes` elements — the Set.union
/// semantics; the order is observable ONLY for localeCompare-equal
/// pairs under the STABLE sort — degenerate, RECORDED). DOMAIN
/// (RECORDED — the build_search_options B394 twin): the state
/// fields ride HOST-EXTRACT params — `folder_type` (the state.type
/// reader) + the FOUR options members (the `??` defaults ride
/// INSIDE the port — the non-boolean falsy legs (0/""/NaN — JS `??`
/// passes them through) are UNREPRESENTABLE in the Option<bool>
/// domain — host-conducted: the options come from the settings
/// storage, realistically bool|undefined) + `repos`/`repo_excludes`
/// as &[String] (the JS Sets — the iteration order = the insertion
/// order; the Set semantics ride host-side). QUIRKS (probe
/// b398_probe.js 14/14 — Node host-language reimplementation):
/// (1) the union insertion-order + the dedup (OP1/OP2/OP11 — the
/// excluded-only repo ENTERS the union with checked=false);
/// (2) the checked leg reads the ORIGINAL excluded slice (not the
/// union — OP2/OP11); (3) the `< 4` VERBATIM filter-disabled
/// threshold — n=0 -> 1 entry (note only — the length-guard drops
/// the separator — OP4), n=1 -> 3 entries (DISABLED), n=2 -> 4
/// (ENABLED — OP5; the JS comment :370); (4) the `??` defaults —
/// authorMe false / assignedMe TRUE / reviewRequested false /
/// includeDrafts TRUE (OP6); (5) the hidden legs — reviewRequested
/// hidden = (type === "issues"), includeDrafts hidden = (type !==
/// "pull-requests"), author/assigned — NO hidden key AT ALL (the
/// key-presence differential — OP7); (6) the separator entry =
/// {type} ONLY (no key/l10nId) + the note entry ALWAYS pushed
/// (OP4/OP8); (7) the 6-entry top-level order (OP10); (8) the 7
/// VERBATIM l10nIds + the keys «repoExclude»/«authorMe»/«assignedMe
/// »/«reviewRequested»/«includeDrafts» + «separator»/«checkbox»
/// (OP9/OP12 — B315 house style — data verbatim). The real caller
/// (name-only citation — B348): onOptionTrigger Q1882 (:381 —
/// `this.options.some(...)` — REJECTED sibling). The 8-argument
/// fan-out — the B090 `#[allow(clippy::too_many_arguments)]`
/// precedent (CONVENTIONS §2 — точечный allow при >7 аргументов).
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn options(
    folder_type: &str,
    author_me: Option<bool>,
    assigned_me: Option<bool>,
    review_requested: Option<bool>,
    include_drafts: Option<bool>,
    repos: &[String],
    repo_excludes: &[String],
    sort_repos: impl FnOnce(&[String]) -> Vec<String>,
) -> Vec<Value> {
    // JS :319 — const excluded = this.state.options.repoExcludes; —
    //     the host-extract slice (the JS Set; the iteration order =
    //     the insertion order).
    // JS :320 — Array.from(this.state.repos.union(excluded)) — the
    //     Set-union INSERTION-ORDER (decision B7): the receiver
    //     (repos) first with the contains-dedup, then the fresh
    //     repo_excludes elements (probe OP1 — the order; OP2 — the
    //     dedup; OP11 — the excluded-only entry).
    let mut union: Vec<String> = Vec::new();
    for repo in repos {
        if !union.contains(repo) {
            union.push(repo.clone());
        }
    }
    for repo in repo_excludes {
        if !union.contains(repo) {
            union.push(repo.clone());
        }
    }
    // JS :321 — .sort((a, b) => a.localeCompare(b)) — localeCompare
    //     = the SEAM (decision B7 — the host-side sorting; the port
    //     NEVER sorts itself — probe OP3: the output order = the
    //     seam-output). EXACTLY ONE UNCONDITIONAL call (probe OP13).
    let sorted = sort_repos(&union);
    // JS :322-331 — .map(repo => ({ l10nId: ..., l10nArgs: { repo },
    //     key: "repoExclude", value: repo, type: "checkbox",
    //     checked: !excluded.has(repo) })) — the checked leg reads
    //     the ORIGINAL excluded slice (NOT the union — probe
    //     OP2/OP11).
    let mut repo_options: Vec<Value> = Vec::new();
    for repo in &sorted {
        let checked = !repo_excludes.contains(repo);
        repo_options.push(menu_obj(vec![
            // JS :323 — l10nId VERBATIM.
            (
                "l10nId",
                Value::String("zen-live-folder-github-option-repo".to_string()),
            ),
            // JS :324 — l10nArgs: { repo } (the nested object).
            (
                "l10nArgs",
                menu_obj(vec![("repo", Value::String(repo.clone()))]),
            ),
            // JS :326 — key VERBATIM.
            ("key", Value::String("repoExclude".to_string())),
            // JS :327 — value = repo.
            ("value", Value::String(repo.clone())),
            // JS :329 — type VERBATIM.
            ("type", Value::String("checkbox".to_string())),
            // JS :330 — checked = !excluded.has(repo).
            ("checked", Value::Bool(checked)),
        ]));
    }
    // JS :333-335 — if (repoOptions.length) { repoOptions.push({
    //     type: "separator" }); } — the LENGTH-GUARD separator
    //     (the empty union -> NO separator — probe OP4).
    if !repo_options.is_empty() {
        repo_options.push(menu_obj(vec![(
            "type",
            Value::String("separator".to_string()),
        )]));
    }
    // JS :337-340 — repoOptions.push({ l10nId: ..., disabled: true
    //     }); — the note entry ALWAYS (even for the empty union —
    //     probe OP4/OP8; the {l10nId, disabled} shape — NO key).
    repo_options.push(menu_obj(vec![
        (
            "l10nId",
            Value::String("zen-live-folder-github-option-repo-list-note".to_string()),
        ),
        ("disabled", Value::Bool(true)),
    ]));
    // JS :371 — disabled: repoOptions.length < 4 — the VERBATIM
    //     threshold (the JS comment :370 — 1 repo + separator +
    //     note = 3 options < 4 -> disabled; n=2 -> 4 -> enabled —
    //     probe OP5); computed BEFORE the repo_options move into
    //     the filter entry.
    let filter_disabled = repo_options.len() < 4;
    // JS :342-373 — return [ ...6 entries... ] — the top-level
    //     order (probe OP10).
    vec![
        // JS :343-347 — authorMe entry (the ?? false default; NO
        //     hidden key — probe OP7).
        menu_obj(vec![
            (
                "l10nId",
                Value::String("zen-live-folder-github-option-author-self".to_string()),
            ),
            ("key", Value::String("authorMe".to_string())),
            ("checked", Value::Bool(author_me.unwrap_or(false))),
        ]),
        // JS :348-352 — assignedMe entry (the ?? TRUE default; NO
        //     hidden key — probe OP7).
        menu_obj(vec![
            (
                "l10nId",
                Value::String("zen-live-folder-github-option-assigned-self".to_string()),
            ),
            ("key", Value::String("assignedMe".to_string())),
            ("checked", Value::Bool(assigned_me.unwrap_or(true))),
        ]),
        // JS :353-358 — reviewRequested entry (the ?? false default
        //     + the hidden leg — type === "issues" — probe OP7).
        menu_obj(vec![
            (
                "l10nId",
                Value::String("zen-live-folder-github-option-review-requested".to_string()),
            ),
            ("key", Value::String("reviewRequested".to_string())),
            ("checked", Value::Bool(review_requested.unwrap_or(false))),
            ("hidden", Value::Bool(folder_type == "issues")),
        ]),
        // JS :359-364 — includeDrafts entry (the ?? TRUE default +
        //     the hidden leg — type !== "pull-requests" — probe
        //     OP7).
        menu_obj(vec![
            (
                "l10nId",
                Value::String("zen-live-folder-github-option-include-drafts".to_string()),
            ),
            ("key", Value::String("includeDrafts".to_string())),
            ("checked", Value::Bool(include_drafts.unwrap_or(true))),
            ("hidden", Value::Bool(folder_type != "pull-requests")),
        ]),
        // JS :365 — { type: "separator" } — the top-level separator
        //     (the {type}-ONLY shape — probe OP8/OP10).
        menu_obj(vec![("type", Value::String("separator".to_string()))]),
        // JS :366-372 — the repo-filter entry (the nested options
        //     leg + the < 4 disabled threshold — probe OP5/OP9/
        //     OP10).
        menu_obj(vec![
            (
                "l10nId",
                Value::String("zen-live-folder-github-option-repo-filter".to_string()),
            ),
            ("key", Value::String("repoExclude".to_string())),
            ("options", Value::Array(repo_options)),
            ("disabled", Value::Bool(filter_disabled)),
        ]),
    ]
}

// --- B270: the SATURATION PAIR part 2 (Q1884 —
//     GithubLiveFolder serialize; the tail block joins the
//     family file — the build_search_options B394 / options
//     B398 precedent). NON-FLAT export: the canonical name
//     COLLIDES with the DONE rss_provider `serialize` (Q1898)
//     at the zen::live_folders glob level (the B355/B398/B401
//     pattern) — access via `github_provider::serialize`.

/// Clean-room port: the GithubLiveFolder state materializer for
/// persistence (`serialize`,
/// `src/zen/live-folders/providers/GithubLiveFolder.sys.mjs:425-437`,
/// Q1884 — size 12, easy): the nested spread
/// `{...state, repos: Array.from(state.repos), options:
/// {...state.options, repoExcludes: Array.from(state.options.repoExcludes)}}`
/// wrapped in the single-key `{state}` object (probe S7).
/// Carrier domain (B394 precedent): the spread legs ride
/// host-extract ordered pair lists; the two Set legs ride
/// `&[String]` (the Set semantics — INSERTION order — ride
/// host-side, B394 RECORD; the Vec order IS the meaningful
/// order, probe S2). The serde_json::Map is the default
/// BTreeMap (NO preserve_order — B398 precedent): the OUTPUT
/// key order is ALPHABETIC, the JS insertion order is NOT
/// observable (JSON objects are unordered by spec — the
/// meaningful order is the ARRAY order). QUIRKS (recorded, NOT
/// mirrored): the JS shallow-spread SHARES nested non-options
/// objects (SHARED-REF aliasing — the owned Value carrier
/// CLONES; recorded divergence, probe S8); `Array.from(undefined)`
/// throws a TypeError when repoExcludes is ABSENT — the Rust
/// carrier has NO absent-Set (the slice is always present; the
/// TypeError leg is HOST-conducted; probe S5); the in-place
/// key position (an existing key keeps its ORIGINAL position —
/// probe S3) is NOT observable through the BTreeMap carrier.
/// Probe b270_probe.js S1-S9 (Node host-language
/// reimplementation; NOT original-code runs).
pub fn serialize(
    fields: &[(&str, Value)],
    repos: &[String],
    options_fields: &[(&str, Value)],
    repo_excludes: &[String],
) -> Value {
    // JS :427-428 — the state spread leg (`...state`).
    let mut state = Map::new();
    for (key, value) in fields {
        state.insert((*key).to_string(), value.clone());
    }
    // JS :429 — repos: Array.from(state.repos) — the SET leg
    //     (the insertion order rides the slice — probe S2); the
    //     assignment REPLACES an existing key IN PLACE (the
    //     position differential is NOT observable through the
    //     BTreeMap carrier — probe S3).
    state.insert(
        "repos".to_string(),
        Value::Array(
            repos
                .iter()
                .map(|repo| Value::String(repo.clone()))
                .collect(),
        ),
    );
    // JS :430-433 — the options spread + the nested
    //     repoExcludes SET materialization (the same in-place
    //     replacement — probe S3 placeholder leg).
    let mut options = Map::new();
    for (key, value) in options_fields {
        options.insert((*key).to_string(), value.clone());
    }
    options.insert(
        "repoExcludes".to_string(),
        Value::Array(
            repo_excludes
                .iter()
                .map(|repo| Value::String(repo.clone()))
                .collect(),
        ),
    );
    state.insert("options".to_string(), Value::Object(options));
    // JS :426 + :435 — the single-key {state} wrapper (probe
    //     S7 — obj.len() == 1).
    let mut root = Map::new();
    root.insert("state".to_string(), Value::Object(state));
    Value::Object(root)
}
