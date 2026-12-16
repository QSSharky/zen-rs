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

    /// Clean-room `formatSecondsToTime`. Original
    /// `src/zen/media/ZenMediaController.sys.mjs:290-304` (Q1917).
    /// RE-PORT (B107): the initial-import simplification (padded
    /// mm:ss only) was a FALSE-DONE — it missed the falsy/NaN guard
    /// ("0:00"), the `Math.ceil` + `Math.max(0)` normalisation, the
    /// hours branch (`h:mm:ss`) and the UNPADDED minutes (probe P5:
    /// "1:40"/"0:00"/"1:01:01" vs the old "01:40"/"00:00"/"61:01").
    /// Degenerate formatting diverges host-side at absurd inputs
    /// ("inf" vs JS "Infinity" — recorded, not chased: media-domain
    /// nonsense).
    pub fn format_seconds_to_time(&self, seconds: f64) -> String {
        // JS: if (!seconds || isNaN(seconds)) {
        //     return "0:00";
        // } — the falsy NUMBER domain is ±0 (NaN via the second
        // condition; the JS order quirk — `!seconds` already catches
        // NaN — is unobservable for a numeric parameter).
        if seconds == 0.0 || seconds.is_nan() {
            return "0:00".to_string();
        }
        // JS: const totalSeconds = Math.max(0, Math.ceil(seconds)); —
        // Math.max PREFERS +0 over -0 (the Rust `f64::max` returns
        // self on equality — `-0.0.max(0.0)` = -0.0, a divergence:
        // the probe P3d "-0:-0" witness). The JS NaN-propagation of
        // Math.max is mirrored too.
        let ce = seconds.ceil();
        let total_seconds = if ce.is_nan() || ce > 0.0 { ce } else { 0.0 };
        // JS: const hours = Math.floor(totalSeconds / 3600);
        let hours = (total_seconds / 3600.0).floor();
        // JS: const minutes = Math.floor((totalSeconds % 3600) / 60).toString();
        let minutes = ((total_seconds % 3600.0) / 60.0).floor().to_string();
        // JS: const secs = (totalSeconds % 60).toString();
        let secs = (total_seconds % 60.0).floor().to_string();
        // JS: if (hours > 0) {
        //     return `${hours}:${minutes.padStart(2, "0")}:${secs.padStart(2, "0")}`;
        // }
        if hours > 0.0 {
            return format!("{}:{:0>2}:{:0>2}", hours, minutes, secs);
        }
        // JS: return `${minutes}:${secs.padStart(2, "0")}`;
        format!("{}:{:0>2}", minutes, secs)
    }
}

/// Clean-room `isSharing` getter (`isSharing`, `ZenMediaController.sys.mjs:80-82`, Q1899)
/// details: archive/FUNCTIONS_modules_B045.md.
#[must_use]
pub fn is_sharing(controller: Option<u64>) -> bool {
    controller.is_none()
}

/// Clean-room port of the position-state listener adapter (`onPositionstateChange`, `ZenMediaController.sys.mjs:134-136` (Q1902,Q1915)
/// details: archive/FUNCTIONS_modules_B049.md.
pub fn on_positionstate_change(event: u64, update_position_state: impl FnOnce(u64)) {
    update_position_state(event);
}

/// Clean-room port of the supported-keys listener adapter (`onSupportedKeysChange`, `ZenMediaController.sys.mjs:143-145` (Q1769,Q1904,Q1914)
/// details: archive/FUNCTIONS_modules_B045.md.
pub fn on_supported_keys_change(update_supported_keys: impl FnOnce()) {
    update_supported_keys();
}

/// Clean-room port of the deactivated listener adapter (`onDeactivated`, `ZenMediaController.sys.mjs:152-154`, Q1906)
/// details: archive/FUNCTIONS_modules_B047.md.
pub fn on_deactivated(destroy: impl FnOnce()) {
    destroy();
}

/// Clean-room port of the visibility refresher (`refreshVisibility`, `ZenMediaController.sys.mjs:164-166` (Q1900,Q1908,Q1909)
/// details: archive/FUNCTIONS_modules_B050.md.
pub fn refresh_visibility(should_be_visible: bool, set_hidden: impl FnOnce(bool)) {
    set_hidden(!should_be_visible);
}

/// Clean-room port of the mute-state updater (`updateMuteState`, `ZenMediaController.sys.mjs:307-309`, Q1918)
/// details: archive/FUNCTIONS_modules_B050.md.
pub fn update_mute_state(
    element: u64,
    audio_muted: bool,
    toggle_attribute: impl FnOnce(u64, &str, bool),
) {
    toggle_attribute(element, "muted", audio_muted);
}

/// Clean-room port of the front-card getter (`frontCard`, `ZenMediaController.sys.mjs:548-550`, Q1936)
/// details: archive/FUNCTIONS_modules_B050.md.
#[must_use]
pub fn front_card(front_to_back: &[u64], is_hidden: impl Fn(u64) -> bool) -> Option<u64> {
    front_to_back
        .iter()
        .copied()
        .find(|&element| !is_hidden(element))
}

/// Clean-room port of the private has-visible-cards getter (`hasVisibleCards`, `ZenMediaController.sys.mjs:557-559`, Q1938)
/// details: archive/FUNCTIONS_modules_B051.md.
#[must_use]
pub fn has_visible_cards(cards: &[u64], is_hidden: impl Fn(u64) -> bool) -> bool {
    cards.iter().any(|&element| !is_hidden(element))
}

/// Clean-room `onToggle`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:345-351` (Q1922). The
/// controller is the `Option<u64>` handle (the `isSharing` precedent);
/// the state read and the two operations are member-seams. The
/// NULLISH mirror (probe P1c): `?.isPlaying` is undefined (falsy) →
/// the else branch's `?.play()` is a NO-OP — the None arm does
/// NOTHING (the `?.` short-circuit covers both branches). The
/// `"user"` pause source is VERBATIM.
pub fn on_toggle(
    controller: Option<u64>,
    is_playing: impl FnOnce(u64) -> bool,
    pause: impl FnOnce(u64, &str),
    play: impl FnOnce(u64),
) {
    // JS: if (this.controller?.isPlaying) {
    match controller {
        // JS: this.controller.pause("user");
        Some(c) if is_playing(c) => pause(c, "user"),
        // JS: } else { this.controller?.play(); } — the nullish case
        // already left the match (probe P1c).
        Some(c) => play(c),
        // JS: a NULLISH controller → both `?.` branches no-op.
        None => {}
    }
}

/// Clean-room `onPlayPrev`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:353-357` (Q1923). The
/// `"previoustrack"` key literal is VERBATIM; the keys read + the
/// operation are member-seams. The NULLISH mirror (probe P2c): the
/// `?.` chain short-circuits BEFORE the keys read — the None arm
/// never calls the read seam.
pub fn on_play_prev(
    controller: Option<u64>,
    supported_keys: impl FnOnce(u64) -> Vec<String>,
    prev_track: impl FnOnce(u64),
) {
    // JS: if (this.controller?.supportedKeys.includes("previoustrack")) {
    if let Some(c) = controller {
        if supported_keys(c).iter().any(|k| k == "previoustrack") {
            // JS: this.controller.prevTrack();
            prev_track(c);
        }
    }
}

/// Clean-room `onPlayNext`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:359-363` (Q1924). The
/// `"nexttrack"` key literal is VERBATIM; the prev/next pair differs
/// ONLY in the key + the operation (probe P3).
pub fn on_play_next(
    controller: Option<u64>,
    supported_keys: impl FnOnce(u64) -> Vec<String>,
    next_track: impl FnOnce(u64),
) {
    // JS: if (this.controller?.supportedKeys.includes("nexttrack")) {
    if let Some(c) = controller {
        if supported_keys(c).iter().any(|k| k == "nexttrack") {
            // JS: this.controller.nextTrack();
            next_track(c);
        }
    }
}

/// Clean-room `onSeekDrag`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:365-369` (Q1925). The
/// pause is UNCONDITIONAL (NO supportedKeys guard — unlike
/// `onSeekComplete`; probe P4a/P4b); the nullish controller makes the
/// pause a NO-OP, yet the textContent write STILL fires (P4b). The
/// event value arrives as a data parameter (the media-module DOM
/// convention: the caller reads `event.target.value`); the format
/// seam mirrors the same-class `this.formatSecondsToTime` call (the
/// receiver is unavailable to the free-function port — the caller
/// wires the B107-fixed `ZenMediaCard::format_seconds_to_time`; the
/// family integration pins it in the tests).
pub fn on_seek_drag(
    controller: Option<u64>,
    pause: impl FnOnce(u64, &str),
    event_value: f64,
    duration: f64,
    current_time_el: u64,
    format_seconds: impl FnOnce(f64) -> String,
    set_text_content: impl FnOnce(u64, String),
) {
    // JS: this.controller?.pause("user"); — unconditional.
    if let Some(c) = controller {
        pause(c, "user");
    }
    // JS: const newTime = (event.target.value / 100) * this.duration;
    let new_time = (event_value / 100.0) * duration;
    // JS: this.currentTimeEl.textContent = this.formatSecondsToTime(newTime);
    set_text_content(current_time_el, format_seconds(new_time));
}

/// Clean-room `onSeekComplete`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:371-377` (Q1926). The
/// position is computed BEFORE the guard (pure arithmetic — the order
/// mirrors; the NaN witness pins the computation happened: a NaN
/// duration flows INTO seek_to). The `"seekto"` key literal is
/// VERBATIM; BOTH calls (seekTo + play) are INSIDE the guard (probe
/// P5a — the pair fires together; P5b/P5c — neither fires).
pub fn on_seek_complete(
    controller: Option<u64>,
    event_value: f64,
    duration: f64,
    supported_keys: impl FnOnce(u64) -> Vec<String>,
    seek_to: impl FnOnce(u64, f64),
    play: impl FnOnce(u64),
) {
    // JS: const newPosition = (event.target.value / 100) * this.duration;
    let new_position = (event_value / 100.0) * duration;
    // JS: if (this.controller?.supportedKeys.includes("seekto")) {
    if let Some(c) = controller {
        if supported_keys(c).iter().any(|k| k == "seekto") {
            // JS: this.controller.seekTo(newPosition);
            seek_to(c, new_position);
            // JS: this.controller.play();
            play(c);
        }
    }
}

/// Clean-room `onAudioPlaybackStopped`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:542-546` (Q1935): the
/// controller-level mute-state sweep — every card in the collection
/// gets `updateMuteState()`. The cards are the `u64` handles
/// (front_card/has_visible_cards convention); the per-card operation
/// is a member-seam (`impl Fn` — called per card). The iteration
/// order is the collection's insertion order (probe P1a); the empty
/// collection is a no-op (P1b).
pub fn on_audio_playback_stopped(cards: &[u64], update_mute_state: impl Fn(u64)) {
    // JS: for (const card of this.#cards.values()) {
    //         card.updateMuteState();
    //     }
    for &card in cards {
        update_mute_state(card);
    }
}

/// Clean-room `orderedCards` (the private getter,
/// `ZenMediaController.sys.mjs:552-555`, Q1937): the newest-first
/// stack order — `Array.from(this.#cards.values()).reverse()`. The
/// parameter carries the Map insertion order (oldest first); the
/// result is the REVERSED copy (the original mutates the `Array.from`
/// copy, never the Map — probe P2b). Probe P2: [1,2,3]→[3,2,1],
/// empty→[], single unchanged.
#[must_use]
pub fn ordered_cards(oldest_first: &[u64]) -> Vec<u64> {
    // JS: return Array.from(this.#cards.values()).reverse();
    // (the comment at :553: "Newest media sits at the front of the stack")
    let mut ordered = oldest_first.to_vec();
    ordered.reverse();
    ordered
}

/// Clean-room `sharingCardForBrowser` (the private method,
/// `ZenMediaController.sys.mjs:561-567`, Q1939): the first sharing
/// card whose browser id matches, else `null` (the `?? null` →
/// `None`). The `&&` SHORT-CIRCUITS: a non-sharing card never reaches
/// the browser-id read (the seam-call counters pin it — the JS `&&`
/// mirrors). Probe P3: first-match wins among several sharing cards.
#[must_use]
pub fn sharing_card_for_browser(
    cards: &[u64],
    browser_id: u64,
    is_sharing: impl Fn(u64) -> bool,
    card_browser_id: impl Fn(u64) -> u64,
) -> Option<u64> {
    // JS: return (
    //       Array.from(this.#cards.values()).find(
    //         card => card.isSharing && card.browser.browserId === browser.browserId
    //       ) ?? null
    //     );
    cards
        .iter()
        .copied()
        .find(|&card| is_sharing(card) && card_browser_id(card) == browser_id)
}

/// Clean-room `cardForBrowser` (the private method,
/// `ZenMediaController.sys.mjs:569-575`, Q1940): the first card whose
/// browser id matches, else `null`. The sharing-card twin MINUS the
/// `isSharing` predicate (probe P4).
#[must_use]
pub fn card_for_browser(
    cards: &[u64],
    browser_id: u64,
    card_browser_id: impl Fn(u64) -> u64,
) -> Option<u64> {
    // JS: return (
    //       Array.from(this.#cards.values()).find(
    //         card => card.browser.browserId === browser.browserId
    //       ) ?? null
    //     );
    cards
        .iter()
        .copied()
        .find(|&card| card_browser_id(card) == browser_id)
}

/// Clean-room `uninit`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:646-652` (Q1945): the
/// per-card teardown+remove interleaving (probe P5a: teardown:1,
/// remove:1, teardown:2, remove:2 — per card, in order) followed by
/// the UNCONDITIONAL collection clear (P5c: the clear runs even for
/// the empty collection — the seam fires exactly once).
pub fn uninit(
    cards: &[u64],
    teardown: impl Fn(u64),
    remove_element: impl Fn(u64),
    clear: impl FnOnce(),
) {
    // JS: for (const card of this.#cards.values()) {
    //         card.teardown();
    //         card.element.remove();
    //     }
    for &card in cards {
        teardown(card);
        remove_element(card);
    }
    // JS: this.#cards.clear();
    clear();
}

/// Clean-room `closeAllCards`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:654-658` (Q1946): the
/// destroy sweep in insertion order (probe P6a). The `Array.from`
/// SNAPSHOT in the original protects against mid-loop mutation (P6c:
/// a destroy that deletes from the Map still visits every snapshot
/// card) — the slice input is inherently a snapshot; the quirk is
/// recorded, the behaviour mirrored.
pub fn close_all_cards(cards: &[u64], destroy: impl Fn(u64)) {
    // JS: for (const card of Array.from(this.#cards.values())) {
    //         card.destroy();
    //     }
    for &card in cards {
        destroy(card);
    }
}

/// Clean-room `shouldBeVisible` getter (Q1900): the card-visibility
/// predicate consumed by `refresh_visibility` (Q1908: setHidden(!sbv)).
/// Original `src/zen/media/ZenMediaController.sys.mjs:84-94`. The
/// GUARD ORDER matters (probe P1a): the sharing branch returns FIRST —
/// the PIP/fullscreen read NEVER happens for a sharing card (in JS the
/// controller is undefined there; the guard order is what protects the
/// property access). Then the PIP/fullscreen branch forces false;
/// otherwise the card is visible when its OWN tab is NOT the selected
/// one (browser-id inequality). Probe P1: sharing→true (pip unread),
/// pip→false, differing ids→true, equal ids→false.
#[must_use]
pub fn should_be_visible(
    is_sharing: bool,
    pip_or_fullscreen: bool,
    selected_browser_id: u64,
    browser_id: u64,
) -> bool {
    // JS: if (this.isSharing) { return true; }
    if is_sharing {
        return true;
    }
    // JS: if (this.controller.isBeingUsedInPIPModeOrFullscreen) {
    //         return false;
    //     }
    if pip_or_fullscreen {
        return false;
    }
    // JS: return this.window.gBrowser.selectedBrowser.browserId !==
    //         this.browser.browserId;
    selected_browser_id != browser_id
}

/// Clean-room `onPlaybackstateChange` (Q1903): the playback-state
/// class toggle + position refresh. Original
/// `src/zen/media/ZenMediaController.sys.mjs:138-141`. `classList.toggle`
/// with a force argument: force=true ADDS the class, force=false REMOVES
/// it (probe P2b) — the seam receives the raw force value; the
/// `updatePosition` leg fires UNCONDITIONALLY afterwards (P2c — no
/// early return).
pub fn on_playbackstate_change(
    is_playing: bool,
    toggle_playing_class: impl FnOnce(bool),
    update_position: impl FnOnce(),
) {
    // JS: this.element.classList.toggle("playing", this.controller.isPlaying);
    toggle_playing_class(is_playing);
    // JS: this.updatePosition();
    update_position();
}

/// Clean-room `onMetadataChange` (Q1905): the metadata-change adapter —
/// TWO fixed-order legs. Original
/// `src/zen/media/ZenMediaController.sys.mjs:147-150`. Probe P3:
/// updateMetadata FIRST, updatePipButton SECOND; each seam fires
/// exactly once per call.
pub fn on_metadata_change(update_metadata: impl FnOnce(), update_pip_button: impl FnOnce()) {
    // JS: this.updateMetadata();
    update_metadata();
    // JS: this.updatePipButton();
    update_pip_button();
}

/// Clean-room `onPipModeChange` (Q1907): the PIP-mode attribute toggle +
/// visibility refresh. Original `src/zen/media/ZenMediaController.sys.mjs:156-162`.
/// `toggleAttribute` with a force argument: force=true ADDS the
/// attribute, force=false REMOVES it (probe P4b) — the seam receives
/// the raw force value; `refresh_visibility` fires UNCONDITIONALLY
/// afterwards (the family seam — Q1908 consumes `should_be_visible`).
pub fn on_pip_mode_change(
    pip_or_fullscreen: bool,
    toggle_pip_attribute: impl FnOnce(bool),
    refresh_visibility: impl FnOnce(),
) {
    // JS: this.element.toggleAttribute(
    //         "pip",
    //         this.controller.isBeingUsedInPIPModeOrFullscreen
    //     );
    toggle_pip_attribute(pip_or_fullscreen);
    // JS: this.refreshVisibility();
    refresh_visibility();
}

/// Clean-room `onPip`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:379-383` (Q1927): the
/// PictureInPicture actor message — the `"PictureInPicture:KeyToggle"`
/// literal is VERBATIM (probe P1a: exactly one send per call); the
/// actor handle is the caller's, the message is the function's
/// identity (the seam receives it for pinning).
pub fn on_pip(send_message: impl FnOnce(&str)) {
    // JS: this.browser.browsingContext.currentWindowGlobal
    //         .getActor("PictureInPictureLauncher")
    //         .sendAsyncMessage("PictureInPicture:KeyToggle");
    send_message("PictureInPicture:KeyToggle");
}

/// Clean-room `onMicrophoneMuteToggle`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:385-394` (Q1928): the
/// ternary maps the CURRENT attribute state to the OPPOSITE
/// action (muted → `"webrtc:UnmuteMicrophone"`, unmuted →
/// `"webrtc:MuteMicrophone"` — probe P2a/P2b; both literals
/// VERBATIM); the send precedes the attribute toggle, which is a
/// TOGGLE (no force — flip) and fires UNCONDITIONALLY (P2c).
pub fn on_microphone_mute_toggle(
    has_mic_muted: impl FnOnce() -> bool,
    send_message: impl FnOnce(&str),
    toggle_mic_attribute: impl FnOnce(),
) {
    // JS: const shouldMute = this.element.hasAttribute("mic-muted")
    //         ? "webrtc:UnmuteMicrophone"
    //         : "webrtc:MuteMicrophone";
    let should_mute = if has_mic_muted() {
        "webrtc:UnmuteMicrophone"
    } else {
        "webrtc:MuteMicrophone"
    };
    // JS: ...getActor("WebRTC").sendAsyncMessage(shouldMute);
    send_message(should_mute);
    // JS: this.element.toggleAttribute("mic-muted"); — flip, no force.
    toggle_mic_attribute();
}

/// Clean-room `onCameraMuteToggle`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:396-405` (Q1929): the
/// microphone twin — differs ONLY in the attribute (`"camera-muted"`)
/// and the two literals (`"webrtc:UnmuteCamera"` / `"webrtc:MuteCamera"`,
/// probe P3; VERBATIM); same ternary shape, same send-then-toggle
/// order.
pub fn on_camera_mute_toggle(
    has_camera_muted: impl FnOnce() -> bool,
    send_message: impl FnOnce(&str),
    toggle_camera_attribute: impl FnOnce(),
) {
    // JS: const shouldMute = this.element.hasAttribute("camera-muted")
    //         ? "webrtc:UnmuteCamera"
    //         : "webrtc:MuteCamera";
    let should_mute = if has_camera_muted() {
        "webrtc:UnmuteCamera"
    } else {
        "webrtc:MuteCamera"
    };
    // JS: ...getActor("WebRTC").sendAsyncMessage(shouldMute);
    send_message(should_mute);
    // JS: this.element.toggleAttribute("camera-muted"); — flip, no force.
    toggle_camera_attribute();
}

/// Clean-room `onClose`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:407-418` (Q1930): the
/// controller branch pauses with the VERBATIM `"user"` source and
/// sends NOTHING; the sharing (no-controller) branch sends the TWO
/// unmute messages in FIXED order (mic FIRST, camera SECOND — probe
/// P4d; VERBATIM) and pauses NOTHING. `this.destroy()` fires
/// UNCONDITIONALLY after the branch (P4c) — the card always dies.
/// The TWO unmute messages share ONE WebRTC actor in the original —
/// the seam is a multi-callable `Fn` (the E0382 mirror of the
/// single-actor chain).
pub fn on_close(
    controller: Option<u64>,
    pause: impl FnOnce(u64, &str),
    send_webrtc_message: impl Fn(&str),
    destroy: impl FnOnce(),
) {
    // JS: if (this.controller) { this.controller.pause("user"); }
    //     else { ... }
    match controller {
        // JS: this.controller.pause("user");
        Some(c) => pause(c, "user"),
        // JS: const webRTC = ...getActor("WebRTC");
        //     webRTC.sendAsyncMessage("webrtc:UnmuteMicrophone");
        //     webRTC.sendAsyncMessage("webrtc:UnmuteCamera");
        None => {
            send_webrtc_message("webrtc:UnmuteMicrophone");
            send_webrtc_message("webrtc:UnmuteCamera");
        }
    }
    // JS: this.destroy(); — unconditional (probe P4c).
    destroy();
}

/// Clean-room `updatePositionState`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:246-251` (Q1915): the
/// position-state field updater — THREE field writes in FIXED order
/// (position, duration, playbackRate — probe P1a) followed by the
/// UNCONDITIONAL `updatePosition()` (P1c). The fields are card state
/// (host-side); each write is a seam so the order + the field mapping
/// are pinnable. The Q1902 adapter feeds this updater (P6a: the event
/// path).
pub fn update_position_state(
    position: f64,
    duration: f64,
    playback_rate: f64,
    set_position: impl FnOnce(f64),
    set_duration: impl FnOnce(f64),
    set_playback_rate: impl FnOnce(f64),
    update_position: impl FnOnce(),
) {
    // JS: this.position = positionState.position;
    set_position(position);
    // JS: this.duration = positionState.duration;
    set_duration(duration);
    // JS: this.playbackRate = positionState.playbackRate;
    set_playback_rate(playback_rate);
    // JS: this.updatePosition(); — unconditional (probe P1c).
    update_position();
}

/// Clean-room `onFocus`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:326-335` (Q1920): the
/// focus handler with a TWO-TIER guard — the controller branch
/// focuses directly and NEVER looks up the tab (probe P2a); the
/// sharing branch looks the tab up and switches ONLY when the lookup
/// found one (P2b/P2c — `if (tab)`).
pub fn on_focus(
    controller: Option<u64>,
    focus: impl FnOnce(u64),
    get_tab_for_browser: impl FnOnce() -> Option<u64>,
    switch_tab_if_needed: impl FnOnce(u64),
) {
    // JS: if (this.controller) { this.controller.focus(); }
    //     else { ... }
    match controller {
        // JS: this.controller.focus();
        Some(c) => focus(c),
        None => {
            // JS: const tab = this.window.gBrowser.getTabForBrowser(this.browser);
            //     if (tab) { this.window.gZenWorkspaces.switchTabIfNeeded(tab); }
            if let Some(tab) = get_tab_for_browser() {
                switch_tab_if_needed(tab);
            }
        }
    }
}

/// Clean-room `onMute`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:337-343` (Q1921): the
/// tab-lookup guard — BOTH operations fire ONLY when the lookup found
/// a tab (P3b: no tab → lookup only); the order is toggleMuteAudio
/// THEN updateMuteState (P3c — the source statement order).
pub fn on_mute(
    get_tab_for_browser: impl FnOnce() -> Option<u64>,
    toggle_mute_audio: impl FnOnce(u64),
    update_mute_state: impl FnOnce(),
) {
    // JS: const tab = this.window.gBrowser.getTabForBrowser(this.browser);
    //     if (tab) {
    //         tab.toggleMuteAudio();
    //         this.updateMuteState();
    //     }
    if let Some(tab) = get_tab_for_browser() {
        // JS: tab.toggleMuteAudio();
        toggle_mute_audio(tab);
        // JS: this.updateMuteState(); — the card method (Q1918 family).
        update_mute_state();
    }
}

/// Clean-room `onTabDiscardedOrClosed`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:633-644` (Q1944): the
/// linked-browser guard (no linkedBrowser → EARLY return, zero card
/// visits — probe P4a) + the destroy sweep. The sweep destroys ALL
/// matching cards (P4b: BOTH id-10 cards — NOT find-first like the
/// B110 card_for_browser family); the iteration is the
/// `Array.from` snapshot (insertion order).
pub fn on_tab_discarded_or_closed(
    linked_browser_id: Option<u64>,
    cards: &[u64],
    card_browser_id: impl Fn(u64) -> u64,
    destroy: impl Fn(u64),
) {
    // JS: const { linkedBrowser } = event.target;
    //     if (!linkedBrowser) { return; }
    let linked = match linked_browser_id {
        Some(id) => id,
        None => return,
    };
    // JS: for (const card of Array.from(this.#cards.values())) {
    //         if (card.browser.browserId === linkedBrowser.browserId) {
    //             card.destroy();
    //         }
    //     }
    for &card in cards {
        if card_browser_id(card) == linked {
            destroy(card);
        }
    }
}

/// Clean-room `refreshToolbarVisibility` (the private method,
/// `ZenMediaController.sys.mjs:747-753`, Q1954): the toolbar
/// visibility branch over the has-visible-cards predicate (Q1938
/// family — P6b twin): visible cards → showMediaControls, none →
/// hideMediaControls; EXACTLY ONE leg per call (probe P5c). Consumed
/// by onCardVisibilityChanged (Q1947 family).
pub fn refresh_toolbar_visibility(
    has_visible_cards: bool,
    show_media_controls: impl FnOnce(),
    hide_media_controls: impl FnOnce(),
) {
    // JS: if (this.#hasVisibleCards) { this.showMediaControls(); }
    //     else { this.hideMediaControls(); }
    if has_visible_cards {
        show_media_controls();
    } else {
        hide_media_controls();
    }
}

/// Clean-room `updateMetadata`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:216-222` (Q1911): the
/// metadata text updater — read the metadata, write title THEN
/// artist textContent (each with the `|| ""` FALSY fallback:
/// undefined/empty/null → "" — probe P1b-P1d), then the TWO tail
/// legs in FIXED order: updateIcon THEN updateLabelOverflows
/// (P1e). The metadata fields are Option<String> (JS undefined/
/// null → None); the fallback mapping is `unwrap_or_default`
/// (Some("") stays "" — the falsy result is identical).
pub fn update_metadata(
    get_metadata: impl FnOnce() -> (Option<String>, Option<String>),
    set_title_text: impl FnOnce(&str),
    set_artist_text: impl FnOnce(&str),
    update_icon: impl FnOnce(),
    update_label_overflows: impl FnOnce(),
) {
    // JS: const metadata = this.controller.getMetadata();
    let (title, artist) = get_metadata();
    // JS: this.titleEl.textContent = metadata.title || "";
    set_title_text(title.as_deref().unwrap_or(""));
    // JS: this.artistEl.textContent = metadata.artist || "";
    set_artist_text(artist.as_deref().unwrap_or(""));
    // JS: this.updateIcon();
    update_icon();
    // JS: this.updateLabelOverflows();
    update_label_overflows();
}

/// Clean-room `updateIcon`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:224-228` (Q1912): the
/// icon-URL picker + the list-style-image writer. `mIconURL ||
/// \`page-icon:${spec}\`` — the OWN icon wins when truthy (empty
/// string is FALSY → fallback — probe P2c); the fallback prefix
/// `"page-icon:"` is VERBATIM; the final value wraps the URL in
/// `url(...)` (the template literal at :227).
pub fn update_icon(
    m_icon_url: Option<&str>,
    current_uri_spec: &str,
    set_list_style_image: impl FnOnce(String),
) {
    // JS: const iconURL = this.browser.mIconURL ||
    //         `page-icon:${this.browser.currentURI.spec}`;
    let icon_url = match m_icon_url {
        Some(url) if !url.is_empty() => url.to_string(),
        // JS: the falsy fallback — the empty string included (P2c).
        // Template literal `page-icon:${spec}` — VERBATIM prefix.
        _ => format!("page-icon:{current_uri_spec}"),
    };
    // JS: this.focusButton.style.listStyleImage = `url(${iconURL})`;
    set_list_style_image(format!("url({icon_url})"));
}

/// Clean-room `updateLabelOverflows`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:230-237` (Q1913): the
/// per-label overflow recalc — for EACH label (the fixed
/// [titleEl, artistEl] pair; the caller passes the handles):
/// removeAttribute("overflow") FIRST (the :232 comment: "So we can
/// properly recalculate the overflow" — the removal precedes the
/// measurement), then the STRICT `>` comparison (equal widths do
/// NOT overflow — probe P1c), then the conditional
/// setAttribute("overflow", "") with the VERBATIM empty value.
pub fn update_label_overflows(
    labels: &[u64],
    remove_overflow: impl Fn(u64),
    scroll_width: impl Fn(u64) -> u64,
    parent_client_width: impl Fn(u64) -> u64,
    set_overflow: impl Fn(u64, &str),
) {
    // JS: for (const label of [this.titleEl, this.artistEl]) {
    for &label in labels {
        // JS: label.removeAttribute("overflow");
        remove_overflow(label);
        // JS: if (label.scrollWidth > label.parentElement.clientWidth) {
        if scroll_width(label) > parent_client_width(label) {
            // JS: label.setAttribute("overflow", ""); — VERBATIM "".
            set_overflow(label, "");
        }
    }
}

/// The VERBATIM static key list (`ZenMediaCard.supportedKeys`,
/// `ZenMediaController.sys.mjs:28`) — the iteration domain of
/// `updateSupportedKeys` (the static field is the class's contract,
/// not injectable — the GLANCE_OPEN_BOUNCE const precedent).
const SUPPORTED_KEYS: [&str; 3] = ["playpause", "previoustrack", "nexttrack"];

/// Clean-room `updateSupportedKeys`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:239-244` (Q1914): the
/// per-key button-disable sweep over the VERBATIM static key list
/// (probe P2e order). Per key: the querySelector template
/// `.zen-media-${key}-button` (VERBATIM — the port builds it), then
/// `button.disabled = !controller.supportedKeys.includes(key)` —
/// the keys read happens INSIDE the loop (one read per key — probe
/// P2b; the JS property access mirrors); the disabled write is
/// UNCONDITIONAL (no null guard in the source — a missing button
/// would throw in JS; the port assumes caller-supplied handles —
/// recorded quirk).
pub fn update_supported_keys(
    controller_supported_keys: impl Fn() -> Vec<String>,
    query_button: impl Fn(&str) -> u64,
    set_disabled: impl Fn(u64, bool),
) {
    // JS: for (const key of ZenMediaCard.supportedKeys) {
    for key in SUPPORTED_KEYS {
        // JS: const button = this.element.querySelector(
        //         `.zen-media-${key}-button`);
        let button = query_button(&format!(".zen-media-{key}-button"));
        // JS: button.disabled = !this.controller.supportedKeys.includes(key);
        let supported = controller_supported_keys().iter().any(|k| k == key);
        set_disabled(button, !supported);
    }
}

/// Clean-room `updatePipButton`. Original
/// `src/zen/media/ZenMediaController.sys.mjs:311-324` (Q1919): the
/// can-pip attribute updater with the SHARING EARLY branch
/// (probe P1a: removeAttribute("can-pip") + RETURN — the count read
/// and the toggle NEVER happen for a sharing card). The canPip
/// formula (:319-321): `totalPipCount === 1` STRICT equality wins
/// first (P2a/P2b — the pref is irrelevant then), else the fallback
/// `totalPipDisabled > 0 && respect` (P2c-P2e; `> 0` strict — a
/// negative count is false, P2g). `lazy.RESPECT_PIP_DISABLED` is a
/// pref field → bool PARAMETER (B109 prefs-to-params precedent).
/// The `"can-pip"` literal appears TWICE (remove + toggle) —
/// VERBATIM; toggleAttribute force mirrors add/remove (P3).
pub fn update_pip_button(
    is_sharing: bool,
    get_eligible_pip_video_count: impl FnOnce() -> (u64, u64),
    respect_pip_disabled: bool,
    remove_can_pip: impl FnOnce(),
    toggle_can_pip: impl FnOnce(bool),
) {
    // JS: if (this.isSharing) {
    //         this.element.removeAttribute("can-pip");
    //         return;
    //     }
    if is_sharing {
        // JS: the "can-pip" literal — VERBATIM (1st occurrence).
        remove_can_pip();
        return;
    }
    // JS: const { totalPipCount, totalPipDisabled } =
    //         PictureInPicture.getEligiblePipVideoCount(this.browser);
    let (total_pip_count, total_pip_disabled) = get_eligible_pip_video_count();
    // JS: const canPip = totalPipCount === 1 ||
    //         (totalPipDisabled > 0 && lazy.RESPECT_PIP_DISABLED);
    let can_pip = total_pip_count == 1 || (total_pip_disabled > 0 && respect_pip_disabled);
    // JS: this.element.toggleAttribute("can-pip", canPip);
    toggle_can_pip(can_pip);
}

/// Clean-room `onCardVisibilityChanged` (Q1947): the visibility
/// invalidation pair — updateStack THEN refreshToolbarVisibility
/// (the source order at :661-662; probe P4a). EXACTLY two legs per
/// call (P4b). Consumers: setHidden (Q1909 :174/:194), addCard
/// (Q1949), onCardDestroyed (Q1948) — the family pin.
pub fn on_card_visibility_changed(
    update_stack: impl FnOnce(),
    refresh_toolbar_visibility: impl FnOnce(),
) {
    // JS: this.#updateStack();
    update_stack();
    // JS: this.#refreshToolbarVisibility();
    refresh_toolbar_visibility();
}

/// Clean-room `onCardDestroyed(card)` (Q1948): the map-entry
/// removal + the UNCONDITIONAL visibility invalidation. The scan
/// deletes the FIRST entry whose value is identity-equal to the
/// card and BREAKS (probe P5a/P5d: later equal cards SURVIVE — the
/// `break` at :669); the visibility leg runs EVEN WHEN no entry
/// matched (P5b/P5c — the :672 call is outside the loop). The map
/// is modelled as `&[(key, card)]` pairs (insertion order — the
/// Map iteration order); the delete seam receives the KEY.
pub fn on_card_destroyed(
    entries: &[(u64, u64)],
    card: u64,
    delete_key: impl FnOnce(u64),
    on_card_visibility_changed: impl FnOnce(),
) {
    // JS: for (const [key, existing] of this.#cards) {
    //         if (existing === card) {
    //             this.#cards.delete(key);
    //             break;
    //         }
    //     }
    for &(key, existing) in entries {
        if existing == card {
            // JS: this.#cards.delete(key);
            delete_key(key);
            // JS: break; — ONLY the first match (P5a).
            break;
        }
    }
    // JS: this.onCardVisibilityChanged(); — UNCONDITIONAL (P5b).
    on_card_visibility_changed();
}
