// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::HashMap;

pub struct ZenLibraryUtils;

// --- Q1097: isLibraryCopy (ZenLibraryUtils.sys.mjs:74) ---

/// The attribute pinning a library-copy element: the original
/// `LIBRARY_COPY_ATTRIBUTE` (`ZenLibraryUtils.sys.mjs:63`); the observed
/// writer pins the value `"true"` (`ZenLibrarySpacesSection.mjs:532`).
pub const LIBRARY_COPY_ATTRIBUTE: &str = "zen-library-copy";

/// Carrier for the library-copy probe target: the injected `hasAttribute`
/// method handle. `None` models the second `?.` hop — the member itself
/// nullish (no target, no method).
#[derive(Clone, Copy)]
pub struct LibraryCopyTarget {
    pub has_attribute: Option<fn(&str) -> bool>,
}

/// Clean-room `isLibraryCopy(target)` (`ZenLibraryUtils.sys.mjs:74-76`, queue Q1097): `!!target?.hasAttribute?.(LIBRARY_COPY_ATTRIBUTE)`
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn is_library_copy(target: Option<LibraryCopyTarget>) -> bool {
    target
        .and_then(|target| target.has_attribute)
        .is_some_and(|has_attribute| has_attribute(LIBRARY_COPY_ATTRIBUTE))
}

// --- Q1104: downloadString (ZenLibraryUtils.sys.mjs:209) ---

/// Opaque pass-through handle for the Fluent arguments. The unit never
/// reads members; the sole observed argument shape is `{ start, end }`
/// at the `joinDownloadStatus` call site (`:223`) — its construction is
/// a separate queue position, not this unit's business.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DownloadStringArgs(pub u64);

/// Clean-room `downloadString(id, args)` (`ZenLibraryUtils.sys.mjs:209-211`, queue Q1104): `return lazy.l10n.formatValueSync(id, args);` — pure
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn download_string(
    format_value_sync: &dyn Fn(&str, Option<DownloadStringArgs>) -> String,
    id: &str,
    args: Option<DownloadStringArgs>,
) -> String {
    format_value_sync(id, args)
}

// --- Q1106: isBlocked (ZenLibraryUtils.sys.mjs:231) ---

/// Carrier for a download's error member: the injected
/// `becauseBlockedByReputationCheck` boolean.
#[derive(Clone, Copy)]
pub struct BlockedDownloadError {
    pub because_blocked_by_reputation_check: bool,
}

/// Carrier for any download: the `error` member folds the nullish case
/// into `None` — the `?.` hop of the original. `download` itself is
/// never nullish at the observed positions (every call site passes a
/// download object — recorded).
#[derive(Clone, Copy)]
pub struct BlockedDownload {
    pub error: Option<BlockedDownloadError>,
}

/// Clean-room `isBlocked(download)` (`ZenLibraryUtils.sys.mjs:231-233`, queue Q1106): `!!download.error?.becauseBlockedByReputationCheck`
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn is_blocked(download: BlockedDownload) -> bool {
    download
        .error
        .is_some_and(|error| error.because_blocked_by_reputation_check)
}

// --- B327: file-type chain (Q1444-Q1448) ---

/// Verbatim data table `EXTRA_KINDS` (`ZenLibraryUtils.sys.mjs:49-52`):
/// the few extensions the browser has no type for, or types
/// differently from how these lists read them — Matroska is unknown
/// to it, Ogg is reported as a container rather than as sound.
const EXTRA_KINDS: [(&str, &str); 2] = [("mkv", "video"), ("ogg", "audio")];

/// Verbatim data table `GROUP_EXTENSIONS` (`ZenLibraryUtils.sys.mjs:37-42`):
/// the groups the library filter offers beyond the media kinds, with
/// their space-separated extension lists. The original folds these
/// into `GROUP_BY_EXTENSION` (:54-59) with `Map.set` — LAST writer
/// wins; the three lists carry no duplicate extension (probe
/// `fg:no-dup-extensions`), and `group_by_extension` below mirrors
/// the last-wins semantics with a reversed scan regardless.
const GROUP_EXTENSIONS: [(&str, &str); 3] = [
    (
        "documents",
        "pdf doc docx xls xlsx ppt pptx txt md rtf odt ods odp csv epub pages numbers key",
    ),
    ("archives", "zip rar 7z tar gz bz2 xz tgz zst"),
    ("apps", "dmg pkg exe msi app deb rpm appimage apk jar"),
];

/// Verbatim data table `NOT_DRAWN` (`ZenLibraryUtils.sys.mjs:99-111`):
/// the image content types the library refuses to stand in for their
/// own icon — SVG, the HEIF family, JPEG XL, TIFF and the RAW
/// families.
const NOT_DRAWN: [&str; 11] = [
    "image/svg+xml",
    "image/heic",
    "image/heic-sequence",
    "image/heif",
    "image/heif-sequence",
    "image/jxl",
    "image/tiff",
    "image/x-canon-cr2",
    "image/x-nikon-nef",
    "image/x-sony-arw",
    "image/x-adobe-dng",
];

/// `EXTRA_KINDS.get(extension) ?? null` (:159) — the media-kind
/// fallback for the two extensions the browser types differently.
fn extra_kind(extension: &str) -> Option<&'static str> {
    EXTRA_KINDS
        .iter()
        .find(|(known, _)| *known == extension)
        .map(|(_, kind)| *kind)
}

/// `GROUP_BY_EXTENSION.get(extension) ?? null` (:171) — scanned in
/// REVERSED list order so the LAST `Map.set` wins exactly like the
/// original's construction loop (:54-59).
fn group_by_extension(extension: &str) -> Option<&'static str> {
    GROUP_EXTENSIONS
        .iter()
        .rev()
        .find(|(_, extensions)| extensions.split(' ').any(|known| known == extension))
        .map(|(group, _)| *group)
}

/// Clean-room port: file extension, lowercased (`extensionOf`,
/// `ZenLibraryUtils.sys.mjs:117-121`, Q1444). The
/// `fileName?.split(/[/\\]/).pop() ?? ""` chain (:118) takes the
/// LAST path segment (both separators) and folds a missing file
/// name to the empty string; `dot > 0` (:120) is STRICT — a
/// leading-dot name like `.bashrc` (dot at 0) has NO extension, and
/// a trailing dot slices to "" (probe `ext:dotfile` /
/// `ext:trailing-dot`). The directory part never leaks: `dir.d/file`
/// yields "" because the last segment `file` carries no dot (probe
/// `ext:dir-with-dot` — an expectation defect the probe caught,
/// lesson 10; the port logic was right throughout). Lowercasing is
/// Rust `to_lowercase`; for the ASCII extensions in practice the
/// two Unicode lowercases coincide. Quirks pinned by probe
/// b327_probe.js (58/58).
#[must_use]
pub fn extension_of(file_name: Option<&str>) -> String {
    let name = file_name
        .and_then(|name| name.rsplit(['/', '\\']).next())
        .unwrap_or("");
    match name.rfind('.') {
        Some(dot) if dot > 0 => name[dot + 1..].to_lowercase(),
        _ => String::new(),
    }
}

/// Clean-room port: browser content type of a file (`contentTypeOf`,
/// `ZenLibraryUtils.sys.mjs:130-145`, Q1445). The `!extension`
/// guard (:132) returns "" BEFORE the mime seam runs — a name
/// without a usable extension never reaches `lazy.mimeService`
/// (probe `ct:no-ext-calls`). The module-level `TYPE_BY_EXTENSION`
/// cache (:123, :135-143) becomes a caller-owned `&mut HashMap`
/// (B089 precedent): a cache hit returns without calling the seam
/// (probe `ct:png-calls`), and the seam result is cached EVEN ON
/// the catch path — a throwing lookup caches "" exactly like an
/// empty answer (probe `ct:throw-cached` / `ct:throw-calls`). The
/// seam models `getTypeFromExtension` with `None` standing for the
/// throw the original catches (:139-141). Quirks pinned by probe
/// b327_probe.js (58/58).
#[must_use]
pub fn content_type_of(
    file_name: Option<&str>,
    mime_lookup: impl FnOnce(&str) -> Option<String>,
    cache: &mut HashMap<String, String>,
) -> String {
    let extension = extension_of(file_name);
    if extension.is_empty() {
        return String::new();
    }
    if let Some(cached) = cache.get(&extension) {
        return cached.clone();
    }
    let mime_type = mime_lookup(&extension).unwrap_or_default();
    cache.insert(extension.clone(), mime_type.clone());
    mime_type
}

/// Clean-room port: media kind of a file (`mediaKindOf`,
/// `ZenLibraryUtils.sys.mjs:152-160`, Q1446). The startsWith loop
/// (:154-158) checks the kinds in the FIXED order image, video,
/// audio — a content type wins over the extension fallback even
/// when the extension is listed in `EXTRA_KINDS` (probe
/// `mk:image-before-video`: an `image/png` type on `x.mkv` answers
/// "image", never "video"). The fallback `EXTRA_KINDS.get(...) ?? null`
/// (:159) re-derives the extension through a SECOND `extensionOf`
/// call — mirrored faithfully; both calls are pure and consistent.
/// A name without a usable extension answers null: the type is ""
/// and `EXTRA_KINDS` holds no "" key (probe `mk:no-ext`). The seam
/// and the cache flow through to `content_type_of` unchanged.
/// Quirks pinned by probe b327_probe.js (58/58).
#[must_use]
pub fn media_kind_of(
    file_name: Option<&str>,
    mime_lookup: impl FnOnce(&str) -> Option<String>,
    cache: &mut HashMap<String, String>,
) -> Option<&'static str> {
    let content_type = content_type_of(file_name, mime_lookup, cache);
    for (kind, prefix) in [
        ("image", "image/"),
        ("video", "video/"),
        ("audio", "audio/"),
    ] {
        if content_type.starts_with(prefix) {
            return Some(kind);
        }
    }
    extra_kind(&extension_of(file_name))
}

/// Clean-room port: library filter group of a file (`fileGroupOf`,
/// `ZenLibraryUtils.sys.mjs:166-172`, Q1447). A media kind wins
/// over the extension group, and "image" alone is PLURALIZED to
/// "images" (:169) — video and audio keep their singular kind
/// (probe `fg:image-plural` / `fg:video-not-plural`). The priority
/// is pinned adversarially: a `doc` extension under an `image/png`
/// content type answers "images", never "documents" (probe
/// `fg:kind-beats-group`). The fallback is the verbatim
/// `GROUP_EXTENSIONS` fold with last-wins `Map.set` semantics
/// (:54-59). Quirks pinned by probe b327_probe.js (58/58).
#[must_use]
pub fn file_group_of(
    file_name: Option<&str>,
    mime_lookup: impl FnOnce(&str) -> Option<String>,
    cache: &mut HashMap<String, String>,
) -> Option<&'static str> {
    if let Some(kind) = media_kind_of(file_name, mime_lookup, cache) {
        return Some(if kind == "image" { "images" } else { kind });
    }
    group_by_extension(&extension_of(file_name))
}

/// Clean-room port: icon stand-in eligibility (`canDrawThumbnail`,
/// `ZenLibraryUtils.sys.mjs:178-181`, Q1448). The conjunction
/// requires BOTH an `image/` content type AND absence from the
/// verbatim `NOT_DRAWN` set (:180) — an empty type fails the
/// startsWith leg (probe `dt:empty-type`), and the set membership
/// is EXACT, not a prefix: `image/svg+xml_extra` stays drawable
/// while every one of the eleven members does not (probe
/// `dt:not-drawn`). Quirks pinned by probe b327_probe.js (58/58).
#[must_use]
pub fn can_draw_thumbnail(
    file_name: Option<&str>,
    mime_lookup: impl FnOnce(&str) -> Option<String>,
    cache: &mut HashMap<String, String>,
) -> bool {
    let content_type = content_type_of(file_name, mime_lookup, cache);
    content_type.starts_with("image/") && !NOT_DRAWN.contains(&content_type.as_str())
}

// --- B350: the ZenLibraryUtils «download status» trio (Q1451/Q1453/Q1458) ---

// --- Q1451: joinDownloadStatus (ZenLibraryUtils.sys.mjs:219) ---

/// Clean-room port: the status joiner (`joinDownloadStatus`,
/// `src/zen/library/ZenLibraryUtils.sys.mjs:219-225`, Q1451 — size
/// 7): `parts.filter(Boolean).reduce((start, end) =>
/// downloadString("downloads-status-separator", { start, end }))`
/// with NO seed. QUIRKS (all pinned by probe b350_probe.js (27/27),
/// none fixed): (1) filter(Boolean) is TRUTHINESS — the empty part
/// "" drops, but a whitespace part SURVIVES (no trim — probe J5);
/// (2) the reduce has NO seed — an all-empty (or empty) parts
/// array THROWS the reduce TypeError in JS; the port models the
/// leg as `None` (panic forbidden — FINDINGS record; probe J4);
/// (3) the fold runs LEFT-to-right — the accumulated value rides
/// as the NEXT start (probe J1/J7); (4) a single surviving part
/// rides AS-IS — the seam runs ZERO times (probe J2); (5) the
/// separator key "downloads-status-separator" rides VERBATIM
/// inside the port. The seam is DEDICATED (`&dyn Fn(&str, &str,
/// &str)` — id, start, end): the `download_string` Q1104 sibling
/// carries the opaque `DownloadStringArgs(u64)` that cannot carry
/// the `{ start, end }` STRINGS — the composition is impossible
/// (QUESTIONS.md record).
#[must_use]
pub fn join_download_status(
    parts: &[&str],
    format_download_string: &dyn Fn(&str, &str, &str) -> String,
) -> Option<String> {
    // JS: parts.filter(Boolean) — the falsy parts (the empty
    // string; the parts ride as strings — probe J3/J5) drop.
    let kept: Vec<&str> = parts
        .iter()
        .copied()
        .filter(|part| !part.is_empty())
        .collect();
    let mut kept = kept.into_iter();
    // JS quirk: reduce WITHOUT a seed THROWS the TypeError on an
    // empty array — the None leg models it (`?` rides the
    // function's own Option; panic forbidden).
    let first = kept.next()?;
    // JS: .reduce((start, end) => downloadString("downloads-status-
    // separator", { start, end })) — the fold rides LEFT-to-right,
    // the key VERBATIM (probe J1/J7).
    let mut start = first.to_string();
    for end in kept {
        start = format_download_string("downloads-status-separator", &start, end);
    }
    Some(start)
}

// --- Q1453: canRetry (ZenLibraryUtils.sys.mjs:239) ---

/// Carrier for the retry predicate: the four host-extracted legs —
/// the `stopped`, `succeeded`, `canceled` booleans and the `error`
/// member folded into `Option` (the `!!` leg below reads ONLY the
/// PRESENCE — the member value is irrelevant, probe R5). The error
/// carrier reuses `BlockedDownloadError` (the same host object —
/// QUESTIONS.md record).
#[derive(Clone, Copy)]
pub struct CanRetryDownload {
    pub stopped: bool,
    pub succeeded: bool,
    pub error: Option<BlockedDownloadError>,
    pub canceled: bool,
}

/// Clean-room port: the retry predicate (`canRetry`,
/// `src/zen/library/ZenLibraryUtils.sys.mjs:239-246`, Q1453 — size
/// 8): the four-leg conjunction `stopped && !succeeded &&
/// !isBlocked(download) && (canceled || !!error)`. The third leg
/// COMPOSES the in-crate `is_blocked` (Q1106 sibling, same module
/// — the file_group_of/media_kind_of composition precedent): the
/// carrier error folds into the `BlockedDownload` shape. QUIRKS
/// (all pinned by probe b350_probe.js (27/27), none fixed): (1)
/// `!!error` is a PRESENCE check — an error with
/// `because=false` STILL counts as "has error" (probe R5/R7);
/// (2) the JS `&&` short-circuit order rides verbatim as the Rust
/// `&&` order; (3) a blocked download NEVER retries (probe R2).
#[must_use]
pub fn can_retry(download: CanRetryDownload) -> bool {
    // JS: return (download.stopped && !download.succeeded &&
    //     !isBlocked(download) && (download.canceled || !!download.error));
    download.stopped
        && !download.succeeded
        && !is_blocked(BlockedDownload {
            error: download.error,
        })
        && (download.canceled || download.error.is_some())
}

// --- Q1458: speedText (ZenLibraryUtils.sys.mjs:340) ---

/// Opaque pass-through handle for the converted rate/unit pair
/// (the `DownloadStringArgs` precedent — the unit reads no members;
/// the host seams fill them with their own representation of the
/// converted pair).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpeedTextArgs {
    pub rate: u64,
    pub unit: u64,
}

/// Carrier for the speed formatter: the `stopped` flag and the
/// `speed` number (f64 — the NaN guard leg below needs the exact
/// JS comparison semantics).
#[derive(Clone, Copy)]
pub struct SpeedTextDownload {
    pub stopped: bool,
    pub speed: f64,
}

/// Clean-room port: the download-speed text (`speedText`,
/// `src/zen/library/ZenLibraryUtils.sys.mjs:340-346`, Q1458 — size
/// 7): the guard `stopped || !(speed > 0)` answers the empty
/// string, then the pair converts ONCE and formats with the
/// verbatim key "library-downloads-speed". The original is
/// module-PRIVATE (no `export` — the B171 plain-fn precedent).
/// QUIRKS (all pinned by probe b350_probe.js (27/27), none fixed):
/// (1) the double negation `!(speed > 0)` rides NaN THROUGH the
/// guard — NaN > 0 is false => !false => "" (probe S5; the
/// `<= 0.0` rewriting would BREAK the leg on NaN — recorded);
/// (2) the guard answers BEFORE any seam runs (probe S2/S3/S4 —
/// convert ZERO times); (3) the smallest positive speed passes
/// (0.5 — probe S6); (4) the speed rides the convert seam EXACTLY
/// ONCE (probe S1b).
#[must_use]
pub fn speed_text(
    download: SpeedTextDownload,
    convert_byte_units: impl FnOnce(f64) -> SpeedTextArgs,
    format_value_sync: &dyn Fn(&str, Option<SpeedTextArgs>) -> String,
) -> String {
    // JS: if (download.stopped || !(download.speed > 0)) { return ""; }
    // The comparison result (false for NaN) rides through the
    // negation — the double negation IS the NaN leg (probe S5); a
    // `<= 0.0` rewriting would BREAK it on NaN (recorded).
    let has_speed = download.speed > 0.0;
    if download.stopped || !has_speed {
        return String::new();
    }
    // JS: const [rate, unit] =
    //     lazy.DownloadUtils.convertByteUnits(download.speed);
    let args = convert_byte_units(download.speed);
    // JS: return lazy.l10n.formatValueSync("library-downloads-speed",
    //     { rate, unit }); — the key VERBATIM, the pair rides as the
    // opaque handle (the unit reads no members).
    format_value_sync("library-downloads-speed", Some(args))
}

// --- B357: the ZenLibraryUtils «download text» PAIR (Q1449+Q1459 —
//     ZenLibraryUtils.sys.mjs; the continuation of the established
//     download-strings family — the B350 trio precedent (Q1451/
//     Q1453/Q1458); the B356 failure_text consumer named blockedText
//     as its host-seam source — this batch ports the producer).

// --- Q1449: blockedText (ZenLibraryUtils.sys.mjs:189) ---

/// Clean-room port: the blocked-download text selector (`blockedText`,
/// `src/zen/library/ZenLibraryUtils.sys.mjs:189-200`, Q1449 — size
/// 12): the switch TREE over `download.error?.reputationCheckVerdict`
/// (:190) — the `?.` nullish hop folds into the `Option` seam (a
/// nullish verdict NEVER equals a u32 constant — the default leg,
/// probe B5/B10); the three CASE legs (:191-196) compare the verdict
/// against the Gecko constants `lazy.Downloads.Error.BLOCK_VERDICT_
/// UNCOMMON` / `_INSECURE` / `_POTENTIALLY_UNWANTED` — the constant
/// VALUES are HOST-INJECTED (the B178 precedent: the port owns the
/// comparison chain and its ORDER — JS switch top-to-bottom, first
/// match wins, probe B6 — never the values, probe B12); the DEFAULT
/// leg (:197-198) answers the malware id. The localized lookup rides
/// the HOST closure (the module sibling `downloadString` Q1104 — the
/// seam is DEDICATED `impl FnOnce(&str) -> String`: the ids are plain
/// strings with NO `DownloadStringArgs` shape — the B356
/// failure_text precedent for the same id-only call shape; the
/// Q1104 composition alternative is RECORDED in QUESTIONS.md); the
/// VERBATIM ids are port-owned. Probe b357_probe.js 29/29 (pins
/// B1-B12).
#[must_use]
pub fn blocked_text(
    reputation_check_verdict: Option<u32>,
    block_verdict_uncommon: u32,
    block_verdict_insecure: u32,
    block_verdict_potentially_unwanted: u32,
    download_string: impl FnOnce(&str) -> String,
) -> String {
    // JS :191-192 — case BLOCK_VERDICT_UNCOMMON (first in the
    // switch order — probe B6).
    if reputation_check_verdict == Some(block_verdict_uncommon) {
        // JS :192 — "downloads-blocked-uncommon".
        return download_string("downloads-blocked-uncommon");
    }
    // JS :193-194 — case BLOCK_VERDICT_INSECURE.
    if reputation_check_verdict == Some(block_verdict_insecure) {
        // JS :194 — "downloads-blocked-potentially-insecure".
        return download_string("downloads-blocked-potentially-insecure");
    }
    // JS :195-196 — case BLOCK_VERDICT_POTENTIALLY_UNWANTED.
    if reputation_check_verdict == Some(block_verdict_potentially_unwanted) {
        // JS :196 — "downloads-blocked-potentially-unwanted".
        return download_string("downloads-blocked-potentially-unwanted");
    }
    // JS :197-198 — default: "downloads-blocked-malware".
    download_string("downloads-blocked-malware")
}

// --- Q1459: transferText (ZenLibraryUtils.sys.mjs:355) ---

/// Carrier for one `convertByteUnits` answer: the JS `[value, unit]`
/// pair — BOTH strings: the `Number`-to-string semantics of the JS
/// template interpolation ride the HOST (the Rust `f64` Display
/// would DIVERGE from the JS `String(Number)` at edge values —
/// QUESTIONS.md record); the port owns the TEMPLATES that consume
/// them. The `DownloadStringArgs`/`SpeedTextArgs` opaque precedent —
/// but this carrier IS read by the port (templates + the unit
/// ternary), so it carries real strings.
#[derive(Clone, Debug, PartialEq)]
pub struct ConvertedBytes {
    pub value: String,
    pub unit: String,
}

/// Joins the parts the way the original `.filter(Boolean).join(SEP)`
/// does (:361, :371): the falsy parts — the EMPTY strings — drop
/// (whitespace SURVIVES — no trim — the B350 J5 precedent); the
/// VERBATIM separator is SPACE + U+00B7 (MIDDLE DOT) + SPACE, the
/// escape form ` \u{00B7} ` (the JS literal bytes 20 C2 B7 20 —
/// probe-verified; the ASCII-source rule keeps the escape).
fn join_filter_boolean(parts: &[String]) -> String {
    parts
        .iter()
        .filter(|part| !part.is_empty())
        .cloned()
        .collect::<Vec<String>>()
        .join(" \u{00B7} ")
}

/// Clean-room port: the transfer text assembly (`transferText`,
/// `src/zen/library/ZenLibraryUtils.sys.mjs:355-372`, Q1459 — size
/// 18): the convert(currentBytes) leg (:356-358) ALWAYS runs; the
/// speed ternary (:359) calls the rate closure ONLY when speed; the
/// no-progress EARLY return (:360-362) joins the current-text part
/// with the rate; the progress leg (:363-369) converts the total
/// bytes and picks the unit-equality template — STRICT `===` on the
/// unit strings (case-sensitive — probe T11), the two VERBATIM
/// templates with their EXACT space/slash placements (probe T12);
/// the left-text closure (:370) runs ONLY in the progress leg (the
/// sibling `timeLeftText` Q1456 is NOT ported yet — it rides the
/// host seam; QUESTIONS.md record). The byte conversion + the
/// Number-to-string semantics ride the HOST closure (the
/// `ConvertedBytes` carrier); the `speed = false` options-default
/// (:355 destructuring) is HOST-resolved (the seam is a plain bool).
/// The `download` object itself never nullishes at the observed
/// positions (every call site passes one — recorded). QUIRKS pinned
/// by probe b357_probe.js (29/29), none fixed: pins T1-T14.
#[must_use]
pub fn transfer_text(
    current_bytes: u64,
    total_bytes: u64,
    has_progress: bool,
    speed: bool,
    convert_byte_units: impl Fn(u64) -> ConvertedBytes,
    speed_text: impl FnOnce() -> String,
    time_left_text: impl FnOnce() -> String,
) -> String {
    // JS :356-358 — const [current, currentUnit] =
    //     lazy.DownloadUtils.convertByteUnits(download.currentBytes);
    let current = convert_byte_units(current_bytes);
    // JS :359 — const rate = speed ? speedText(download) : ""; —
    // the closure runs ONLY on the speed leg (probe T7). The
    // parameter name shadows the Q1458 sibling fn item INSIDE this
    // body only — legal Rust, the B356 failure_text precedent.
    let rate = if speed { speed_text() } else { String::new() };
    // JS :360-362 — the no-progress early return: the current-text
    // part + the rate (the empty rate DROPS — probe T1/T10).
    if !has_progress {
        return join_filter_boolean(&[format!("{} {}", current.value, current.unit), rate]);
    }
    // JS :363-365 — const [total, totalUnit] =
    //     lazy.DownloadUtils.convertByteUnits(download.totalBytes);
    // (the SECOND convert call — progress leg ONLY, probe T6).
    let total = convert_byte_units(total_bytes);
    // JS :366-369 — the unit-equality ternary (STRICT ===, probe
    // T11): the same-unit template has the slash WITHOUT spaces;
    // the split template keeps the unit next to the current value.
    let transfer = if current.unit == total.unit {
        format!("{}/{} {}", current.value, total.value, total.unit)
    } else {
        format!(
            "{} {}/{} {}",
            current.value, current.unit, total.value, total.unit
        )
    };
    // JS :370 — const left = timeLeftText(download); — progress
    // leg ONLY (probe T8).
    let left = time_left_text();
    // JS :371 — return [transfer, rate, left].filter(Boolean)
    //     .join(SEP); — the SEP literal stays escape-form below.
    join_filter_boolean(&[transfer, rate, left])
}
