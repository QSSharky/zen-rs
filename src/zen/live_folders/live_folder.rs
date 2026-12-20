// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use regex::Regex;
use std::sync::LazyLock;

use super::lib::{LiveFolder, ZenLiveFoldersManager};

/// The abstract stubs' throw side (`ZenLiveFolder.sys.mjs:22` and `:26`:
/// `throw new Error("Unimplemented")`), modeled as a `Result` error — the
/// units themselves never panic; the observed message is the constant,
/// pinned in tests. One carrier shared by both stub positions: they throw
/// the same error value (house pattern: the sessionstore `set data`
/// throw-side error type).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveFolderProviderError;

impl LiveFolderProviderError {
    /// The observed error message (`:22`/`:26`: `throw new Error(
    /// "Unimplemented")`).
    #[must_use]
    pub const fn message(&self) -> &'static str {
        "Unimplemented"
    }
}

/// Clean-room port: `fetchItems()` (`fetchItems`, `ZenLiveFolder.sys.mjs:21-23`, Q1825). Original observation
/// details: archive/FUNCTIONS_modules_B046.md.
pub fn fetch_items() -> Result<(), LiveFolderProviderError> {
    Err(LiveFolderProviderError)
}

/// Clean-room port: `getMetadata()` (`getMetadata`, `ZenLiveFolder.sys.mjs:25-27`, Q1826). Original observation
/// details: archive/FUNCTIONS_modules_B046.md.
pub fn get_metadata() -> Result<(), LiveFolderProviderError> {
    Err(LiveFolderProviderError)
}

/// Clean-room port: `get options()` (`options`, `ZenLiveFolder.sys.mjs:86-88`, Q1831). Original observation
/// details: archive/FUNCTIONS_modules_B046.md.
pub fn options() -> Vec<()> {
    Vec::new()
}

/// Clean-room port of `requestSave()` (`requestSave`, `ZenLiveFolder.sys.mjs:121-123`, Q1834)
/// details: archive/FUNCTIONS_modules_B045.md.
pub fn request_save(manager: &ZenLiveFoldersManager) {
    manager.save_state();
}

// ---------------------------------------------------------------------------
// B411 (2026-12-21): ZenLiveFolder item-tail + charset-пара — refresh /
// stop / #fetchLiveFolder / onActionButtonClick / sniffCharset /
// normalizeAndValidateEncodingLabel
// (ZenLiveFolder.sys.mjs:29-34 / :67-71 / :73-84 / :112-119 / :266-323 /
// :331-343). Clean-room; no original code copied. Дом — THIS файл
// (item-сторона; Q1825/Q1826/Q1831/Q1834 выще — B045/B046-эпоха).
// Семейная связность: Q1829 stop + Q1833 onActionButtonClick — ТОЧНЫЕ
// counterpart-шов B410 (observe stop-шов / on_action_button_click
// dispatch-шов). Прецеденты швов: side-effect соседи → BARE/dispatch
// (B410 delete_folder→save_state / save_state→write_state_to_disk);
// pure-value → DIRECT (B405/B409). Probe: /tmp/opencode/b411_probe.js
// (37/37). Async-барьеры (await fetchLiveFolder / await fetchItems)
// HOST-RESOLVED (B205/B257/B406 — зеркала пробы синхронны).
// ---------------------------------------------------------------------------

/// The opaque items carrier (Q1830 `#fetchLiveFolder`) — the base class
/// NEVER inspects the items (pure pass-through: fetch → dispatch →
/// return); the provider-specific payload (RSS items / github repos)
/// rides HOST-SIDE (the Q1863 «the data rides as an opaque handle»
/// precedent; the B331 flat-carrier family — the base-class surface
/// carries only the pass-through SHAPE). The future Q1854
/// `onLiveFolderFetch` port decides the concrete representation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LiveFolderItems;

/// Clean-room port: `refresh()`
/// (`src/zen/live-folders/ZenLiveFolder.sys.mjs:29-34`, Q1827 — size 6):
/// the async re-schedule — `#task.disarm()` THEN `await #fetchLiveFolder()`
/// THEN `#task.arm()` THEN return the result (the `:30-33` order — probe
/// R1 adjacency pin). The `#task` DeferredTask handle (`:13` — gecko
/// `resource://gre/modules/DeferredTask.sys.mjs`) is NOT in the Rust
/// `LiveFolder` struct — it rides HOST-SIDE; disarm/arm are functional
/// seams. The `await` barrier is HOST-RESOLVED (B406 async-стёрт — the
/// fetch seam is the synchronous stand-in; the call ORDER is the pin).
/// QUIRK (R4): the JS body has NO try — a throwing fetch seam ESCAPES
/// refresh (arm NEVER runs); the Rust seam is TOTAL (`FnOnce -> Option`),
/// so the throw-escape leg is host-resolved and NOT representable
/// (recorded, NOT fixed). QUIRK (R5): `#task` starts `null` (`:13`) —
/// refresh() BEFORE start() throws TypeError in the JS (ungated
/// dereference); host-contract violation, documented (contrast stop's
/// gate — probe S2/R5 asymmetry).
pub fn refresh(
    task_disarm: impl FnOnce(),
    fetch_live_folder: impl FnOnce() -> Option<LiveFolderItems>,
    task_arm: impl FnOnce(),
) -> Option<LiveFolderItems> {
    // JS :30 — this.#task.disarm() — the seam (ungated; R5 quirk).
    task_disarm();
    // JS :31 — const result = await this.#fetchLiveFolder() — the
    // side-effectful same-batch port rides as the BARE dispatch seam
    // (the B410 delete_folder→save_state precedent — NOT a direct
    // call); the parameter name shadows the module fn (the delete_folder
    // save_state pattern).
    let result = fetch_live_folder();
    // JS :32 — this.#task.arm() — re-schedule (the R3 pin: the arm
    // fires EVEN when the fetch result is null — no early exit).
    task_arm();
    // JS :33 — return result (the passthrough — probe R2).
    result
}

/// Clean-room port: `stop()`
/// (`src/zen/live-folders/ZenLiveFolder.sys.mjs:67-71`, Q1829 — size 5):
/// the gated disarm — `if (this.#task) { this.#task.disarm(); }` (the
/// `:68` null GATE — probe S1/S2). The `#task` handle rides HOST-SIDE
/// (the refresh doc): `None` mirrors the JS null (the gate fires, NO
/// call — S2); `Some` = the disarm method bound to the task. This is
/// the B410 `observe` stop-seam counterpart (the manager-side observer
/// calls stop per folder — the item-side gate). QUIRK (asymmetry):
/// stop GATES the null task; refresh does NOT (R5 TypeError) — the
/// JS-side asymmetry is recorded, NOT unified.
pub fn stop(task: Option<&dyn Fn()>) {
    // JS :68-70 — if (this.#task) { this.#task.disarm(); } — the gate
    // mirrors the Option (the null task → 0 calls, no panic).
    if let Some(disarm) = task {
        disarm();
    }
}

/// Clean-room port: `#fetchLiveFolder()`
/// (`src/zen/live-folders/ZenLiveFolder.sys.mjs:73-84`, Q1830 — size 12):
/// the fetch leg — leading-`#` private convention DROPPED (B171). The
/// try-body order (the `:75-80` sequence — probe F1/F2): `fetchItems()`
/// → `state.lastFetched = Date.now()` → `requestSave()` →
/// `manager.onLiveFolderFetch(this, items)` → return items. The
/// `catch {}` (`:81`) SWALLOWS ANY throw → return null (probe F3/F4/F6 —
/// the base-class `fetchItems` stub ALWAYS throws `Unimplemented`
/// (Q1825 — B325 category E scaffold), so the BASE path is always the
/// null leg). `Date.now()` rides host-extracted as `now_ms` (facts-in).
/// `requestSave` (Q1834 DONE, side-effectful) → the BARE dispatch seam
/// (the B410 delete_folder→save_state precedent — the parameter name
/// shadows the module fn). `onLiveFolderFetch` is Q1854 NOT_STARTED
/// (dom-heavy: documentGlobal/gBrowser) → functional seam carrying
/// (folder, items). The `fetchItems` seam returns `Result` — ANY `Err`
/// mirrors the catch leg (the JS catch{} NEVER inspects the error — the
/// error type is unobservable; the base stub's `LiveFolderProviderError`
/// is the only typed value the base class produces). QUIRK: the JS
/// catch ALSO wraps the post-fetch body (a throwing requestSave /
/// onLiveFolderFetch would escape to the catch AFTER the state mutation
/// and save) — the Rust seams are TOTAL by contract (host-resolved,
/// recorded NOT fixed). The `await` barrier is HOST-RESOLVED (B406).
pub fn fetch_live_folder(
    live_folder: &mut LiveFolder,
    now_ms: u64,
    fetch_items: impl FnOnce() -> Result<LiveFolderItems, LiveFolderProviderError>,
    request_save: impl FnOnce(),
    on_live_folder_fetch: impl FnOnce(&LiveFolder, &LiveFolderItems),
) -> Option<LiveFolderItems> {
    // JS :75 — const items = await this.fetchItems() — the subclass
    // override rides the seam (the base = the Q1825 stub → Err); the
    // parameter name shadows the module fn (the delete_folder pattern).
    let items = match fetch_items() {
        Ok(items) => items,
        // JS :81-83 — catch {} → return null (ANY error swallowed —
        // the error type unobservable; probe F3/F4).
        Err(_) => return None,
    };
    // JS :76 — this.state.lastFetched = Date.now() — the host-extracted
    // timestamp (facts-in).
    live_folder.state.last_fetched = now_ms;
    // JS :77 — this.requestSave() — Q1834 DONE side-effectful → the
    // BARE dispatch seam (the B410 precedent; the 1-arg fan-out rides
    // host-side in the wired closure).
    request_save();
    // JS :79 — this.manager.onLiveFolderFetch(this, items) — Q1854 NS
    // (dom-heavy) → functional seam; `this` rides as the folder.
    on_live_folder_fetch(live_folder, &items);
    // JS :80 — return items (the passthrough — probe F1/F5 identity).
    Some(items)
}

/// Clean-room port: `onActionButtonClick(errorId)`
/// (`src/zen/live-folders/ZenLiveFolder.sys.mjs:112-119`, Q1833 — size 8):
/// the item-side action dispatcher — the EXACT counterpart of the B410
/// manager-side `on_action_button_click` dispatch seam (the manager
/// forwards `event.target.getAttribute("data-l10n-id")` here — the
/// l10n attribute IS the `errorId`). SINGLE switch case
/// `"zen-live-folder-failed-fetch"` (VERBATIM, case-sensitive — probe
/// A1/A2) with NO DEFAULT — any other id silently passes (A2). The
/// `null`/`undefined` errorId leg: the JS `switch` matches NO case
/// (probe A3 — 0 calls, no throw) — the facts-in contract carries
/// `Option<&str>` (None = nullish). The callee `this.refresh()` is the
/// same-batch side-effectful port → the BARE dispatch seam (the
/// parameter name shadows the module fn — the delete_folder save_state
/// precedent). NON-FLAT export: the flat name `on_action_button_click`
/// is TAKEN by the B410 manager-side port (mod.rs explicit re-export
/// wins over the live_folder glob) — the canonical item-side path is
/// `zen::live_folders::live_folder::on_action_button_click` (the B401
/// handle_event / B410 observe pattern).
pub fn on_action_button_click(error_id: Option<&str>, refresh: impl FnOnce()) {
    // JS :113-118 — switch (errorId) { case "zen-live-folder-failed-
    // fetch": this.refresh(); break; } — the single-case switch with NO
    // default: the if-let's absent else arm IS the JS switch exit
    // (unknown/nullish ids silent — probe A2/A3; the B410 observe
    // single-case pattern).
    if let Some("zen-live-folder-failed-fetch") = error_id {
        refresh();
    }
}

/// Clean-room port: `normalizeAndValidateEncodingLabel(label)`
/// (`src/zen/live-folders/ZenLiveFolder.sys.mjs:331-343`, Q1837 — size 13):
/// the charset-label validator — `(label || "").trim()` → falsy (empty)
/// → `None` (probe N1/N2/N3); otherwise the WHATWG `TextDecoder(l)`
/// constructor validates + normalizes — `.encoding` is the result
/// (probe N4); a THROWING constructor = invalid/unsupported label →
/// `None` (the `:339-341` catch leg — probe N6). The TextDecoder is a
/// WHATWG FFI → the `validate` seam returns `Some` (the `.encoding`
/// label) / `None` (the throw mirror). QUIRK (N7): the JS `return` has
/// NO falsy check on `.encoding` — the seam result rides VERBATIM
/// (Some("") stays Some("") HERE; the caller sniff_charset's `if (n)`
/// truthy gate is THAT leg's business — probe N7/C8 split). QUIRK
/// (trim): the JS `(label || "")` nullish guard + JS `<WS>` trim (which
/// includes U+200B ZWSP / U+FEFF BOM) vs the Rust `&str` (null maps
/// host-side to "" — observably equal: "" → trim → empty → None) + Rust
/// `trim` (Unicode White_Space — excludes U+200B/U+FEFF): the divergence
/// is pathological-label-only, recorded NOT fixed.
pub fn normalize_and_validate_encoding_label(
    label: &str,
    validate: &dyn Fn(&str) -> Option<String>,
) -> Option<String> {
    // JS :332 — const l = (label || "").trim() — the nullish guard
    // rides host-side (null → "" — observably equal); the trim is Rust
    // `str::trim` (the Unicode divergence quirk above).
    let trimmed = label.trim();
    // JS :333-335 — if (!l) { return null; } — the falsy gate: the
    // ONLY falsy string is "" (probe N1/N2/N3).
    if trimmed.is_empty() {
        return None;
    }
    // JS :336-342 — try { return new TextDecoder(l).encoding; }
    // catch (e) {} return null; — the seam: Some = .encoding VERBATIM
    // (N7 — no falsy check here), None = the throw leg (N6).
    validate(trimmed)
}

/// Static pattern 1 of `sniffCharset` — `/<meta\s+charset\s*=\s*["']?
/// ([a-z0-9_-]+)/i` (`ZenLiveFolder.sys.mjs:294`): VERBATIM conversion
/// (the JS `i` flag → the Rust `(?i)` inline — the boosts/manager_ops
/// precedent; the char-class `[a-z0-9_-]` keeps its literal trailing
/// dash). `String.prototype.match` (first match) = Rust `captures`
/// (first match); non-global → at most one match (the history.rs
/// static-pattern doc). Compiled once.
static META_CHARSET_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)<meta\s+charset\s*=\s*["']?([a-z0-9_-]+)"#)
        .expect("statically valid meta-charset pattern")
});

/// Static pattern 2 of `sniffCharset` — `/<meta\s+http-equiv\s*=\s*
/// ["']?content-type["']?[^>]*content\s*=\s*["'][^"']*charset\s*=\s*
/// ([a-z0-9_-]+)/i` (`ZenLiveFolder.sys.mjs:298-299`): VERBATIM
/// conversion (the `i` flag → `(?i)`); the `["']` / `[^>]*` / `[^"']*`
/// classes are regex-crate-compatible. Compiled once.
static META_HTTP_EQUIV_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)<meta\s+http-equiv\s*=\s*["']?content-type["']?[^>]*content\s*=\s*["'][^"']*charset\s*=\s*([a-z0-9_-]+)"#)
        .expect("statically valid http-equiv-charset pattern")
});

/// Clean-room port: `sniffCharset(bytes, headerCharset = "")`
/// (`src/zen/live-folders/ZenLiveFolder.sys.mjs:266-323`, Q1836 — size
/// 58, complex): the 4-step charset chain — (1) BOM detection (HIGHEST
/// priority — the `:268-283` byte table VERBATIM: EF BB BF → "utf-8";
/// FE FF → "utf-16be"; FF FE → "utf-16le"; the length gates `>= 3` /
/// `>= 2` included — probe C1/C2/C3); (2) the first-8KB meta scan
/// (`:285-311` — the scan precedes the HTTP header «as a heuristic for
/// misconfigured servers»): `Math.min(bytes.length, 8192)` head + the
/// windows-1252 decode (WHATWG FFI → the `decode_head` seam) + the TWO
/// static regexes (first-match priority: charset BEFORE http-equiv —
/// the `:295-301` leg) + the capture forwarded VERBATIM through
/// `normalize_and_validate_encoding_label` (the DIRECT pure-value
/// call — the B405/B409 precedent; the `validate` seam threads
/// through); (3) the HTTP header charset (`:313-319` — the `= ""`
/// default parameter rides HOST-RESOLVED, the W7 precedent; the
/// `if (headerCharset)` truthy gate = non-empty — probe C10/C11);
/// (4) the "utf-8" default (`:322` — probe C9/C11). QUIRK (truthy
/// gates): the JS `if (n)` after normalize treats "" as FALSY (skip —
/// the header/meta legs both gate this way); the Rust mirror is
/// `Some(non-empty)` — the normalize-internal N7 leg (no falsy check)
/// and THIS leg (truthy gate) are DIFFERENT JS reads (probe C8/N7
/// split). QUIRK (try/catch `:288-311`): the JS catch falls through
/// to the header leg on a decode/match throw; the Rust seams are TOTAL
/// (the regex is infallible, normalize returns Option) — the
/// throw-fallthrough leg is host-resolved (recorded NOT fixed). The
/// `Uint8Array` rides `&[u8]` (the `subarray` slice mirror).
pub fn sniff_charset(
    bytes: &[u8],
    header_charset: &str,
    decode_head: &dyn Fn(&[u8]) -> String,
    validate: &dyn Fn(&str) -> Option<String>,
) -> String {
    // JS :268-275 — 1. BOM detection (highest priority): UTF-8 BOM.
    if bytes.len() >= 3 && bytes[0] == 0xef && bytes[1] == 0xbb && bytes[2] == 0xbf {
        // JS :274 — return "utf-8" (the BOM wins over header/meta —
        // probe C1).
        return "utf-8".to_owned();
    }
    // JS :276-283 — the UTF-16 BOMs (the length gate + the BE-before-LE
    // check order — probe C2/C3).
    if bytes.len() >= 2 {
        if bytes[0] == 0xfe && bytes[1] == 0xff {
            return "utf-16be".to_owned();
        }
        if bytes[0] == 0xff && bytes[1] == 0xfe {
            return "utf-16le".to_owned();
        }
    }
    // JS :288-311 — 2. Scan the first 8KB for a meta-declared charset
    // (BEFORE the HTTP header — the `:285-287` heuristic comment).
    {
        // JS :289 — const headLen = Math.min(bytes.length, 8192)
        // (probe C9 — the boundary).
        let head_len = bytes.len().min(8192);
        // JS :290-292 — new TextDecoder("windows-1252").decode(
        // bytes.subarray(0, headLen)) — the WHATWG decode seam (the
        // slice mirror; the throw-fallthrough leg host-resolved — the
        // quirk above).
        let head = decode_head(&bytes[..head_len]);
        // JS :295-301 — let match = head.match(re1); if (!match)
        // { match = head.match(re2); } — the first-match priority
        // (charset BEFORE http-equiv — probe C4/C7).
        let caps = META_CHARSET_RE
            .captures(&head)
            .or_else(|| META_HTTP_EQUIV_RE.captures(&head));
        // JS :303-308 — if (match && match[1]) { const norm =
        // this.normalizeAndValidateEncodingLabel(match[1]); if (norm)
        // { return norm; } } — the capture VERBATIM (probe C13); the
        // DIRECT pure-value call (the validate seam threads through);
        // the `if (norm)` TRUTHY gate — "" is falsy (the quirk above).
        if let Some(caps) = caps {
            if let Some(capture) = caps.get(1) {
                let norm = normalize_and_validate_encoding_label(capture.as_str(), validate);
                if let Some(norm) = norm {
                    if !norm.is_empty() {
                        return norm;
                    }
                }
            }
        }
    }
    // JS :314-319 — 3. Use the charset from the HTTP header if valid
    // (the `= ""` default host-resolved — the W7 precedent; the
    // `if (headerCharset)` truthy gate = non-empty — probe C10).
    if !header_charset.is_empty() {
        let norm = normalize_and_validate_encoding_label(header_charset, validate);
        // The SAME truthy gate (the `if (norm)` — probe C8/C11).
        if let Some(norm) = norm {
            if !norm.is_empty() {
                return norm;
            }
        }
    }
    // JS :322 — 4. return "utf-8" (the default — probe C9/C11).
    "utf-8".to_owned()
}
