// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the GithubLiveFolder provider family (batch
//! B394): `#buildSearchOptions` (queue Q1880,
//! `src/zen/live-folders/providers/GithubLiveFolder.sys.mjs:261-316`,
//! size 56) — the GitHub search-query builder. The family siblings:
//! `get options` (Q1881 s57@318 — DEFERRED to a later batch: the
//! `options` canonical name COLLIDES at the zen::live_folders glob
//! level with the live_folder stub `options` (Q1831) + the DONE
//! rss_provider `options` (Q1893) — the B355 non-flat precedent; the
//! heterogeneous menu carrier (serde_json::Value domain question) +
//! the localeCompare ordering divergence + the Set-union semantics —
//! three open design questions — QUESTIONS B394 record) and
//! `onOptionTrigger` (Q1882 s30@376 — REJECTED by body triage: the
//! option.getAttribute/hasAttribute DOM reads + the super delegation
//! + refresh/requestSave).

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
