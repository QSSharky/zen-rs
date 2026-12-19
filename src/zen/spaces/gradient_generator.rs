// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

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

#[cfg(test)]
#[path = "gradient_generator_branch_tests.rs"]
mod gradient_generator_branch_tests;
