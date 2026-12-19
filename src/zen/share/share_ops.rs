// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
//
// --- B376: the ZenShareManager share family (4 строки ОДНОГО
//     модуля — плотный кластер rule 0): Q2306 shareFolder
//     (:83-88 s6) + Q2307 shareSplitView (:90-100 s11) +
//     Q2312 showCreateError (:176-190 s15) + Q2338
//     importGradientColor (:783-789 s7). The trio shares the
//     delegation chain: shareSplitView calls showCreateError
//     (:96 — the B373 same-batch delegation precedent);
//     shareFolder/shareSplitView delegate to the DONE
//     serialize ports (Q2314 serialize_folder / Q2308
//     serialize_split_group — the B367/B371 internal
//     delegation). The new home share_ops.rs follows the
//     module ops-convention (client_ops/serialize_ops/
//     style_ops — the B375 shortcuts_ops precedent: the
//     lib.rs ZenShareManager struct + its stub methods stay
//     UNTOUCHED). Guard shapes: B314 context_share_split_view
//     precedent (Option<u64> group + has_attribute seam + the
//     literal «split-view-group» IN the port — B115) and the
//     B374 guard-collapse (is_zen_folder: bool — the host
//     resolves the optional chaining → false). Probe
//     b376_probe.js 27/27 (pins F1-F6, S1-S7, E1-E7, G1-G5).

use super::serialize_ops::serialize_folder;
use super::serialize_ops::serialize_split_group;
use super::serialize_ops::SerializedFolder;
use super::serialize_ops::SerializedSplitGroup;
use super::serialize_ops::SerializedTab;
use super::serialize_ops::ShareItem;
use super::serialize_ops::SplitGroupTab;

/// Clean-room port: `shareFolder`
/// (`src/zen/share/ZenShareManager.mjs:83-88`, Q2306 — size 6,
/// PUBLIC class method -> plain fn convention — the B360
/// on_pane_shown precedent): the isZenFolder guard (:84-86 —
/// `!folder?.isZenFolder` early return; the optional chaining
/// collapses HOST-SIDE: a null folder answers false — the B374
/// has_split_view_group precedent) THEN the serialize_folder
/// DELEGATION (:87 — the Q2314 DONE port, B367 internal
/// delegation: the folder handle + label + serialize_items seam
/// ride through) and the create_and_copy_link seam (:87 — the
/// Q2309 NS callee; the `await` rides on the seam — the
/// B366/B369 precedent; the sync order is the statement order —
/// the F6 witness).
pub fn share_folder(
    folder: u64,
    is_zen_folder: bool,
    folder_label: Option<String>,
    serialize_items: impl FnOnce(u64, bool) -> Vec<ShareItem>,
    create_and_copy_link: impl FnOnce(SerializedFolder),
) {
    // JS :84-86 — if (!folder?.isZenFolder) { return; }
    if !is_zen_folder {
        return;
    }
    // JS :87 — await this.#createAndCopyLink(this.#serializeFolder(folder));
    // — the Q2314 delegation FIRST (the argument evaluates),
    // then the copy-link leg.
    let item = serialize_folder(folder, folder_label, serialize_items);
    create_and_copy_link(item);
}

/// Clean-room port: `shareSplitView`
/// (`src/zen/share/ZenShareManager.mjs:90-100`, Q2307 — size
/// 11, PUBLIC class method -> plain fn convention): the
/// split-view-group guard (:91-93 — `!group?.hasAttribute(...)`
/// early return; the Option<u64> group + the has_attribute seam
/// and the VERBATIM literal IN the port — the B314
/// context_share_split_view precedent, the SAME literal); the
/// serialize_split_group DELEGATION (:95 — the Q2308 DONE port,
/// B367: the tabs list + max_tabs + the two seams ride
/// through — ONE has_attribute seam serves the guard AND the
/// delegate filter, the B372 single-seam precedent); the
/// !item error leg (:96-99 — `new lazy.ZenShareError("empty",
/// "nothing to share")` VERBATIM via the new_share_error seam
/// and the show_create_error SAME-BATCH delegation — the Q2312
/// port below, the B373 precedent); the create_and_copy_link
/// seam (:100 — the await rides on the seam — B366/B369).
/// 8 параметров — #[allow(clippy::too_many_arguments)] (the
/// B371 8-9-parameter precedent).
#[allow(clippy::too_many_arguments)]
pub fn share_split_view<E>(
    group: Option<u64>,
    mut has_attribute: impl FnMut(u64, &str) -> bool,
    group_tabs: Vec<SplitGroupTab>,
    max_tabs: u64,
    serialize_tab: impl FnMut(u64, bool) -> Option<SerializedTab>,
    create_and_copy_link: impl FnOnce(SerializedSplitGroup),
    new_share_error: impl FnOnce(&str, &str) -> E,
    show_create_error: impl FnOnce(E),
) {
    // JS :91-93 — if (!group?.hasAttribute("split-view-group"))
    // { return; } — the null group short-circuits BEFORE the
    // attribute read (the B314 if-let + guard pair shape).
    let group = match group {
        Some(group) => group,
        None => return,
    };
    // JS: the attribute literal — VERBATIM (the B115/B314
    // precedent — the SAME «split-view-group» as the B314
    // caller-side guard).
    if !has_attribute(group, "split-view-group") {
        return;
    }
    // JS :95 — const item = this.#serializeSplitGroup(group);
    // — the Q2308 delegation (the tabs list is caller-owned —
    // the B372 anchor; max_tabs host-resolved).
    let item = serialize_split_group(group_tabs, max_tabs, has_attribute, serialize_tab);
    // JS :96-99 — if (!item) { this.showCreateError(new
    // lazy.ZenShareError("empty", "nothing to share")); return; }
    match item {
        None => {
            let error = new_share_error("empty", "nothing to share");
            show_create_error(error);
        }
        Some(item) => {
            // JS :100 — await this.#createAndCopyLink(item);
            create_and_copy_link(item);
        }
    }
}

/// Clean-room port: `showCreateError`
/// (`src/zen/share/ZenShareManager.mjs:176-190`, Q2312 — size
/// 15, PUBLIC class method -> plain fn convention): the
/// console.error prefix VERBATIM (:177 — «ZenShare: could not
/// create share:» FIRST — the E6 order witness; the error
/// object rides the seam); the descriptions map (:178-185 —
/// five VERBATIM arms; the `descriptions[error.code] ||`
/// fallback (:186-187) fires ONLY on a MISS — every mapped
/// value is a non-empty string, so the || truthiness collapses
/// to the match `_` arm: an unknown code AND an undefined code
/// both answer «zen-share-error-server-description»); the
/// showToast literals VERBATIM (:186-189 — «zen-share-error-
/// toast» + the timeout 6000; the gZenUIManager FFI seam).
/// The error code rides as the get_error_code seam (Option —
/// None = the undefined code, the E4 witness).
pub fn show_create_error<E>(
    error: &E,
    get_error_code: impl FnOnce(&E) -> Option<String>,
    console_error: impl FnOnce(&str, &E),
    show_toast: impl FnOnce(&str, &str, i64),
) {
    // JS :177 — console.error("ZenShare: could not create share:", error);
    console_error("ZenShare: could not create share:", error);
    // JS :178-185 — the descriptions map; :186-187 —
    // descriptions[error.code] || "zen-share-error-server-
    // description" — the five arms + the fallback (the ||
    // fires on a miss only — all values non-empty).
    let description_id = match get_error_code(error).as_deref() {
        Some("auth") => "zen-share-error-auth-description",
        Some("too-large") => "zen-share-error-too-large-description",
        Some("rate-limited") => "zen-share-error-rate-limited-description",
        Some("network") => "zen-share-error-network-description",
        Some("empty") => "zen-share-error-empty-description",
        _ => "zen-share-error-server-description",
    };
    // JS :186-189 — gZenUIManager.showToast("zen-share-error-
    // toast", { descriptionId: ..., timeout: 6000 });
    show_toast("zen-share-error-toast", description_id, 6000);
}

/// Clean-room port: `#importGradientColor`
/// (`src/zen/share/ZenShareManager.mjs:783-789`, Q2338 — size
/// 7, private `#` -> plain fn convention — B171/B375): the
/// isCustom branch (:784 — the bool parameter; the host
/// resolves the property read — the B374 shape); the
/// `[r, g, b]` destructuring (:785 — the get_components seam
/// answers [String; 3]: the JS `${}` stringification rides
/// host-side, incl. the short-array undefined -> «undefined»
/// quirk); the rgb template VERBATIM (:786 — «rgb(» + r +
/// «, » + g + «, » + b + «)» — the B115 precedent); the
/// `{ ...color, c: ... }` spread rides the rebuild seam (the
/// port does not know the color's full field set); the
/// identity leg (:788 — the SAME owned value rides back). The
/// sole caller is :775 (the theme.gradientColors.map inside
/// the Q2336 NS importSpace — the map HOF rides host-side).
#[must_use]
pub fn import_gradient_color<C>(
    color: C,
    is_custom: bool,
    get_components: impl FnOnce(&C) -> [String; 3],
    rebuild: impl FnOnce(C, String) -> C,
) -> C {
    // JS :784-787 — if (color.isCustom) { const [r, g, b] =
    // color.c; return { ...color, c: `rgb(${r}, ${g}, ${b})` }; }
    if is_custom {
        let [r, g, b] = get_components(&color);
        // JS: the template VERBATIM — «rgb(» + r + «, » + g +
        // «, » + b + «)» (the ${} stringification is host-side).
        let css = format!("rgb({}, {}, {})", r, g, b);
        // JS: { ...color, c: css } — the spread rebuild (the
        // host constructs the new object; the old color moves
        // in).
        rebuild(color, css)
    } else {
        // JS :788 — return color; — the identity leg (the same
        // owned value; get_components NEVER runs — the G1
        // witness).
        color
    }
}
