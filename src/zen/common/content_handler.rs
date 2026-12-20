// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Opaque carrier for the `linkData` input/output pair.
///
/// Original `src/zen/common/actors/ZenContentHandlerParent.sys.mjs:59-61`:
/// `#linkData({ url, triggeringPrincipal }) { return { url, triggeringPrincipal }; }`
/// — the unit destructures two fields and repacks them into a new object
/// without reading either member. Both fields are modeled as opaque `u64`
/// handles (the unit reads no members — `DownloadStringArgs` precedent):
/// the URL is host-side data and the principal a host object; their shapes
/// stay with the host. Derived `Copy` so carriers compare in tests without
/// lifetime plumbing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContentHandlerLink {
    pub url: u64,
    pub triggering_principal: u64,
}

/// Clean-room `linkData(link)`. Original `src/zen/common/actors/ZenContentHandlerParent.sys.mjs:59-61` (Q0708)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn link_data(input: ContentHandlerLink) -> ContentHandlerLink {
    ContentHandlerLink {
        url: input.url,
        triggering_principal: input.triggering_principal,
    }
}

// ---------------------------------------------------------------------------
// Child actor side (B308): ZenContentHandlerChild.sys.mjs — the link
// activation cluster (Q0698/Q0700). The parent side above stays untouched.
// ---------------------------------------------------------------------------

/// The verbatim modifier-name list — `ZenContentHandlerChild.sys.mjs:36`:
/// `const MODIFIERS = ["ctrl", "alt", "shift", "meta"];` — the validation
/// vocabulary of `modifiersMatch` and the iteration order of its final
/// `every` (:53).
const MODIFIERS: [&str; 4] = ["ctrl", "alt", "shift", "meta"];

/// The verbatim link-action table — `ZenContentHandlerChild.sys.mjs:21-34`:
/// three `{message, modifiersPref}` pairs in source order (the `find` order
/// of Q0700 — glance BEFORE split BEFORE little-window).
const LINK_ACTIONS: [(&str, &str); 3] = [
    (
        "ZenContentHandler:OpenGlance",
        "zen.glance.activation-method",
    ),
    (
        "ZenContentHandler:OpenSplit",
        "zen.splitView.link-activation-method",
    ),
    (
        "ZenContentHandler:OpenLittleWindow",
        "zen.little-window.link-activation-method",
    ),
];

/// Carrier for the four modifier-key reads — the dynamic
/// `event[`${name}Key`]` access (:53) over the closed MODIFIERS vocabulary:
/// `ctrlKey`, `altKey`, `shiftKey`, `metaKey`. The event object itself is
/// host state; the four booleans are the complete observed read-shape
/// (probe b308_probe.js 45/45). Derived `Copy` so tests compare without
/// lifetime plumbing (ContentHandlerLink precedent).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EventModifiers {
    pub ctrl_key: bool,
    pub alt_key: bool,
    pub shift_key: bool,
    pub meta_key: bool,
}

/// Clean-room port: The modifier-pref predicate (`modifiersMatch`,
/// `src/zen/common/actors/ZenContentHandlerChild.sys.mjs:43-54`, Q0698 —
/// size 12, SYNC, PURE: no DOM reads beyond the four carrier booleans, no
/// FFI; the `ACCEL` module constant (:37 — `AppConstants.platform == "macosx"
/// ? "meta" : "ctrl"`) is HOST STATE and arrives as the `accel` parameter).
/// QUIRKS (probe b308_probe.js 45/45): (1) the DEAD GUARD `!wanted.size`
/// (:50) NEVER fires — `"".split("+")` yields ONE empty token, so the set
/// always has >= 1 member; the empty-pref path falls through to the
/// validation, where `""` is not a MODIFIERS member → false (probe P6);
/// (2) each token is trimmed THEN lowercased BEFORE the accel
/// substitution (:47-48 — `" ACCEL "` -> `"accel"` -> the accel param);
/// (3) the accel substitution replaces the whole token with the host
/// value (:48) — a compound host value (`"ctrl+alt"`) lands as ONE invalid
/// token → false (probe P17b); (4) Set semantics dedupe (`"ctrl+ctrl"` ->
/// `{ctrl}`, probe P5); (5) validation: ANY token outside MODIFIERS fails
/// the whole pref (`"ctrl+foo"`, `"ctrl+"`, probe P7/P8); (6) the final
/// `every` (:53) demands EXACT equality in BOTH directions — an event key
/// true outside the wanted set fails, a wanted member false in the event
/// fails (probe P1/P10); (7) the JS `==` compares booleans to booleans —
/// no coercion in the domain (the four event keys are always defined on
/// mouse/keyboard events — host contract); (8) the MODIFIERS iteration
/// order ctrl → alt → shift → meta short-circuits — unobservable in a
/// pure port. The pref token order is irrelevant (Set — probe P9c).
#[must_use]
pub fn modifiers_match(event: &EventModifiers, pref: &str, accel: &str) -> bool {
    // JS: const wanted = new Set(pref.split("+").map(trim).map(lower).map(accel));
    let mut wanted: Vec<String> = Vec::new();
    for token in pref.split('+') {
        // JS: .map(name => name.trim().toLowerCase()) (:47)
        let name = token.trim().to_lowercase();
        // JS: .map(name => (name == "accel" ? ACCEL : name)) (:48 — the
        //     host-state substitution)
        let name = if name == "accel" { accel } else { &name };
        // JS: new Set(...) — dedup semantics.
        if !wanted.iter().any(|w| w.as_str() == name) {
            wanted.push(name.to_string());
        }
    }
    // JS: if (!wanted.size || [...wanted].some(name => !MODIFIERS.includes(name)))
    //     return false; (:50-52 — the size guard is DEAD: split >= 1 token)
    if wanted.is_empty()
        || wanted
            .iter()
            .any(|name| !MODIFIERS.contains(&name.as_str()))
    {
        return false;
    }
    // JS: return MODIFIERS.every(name => event[`${name}Key`] == wanted.has(name));
    //     (:53 — the dynamic key read over the closed vocabulary)
    MODIFIERS.iter().all(|name| {
        let key_value = match *name {
            "ctrl" => event.ctrl_key,
            "alt" => event.alt_key,
            "shift" => event.shift_key,
            "meta" => event.meta_key,
            // The vocabulary is closed (4 literals) — this arm is unreachable
            // in the domain; `false` keeps the port panic-free.
            _ => false,
        };
        key_value == wanted.iter().any(|w| w.as_str() == *name)
    })
}

/// Clean-room port: The link-action lookup (`actionForEvent`,
/// `src/zen/common/actors/ZenContentHandlerChild.sys.mjs:67-74`, Q0700 —
/// size 8). Consumes the ported `modifiers_match` (Q0698) over the
/// VERBATIM LINK_ACTIONS table. QUIRKS (probe b308_probe.js 45/45):
/// (1) `find` SHORT-CIRCUITS — the get-pref seam is called exactly
/// `first-match-index + 1` times, or 3 times when nothing matches
/// (probe P11b/P11d/P12b); (2) the table order decides ties — glance
/// BEFORE split BEFORE little-window (probe P13); (3) the seam mirrors
/// `Services.prefs.getStringPref(action.modifiersPref, "")` (:71) — the
/// `""` default is VERBATIM at the call site; (4) no match → JS
/// `undefined` → Rust `None`. The returned record mirrors the JS action
/// object `{message, modifiersPref}` as a `&'static str` pair (the table
/// is a const — no allocation, no lifetime plumbing).
#[must_use]
pub fn action_for_event(
    event: &EventModifiers,
    accel: &str,
    get_string_pref: impl Fn(&str, &str) -> String,
) -> Option<(&'static str, &'static str)> {
    // JS: return LINK_ACTIONS.find(action => modifiersMatch(event,
    //       Services.prefs.getStringPref(action.modifiersPref, "")));
    for (message, modifiers_pref) in LINK_ACTIONS.iter() {
        // JS: getStringPref(action.modifiersPref, "") — the "" default.
        let pref = get_string_pref(modifiers_pref, "");
        if modifiers_match(event, &pref, accel) {
            // JS: find returns the FIRST matching action object.
            return Some((*message, *modifiers_pref));
        }
    }
    // JS: find with no match → undefined.
    None
}

// ---------------------------------------------------------------------------
// Child actor event tail (B408): ZenContentHandlerChild.sys.mjs — the
// click-record / glance-close handlers (Q0701/Q0702/Q0704/Q0706). The B308
// scope-deferral of this tail is revisited under the B406/B407/B303/B302
// precedents (host-resolved facts + dispatch seams + state carriers); the
// parent side above stays untouched.
// ---------------------------------------------------------------------------

/// Bounding-rect carrier — the host-extracted `getBoundingClientRect()`
/// result (:86-87) for a node or the event target. The four fields are the
/// complete read-shape (`left`/`top`/`width`/`height` — :97-100). Derived
/// `Copy` so tests compare without lifetime plumbing (EventModifiers
/// precedent).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClickRect {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

/// The `RecordLinkClickData` message payload — the host-extracted rect
/// scaled by `browsingContext.fullZoom` (:96-101): the four fields ride
/// VERBATIM (`clientX`/`clientY`/`width`/`height` in literal order).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RecordLinkClickDataPayload {
    pub client_x: f64,
    pub client_y: f64,
    pub width: f64,
    pub height: f64,
}

/// The `CloseGlance` message payload — the single `hasFocused` field
/// (:193-195): the host-side identity comparison
/// `activeElement !== body` (B303 precedent — the DOM leg stays host-side;
/// the queue `dom=yes` flag lies systematically, body triage).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CloseGlancePayload {
    pub has_focused: bool,
}

/// The host-resolved click-target triple — the `getTargetFromEvent`
/// input/output shape (:112-118): `[href, node, principal]` from
/// `lazy.BrowserUtils.hrefAndLinkNodeForClickEvent(event)`. The host import
/// is opaque; `href`/`principal` are opaque `u64` handles (the B408 ports
/// never read them — ContentHandlerLink/link_data precedent). `node` is
/// the closest A element modeled via its host-extracted rect (`None` =
/// null node). Derived `Copy`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClickTarget {
    pub href: u64,
    pub node: Option<ClickRect>,
    pub principal: u64,
}

/// The `#mouseDownX`/`#mouseDownY` state carrier (:57-58 initial `null`,
/// written at :150-151, read+reset by the deferred on_click Q0705). The
/// B407 share_dialog.rs:111 `state: &mut` precedent — state transitions
/// are modeled. `None` = the initial `null`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MouseDownState {
    pub x: Option<f64>,
    pub y: Option<f64>,
}

impl MouseDownState {
    /// Construct the carrier with the observed initial field values
    /// (:57-58 — both `null`).
    #[must_use]
    pub fn new() -> Self {
        Self { x: None, y: None }
    }
}

/// The `on_mousedown` facts bundle — the five host-extracted reads the
/// handler touches (:142-151): the resolved triple, `event.target`,
/// `event.clientX`/`clientY`, and `browsingContext.fullZoom` (the zoom the
/// callee `#sendClickDataToParent` reads at :95).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MouseDownFacts {
    pub resolved: ClickTarget,
    pub target: Option<ClickRect>,
    pub client_x: f64,
    pub client_y: f64,
    pub zoom: f64,
}

/// Clean-room port: Record the link-click data for the parent
/// (`sendClickDataToParent`, `src/zen/common/actors/ZenContentHandlerChild.sys.mjs:76-102`,
/// Q0701 — size 27). QUIRKS (probe b408_probe.js C1-C10): (1) a falsy node
/// FALLS BACK to `originalTarget` (:77-79) and the guard then applies to
/// the EFFECTIVE node; (2) the `!node?.getBoundingClientRect` guard
/// (:80-82) collapses to the nullish check — method presence on an Element
/// is host-guaranteed (the reachable domain); (3) the area comparison is
/// STRICT `>` (:88-91) — equal areas keep the node rect; (4) all four
/// fields scale by `zoom` (:97-100) — `zoom = 0` yields zeros (a negative
/// `left` gives `-0`, equal to `0`); (5) the message name rides VERBATIM.
/// The `:87` unconditional `originalTarget.getBoundingClientRect()` would
/// THROW TypeError on a nullish target (host contract: `event.target` is
/// an Element — unreachable; the Rust side returns early, recorded).
pub fn send_click_data_to_parent(
    node: Option<ClickRect>,
    original_target: Option<ClickRect>,
    zoom: f64,
    dispatch: impl FnOnce(&'static str, RecordLinkClickDataPayload),
) {
    // JS: if (!node) { node = originalTarget; } (:77-79)
    let effective = if node.is_none() {
        original_target
    } else {
        node
    };
    // JS: if (!node?.getBoundingClientRect) { return; } (:80-82 — the guard
    //     applies to the EFFECTIVE (post-fallback) node; nullish effective
    //     -> return).
    let rect = match effective {
        Some(rect) => rect,
        None => return,
    };
    // JS: const originalTargetRect = originalTarget.getBoundingClientRect();
    //     (:87 — UNCONDITIONAL; QUIRK: a nullish target throws TypeError
    //     here on the node-truthy path — host contract: event.target is an
    //     Element; unreachable, the Rust side returns early.)
    let original_target_rect = match original_target {
        Some(rect) => rect,
        None => return,
    };
    // JS: if (originalTargetRect.width * originalTargetRect.height >
    //     rect.width * rect.height) { rect = originalTargetRect; } (:88-93)
    let rect =
        if original_target_rect.width * original_target_rect.height > rect.width * rect.height {
            original_target_rect
        } else {
            rect
        };
    // JS: const zoom = this.browsingContext.fullZoom; (:95 — fact-in)
    // JS: this.sendAsyncMessage("ZenContentHandler:RecordLinkClickData", {
    //     clientX: rect.left * zoom, clientY: rect.top * zoom,
    //     width: rect.width * zoom, height: rect.height * zoom }); (:96-101)
    dispatch(
        "ZenContentHandler:RecordLinkClickData",
        RecordLinkClickDataPayload {
            client_x: rect.left * zoom,
            client_y: rect.top * zoom,
            width: rect.width * zoom,
            height: rect.height * zoom,
        },
    );
}

/// Clean-room port: Resolve the click target from the event
/// (`getTargetFromEvent`,
/// `src/zen/common/actors/ZenContentHandlerChild.sys.mjs:110-118`, Q0702 —
/// size 10). QUIRKS (probe b408_probe.js T1-T7): (1) the host import
/// `lazy.BrowserUtils.hrefAndLinkNodeForClickEvent(event)` is opaque — the
/// triple arrives host-resolved (fact-in); (2) the return REPACKS into a
/// fresh `{href, node, principal}` object (the link_data Q0708 precedent —
/// destructure/repack without reading members); (3) a short resolved array
/// leaves `node`/`principal` undefined (JS array destructuring); extra
/// elements are ignored. The B408 ports never read `href`/`principal`
/// (on_mousedown destructures ONLY `node`) — they ride as opaque handles.
#[must_use]
pub fn get_target_from_event(input: ClickTarget) -> ClickTarget {
    // JS: let [href, node, principal] =
    //     lazy.BrowserUtils.hrefAndLinkNodeForClickEvent(event); (:112-113)
    // JS: return { href, node, principal }; (:114-118)
    ClickTarget {
        href: input.href,
        node: input.node,
        principal: input.principal,
    }
}

/// Clean-room port: The mousedown link-record handler (`on_mousedown`,
/// `src/zen/common/actors/ZenContentHandlerChild.sys.mjs:141-152`, Q0704 —
/// size 12). QUIRKS (probe b408_probe.js D1-D8): (1) the triple is
/// destructured for `node` ONLY — `href`/`principal` are IGNORED (:142);
/// (2) the record fires REGARDLESS of glance activation (:143-147 comment
/// — the data is sent here because the rect/target is unknown at the
/// glance-open decision); (3) the state writes (:150-151) are
/// UNCONDITIONAL — they follow the (possibly early-returning) callee; (4)
/// a nullish target with a truthy node makes the callee THROW at :87 (host
/// contract: event.target is an Element — unreachable). Both internal calls
/// are direct same-module ports (get_target_from_event Q0702 +
/// send_click_data_to_parent Q0701 — the B406 toggle precedent for
/// DONE-neighbours).
pub fn on_mousedown(
    facts: MouseDownFacts,
    state: &mut MouseDownState,
    dispatch: impl FnOnce(&'static str, RecordLinkClickDataPayload),
) {
    // JS: const { node } = this.#getTargetFromEvent(event); (:142)
    let target = get_target_from_event(facts.resolved);
    // JS: this.#sendClickDataToParent(node, event.target); (:148)
    send_click_data_to_parent(target.node, facts.target, facts.zoom, dispatch);
    // JS: this.#mouseDownX = event.clientX; (:150)
    // JS: this.#mouseDownY = event.clientY; (:151)
    state.x = Some(facts.client_x);
    state.y = Some(facts.client_y);
}

/// Clean-room port: The Escape glance-close handler (`on_keydown`,
/// `src/zen/common/actors/ZenContentHandlerChild.sys.mjs:188-197`, Q0706 —
/// size 10; the queue `dom=yes` flag lies systematically — body triage:
/// the only DOM read is the `activeElement !== body` IDENTITY comparison,
/// host-side per the B303 precedent). QUIRKS (probe b408_probe.js K1-K8):
/// (1) the gate is `defaultPrevented || key !== "Escape"` — STRICT
/// equality (case-sensitive: "escape"/"ESCAPE" do NOT fire); (2)
/// `hasFocused` rides VERBATIM (the host-extracted identity answer); (3)
/// the message name rides VERBATIM.
pub fn on_keydown(
    default_prevented: bool,
    key: &str,
    has_focused: bool,
    dispatch: impl FnOnce(&'static str, CloseGlancePayload),
) {
    // JS: if (event.defaultPrevented || event.key !== "Escape") { return; }
    //     (:189-191)
    if default_prevented || key != "Escape" {
        return;
    }
    // JS: this.sendAsyncMessage("ZenContentHandler:CloseGlance", {
    //     hasFocused: this.contentWindow.document.activeElement !==
    //         this.contentWindow.document.body }); (:192-196)
    dispatch(
        "ZenContentHandler:CloseGlance",
        CloseGlancePayload { has_focused },
    );
}
