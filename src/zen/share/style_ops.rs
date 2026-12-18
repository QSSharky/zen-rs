// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B235: the ZenShareManager style/subtitle helpers family
// --- (ZenShareManager.mjs :323/:342/:353/:364) —
// --- Q2319/Q2320/Q2321/Q2322 — 4 порта (QUESTIONS
// --- #30; проба b235_probe.js PROBE_OK). Seam-паттерн B223+
// --- (DOM-цепи через швы — leg-свидетели; литералы port-side
// --- в ноге шва — B230-прецедент). Leading-`#` у приватных
// --- снят канонизатором (B171). ПАРЫ: serialize_ops.rs —
// --- семья сериализации (B233); этот модуль — style/subtitle
// --- хелперы того же менеджера.

/// Clean-room port: the CSS color parser
/// (`#parseCssColor(value)` —
/// `src/zen/share/ZenShareManager.mjs:323`, Q2319 — size 13 —
/// PRIVATE, PURE — БЕЗ швов): the hex-regex arm
/// (`/^#([0-9a-f]{3}|[0-9a-f]{6})$/i` — ASCII-only pattern →
/// strip_prefix + длина {3,6} + is_ascii_hexdigit — точное
/// зеркало /i-флага, B233-прецедент) + the 3-digit expansion
/// (каждый символ удваивается) + the parseInt-лестница по
/// парам [0,2,4] ИЛИ the number-run arm
/// (`/\d+(\.\d+)?/g` — посимвольный скан: цифровая серия +
/// необязательная точка-с-цифрой; slice(0,3) + guard
/// length === 3, иначе None). Возврат: Option<[f64; 3]> —
/// JS-массив из ровно 3 чисел (hex-ветка — целые 0-255 как
/// f64; number-ветка — Number() = f64) либо null → None.
/// Проба b235_probe.js P1/P2 + purity.
pub fn parse_css_color(value: &str) -> Option<[f64; 3]> {
    // JS: const hex = value.trim().match(/^#([0-9a-f]{3}|[0-9a-f]{6})$/i)?.[1];
    // (trim: Rust trims Unicode White_Space — JS \s-семантика
    // для CSS-цветов эквивалентна; quirk-заметка в FINDINGS).
    let trimmed = value.trim();
    if let Some(hex) = match_hex_color(trimmed) {
        // JS: const full = hex.length === 3
        //   ? [...hex].map(ch => ch + ch).join("") : hex; —
        // 3-значная форма раскрывается посимвольно (hex —
        // ASCII → char-уровень точен).
        let full: String = if hex.chars().count() == 3 {
            hex.chars().flat_map(|ch| [ch, ch]).collect()
        } else {
            hex.to_string()
        };
        // JS: return [0, 2, 4].map(i => parseInt(full.slice(i, i + 2), 16));
        // — full — ASCII-hex → byte-slice по границам пар точен;
        // from_str_radix не может упасть (символы валидированы).
        let mut rgb = [0.0f64; 3];
        for (i, start) in [0usize, 2, 4].into_iter().enumerate() {
            rgb[i] = u32::from_str_radix(&full[start..start + 2], 16).unwrap_or(0) as f64;
        }
        return Some(rgb);
    }
    // JS: const numbers = value.match(/\d+(\.\d+)?/g)?.slice(0, 3).map(Number);
    let runs = extract_number_runs(value);
    // JS: return numbers?.length === 3 ? numbers : null; — slice(0,3)
    // даёт длину 3 ТОЛЬКО если исходных серий >= 3; map(Number)
    // — f64-парсинг (IEEE754 round-to-nearest — Rust парсит
    // идентично); ведущие нули («007») — 7.0 в обеих языках.
    if runs.len() >= 3 {
        Some([
            parse_js_number(&runs[0]),
            parse_js_number(&runs[1]),
            parse_js_number(&runs[2]),
        ])
    } else {
        None
    }
}

/// PRIVATE helper (Q2319-нога): the hex-regex mirror
/// (`/^#([0-9a-f]{3}|[0-9a-f]{6})$/i` → strip_prefix(«#») +
/// длина {3,6} + все символы ASCII-hex). Приватный helper —
/// B233 is_shareable_url прецедент. Some(s) = the JS capture
/// group; None = the regex did not match.
fn match_hex_color(trimmed: &str) -> Option<&str> {
    let rest = trimmed.strip_prefix('#')?;
    if rest.len() != 3 && rest.len() != 6 {
        return None;
    }
    if !rest.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    Some(rest)
}

/// PRIVATE helper (Q2319-нога): the `/\d+(\.\d+)?/g` mirror —
/// посимвольный скан: цифровая серия (\d+ — ASCII 0-9 в JS) +
/// необязательная группа «.цифровая серия» (точка присоединяется
/// только если за ней СЛЕДУЕТ цифра — «12.» даёт просто «12»).
/// Возврат — все найденные серии в порядке JS-match'ов.
fn extract_number_runs(value: &str) -> Vec<String> {
    let chars: Vec<char> = value.chars().collect();
    let mut runs: Vec<String> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let mut run: Vec<char> = Vec::new();
            while i < chars.len() && chars[i].is_ascii_digit() {
                run.push(chars[i]);
                i += 1;
            }
            // JS: (\.\d+)? — точка с ОБЯЗАТЕЛЬНОЙ цифровой хвостой.
            if i + 1 < chars.len() && chars[i] == '.' && chars[i + 1].is_ascii_digit() {
                run.push('.');
                i += 1;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    run.push(chars[i]);
                    i += 1;
                }
            }
            runs.push(run.into_iter().collect());
        } else {
            i += 1;
        }
    }
    runs
}

/// PRIVATE helper (Q2319-нога): the Number() mirror — f64
/// parse. Серии regex'а — только цифры + опциональная точка с
/// цифрой → парсинг не может упасть (unwrap_or — недостижимый
/// fallback).
fn parse_js_number(run: &str) -> f64 {
    run.parse::<f64>().unwrap_or(0.0)
}

/// Clean-room port: the overlay-styles loader
/// (`#ensureStyles()` —
/// `src/zen/share/ZenShareManager.mjs:342`, Q2320 — size 10 —
/// PRIVATE): the stylesLoaded guard + the VERBATIM sheet URI
/// leg («chrome://browser/content/zen-styles/zen-share.css» —
/// port-side литерал; второй аргумент loadSheetUsingURIString —
/// windowUtils.AUTHOR_SHEET — AMBIENT-константа → host-wired
/// (B234 gNavToolbox-прецедент); шов несёт 1 аргумент).
/// Состояние `#stylesLoaded` — host-side (порт без состояния —
/// B234 Q3027-прецедент; флаг читается входным параметром).
/// 0/1 нога (проба b235_probe.js P3 + purity).
pub fn ensure_styles(styles_loaded: bool, load_sheet_using_uri_string: impl FnOnce(&str)) {
    // JS: if (this.#stylesLoaded) { return; } — the guard.
    if styles_loaded {
        return;
    }
    // JS: this.#stylesLoaded = true; — the state flip is
    // host-side (the caller updates its flag after the call).
    // JS: window.windowUtils.loadSheetUsingURIString(
    //   "chrome://browser/content/zen-styles/zen-share.css",
    //   window.windowUtils.AUTHOR_SHEET);
    load_sheet_using_uri_string("chrome://browser/content/zen-styles/zen-share.css");
}

/// Clean-room port: the host-tab subtitle setter
/// (`#setHostTabSubtitle(browser, subtitle)` —
/// `src/zen/share/ZenShareManager.mjs:353`, Q2321 — size 10 —
/// PRIVATE): the getTabForBrowser leg (gBrowser ambient) +
/// the !tab TRUTHINESS guard + the setAttribute(«zen-
/// show-sublabel», subtitle) leg + the querySelector(«zen-
/// tab-sublabel»)/l10n.setArgs legs (VERBATIM селектор +
/// ключ «tabSubtitle»; the querySelector result flows into
/// setArgs WITHOUT a null check — the port mirrors the
/// Option: None = the JS null, quirk kept) — 1/4 legs
/// (проба b235_probe.js P4 + purity). Leading-`#` снят
/// канонизатором (B171).
pub fn set_host_tab_subtitle(
    browser: u64,
    subtitle: &str,
    get_tab_for_browser: impl FnOnce(u64) -> Option<u64>,
    set_attribute: impl FnOnce(u64, &str, &str),
    query_selector: impl FnOnce(u64, &str) -> Option<u64>,
    set_l10n_args: impl FnOnce(Option<u64>, &str, &str),
) {
    // JS: const tab = gBrowser.getTabForBrowser(browser); —
    // the gBrowser ambient через шов-ногу.
    let tab = get_tab_for_browser(browser);
    // JS: if (!tab) { return; } — the TRUTHINESS guard
    // (null/undefined → None; элемент никогда falsy).
    let Some(tab) = tab else {
        return;
    };
    // JS: tab.setAttribute("zen-show-sublabel", subtitle); —
    // the VERBATIM attribute + the subtitle flow.
    set_attribute(tab, "zen-show-sublabel", subtitle);
    // JS: document.l10n.setArgs(tab.querySelector(".zen-tab-
    // sublabel"), { tabSubtitle: subtitle }); — the
    // querySelector result (possibly null — БЕЗ null-check в
    // JS) flows into the setArgs leg as an Option.
    let sublabel = query_selector(tab, ".zen-tab-sublabel");
    set_l10n_args(sublabel, "tabSubtitle", subtitle);
}

/// Clean-room port: the host-tab subtitle clearer
/// (`#clearHostTabSubtitle(browser)` —
/// `src/zen/share/ZenShareManager.mjs:364`, Q2322 — size 10 —
/// PRIVATE): the getTabForBrowser leg + the optional-chain
/// guard `!tab?.hasAttribute("zen-show-sublabel")` (tab None
/// → короткое замыкание БЕЗ legs has_attribute; the
/// TRUTHINESS guard на результате) + the removeAttribute
/// ( «zen-show-sublabel») leg + the querySelector/l10n.setArgs
/// legs with the VERBATIM «zen-default-pinned» default —
/// 1/2/5 legs (проба b235_probe.js P5 + purity). Leading-`#`
/// снят канонизатором (B171).
pub fn clear_host_tab_subtitle(
    browser: u64,
    get_tab_for_browser: impl FnOnce(u64) -> Option<u64>,
    has_attribute: impl FnOnce(u64, &str) -> bool,
    remove_attribute: impl FnOnce(u64, &str),
    query_selector: impl FnOnce(u64, &str) -> Option<u64>,
    set_l10n_args: impl FnOnce(Option<u64>, &str, &str),
) {
    // JS: const tab = gBrowser.getTabForBrowser(browser);
    let tab = get_tab_for_browser(browser);
    // JS: if (!tab?.hasAttribute("zen-show-sublabel")) {
    // return; } — the optional chain: tab None
    // short-circuits (has_attribute НЕ вызывается); guard
    // TRUTHINESS на результате.
    if let Some(tab) = tab {
        if !has_attribute(tab, "zen-show-sublabel") {
            return;
        }
        // JS: tab.removeAttribute("zen-show-sublabel");
        remove_attribute(tab, "zen-show-sublabel");
        // JS: document.l10n.setArgs(tab.querySelector(".zen-tab-
        // sublabel"), { tabSubtitle: "zen-default-pinned" }); —
        // the VERBATIM default literal port-side.
        let sublabel = query_selector(tab, ".zen-tab-sublabel");
        set_l10n_args(sublabel, "tabSubtitle", "zen-default-pinned");
    }
}
