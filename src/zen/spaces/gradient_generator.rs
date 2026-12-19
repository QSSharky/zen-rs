// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

use super::color_compositing::js_round;
use super::color_outputs::hsb_to_rgb;
use super::overlay_math::{js_max, js_min};
use super::theme_structure::K_DEFAULT_TEXTURE;

/// Clean-room `getAccentColorForUI(accentColor, isDarkMode)` without DOM/`this`. Original `ZenGradientGenerator.mjs`
/// details: FUNCTIONS.md (get_accent_color_for_ui).
#[must_use]
pub fn get_accent_color_for_ui(
    accent_color: [u8; 3],
    is_dark_mode: bool,
    instance_is_dark_mode: bool,
) -> String {
    let [r, g, b] = accent_color;
    if is_dark_mode {
        return rgb_string(r, g, b);
    }
    // `gh-15142`: special case grayscale colors.
    if r == g && g == b {
        return rgb_string(r, g, b);
    }

    let (h, s, l) = rgb_to_hsl(accent_color);
    let saturation = (s + 0.3).min(1.0);
    let target_lightness = if instance_is_dark_mode { 0.62 } else { 0.42 };
    let lightness = l * 0.4 + target_lightness * 0.6;
    let (r, g, b) = hsl_to_rgb(h / 360.0, saturation, lightness);
    rgb_string(r, g, b)
}

fn rgb_string(r: u8, g: u8, b: u8) -> String {
    format!("rgb({r}, {g}, {b})")
}

/// `rgbToHsl`: `r/g/b` `[0,255]`, output hue degrees `[-60,360]`, `s/l` `[0,1]`.
fn rgb_to_hsl([r, g, b]: [u8; 3]) -> (f64, f64, f64) {
    let r = f64::from(r) / 255.0;
    let g = f64::from(g) / 255.0;
    let b = f64::from(b) / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else if max == r {
        ((g - b) / d) % 6.0
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    let l = (min + max) / 2.0;
    let s = if d == 0.0 {
        0.0
    } else {
        d / (1.0 - (2.0 * l - 1.0).abs())
    };
    (h * 60.0, s, l)
}

/// `hslToRgb`: `h/s/l` `[0,1]`, output `[0,255]`, JS `Math.round`.
fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (u8, u8, u8) {
    let (r, g, b) = if s == 0.0 {
        (l, l, l)
    } else {
        let q = if l < 0.5 {
            l * (1.0 + s)
        } else {
            l + s - l * s
        };
        let p = 2.0 * l - q;
        (
            hue_to_rgb(p, q, h + 1.0 / 3.0),
            hue_to_rgb(p, q, h),
            hue_to_rgb(p, q, h - 1.0 / 3.0),
        )
    };
    (
        js_round_u8(r * 255.0),
        js_round_u8(g * 255.0),
        js_round_u8(b * 255.0),
    )
}

fn hue_to_rgb(p: f64, q: f64, mut t: f64) -> f64 {
    if t < 0.0 {
        t += 1.0;
    }
    if t > 1.0 {
        t -= 1.0;
    }
    if t < 1.0 / 6.0 {
        return p + (q - p) * 6.0 * t;
    }
    if t < 0.5 {
        return q;
    }
    if t < 2.0 / 3.0 {
        return p + (q - p) * (2.0 / 3.0 - t) * 6.0;
    }
    p
}

/// JS `Math.round`, then clamp to `u8` for safe Rust output; source values are in range.
fn js_round_u8(value: f64) -> u8 {
    let rounded = value.round();
    if rounded <= 0.0 {
        0
    } else if rounded >= 255.0 {
        255
    } else {
        rounded as u8
    }
}

/// Pure custom-list item; no XUL/`customColorList` DOM.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomColorListItem {
    pub color: String,
    pub remove_command_requested: bool,
}

/// Clean-room `addColorToCustomList(color)`. Original `ZenGradientGenerator.mjs`: XUL `hbox.zen-theme-picker-custom-list-item`, `data-color=color`
/// details: FUNCTIONS.md (add_color_to_custom_list).
pub fn add_color_to_custom_list(
    custom_color_list: &mut Vec<CustomColorListItem>,
    color: impl Into<String>,
) {
    custom_color_list.push(CustomColorListItem {
        color: color.into(),
        remove_command_requested: true,
    });
}

/// Pure `addCustomColor()` result; no DOM/`customColorInput` mutation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddCustomColor {
    pub color: String,
    pub color_prefix_added: bool,
    pub opacity_appended: bool,
    pub custom_color_input_cleared: bool,
    pub opacity_reset: bool,
    pub update_current_workspace: bool,
    pub dot_prepend: bool,
}

/// Clean-room `async addCustomColor()`. Original `ZenGradientGenerator.mjs`: `color=customColorInput.value`, empty return
/// details: FUNCTIONS.md (add_custom_color).
#[must_use]
pub fn add_custom_color(color: &str, color_opacity: Option<f64>) -> Option<AddCustomColor> {
    if color.is_empty() {
        return None;
    }
    let mut color = color.to_string();
    let color_opacity = color_opacity.unwrap_or(1.0);
    let mut opacity_appended = false;
    if color_opacity < 1.0 {
        let rounded = (color_opacity * 255.0).round();
        if color.starts_with('#') && color.len() == 7 && rounded.is_finite() {
            let opacity = if rounded < 0.0 {
                format!("-{:02X}", rounded.abs() as u32)
            } else {
                format!("{:02X}", rounded.clamp(0.0, f64::from(u32::MAX)) as u32)
            };
            color.push_str(&opacity);
            opacity_appended = true;
        }
    }
    let color_prefix_added = !color.starts_with('#') && is_ascii_hex_3_to_6(&color);
    if color_prefix_added {
        color.insert(0, '#');
    }
    Some(AddCustomColor {
        color,
        color_prefix_added,
        opacity_appended,
        custom_color_input_cleared: true,
        opacity_reset: true,
        update_current_workspace: true,
        dot_prepend: true,
    })
}

fn is_ascii_hex_3_to_6(color: &str) -> bool {
    (3..=6).contains(&color.len()) && color.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Clean-room port: the browser-background lazy getter
/// (`get browserBackgroundElement()`,
/// `src/zen/spaces/ZenGradientGenerator.mjs:1990`, Q2490 — size 3):
/// `return lazy.browserBackgroundElement;` — the `lazy` module
/// resolution is host-side (the seam IS the resolved element handle
/// — documented wiring, the B201 check_permit_unload forwarding
/// shape; probe P1). The MIRROR sibling is `toolbar_background_element`
/// (Q2491 — distinct lazy name, same shape).
pub fn browser_background_element(get_browser_background: impl FnOnce() -> u64) -> u64 {
    // JS: return lazy.browserBackgroundElement; — the host resolves
    // the lazy module reference; the port forwards the handle.
    get_browser_background()
}

/// Clean-room port: the toolbar-background lazy getter
/// (`get toolbarBackgroundElement()`,
/// `src/zen/spaces/ZenGradientGenerator.mjs:1994`, Q2491 — size 3):
/// `return lazy.toolbarBackgroundElement;` — the EXACT MIRROR of
/// `browser_background_element` (probe P2: the two lazy names are
/// DISTINCT; the shapes coincide). The host resolves the lazy module.
pub fn toolbar_background_element(get_toolbar_background: impl FnOnce() -> u64) -> u64 {
    // JS: return lazy.toolbarBackgroundElement; — the MIRROR of the
    // browser leg (distinct lazy name, same forwarding shape).
    get_toolbar_background()
}

/// Clean-room port: the dark-mode change handler
/// (`handleDarkModeChange()`,
/// `src/zen/spaces/ZenGradientGenerator.mjs:285`, Q2397 — size 5):
/// `this.#nativeAccentColorCache = null; this.updateCurrentWorkspace();
/// Services.obs.notifyObservers(null, "zen-theme-change");` — the
/// `#nativeAccentColorCache = null` reset is host-side field state
/// (the manager's cache field; documented); the port carries the
/// TWO-LEG order (probe P3 witness: update → notify) + the VERBATIM
/// observer topic `zen-theme-change` (the `null` subject is
/// host-side — the seam receives the topic string).
pub fn handle_dark_mode_change(
    update_current_workspace: impl FnOnce(),
    notify_observers: impl FnOnce(&str),
) {
    // JS: this.#nativeAccentColorCache = null; — host-side field
    // reset (the cache is manager state; no port-side trace).
    // JS: this.updateCurrentWorkspace(); — FIRST leg.
    update_current_workspace();
    // JS: Services.obs.notifyObservers(null, "zen-theme-change");
    // — SECOND leg; the topic literal is VERBATIM.
    notify_observers("zen-theme-change");
}

/// Clean-room port: the custom-color-list restorer
/// (`resetCustomColorList()`,
/// `src/zen/spaces/ZenGradientGenerator.mjs:2364`, Q2500 — size 3):
/// `this.customColorList.innerHTML = "";` — the list handle is
/// host-resolved; the port carries the VERBATIM EMPTY string (the
/// innerHTML reset — probe P4 witness: the seam receives "" and
/// nothing else).
pub fn reset_custom_color_list(custom_color_list: u64, set_inner_html: impl FnOnce(u64, &str)) {
    // JS: this.customColorList.innerHTML = ""; — the empty-string
    // literal is VERBATIM (the port performs no validation).
    set_inner_html(custom_color_list, "");
}

// ---------------------------------------------------------------------------
// B335 (2026-12-19): the texture-trio — #onTextureWrapperClick
// (:552-558, Q2411), #onTextureWrapperWheel (:561-577, Q2412) and
// #cycleTexture (:579-591, Q2413) — ZenGradientGenerator. Cohesion:
// BOTH event handlers DISPATCH to the hub cycleTexture (the
// in-cluster edges :557 cycle(1) and :574 cycle(sign)); the hub
// consumes the ported constants K_TEXTURES/K_GRAIN_DEFAULT and the
// NS consumer updateCurrentWorkspace (Q2507 — rides the seam). The
// sibling mouse handlers (Q2414/Q2416 — the bind/listener pair)
// stay for a later batch. Clean-room; no original code copied.
// ---------------------------------------------------------------------------

/// Original `kTextures`, `ZenGradientGenerator.mjs:28`
/// (`const kTextures = ["none", "grain", "sand", "denim", "tweed"];`)
/// — VERBATIM; the texture cycle table (the K_-prefix ported-
/// constant precedent — `K_CUSTOM_GRADIENT_ANGLE`).
pub const K_TEXTURES: [&str; 5] = ["none", "grain", "sand", "denim", "tweed"];

/// Original `kGrainDefault`, `ZenGradientGenerator.mjs:30`
/// (`const kGrainDefault = 10 / 16;`) — VERBATIM (the expression
/// rides; 0.625 exact).
pub const K_GRAIN_DEFAULT: f64 = 10.0 / 16.0;

// --- Q2411: onTextureWrapperClick (ZenGradientGenerator.mjs:552) ---

/// The click-path state carrier: the `_textureMoved` member
/// (`:553` read / `:554` write — the drag-suppression flag). The
/// other texture state members (`_textureHandler` — the DOM
/// identity compared at `:553`, host-resolved) are not carried
/// (the B037 member-selection precedent). Pure transition: the
/// incoming slot is NOT mutated — the answer is a NEW state (the
/// B177/B331 precedent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextureMovedState {
    /// The `_textureMoved` member (`:553`/`:554`).
    pub texture_moved: bool,
}

/// Clean-room port: the texture-wrapper click handler
/// (`#onTextureWrapperClick(event)`,
/// `src/zen/spaces/ZenGradientGenerator.mjs:552-558`, Q2411 —
/// size 7): the GUARD `event.target === this._textureHandler ||
/// this._textureMoved` — the identity comparison is host-resolved
/// (the DOM node identity; the port carries the resolved bool) —
/// guard-true writes `_textureMoved = false` (the TOTAL flip —
/// probe CK1/CK2/CK4) and RETURNS (the cycle leg NEVER fires);
/// guard-false dispatches `this.cycleTexture(1)` — the VERBATIM
/// step 1 — and the member stays UNTOUCHED (probe CK3/CK5). The
/// hub rides the seam (the B233/B238 in-family convention — the
/// host wires the hub state + legs). The leading-`#` private
/// convention is DROPPED (the B171 precedent). Pins from probe
/// b335_probe.js 34/34 (Node host-language reimplementation; NOT
/// original-code runs).
pub fn on_texture_wrapper_click(
    state: TextureMovedState,
    target_is_texture_handler: bool,
    cycle_texture: impl FnOnce(i64),
) -> TextureMovedState {
    // JS :553 — if (event.target === this._textureHandler ||
    // this._textureMoved) — the resolved identity + the flag.
    if target_is_texture_handler || state.texture_moved {
        // JS :554 — this._textureMoved = false; — the TOTAL flip;
        // JS :555 — return; — the cycle leg NEVER fires.
        let mut next = state;
        next.texture_moved = false;
        return next;
    }
    // JS :557 — this.cycleTexture(1); — the in-cluster hub via
    // seam; the step VERBATIM 1.
    cycle_texture(1);
    // The member is UNTOUCHED on the else path (the guard was
    // falsy — probe CK3).
    state
}

// --- Q2412: onTextureWrapperWheel (ZenGradientGenerator.mjs:561) ---

/// The wheel-path state carrier: the THREE members the handler
/// reads/writes — `_lastTextureWheelEvent` (`:563`/`:566`),
/// `_textureWheelDelta` (`:564`/`:567`/`:575`) and
/// `_lastTextureCycle` (`:570`/`:576`). All three read through
/// the `?? 0` NULLISH coalescing — the `Option<f64>` carrier
/// (None = the JS undefined member). Pure transition: the
/// incoming slot is NOT mutated — the answer is a NEW state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextureWheelState {
    /// The `_lastTextureWheelEvent` member (`:563`/`:566`).
    pub last_texture_wheel_event: Option<f64>,
    /// The `_textureWheelDelta` member (`:564`/`:567`/`:575`).
    pub texture_wheel_delta: Option<f64>,
    /// The `_lastTextureCycle` member (`:570`/`:576`).
    pub last_texture_cycle: Option<f64>,
}

/// The `Math.sign` conversion (`:574`) for the REACHABLE domain:
/// after the guard (`|delta| < 40` early-return) the delta is
/// ±(≥40) — the sign answers ±1 exactly (0/-0 are excluded by the
/// guard; the NaN path is host-resolved — the DOM `deltaX` field
/// is a number, probe WH11 pins the JS ground truth).
fn wheel_sign_step(delta: f64) -> i64 {
    if delta < 0.0 {
        -1
    } else {
        1
    }
}

/// Clean-room port: the trackpad-swipe wheel handler
/// (`#onTextureWrapperWheel(event)`,
/// `src/zen/spaces/ZenGradientGenerator.mjs:561-577`, Q2412 —
/// size 17): the idle-reset window (`now - (lastWheel ?? 0) >
/// 200` — the STRICT `>` — probe WH8), the last-event write on
/// EVERY call (WH10), the delta accumulation (`(delta ?? 0) +
/// event.deltaX` — WH2), the TWO-part guard (`Math.abs(delta) <
/// 40 || now - (lastCycle ?? 0) < 350` — both STRICT `<` — WH3/
/// WH4/WH7/WH9) with the early return (the delta WRITTEN, the
/// cycle silent), then the hub dispatch `cycleTexture(Math.sign
/// (delta))` (the ±1 conversion — WH5/WH6) + the delta reset +
/// the last-cycle write. The clock `Date.now()` is an INPUT (the
/// B110 precedent — f64 milliseconds, IEEE semantics). The hub
/// rides the seam (the B233/B238 convention). The leading-`#`
/// private convention is DROPPED (the B171 precedent). Pins from
/// probe b335_probe.js 34/34 (Node host-language reimplementation;
/// NOT original-code runs).
pub fn on_texture_wrapper_wheel(
    state: TextureWheelState,
    now_ms: f64,
    delta_x: f64,
    cycle_texture: impl FnOnce(i64),
) -> TextureWheelState {
    let mut next = state;
    // JS :563-565 — if (now - (this._lastTextureWheelEvent ?? 0)
    // > 200) { this._textureWheelDelta = 0; } — the STRICT `>`;
    // the first call (None ?? 0) trips it (the clock minus zero).
    if now_ms - next.last_texture_wheel_event.unwrap_or(0.0) > 200.0 {
        next.texture_wheel_delta = Some(0.0);
    }
    // JS :566 — this._lastTextureWheelEvent = now; — EVERY call.
    next.last_texture_wheel_event = Some(now_ms);
    // JS :567 — this._textureWheelDelta = (this._textureWheelDelta
    // ?? 0) + event.deltaX; — the accumulation.
    let delta = next.texture_wheel_delta.unwrap_or(0.0) + delta_x;
    next.texture_wheel_delta = Some(delta);
    // JS :568-573 — if (Math.abs(this._textureWheelDelta) < 40 ||
    // now - (this._lastTextureCycle ?? 0) < 350) { return; } —
    // both STRICT `<`; the guard return keeps the written delta.
    if delta.abs() < 40.0 || now_ms - next.last_texture_cycle.unwrap_or(0.0) < 350.0 {
        return next;
    }
    // JS :574 — this.cycleTexture(Math.sign(this._textureWheelDelta));
    // — the ±1 conversion (wheel_sign_step — the NaN path
    // host-resolved).
    cycle_texture(wheel_sign_step(delta));
    // JS :575 — this._textureWheelDelta = 0;
    next.texture_wheel_delta = Some(0.0);
    // JS :576 — this._lastTextureCycle = now;
    next.last_texture_cycle = Some(now_ms);
    next
}

// --- Q2413: cycleTexture (ZenGradientGenerator.mjs:579) ---

/// The hub state carrier: the TWO members `#cycleTexture` reads/
/// writes — `currentTextureType` (`:580` read / `:581-582` write —
/// the texture id; the `Option<String>` carrier models the JS
/// UNDEFINED write when the computed index leaves the table —
/// probe CY9) and `currentTexture` (`:584`/`:586` write; the
/// grain opacity number — `:585` falsy read). Pure transition:
/// the incoming slot is NOT mutated — the answer is a NEW state.
#[derive(Clone, Debug, PartialEq)]
pub struct TextureCycleState {
    /// The `currentTextureType` member (`:580`/`:581-582`); None
    /// = the JS undefined write (the out-of-range index — the
    /// reachable call sites never produce it).
    pub current_texture_type: Option<String>,
    /// The `currentTexture` member (`:584`/`:585`/`:586`).
    pub current_texture: f64,
}

/// Clean-room port: the texture hub (`#cycleTexture(step)`,
/// `src/zen/spaces/ZenGradientGenerator.mjs:579-591`, Q2413 —
/// size 13): the table rotation — `indexOf` with the NOT-FOUND
/// answer -1 (the quirk — probe CY3: an off-table member still
/// rotates INTO the table), the wraparound `(index + step +
/// length) % length` with the JS % keeping the DIVIDEND sign
/// (CY4 start-wrap; CY9 the out-of-range index → the JS array
/// read answers UNDEFINED — the `Option` write), the `none` reset
/// to 0 (CY2/CY8 — the read of the JUST-WRITTEN member), the
/// falsy fill with `kGrainDefault` (`!currentTexture` — 0/-0/NaN
/// falsy — CY5/CY6; truthy keeps — CY1/CY7), then the TWO ALWAYS-
/// firing legs: `Services.zen.playHapticFeedback()` (the FFI; the
/// eslint-disable comment at `:588` is a host-side artifact — no
/// port trace) and `this.updateCurrentWorkspace()` (the NS Q2507
/// consumer rides the seam — CY10). The leading-`#` private
/// convention is DROPPED (the B171 precedent). CONSUMERS: the two
/// same-batch handlers (Q2411/Q2412 — the in-cluster edges).
/// Pins from probe b335_probe.js 34/34 (Node host-language
/// reimplementation; NOT original-code runs).
pub fn cycle_texture(
    step: i64,
    state: TextureCycleState,
    play_haptic_feedback: impl FnOnce(),
    update_current_workspace: impl FnOnce(),
) -> TextureCycleState {
    // JS :580 — const index = kTextures.indexOf(this
    // .currentTextureType); — the NOT-FOUND answer is -1 (the
    // undefined member reads as -1 too).
    let index = state
        .current_texture_type
        .as_deref()
        .and_then(|t| K_TEXTURES.iter().position(|x| *x == t))
        .map_or(-1, |i| i as i64);
    // JS :581-582 — kTextures[(index + step + kTextures.length)
    // % kTextures.length]; — the JS % keeps the DIVIDEND sign.
    let len = K_TEXTURES.len() as i64;
    let next_index = (index + step + len) % len;
    let written = if (0..len).contains(&next_index) {
        Some(K_TEXTURES[next_index as usize].to_string())
    } else {
        // The JS array read with an out-of-range index answers
        // UNDEFINED (probe CY9 — the reachable call sites never
        // leave the table; the domain is documented).
        None
    };
    let mut next = TextureCycleState {
        // JS :581-582 — the JUST-WRITTEN member.
        current_texture_type: written,
        current_texture: state.current_texture,
    };
    // JS :583-584 — if (this.currentTextureType === "none") {
    // this.currentTexture = 0; } — the undefined write never
    // equals "none" (CY9).
    if next.current_texture_type.as_deref() == Some("none") {
        next.current_texture = 0.0;
    // JS :585-586 — else if (!this.currentTexture) {
    // this.currentTexture = kGrainDefault; } — the JS falsy
    // (0/-0/NaN — the truthy keeps ride untouched).
    } else if next.current_texture == 0.0 || next.current_texture.is_nan() {
        next.current_texture = K_GRAIN_DEFAULT;
    }
    // JS :588-589 — Services.zen.playHapticFeedback(); — the FFI
    // leg ALWAYS fires (the eslint comment is host-side).
    play_haptic_feedback();
    // JS :590 — this.updateCurrentWorkspace(); — the NS Q2507
    // consumer via seam.
    update_current_workspace();
    next
}

// ---------------------------------------------------------------------------
// B336 (2026-12-19): the mouse-trio — #onTextureHandlerMouseDown
// (:593-600, Q2414), #onTextureMouseMove (:602-635, Q2415) and
// #onTextureMouseUp (:637-643, Q2416) — ZenGradientGenerator.
// Cohesion: the DOWN handler REGISTERS the move/up listeners (the
// add pair), the UP handler REMOVES them (the remove pair — the
// same two VERBATIM event literals, the symmetric add/remove edge);
// the MOVE handler is the payload BETWEEN them and shares the
// texture members with the B335 hub (currentTexture/currentTextureType)
// + the _textureMoved drag flag. The bound-identity members
// (_onTextureMouseMove/_onTextureMouseUp — the bind lines :596-597
// and the nulling :641-642) are HOST-SIDE (no port trace — the
// B037 member-selection precedent). Clean-room; no original code
// copied.
// ---------------------------------------------------------------------------

// --- Q2414: onTextureHandlerMouseDown (ZenGradientGenerator.mjs:593) ---

/// Clean-room port: the texture-handler press-down registrar
/// (`#onTextureHandlerMouseDown(event)`,
/// `src/zen/spaces/ZenGradientGenerator.mjs:593-600`, Q2414 —
/// size 8): the `_textureMoved = false` reset (the TOTAL flip —
/// probe MD1/MD4), the `event.preventDefault()` leg, then the TWO
/// VERBATIM document-listener registrations ("mousemove" FIRST,
/// "mouseup" SECOND — probe MD2/MD3). The TWO bind lines (`:596-597`
/// — `this._onTextureMouseMove = this.onTextureMouseMove.bind(this)`
/// and the up sibling) are HOST-SIDE (the bound-identity members;
/// the port carries no function values). The listener seam is ONE
/// FnMut (the two calls — the B221 mut-declaration lesson). The
/// state carrier is the B335 TextureMovedState (the SAME single
/// member). The leading-`#` private convention is DROPPED (the
/// B171 precedent). Pins from probe b336_probe.js 30/30 (Node
/// host-language reimplementation; NOT original-code runs).
pub fn on_texture_handler_mouse_down(
    state: TextureMovedState,
    prevent_default: impl FnOnce(),
    mut add_document_listener: impl FnMut(&str),
) -> TextureMovedState {
    // JS :594 — this._textureMoved = false; — the TOTAL flip.
    let mut next = state;
    next.texture_moved = false;
    // JS :595 — event.preventDefault();
    prevent_default();
    // JS :598 — document.addEventListener("mousemove", ...); — the
    // VERBATIM event literal (the :596-597 binds are host-side).
    add_document_listener("mousemove");
    // JS :599 — document.addEventListener("mouseup", ...);
    add_document_listener("mouseup");
    next
}

// --- Q2415: onTextureMouseMove (ZenGradientGenerator.mjs:602) ---

/// The move-path state carrier: the THREE members
/// `#onTextureMouseMove` reads/writes — `_textureMoved` (`:603`
/// write — the drag flag), `currentTexture` (`:614` read / `:615`
/// -`:625` write — the grain-opacity number) and `currentTextureType`
/// (`:627` read / `:628` write — the texture id; the `Option<String>`
/// carrier models the JS undefined member — the `=== "none"`
/// comparison answers false for it, probe MM8). The set is DISTINCT
/// from the B335 TextureCycleState (the hub pair only — the B037
/// member-selection precedent). Pure transition: the incoming slot
/// is NOT mutated — the answer is a NEW state.
#[derive(Clone, Debug, PartialEq)]
pub struct TexturePointerState {
    /// The `_textureMoved` member (`:603`).
    pub texture_moved: bool,
    /// The `currentTexture` member (`:614`/`:615`/`:618`/`:621`/
    /// `:623`/`:625`).
    pub current_texture: f64,
    /// The `currentTextureType` member (`:627`/`:628`); None = the
    /// JS undefined member.
    pub current_texture_type: Option<String>,
}

/// Clean-room port: the texture-pointer move handler
/// (`#onTextureMouseMove(event)`,
/// `src/zen/spaces/ZenGradientGenerator.mjs:602-635`, Q2415 —
/// size 34): the `_textureMoved = true` write on EVERY call (probe
/// MM11), the `event.preventDefault()` leg, then the ANGLE pipeline —
/// the wrapper query + bounds read (`:605-608`) are HOST-SIDE (the
/// getElementById id literal
/// "PanelUI-zen-gradient-generator-texture-wrapper" and the
/// windowUtils FFI resolve to the DOMRect 4-tuple the port receives
/// as INPUT — the split_view B308 precedent); `Math.atan2` rides the
/// IEEE/C semantics (y FIRST, x SECOND); the degrees conversion
/// `(rotation * 180) / Math.PI + 90`; the negative wrap `+= 360`
/// (STRICT `<` — MM3); the `/360` normalisation; the 16-button
/// quantisation `Math.round(x * 16) / 16` (the HOUSE js_round —
/// color_compositing, the Math.round bit-for-bit helper, the
/// history reuse precedent); the top-button wrap `=== 1 -> 0`
/// (reachable via degrees in (-90, 0) — MM5); the none-type gate
/// `> 0 && type === "none"` -> kDefaultTexture (the REUSED
/// theme_structure constant — the SAME original `:29` literal; the
/// wrapped 0 skips the gate — MM5/MM7); and the CHANGE legs —
/// `previousTexture !== currentTexture` fires updateCurrentWorkspace
/// FIRST and playHapticFeedback SECOND (the REVERSE order of the
/// B335 hub — MM1). The `!==` strict comparison: NaN !== NaN is
/// TRUE (the legs fire — MM6); +0/-0 compare equal (the house
/// f64 semantics match). The NaN input path is host-resolved (the
/// DOM clientX/clientY fields are numbers — the domain documented).
/// The leading-`#` private convention is DROPPED (the B171
/// precedent). Pins from probe b336_probe.js 30/30 (Node
/// host-language reimplementation; NOT original-code runs).
pub fn on_texture_mouse_move(
    state: TexturePointerState,
    client_x: f64,
    client_y: f64,
    wrapper_rect: (f64, f64, f64, f64),
    prevent_default: impl FnOnce(),
    update_current_workspace: impl FnOnce(),
    play_haptic_feedback: impl FnOnce(),
) -> TexturePointerState {
    // JS :603 — this._textureMoved = true; — EVERY call.
    let mut next = state;
    next.texture_moved = true;
    // JS :604 — event.preventDefault();
    prevent_default();
    // JS :605-608 — the wrapper getElementById + the
    // getBoundsWithoutFlushing read: HOST-SIDE (the id literal and
    // the FFI resolve to the DOMRect 4-tuple input).
    let (left, top, width, height) = wrapper_rect;
    // JS :610-613 — const rotation = Math.atan2(y, x): the IEEE/C
    // atan2 semantics ride (y FIRST, x SECOND — the JS order).
    let rotation = (client_y - top - height / 2.0).atan2(client_x - left - width / 2.0);
    // JS :614 — const previousTexture = this.currentTexture;
    let previous_texture = next.current_texture;
    // JS :615 — this.currentTexture = (rotation * 180) /
    // Math.PI + 90; — the expression VERBATIM.
    next.current_texture = (rotation * 180.0) / std::f64::consts::PI + 90.0;
    // JS :617-619 — if (this.currentTexture < 0) {
    // this.currentTexture += 360; } — the STRICT `<`.
    if next.current_texture < 0.0 {
        next.current_texture += 360.0;
    }
    // JS :621 — this.currentTexture /= 360;
    next.current_texture /= 360.0;
    // JS :623 — this.currentTexture = Math.round(this
    // .currentTexture * 16) / 16; — the 16-button quantisation
    // (the house js_round — Math.round bit-for-bit).
    next.current_texture = js_round(next.current_texture * 16.0) / 16.0;
    // JS :624-626 — if (this.currentTexture === 1) {
    // this.currentTexture = 0; } — the top-button wrap.
    if next.current_texture == 1.0 {
        next.current_texture = 0.0;
    }
    // JS :627-629 — if (this.currentTexture > 0 && this
    // .currentTextureType === "none") { this.currentTextureType =
    // kDefaultTexture; } — the gate reads the JUST-computed opacity
    // (the wrapped 0 fails `> 0` — MM5); the type constant is the
    // REUSED theme_structure K_DEFAULT_TEXTURE (the SAME original
    // `:29` literal).
    if next.current_texture > 0.0 && next.current_texture_type.as_deref() == Some("none") {
        next.current_texture_type = Some(K_DEFAULT_TEXTURE.to_string());
    }
    // JS :630-634 — if (previousTexture !== this.currentTexture) {
    // this.updateCurrentWorkspace(); Services.zen.playHapticFeedback(); }
    // — the legs fire on CHANGE ONLY; the order is UPDATE FIRST,
    // HAPTIC SECOND (the REVERSE of the B335 hub); the eslint
    // comment at `:632` is a host-side artifact (no port trace).
    if previous_texture != next.current_texture {
        update_current_workspace();
        play_haptic_feedback();
    }
    next
}

// --- Q2416: onTextureMouseUp (ZenGradientGenerator.mjs:637) ---

/// Clean-room port: the texture-pointer press-up unregistrar
/// (`#onTextureMouseUp(event)`,
/// `src/zen/spaces/ZenGradientGenerator.mjs:637-643`, Q2416 —
/// size 7): the `event.preventDefault()` leg FIRST, then the TWO
/// VERBATIM document-listener REMOVALS ("mousemove" FIRST, "mouseup"
/// SECOND — probe MU1/MU2). The bound-identity members are NULLed
/// host-side (`:641-642` — no port trace). NO port-side state at
/// all (the function is a pure leg runner — the setup_observers
/// void-seam precedent). The listener seam is ONE FnMut (the two
/// calls — the B221 mut-declaration lesson). The leading-`#`
/// private convention is DROPPED (the B171 precedent). Pins from
/// probe b336_probe.js 30/30 (Node host-language reimplementation;
/// NOT original-code runs).
pub fn on_texture_mouse_up(
    prevent_default: impl FnOnce(),
    mut remove_document_listener: impl FnMut(&str),
) {
    // JS :638 — event.preventDefault();
    prevent_default();
    // JS :639 — document.removeEventListener("mousemove", ...);
    // (the :641-642 nulling is host-side).
    remove_document_listener("mousemove");
    // JS :640 — document.removeEventListener("mouseup", ...);
    remove_document_listener("mouseup");
}

// ---------------------------------------------------------------------------
// B337 (2026-12-19): the geometry pair — #calculateInitialPosition
// (:738-758, Q2422) and #getColorFromPosition (:759-803, Q2423) —
// ZenGradientGenerator. Cohesion: the pair are the INVERSE maps of
// the dot-picker circle geometry (colour → position / position →
// colour) and BOTH CONSUME the DONE colour-conversion anchors of the
// family (rgb_to_hsl Q2420, hsl_to_rgb Q2419, hsb_to_rgb Q2424 — the
// color_outputs module). The EXPLICIT_* type constants (:162-163)
// ride VERBATIM. Clean-room; no original code copied.
// ---------------------------------------------------------------------------

/// Original `EXPLICIT_LIGHTNESS_TYPE`, `ZenGradientGenerator.mjs:162`
/// (`const EXPLICIT_LIGHTNESS_TYPE = "explicit-lightness";`) —
/// VERBATIM; the lightness-driven picker type marker (the K_-prefix
/// ported-constant precedent — `K_CUSTOM_GRADIENT_ANGLE`).
pub const K_EXPLICIT_LIGHTNESS_TYPE: &str = "explicit-lightness";

/// Original `EXPLICIT_BLACKWHITE_TYPE`, `ZenGradientGenerator.mjs:163`
/// (`const EXPLICIT_BLACKWHITE_TYPE = "explicit-black-white";`) —
/// VERBATIM; the grayscale-driven picker type marker.
pub const K_EXPLICIT_BLACKWHITE_TYPE: &str = "explicit-black-white";

// --- Q2422: calculateInitialPosition (ZenGradientGenerator.mjs:738) ---

/// The picker-lightness state carrier: the `#currentLightness` member
/// (`:785` write / `:787` read — the class-field initial 50 at `:178`
/// is host-side). Pure transition: the incoming slot is NOT mutated —
/// the answer is a NEW state. The leading-`#` private convention is
/// DROPPED (the B171 precedent).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PickerLightnessState {
    /// The `#currentLightness` member (`:785`/`:787`; the initial 50
    /// at `:178` is host-side).
    pub current_lightness: f64,
}

/// Clean-room port: the initial dot-position mapper
/// (`calculateInitialPosition([r, g, b])`,
/// `src/zen/spaces/ZenGradientGenerator.mjs:738-758`, Q2422 —
/// size 20): the HARD-CODED picker rect (the `:739-740` comment —
/// "called before the picker is even rendered"; 364 + padding·2 with
/// padding 0 → 364 — the literals ride VERBATIM), the DONE
/// `rgb_to_hsl` anchor (Q2420 — the (h·60, s, l) triple; the
/// LIGHTNESS element is UNREAD — probe CI7), the radians conversion
/// `(hue / 360) * 2 * Math.PI` and the cos/sin placement. The QUIRK:
/// `normalizedSaturation = saturation / 100` (`:751`) — the anchor's
/// s is ALREADY in [0, 1] (the `:751` comment "Convert to [0, 1]"
/// does not match the expression — the dot lands within 1% of the
/// radius — probe CI1/CI2 pin the shape). The answer is the (x, y)
/// tuple — the object-literal key order is preserved (x FIRST).
/// NO state. The input channels ride the DONE anchor domain
/// ([u8; 3] — the host-extract convention). Pins from probe
/// b337_probe.js 23/23 (Node host-language reimplementation; NOT
/// original-code runs).
pub fn calculate_initial_position(color: [u8; 3]) -> (f64, f64) {
    // JS :741 — const padding = 0;
    let padding = 0.0;
    // JS :742-745 — the hard-coded rect { width: 364 + padding * 2,
    // height: 364 + padding * 2 } — the literals VERBATIM.
    let width = 364.0 + padding * 2.0;
    let height = 364.0 + padding * 2.0;
    // JS :746-748 — the centre + the radius.
    let center_x = width / 2.0;
    let center_y = height / 2.0;
    let radius = (width - padding) / 2.0;
    // JS :749 — const [hue, saturation] = this.rgbToHsl(r, g, b); —
    // the DONE anchor (Q2420); the lightness element UNREAD (probe CI7).
    let (hue, saturation, _lightness) = rgb_to_hsl(color);
    // JS :750 — const angle = (hue / 360) * 2 * Math.PI; — the radians
    // conversion (the expression VERBATIM).
    let angle = (hue / 360.0) * 2.0 * std::f64::consts::PI;
    // JS :751 — const normalizedSaturation = saturation / 100; — the
    // QUIRK (s is already [0, 1] — the comment mismatches; verbatim).
    let normalized_saturation = saturation / 100.0;
    // JS :752-753 — the x placement: centerX + radius *
    // normalizedSaturation * Math.cos(angle) - padding.
    let x = center_x + radius * normalized_saturation * angle.cos() - padding;
    // JS :754-755 — the y placement (the sin sibling).
    let y = center_y + radius * normalized_saturation * angle.sin() - padding;
    (x, y)
}

// --- Q2423: getColorFromPosition (ZenGradientGenerator.mjs:759) ---

/// Clean-room port: the position → colour mapper (`getColorFromPosition(x,
/// y, type = undefined)`, `src/zen/spaces/ZenGradientGenerator.mjs:759-803`,
/// Q2423 — size 46): the INVERSE of the Q2422 placement — the picker
/// circle geometry with the HARD constants (padding 30 `:763`,
/// dotHalfSize 29 `:764` — the input shift `x/y += 29` `:765-766`; the
/// rect width/height grow by padding·2 `:767-768`). The QUIRKS: the
/// centre reads the ADJUSTED width/height WITHOUT the left/top
/// offsets (`:769-770` — the DOMRect 4-tuple's first two elements are
/// UNREAD — probe GC6 pins the invariance); the distance carries the
/// `- 0.2` fudge (`:772` — reachable NEGATIVE at the centre →
/// normalizedDistance > 1 → the lightness member writes -0 — probe
/// GC1); the STRICT angle wrap `< 0 → +360` (`:775-777` — exactly
/// +180 stays — probe GC9); the hue round-trip `(angle / 360) * 360`
/// (`:779`); the type gates — the EXPLICIT_LIGHTNESS branch keeps the
/// member and rides `hsb_to_rgb` (Q2424 — the SECOND argument is the
/// normalizedDistance, NOT the saturation — `:795`), the
/// EXPLICIT_BLACKWHITE branch zeroes the saturation and OVERWRITES
/// the local lightness (`:788-792` — while the member write at
/// `:785` STILL fired — probe GC3); the other path rides `hsl_to_rgb`
/// (Q2419 — the u8 triple → f64 for the clamp). The return clamp
/// `Math.min(255, Math.max(0, ·))` (`:799-803`) rides the house
/// js_min/js_max pair (NaN poisoning — the hsb NaN seam answers
/// [NaN; 3] per the B087 contract — probe GC5; the -0 → 0 collapse
/// — GC1). The `** 2` exponentiation rides as plain multiplication
/// (the V8 fast-path bit-equality — probe CI0). The querySelector +
/// getBoundsWithoutFlushing pair (`:761-762`) is HOST-SIDE (the
/// selector literal ".zen-theme-picker-gradient" resolves to the
/// DOMRect 4-tuple input — the split_view B308 precedent). The
/// `type` parameter name is a Rust keyword → `color_type` (the house
/// event_type/grid_type naming precedent). The answer is the
/// (state, colour) tuple — the written state FIRST. Pins from probe
/// b337_probe.js 23/23 (Node host-language reimplementation; NOT
/// original-code runs).
pub fn get_color_from_position(
    state: PickerLightnessState,
    x: f64,
    y: f64,
    color_type: Option<&str>,
    gradient_rect: (f64, f64, f64, f64),
) -> (PickerLightnessState, [f64; 3]) {
    // JS :761-762 — the querySelector + the bounds read: HOST-SIDE
    // (the rect rides as the DOMRect 4-tuple input).
    let (_rect_left, _rect_top, rect_width, rect_height) = gradient_rect;
    // JS :763 — const padding = 30; // each side
    let padding = 30.0;
    // JS :764 — const dotHalfSize = 29; // half the size of the dot...
    let dot_half_size = 29.0;
    // JS :765-766 — x += dotHalfSize; y += dotHalfSize;
    let x = x + dot_half_size;
    let y = y + dot_half_size;
    // JS :767-768 — rect.width += padding * 2; rect.height += padding
    // * 2; — the adjusted size.
    let width = rect_width + padding * 2.0;
    let height = rect_height + padding * 2.0;
    // JS :769-770 — the centre from the ADJUSTED size — the left/top
    // offsets are UNREAD (the QUIRK — probe GC6).
    let center_x = width / 2.0;
    let center_y = height / 2.0;
    // JS :771 — const radius = (rect.width - padding) / 2;
    let radius = (width - padding) / 2.0;
    // JS :772 — the distance with the - 0.2 fudge; the ** 2 rides as
    // plain multiplication (the V8 fast-path — probe CI0).
    let distance = ((x - center_x) * (x - center_x) + (y - center_y) * (y - center_y)).sqrt() - 0.2;
    // JS :773-774 — the angle: atan2(y, x) → the degrees conversion.
    let mut angle = (y - center_y).atan2(x - center_x);
    angle = (angle * 180.0) / std::f64::consts::PI;
    // JS :775-777 — the STRICT wrap: < 0 → + 360.
    if angle < 0.0 {
        angle += 360.0;
    }
    // JS :778 — const normalizedDistance = 1 - Math.min(distance /
    // radius, 1); — the house js_min (NaN poisoning).
    let normalized_distance = 1.0 - js_min(distance / radius, 1.0);
    // JS :779 — let hue = (angle / 360) * 360; — the round-trip
    // (the expression VERBATIM — the ulp quirk rides).
    let hue = (angle / 360.0) * 360.0;
    // JS :780 — let saturation = normalizedDistance * 100;
    let mut saturation = normalized_distance * 100.0;
    let mut next = state;
    // JS :781-786 — if (type !== EXPLICIT_LIGHTNESS_TYPE) {
    // saturation = 90 + (1 - normalizedDistance) * 10;
    // this.#currentLightness = Math.round((1 - normalizedDistance) * 100); }
    // — the member write (the house js_round — Math.round
    // bit-for-bit).
    if color_type != Some(K_EXPLICIT_LIGHTNESS_TYPE) {
        saturation = 90.0 + (1.0 - normalized_distance) * 10.0;
        next.current_lightness = js_round((1.0 - normalized_distance) * 100.0);
    }
    // JS :787 — let lightness = this.#currentLightness; — the read of
    // the JUST-written (or untouched) member.
    let mut lightness = next.current_lightness;
    // JS :788-792 — if (type === EXPLICIT_BLACKWHITE_TYPE) {
    // saturation = 0; lightness = Math.round((1 - normalizedDistance)
    // * 100); } — the LOCAL overwrite; the member write at :785
    // already fired (probe GC3).
    if color_type == Some(K_EXPLICIT_BLACKWHITE_TYPE) {
        saturation = 0.0;
        lightness = js_round((1.0 - normalized_distance) * 100.0);
    }
    // JS :793-798 — the branch: the EXPLICIT_LIGHTNESS rides
    // hsb_to_rgb (the SECOND argument normalizedDistance — NOT the
    // saturation; the NaN seam [NaN; 3] per the B087 contract); the
    // other path rides hsl_to_rgb (the u8 triple → f64 for the clamp).
    let rgb: [f64; 3] = if color_type == Some(K_EXPLICIT_LIGHTNESS_TYPE) {
        hsb_to_rgb(hue, normalized_distance, lightness / 100.0)
    } else {
        let (r, g, b) = hsl_to_rgb(hue / 360.0, saturation / 100.0, lightness / 100.0);
        [f64::from(r), f64::from(g), f64::from(b)]
    };
    // JS :799-803 — the clamp: Math.min(255, Math.max(0, ·)) per
    // channel — the house js_min/js_max (NaN poisoning; the -0 → 0
    // collapse — probe GC1).
    (
        next,
        [
            js_min(255.0, js_max(0.0, rgb[0])),
            js_min(255.0, js_max(0.0, rgb[1])),
            js_min(255.0, js_max(0.0, rgb[2])),
        ],
    )
}

#[cfg(test)]
#[path = "gradient_generator_branch_tests.rs"]
mod gradient_generator_branch_tests;

// B371: the CONNECTED GRAIN TREE (ONE module ZenGradientGenerator):
// Q2481 update_noise (:1882-1897) DIRECTLY calls set_grain_layer
// Q2482 (:1899-1919 — the :1893 call), which lexically NESTS the
// strength closure Q2483 (:1911-1915 — the :1911 nesting). The
// lazy-getter legs are the DONE Q2490/Q2491 ports
// (browser_background_element / toolbar_background_element —
// INTERNAL delegation, the B367 precedent). Appended at the end
// of the file (zero line shift). Clean-room ports; no original
// code copied. Probe: /tmp/opencode/b371_probe.js (26/26).

/// Written-state carrier for `updateNoise` (the dedup-guard
/// fields — the `#lastNoiseTexture` / `#lastNoiseTextureType`
/// host fields, initialized null host-side; `None` = the JS
/// null — the guard `texture === null` is false for the string
/// textures the host passes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoiseState {
    /// JS — the `#lastNoiseTexture` field (the previous texture).
    pub last_noise_texture: Option<String>,
    /// JS — the `#lastNoiseTextureType` field (the previous
    /// texture type).
    pub last_noise_texture_type: Option<String>,
}

/// Clean-room port: the grain-strength reader
/// (`const strength = slot => ...`,
/// `src/zen/spaces/ZenGradientGenerator.mjs:1911-1915`, Q2483 —
/// the NESTED closure inside set_grain_layer, lexically nested):
/// the VERBATIM template «--zen-grainy-background-opacity{slot}»
/// (:1913 — the BASE name + the slot suffix; the "" slot yields
/// the base name) -> the `element.style.getPropertyValue` seam
/// (the JS DOM semantics: the ABSENT property answers "" — NOT
/// null; the raw String rides) -> the `parseFloat` seam (the
/// JS-global FFI — host-side; the hex/exponent/Infinity
/// semantics are non-trivial, recorded) -> the JS `|| 0`
/// collapse (:1915 — NaN AND ±0 are falsy -> 0.0; the fidelity:
/// `-0 || 0` answers +0 — the Rust `parsed == 0.0` leg covers
/// -0.0). Probe b371_probe.js 26/26 (pins S1-S7).
#[must_use]
pub fn strength(
    slot: &str,
    element: u64,
    get_property_value: impl Fn(u64, &str) -> String,
    parse_float: impl Fn(&str) -> f64,
) -> f64 {
    // JS :1913 — `--zen-grainy-background-opacity${slot}` — VERBATIM.
    let raw = get_property_value(element, &format!("--zen-grainy-background-opacity{slot}"));
    // JS :1912-1914 — parseFloat(...) — the FFI seam (the host
    // runs the JS-faithful parser; NaN on failure).
    let parsed = parse_float(&raw);
    // JS :1915 — `|| 0` — the falsy collapse (NaN/±0 -> 0.0;
    // -0 || 0 -> +0 — the == 0.0 leg covers -0.0).
    if parsed.is_nan() || parsed == 0.0 {
        0.0
    } else {
        parsed
    }
}

/// Clean-room port: the grain-layer writer
/// (`setGrainLayer(element, texture, textureType = kDefaultTexture,
/// { old = false } = {})`,
/// `src/zen/spaces/ZenGradientGenerator.mjs:1899-1919`, Q2482 —
/// size 16): the suffix (:1905 — VERBATIM «-old» / "") -> the
/// texture attribute (:1906 — «zen-grain-texture{suffix}») ->
/// the style property (:1907-1910 — «--zen-grainy-background-
/// opacity{suffix}») -> the NESTED strength delegation x2
/// (:1916-1917 — strength("") > 0 || strength("-old") > 0 — the
/// JS || SHORT-CIRCUITS: the -old leg fires only when the base
/// leg is <= 0; the Rust || preserves the short-circuit — the
/// seam call order is witnessed, probe G6/G7) -> the show
/// attribute (:1917-1920 — VERBATIM «zen-show-grainy-background»
/// with «true»/«false»). The JS defaults (textureType =
/// kDefaultTexture «grain» / { old = false } :1902) are
/// host-resolved (the «grain» literal recorded VERBATIM — the
/// Rust K_GRAIN_DEFAULT is a DIFFERENT constant, the 10/16
/// opacity, NOT the name). The () return mirrors the JS (DOM ops
/// only). Probe b371_probe.js 26/26 (pins G1-G8).
#[allow(clippy::too_many_arguments)] // 8 flat seams+inputs (the family convention; precedent: zen/spaces/overlay_math.rs:265)
pub fn set_grain_layer(
    element: u64,
    texture: &str,
    texture_type: &str,
    old: bool,
    set_attribute: impl Fn(u64, &str, &str),
    style_set_property: impl Fn(u64, &str, &str),
    get_property_value: impl Fn(u64, &str) -> String,
    parse_float: impl Fn(&str) -> f64,
) {
    // JS :1905 — const suffix = old ? "-old" : ""; — VERBATIM.
    let suffix = if old { "-old" } else { "" };
    // JS :1906 — element.setAttribute(`zen-grain-texture${suffix}`, textureType);
    set_attribute(element, &format!("zen-grain-texture{suffix}"), texture_type);
    // JS :1907-1910 — element.style.setProperty(`--zen-grainy-background-opacity${suffix}`, texture);
    style_set_property(
        element,
        &format!("--zen-grainy-background-opacity{suffix}"),
        texture,
    );
    // JS :1916-1917 — strength("") > 0 || strength("-old") > 0 —
    // the NESTED strength delegation (Q2483, this batch —
    // INTERNAL, the B367 precedent; the VERBATIM "" / "-old"
    // slots; the Rust || SHORT-CIRCUITS like the JS — the -old
    // leg fires only when the base leg is <= 0).
    let base = strength("", element, &get_property_value, &parse_float);
    let show = base > 0.0 || strength("-old", element, &get_property_value, &parse_float) > 0.0;
    // JS :1917-1920 — element.setAttribute("zen-show-grainy-background",
    // ... ? "true" : "false"); — VERBATIM literals.
    set_attribute(
        element,
        "zen-show-grainy-background",
        if show { "true" } else { "false" },
    );
}

/// Clean-room port: the noise-texture updater
/// (`updateNoise(texture, textureType = kDefaultTexture)`,
/// `src/zen/spaces/ZenGradientGenerator.mjs:1882-1897`, Q2481 —
/// size 16): the dedup guard (:1883-1887 — texture ===
/// lastNoiseTexture && textureType === lastNoiseTextureType ->
/// EARLY return, NO seams fire) -> the field writes (:1889-1891
/// — the written state; the JS default textureType =
/// kDefaultTexture «grain» is host-resolved — recorded
/// VERBATIM) -> the loop (:1892-1896 — the array order:
/// lazy.browserBackgroundElement FIRST, then
/// lazy.toolbarBackgroundElement — the DONE Q2490/Q2491 legs,
/// INTERNAL delegation, the B367 precedent) -> setGrainLayer x2
/// (:1893 — INTERNAL delegation, this batch; old=false — the
/// :1902 default). The written-state return mirrors the field
/// writes (the EmojiPickerState precedent, emoji_ops.rs). Probe
/// b371_probe.js 26/26 (pins U1-U9, W1-W2).
#[allow(clippy::too_many_arguments)] // 9 flat seams+inputs (the family convention; precedent: zen/spaces/overlay_math.rs:265)
#[must_use]
pub fn update_noise(
    texture: &str,
    texture_type: &str,
    state: NoiseState,
    get_browser_background: impl FnOnce() -> u64,
    get_toolbar_background: impl FnOnce() -> u64,
    set_attribute: impl Fn(u64, &str, &str),
    style_set_property: impl Fn(u64, &str, &str),
    get_property_value: impl Fn(u64, &str) -> String,
    parse_float: impl Fn(&str) -> f64,
) -> NoiseState {
    // JS :1883-1887 — the dedup guard (BOTH legs — the && is
    // faithful: a partial match proceeds — probe U7/U9).
    if state.last_noise_texture.as_deref() == Some(texture)
        && state.last_noise_texture_type.as_deref() == Some(texture_type)
    {
        return state;
    }
    // JS :1889-1891 — this.#lastNoiseTexture = texture;
    // this.#lastNoiseTextureType = textureType; — the written
    // state (constructed BEFORE the loop — the JS write order).
    let next = NoiseState {
        last_noise_texture: Some(texture.to_string()),
        last_noise_texture_type: Some(texture_type.to_string()),
    };
    // JS :1892-1896 — for (const element of
    // [lazy.browserBackgroundElement, lazy.toolbarBackgroundElement])
    // — the DONE lazy-getter legs (INTERNAL delegation, the B367
    // precedent; the array order: browser FIRST — probe U4).
    let browser = browser_background_element(get_browser_background);
    let toolbar = toolbar_background_element(get_toolbar_background);
    for element in [browser, toolbar] {
        // JS :1893 — this.setGrainLayer(element, texture, textureType);
        // — the INTERNAL delegation (this batch; old=false — the
        // :1902 default — probe U6).
        set_grain_layer(
            element,
            texture,
            texture_type,
            false,
            &set_attribute,
            &style_set_property,
            &get_property_value,
            &parse_float,
        );
    }
    next
}
