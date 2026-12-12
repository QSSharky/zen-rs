// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
#[derive(Default)]
pub struct ZenMediaCard;

impl ZenMediaCard {
    pub fn new() -> Self {
        Self
    }

    pub fn format_seconds_to_time(&self, seconds: f64) -> String {
        let mins = (seconds / 60.0).floor() as i32;
        let secs = (seconds % 60.0).round() as i32;
        format!("{:02}:{:02}", mins, secs)
    }
}

/// Clean-room `isSharing` getter (`isSharing`,
/// `ZenMediaController.sys.mjs:80-82`, Q1899).
///
/// Original observation:
/// ```js
/// get isSharing() {
///     return !this.controller;
/// }
/// ```
/// A public getter on `ZenMediaCard` (`:23`) negating the controller
/// field — the field is assigned once, at the constructor (`:35`
/// `this.controller = controller;`), domain: a `MediaController`
/// object or `undefined`/`null`. The controller is a host object
/// (unported media/DOM dependency) — the field enters the port as
/// an opaque presence handle (`Option<u64>`, the
/// `EmojiPickerState`/`DownloadStringArgs` precedent); the unit owns
/// ONLY the presence→bool transition: absent → `true` (sharing),
/// present → `false`. Observed consumers: `:85` `shouldBeVisible`
/// (`if (this.isSharing) { return true; }`), `:312`, `:526`
/// `card.isSharing` (external read), `:564` `card.isSharing &&
/// card.browser.browserId === browser.browserId` (the
/// `MediaDeviceCard.is_sharing` field port models the same fact as
/// data). Quirk (recorded, not fixed): JS `!x` coerces truthiness —
/// the port models presence/absence only; a falsy non-object
/// controller value is unobservable at this position (the
/// constructor assigns object or nullish). Family ×1 (measured: one
/// distinct position, rows in both queue tables). Queue note: the
/// dead-tree draft `src/zen/tests/media_tests.rs`
/// (`test_media_card_is_sharing`, not compiled — `src/zen/mod.rs`
/// declares no `tests` module) expected the same None→true
/// semantic; the live carrier `ZenMediaCard` (AS-IS unit struct)
/// stays untouched — projection pattern per the Q1762/`get_folder`
/// getter ports.
#[must_use]
pub fn is_sharing(controller: Option<u64>) -> bool {
    controller.is_none()
}

/// Clean-room port of the position-state listener adapter
/// (`#onPositionstateChange`, `ZenMediaController.sys.mjs:134-136`,
/// Q1902).
///
/// Original observation: a single delegation — the adapter calls
/// `this.updatePositionState(event);` and nothing else. No JSDoc at
/// the position. Registered in the `#controllerListeners` map at
/// `:50` (`positionstatechange: this.#onPositionstateChange.bind(this)`),
/// attached through the `controller.addEventListener` loop
/// (`:57-60`); the registration site is the sole consumer (measured:
/// family x1).
///
/// Seam: an opaque `impl FnOnce(u64)` stand-in for
/// `updatePositionState` (Q1915, `:246`, pending — a 6-line body with
/// its own DOM reads); the DOM event is an unported host object — it
/// enters the port as an opaque handle (`u64`, the
/// `EmojiPickerState`/`DownloadStringArgs`/`is_sharing`
/// controller-handle precedent); no event type fabricated. The
/// contract pins exactly one seam call per invocation and the same
/// handle passing through unchanged.
pub fn on_positionstate_change(event: u64, update_position_state: impl FnOnce(u64)) {
    update_position_state(event);
}

/// Clean-room port of the supported-keys listener adapter
/// (`#onSupportedKeysChange`, `ZenMediaController.sys.mjs:143-145`,
/// Q1904).
///
/// Original observation: a single delegation — the adapter calls
/// `this.updateSupportedKeys();` and nothing else. No JSDoc at the
/// position. Registered in the `#controllerListeners` map at `:52`
/// (`supportedkeyschange: this.#onSupportedKeysChange.bind(this)`),
/// attached through the `controller.addEventListener` loop
/// (`:57-60`); the registration site is the sole consumer (measured:
/// family x1).
///
/// Seam: an opaque `impl FnOnce()` stand-in for `updateSupportedKeys`
/// (Q1914, `:239`, pending); no arguments fabricated — the original
/// adapter takes none. The contract pins exactly one seam call per
/// invocation, mirroring the Q1769 `on_view_close` adapter precedent
/// (`little_window/chrome.rs:45`).
pub fn on_supported_keys_change(update_supported_keys: impl FnOnce()) {
    update_supported_keys();
}

/// Clean-room port of the deactivated listener adapter
/// (`#onDeactivated`, `ZenMediaController.sys.mjs:152-154`, Q1906).
///
/// Original observation: a single delegation — the adapter calls
/// `this.destroy();` and nothing else. No JSDoc at the position.
/// Registered in the `#controllerListeners` map at `:54`
/// (`deactivated: this.#onDeactivated.bind(this)`), attached through
/// the `controller.addEventListener` loop (`:57-60`); the
/// registration site is the sole consumer at this position.
///
/// Seam: an opaque `impl FnOnce()` stand-in for `destroy()` (Q1932,
/// `:443`): the queue marks Q1932 DONE, but its port lives under
/// `settings/lib.rs:48` — a different carrier (canonical-name
/// mapping; equivalence NOT verified there), so no cross-carrier
/// wiring; the seam stays opaque per the carrier rule.
///
/// Family x2 divergent: the sister position Q1803
/// (`ZenLittleWindowChrome.mjs:451`, consumer `:74`
/// `setTimeout(() => this.#onDeactivated(), 0)`) has a completely
/// different body (an `#isActive` guard + focus work); the canonical
/// name belongs to the queue head Q1906 (rank 3 vs 593) — the audit
/// flips rows by canonical name, and the sister takes a
/// module-prefixed name when ported.
pub fn on_deactivated(destroy: impl FnOnce()) {
    destroy();
}

/// Clean-room port of the visibility refresher
/// (`refreshVisibility`, `ZenMediaController.sys.mjs:164-166`,
/// Q1908).
///
/// Original observation: a single delegation —
/// `this.setHidden(!this.shouldBeVisible);` — and nothing else. No
/// JSDoc at the position. `shouldBeVisible` (Q1900, `:84`, pending)
/// is an opaque input; `setHidden` (Q1909, `:168`, pending) is the
/// opaque seam. Consumers (measured): `:161` (inside
/// `#onPipModeChange`), `:211` (inside `onTabSelect`'s 500 ms
/// reappear timeout), `:530`/`:693` (controller-side
/// `card.refreshVisibility()`).
///
/// Seam: `set_hidden` receives the exact negation of the input; the
/// `!` is this function's own body, not a seam responsibility.
pub fn refresh_visibility(should_be_visible: bool, set_hidden: impl FnOnce(bool)) {
    set_hidden(!should_be_visible);
}

/// Clean-room port of the mute-state updater (`updateMuteState`,
/// `ZenMediaController.sys.mjs:307-309`, Q1918).
///
/// Original observation: a single statement —
/// `this.element.toggleAttribute("muted", this.browser.audioMuted);`
/// — and nothing else. No JSDoc at the position. `element` is the
/// card's DOM node: an opaque u64 handle per the `is_sharing`
/// precedent; `this.browser.audioMuted` is the opaque `audio_muted`
/// input. Consumers (measured): `:77` (constructor tail, after
/// `updatePipButton`), `:341` (inside `onMute`), `:544`
/// (controller `onAudioPlaybackStopped`, over all cards).
///
/// Seam: `toggle_attribute` stands in for `element.toggleAttribute`
/// (DOM, unported); the verbatim body literal `"muted"` stays in this
/// body, not in the seam. The `&str`-in-seam precedent is
/// `compact_mode/sidebar.rs:155`.
pub fn update_mute_state(
    element: u64,
    audio_muted: bool,
    toggle_attribute: impl FnOnce(u64, &str, bool),
) {
    toggle_attribute(element, "muted", audio_muted);
}

/// Clean-room port of the front-card getter (`frontCard`,
/// `ZenMediaController.sys.mjs:548-550`, Q1936).
///
/// Original observation: `this.#orderedCards.find(card =>
/// !card.element.hidden) ?? null;` — the first non-hidden card in
/// stack order, or null. No JSDoc at the position. The stack order
/// belongs to the private `#orderedCards` getter (Q1937, `:552`,
/// pending: newest card first —
/// `Array.from(this.#cards.values()).reverse()`), so the ordered
/// slice enters as an input; the port does not fabricate ordering.
/// Consumers (measured): the sole production read is `:792`
/// (`showMediaControls`: null re-hides the bar, otherwise its height
/// is measured); test-side reads at `zen/tests/media/head.js:67` and
/// `zen/tests/media/browser_media_sharing_two_tabs.js:97`.
///
/// Seam: `is_hidden` stands in for `card.element.hidden`, called per
/// card in slice order — an `impl Fn`, not `FnOnce`, because the
/// original `find` may call the predicate once per card. `None`
/// models the `?? null`.
#[must_use]
pub fn front_card(front_to_back: &[u64], is_hidden: impl Fn(u64) -> bool) -> Option<u64> {
    front_to_back
        .iter()
        .copied()
        .find(|&element| !is_hidden(element))
}

/// Clean-room port of the private has-visible-cards getter
/// (`#hasVisibleCards`, `ZenMediaController.sys.mjs:557-559`, Q1938).
///
/// Original observation: `Array.from(this.#cards.values()).some(card =>
/// !card.element.hidden);` — true when at least one card is not hidden.
/// Unlike the ordered-cards getter (Q1937, `:552`), there is no
/// `.reverse()`: the scan runs in map insertion order, but `some`
/// short-circuits on the first non-hidden card, so the order cannot
/// change the boolean result. Consumers (measured): `:748` inside
/// `#refreshToolbarVisibility` (visible → showMediaControls, else
/// hideMediaControls) and `:772` inside the hide-animation completion
/// (a re-appeared card reveals the bar again instead of hiding it for
/// good).
///
/// Seam: `is_hidden` stands in for `card.element.hidden`, called per
/// card — an `impl Fn`, not `FnOnce`, because the original `some` may
/// call the predicate once per card until the first true.
#[must_use]
pub fn has_visible_cards(cards: &[u64], is_hidden: impl Fn(u64) -> bool) -> bool {
    cards.iter().any(|&element| !is_hidden(element))
}
