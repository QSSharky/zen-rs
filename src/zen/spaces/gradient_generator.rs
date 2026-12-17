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

#[cfg(test)]
#[path = "gradient_generator_branch_tests.rs"]
mod gradient_generator_branch_tests;
