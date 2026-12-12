// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Clean-room `getAccentColorForUI(accentColor, isDarkMode)` without DOM/`this`.
///
/// Original `ZenGradientGenerator.mjs`:
/// dark mode returns original RGB; grayscale is unchanged; otherwise
/// `rgbToHsl`, `saturation=min(1,s+0.3)`, `targetLightness=this.isDarkMode?0.62:0.42`,
/// `lightness=l*0.4+targetLightness*0.6`, `hslToRgb(h/360,saturation,lightness)`.
/// `is_dark_mode` is original argument; `instance_is_dark_mode` is original `this.isDarkMode`.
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

/// Clean-room `addColorToCustomList(color)`.
///
/// Original `ZenGradientGenerator.mjs`: XUL `hbox.zen-theme-picker-custom-list-item`, `data-color=color`,
/// `--zen-theme-picker-dot-color`, `label.textContent=color`, `command` `removeCustomColor`, `customColorList.appendChild`.
/// No DOM/`MozXULElement`, no `querySelector`, no `setAttribute`, no style, no `addEventListener`, no `removeCustomColor`.
/// Appends `CustomColorListItem{color, remove_command_requested}`; no no-op. `appendChild` order preserved.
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

/// Clean-room `async addCustomColor()`.
///
/// Original `ZenGradientGenerator.mjs`: `color=customColorInput.value`, empty return;
/// `colorOpacity=...??1`, `<1`, `Math.round(opacity*255).toString(16).padStart(2,"0").toUpperCase()`;
/// `#` + 7-length append; `#` prefix for `[0-9A-Fa-f]{3,6}`; hidden custom dot prepend; input reset; `updateCurrentWorkspace`.
/// No async, no DOM/XUL, no `document`, no `createElement`, no `prepend`, no `updateCurrentWorkspace`, no `addColorToCustomList`.
/// no no-op, no unknown kind. `None` empty color. `color_opacity` `None=1`.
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
