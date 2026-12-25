// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
//! B208 — the «DOM writer» family of ZenMods.mjs: `writeToDom`
//! (`src/zen/mods/ZenMods.mjs:177-254`, Q2011 — size 78, DOM-heavy)
//! and its inner preferences map lambda (`:185-199`, Q2012 — size
//! 15). The port pair: `write_to_dom` drives the browser loop over
//! the host-provided DOM seam traits; `map` is the per-mod
//! preferences precompute the original inlines at :185 (the queue
//! carries it as its OWN row — the R4 citation flips it). Call
//! sites: :99 (the rebuild pipeline) + :511 (init) — the host
//! wiring is the future integration phase (the B242 form); this
//! batch does NOT touch it.
//!
//! NAMES: both NON-FLAT (the family precedent — lifecycle::map
//! B203 / ops::map B205 / dom::map B208: the literal `map` is
//! occupied per module; the B203 literal-name policy rejects
//! prefixed twins; the three `map` ports cover DIFFERENT original
//! units — :185 here vs :87/:500 in ops.rs). Full paths:
//! zen::mods::dom::write_to_dom / ::map.
//!
//! §9 seam note: the §9 row designed «rebuild: impl
//! FnOnce(&[ModPrefsEntry]); init (B205): impl FnOnce(&
//! [ModsMapOutput])» — but BOTH handle carriers lack the per-pref
//! property/type the :185 lambda destructures (ModPrefsEntry.
//! preferences is a u64 ANSWER HANDLE; PreferenceEntry carries
//! only disabledOn). The port therefore owns its DATA carriers
//! (DomModInput/DomPrefInput — the :182/:185 destructuring shapes);
//! the host wiring (B242 form) resolves the handles into them.
//!
//! QUIRKS LEDGER (probe b208_probe.js — Node host-language
//! reimplementation, 47 checks; NOT original-code runs):
//! 1. HOIST (:178-179 comment): the prepared list is computed ONCE
//!    — pref reads happen per mod-pref, NOT per browser window
//!    (O(windows) work hoisted; P2.1: 1 call, 2 browsers).
//! 2. UNBOUND method references (:189-190): `getPref` picks
//!    Services.prefs.getBoolPref/getStringPref WITHOUT a receiver
//!    and calls them bare — the port seams are plain closures;
//!    the host binds (P1.1/P1.4 pin the leg choice).
//! 3. UNDEFINED-property domain (:185/:196): `property?.`
//!    short-circuits — sanitizedProperty None; the pref seam
//!    receives the None key as-is (P1.6); the DOM legs coerce
//!    None to the string "undefined" (the :218/:244/:246 template
//!    legs — P2.12 pins "--undefined"; the :237 setAttribute leg
//!    follows the same JS string-coercion rule, unpinned
//!    separately).
//! 4. VERBATIM literals: the "--" custom-property prefix (:218/
//!    :244/:246), the "div" tag (:231), the "none" display (:232),
//!    the "id" attribute (:233), the "" fallbacks (:191).
//! 5. Disabled branch (:208-222): element.remove() ONLY when the
//!    element EXISTS (:210 — P2.3: absent => no remove, rootRemove
//!    still fires); checkbox prefs SKIP the rootRemove loop
//!    (:215-217 — P2.2).
//! 6. Dropdown (:226-239): value "" => NOTHING — not even a
//!    getElementById (:227 — P2.4); the create-flow ORDER
//!    (:231-234 — P2.5: createElement | display | setAttribute id
//!    | appendChild) then setAttribute prop/value AFTER the append
//!    (:237 — P2.5/P2.6: an existing element skips the create).
//! 7. The enabled-branch switch (:225-250) has NO "checkbox" case
//!    and NO default — checkbox rides NO DOM op (P2.9); an unknown
//!    type likewise (P2.10).
//! 8. `enabled === undefined || enabled` (:186): the Option<bool>
//!    domain — None = undefined => isEnabled true (P1.1); a JSON
//!    null is host-side (the B207 precedent).
//! 9. The Bool value arm in the DOM legs is UNREACHABLE under the
//!    mod-schema type consistency (the leg type decides the value
//!    type — the B207 precedent); DomPrefValue::display() stays
//!    total (the JS String() coercion) — no expect/panic.
//! 10. The element handles are BORROWS: dropping the Box from
//!     get_element_by_id/create_element does NOT remove the element
//!     from the DOM (the host wrapper owns no lifetime).

use super::lib::sanitize_mod_name;

/// The :182 destructuring `({ enabled, preferences, name })` — the
/// per-mod input of the precompute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomModInput {
    /// JS: `enabled` (:182/:186) — None = undefined (quirk 8).
    pub enabled: Option<bool>,
    /// JS: `name` (:182/:184) — the sanitizeModName input; None =>
    /// "theme-undefined" (the lib.rs port).
    pub name: Option<String>,
    /// JS: `preferences` (:182/:185) — the map lambda input.
    pub preferences: Vec<DomPrefInput>,
}

/// The :185 destructuring `({ property, type })`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomPrefInput {
    /// JS: `property` (:185/:196) — the `property?.` optional
    /// chaining: None = undefined (the quirk 3 domain).
    pub property: Option<String>,
    /// JS: `type` (:185/:188/:191) — "checkbox" picks the bool leg,
    /// everything else the string leg; the DOM switch keys on it.
    pub pref_type: String,
}

/// The :193-198 output record of the map lambda.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomPrefOutput {
    /// JS: `property` (:194) — passthrough.
    pub property: Option<String>,
    /// JS: `type` (:195) — passthrough.
    pub pref_type: String,
    /// JS: `sanitizedProperty` (:196) — `property?.replaceAll(DOT_RE,
    /// "-")`; None = the short-circuit (quirk 3).
    pub sanitized_property: Option<String>,
    /// JS: `value` (:197) — see DomPrefValue.
    pub value: DomPrefValue,
}

/// The :197 `value` — dynamic in JS: the getBoolPref leg answers
/// bool, the getStringPref leg a string; the disabled fallback is
/// `false` / `""` (:191). f64-free — Eq derives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomPrefValue {
    /// The checkbox leg (getBoolPref / the false fallback).
    Bool(bool),
    /// The string leg (getStringPref / the "" fallback).
    Str(String),
}

impl DomPrefValue {
    /// The JS String() coercion for the DOM legs (the :237
    /// setAttribute / the :246 setProperty): Str passes through;
    /// the Bool arm is unreachable under the type consistency
    /// (quirk 9) but stays total — `true`/`false` mirror String().
    pub fn display(&self) -> String {
        match self {
            DomPrefValue::Str(s) => s.clone(),
            DomPrefValue::Bool(b) => b.to_string(),
        }
    }
}

/// The host seam: ONE element handle — the :211 `remove`, the :232
/// `style.display`, the :233/:237 `setAttribute` legs. Dropping the
/// handle does NOT touch the DOM (quirk 10 — the host wrapper owns
/// no lifetime).
pub trait ZenDomElement {
    /// JS: `element.remove()` (:211).
    fn remove(&mut self);
    /// JS: `element.style.display = value` (:232 — the port passes
    /// "none" VERBATIM).
    fn set_display(&mut self, value: &str);
    /// JS: `element.setAttribute(name, value)` (:233/:237).
    fn set_attribute(&mut self, name: &str, value: &str);
}

/// The host seam: ONE browser window's DOM surface — the :203-205
/// `browser.document` / `doc.documentElement` folded into one
/// handle; the root-style legs :218/:244/:246. The browsers list
/// itself rides the `browsers` closure (the :203 for-of over
/// nsZenMultiWindowFeature.browsers).
pub trait ZenBrowserDom {
    /// JS: `doc.getElementById(id)` (:209/:228) — None = absent.
    fn get_element_by_id(&mut self, id: &str) -> Option<Box<dyn ZenDomElement>>;
    /// JS: `doc.createElement(tag)` (:231).
    fn create_element(&mut self, tag: &str) -> Box<dyn ZenDomElement>;
    /// JS: `doc.body.appendChild(element)` (:234) — borrowed: the
    /// caller keeps its handle for the post-append setAttribute.
    fn append_child(&mut self, element: &dyn ZenDomElement);
    /// JS: `root.style.removeProperty(name)` (:218/:244) — the port
    /// builds the full "--{}" string.
    fn remove_root_property(&mut self, name: &str);
    /// JS: `root.style.setProperty(name, value)` (:246).
    fn set_root_property(&mut self, name: &str, value: &str);
}

/// Clean-room port of the inner preferences map lambda —
/// `src/zen/mods/ZenMods.mjs:185-199` (Q2012 — the queue row is
/// its OWN; the test cites :185 + imports `map` — the R4 path).
/// The closure captures `enabled` (:186) and the two Services.prefs
/// getters (:189-190) — the port takes them as parameters (quirk 2:
/// the original calls the picked getter UNBOUND).
pub fn map(
    enabled: Option<bool>,
    preferences: &[DomPrefInput],
    mut get_bool_pref: impl FnMut(Option<&str>, bool) -> bool,
    mut get_string_pref: impl FnMut(Option<&str>, &str) -> String,
) -> Vec<DomPrefOutput> {
    // JS: preferences.map(({ property, type }) => {...}) — the
    // output preserves the input order (the Array.map semantics).
    let mut outputs = Vec::with_capacity(preferences.len());
    for pref in preferences {
        // JS: const isEnabled = enabled === undefined || enabled;
        // (quirk 8: None = undefined => true; the `|| enabled` leg
        // is a no-op on the Option<bool> domain).
        let is_enabled = enabled.unwrap_or(true);
        // JS: const getPref = type === "checkbox"
        //     ? Services.prefs.getBoolPref
        //     : Services.prefs.getStringPref;
        let is_checkbox = pref.pref_type == "checkbox";
        // JS: const fallback = type === "checkbox" ? false : "";
        // JS: sanitizedProperty: property?.replaceAll(DOT_RE, "-")
        // — DOT_RE = /\./g (:10); str::replace covers every
        // occurrence (the replaceAll /g mirror).
        let sanitized_property = pref
            .property
            .as_deref()
            .map(|property| property.replace('.', "-"));
        // JS: value: isEnabled ? getPref(property, fallback) :
        //     fallback — the seam receives the None key as-is
        // (quirk 3 / P1.6: the host boundary decides).
        let value = if is_enabled {
            if is_checkbox {
                DomPrefValue::Bool(get_bool_pref(pref.property.as_deref(), false))
            } else {
                DomPrefValue::Str(get_string_pref(pref.property.as_deref(), ""))
            }
        } else if is_checkbox {
            DomPrefValue::Bool(false)
        } else {
            DomPrefValue::Str(String::new())
        };
        outputs.push(DomPrefOutput {
            property: pref.property.clone(),
            pref_type: pref.pref_type.clone(),
            sanitized_property,
            value,
        });
    }
    outputs
}

/// Clean-room port of `#writeToDom` — `src/zen/mods/ZenMods.mjs:
/// 177-254` (Q2011 — the test cites :177; the name is UNIQUE on
/// the original side). The DOM operations ride the seam traits; the
/// browsers list the closure; the pref reads ride the two getters
/// (quirk 2). Returns NOTHING — the JS method is void (:177).
pub fn write_to_dom(
    mods: &[DomModInput],
    mut get_bool_pref: impl FnMut(Option<&str>, bool) -> bool,
    mut get_string_pref: impl FnMut(Option<&str>, &str) -> String,
    browsers: impl FnOnce() -> Vec<Box<dyn ZenBrowserDom>>,
) {
    // The prepared list (:178-201) — the precompute ONCE (quirk 1:
    // the O(windows) hoist — the :178-179 comment: values are
    // global prefs, sanitized names don't vary per window). The JS
    // object keys {enabled, sanitizedName, prefs} map to the local
    // struct.
    struct Prepared {
        enabled: Option<bool>,
        sanitized_name: String,
        prefs: Vec<DomPrefOutput>,
    }
    let prepared: Vec<Prepared> = mods
        .iter()
        .map(|m| Prepared {
            enabled: m.enabled,
            // JS: sanitizedName: this.sanitizeModName(name) (:184)
            // — the lib.rs port; called ONCE per mod (the hoist).
            sanitized_name: sanitize_mod_name(m.name.as_deref()),
            // JS: prefs: preferences.map(({ property, type }) =>
            //     {...}) (:185) — the Q2012 port.
            prefs: map(
                m.enabled,
                &m.preferences,
                &mut get_bool_pref,
                &mut get_string_pref,
            ),
        })
        .collect();

    // JS: for (const browser of nsZenMultiWindowFeature.browsers)
    //     (:203) — the browser order is observable (the P2.11 leg).
    for mut browser in browsers() {
        // JS: const doc = browser.document; (:204)
        //     const root = doc.documentElement; (:205)
        // — the seam folds doc+root into the browser handle.
        for prepared_mod in &prepared {
            // JS: if (enabled !== undefined && !enabled) (:208)
            // — Some(false) only (the quirk 8 domain).
            if matches!(prepared_mod.enabled, Some(false)) {
                // JS: const element = doc.getElementById(sanitizedName);
                //     (:209)
                let element = browser.get_element_by_id(&prepared_mod.sanitized_name);
                // JS: if (element) { element.remove(); } (:210-212)
                // — absent element: NO remove (P2.3).
                if let Some(mut el) = element {
                    el.remove();
                }
                // JS: for (const { type, sanitizedProperty } of prefs)
                //     (:214) — the rootRemove loop.
                for pref in &prepared_mod.prefs {
                    // JS: if (type === "checkbox") { continue; }
                    //     (:215-217)
                    if pref.pref_type == "checkbox" {
                        continue;
                    }
                    // JS: root.style.removeProperty(`--${sanitizedProperty}`)
                    //     (:218) — the template coerces None to
                    //     "undefined" (quirk 3 / P2.12).
                    let name = format!(
                        "--{}",
                        pref.sanitized_property.as_deref().unwrap_or("undefined")
                    );
                    browser.remove_root_property(&name);
                }
                // JS: continue; (:221) — the next mod.
                continue;
            }

            // JS: for (const { type, sanitizedProperty, value } of
            //     prefs) { switch (type) {...} } (:224-251)
            for pref in &prepared_mod.prefs {
                match pref.pref_type.as_str() {
                    // JS: case "dropdown": (:226-240)
                    "dropdown" => {
                        // JS: if (value !== "") (:227) — the strict
                        // compare: a Bool value would pass (the types
                        // differ), but the leg type makes it
                        // unreachable (quirk 9); "" => NOTHING, not
                        // even a getElementById (P2.4).
                        let value_empty = match &pref.value {
                            DomPrefValue::Str(s) => s.is_empty(),
                            DomPrefValue::Bool(_) => false,
                        };
                        if !value_empty {
                            // JS: let element =
                            //     doc.getElementById(sanitizedName);
                            //     (:228)
                            let mut element =
                                browser.get_element_by_id(&prepared_mod.sanitized_name);
                            // JS: if (!element) { create-flow } (:230-235)
                            // — the ORDER is observable (P2.5).
                            if element.is_none() {
                                // JS: element = doc.createElement("div");
                                let mut created = browser.create_element("div");
                                // JS: element.style.display = "none"; (:232)
                                created.set_display("none");
                                // JS: element.setAttribute("id", sanitizedName);
                                //     (:233)
                                created.set_attribute("id", &prepared_mod.sanitized_name);
                                // JS: doc.body.appendChild(element); (:234)
                                browser.append_child(&*created);
                                element = Some(created);
                            }
                            // JS: element.setAttribute(sanitizedProperty,
                            //     value); (:237) — AFTER the append; the
                            // None name coerces to "undefined"
                            // (quirk 3).
                            if let Some(mut el) = element {
                                el.set_attribute(
                                    pref.sanitized_property.as_deref().unwrap_or("undefined"),
                                    &pref.value.display(),
                                );
                            }
                        }
                        // JS: break; (:239)
                    }
                    // JS: case "string": (:242-249)
                    "string" => {
                        // JS: if (value === "") { removeProperty }
                        //     else { setProperty } (:243-247) — the
                        // template + the String() coercion per
                        // (quirks 3/9).
                        let value_empty = match &pref.value {
                            DomPrefValue::Str(s) => s.is_empty(),
                            DomPrefValue::Bool(_) => false,
                        };
                        if value_empty {
                            let name = format!(
                                "--{}",
                                pref.sanitized_property.as_deref().unwrap_or("undefined")
                            );
                            browser.remove_root_property(&name);
                        } else {
                            let name = format!(
                                "--{}",
                                pref.sanitized_property.as_deref().unwrap_or("undefined")
                            );
                            browser.set_root_property(&name, &pref.value.display());
                        }
                        // JS: break; (:248)
                    }
                    // JS: (no default case — an unknown type rides
                    //     NOTHING; P2.10)
                    _ => {}
                }
            }
        }
    }
}
