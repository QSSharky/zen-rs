// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::mods::{build_mods_list, ModEntry, ModOption, ModPreference};

type Log = Rc<RefCell<Vec<String>>>;
type PlainListener = Box<dyn FnMut()>;
type EventListener = Box<dyn FnMut(&String)>;

/// Runtime configuration shared by the port run and the reference model.
#[derive(Clone)]
struct Cfg {
    mods_list_present: bool,
    do_not_rebuild: bool,
    mods_err: bool,
    prefs_err: bool,
    typed_value: String,
    selected_value: String,
    format_msg: String,
    mod_id_attr: String,
    zen_pref_attr: String,
    pressed_present: bool,
    checked_present: bool,
    bool_pref: bool,
    confirm_ok: bool,
    browser_elem_present: bool,
    fire_timeout: bool,
}

impl Default for Cfg {
    fn default() -> Self {
        Cfg {
            mods_list_present: true,
            do_not_rebuild: false,
            mods_err: false,
            prefs_err: false,
            typed_value: "typed".to_string(),
            selected_value: "none".to_string(),
            format_msg: "remove-msg".to_string(),
            mod_id_attr: "mod-42".to_string(),
            zen_pref_attr: "pref-key".to_string(),
            pressed_present: false,
            checked_present: false,
            bool_pref: false,
            confirm_ok: true,
            browser_elem_present: false,
            fire_timeout: false,
        }
    }
}

#[derive(Clone)]
struct Stores {
    plain: Rc<RefCell<Vec<(String, String, PlainListener)>>>,
    with_event: Rc<RefCell<Vec<(String, String, EventListener)>>>,
}

impl Stores {
    fn new() -> Stores {
        Stores {
            plain: Rc::new(RefCell::new(Vec::new())),
            with_event: Rc::new(RefCell::new(Vec::new())),
        }
    }
}

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn mod_entry(
    name: &str,
    version: Option<&str>,
    enabled: Option<bool>,
    id: &str,
    description: &str,
    homepage: Option<&str>,
    has_preferences: bool,
) -> ModEntry {
    ModEntry {
        name: name.to_string(),
        version: version.map(str::to_string),
        enabled,
        id: id.to_string(),
        description: description.to_string(),
        homepage: homepage.map(str::to_string),
        has_preferences,
    }
}

fn option(label: &str, value_type: &str, value_text: &str) -> ModOption {
    ModOption {
        label: label.to_string(),
        value_type: value_type.to_string(),
        value_text: value_text.to_string(),
    }
}

fn dropdown_pref(
    property: &str,
    label: &str,
    placeholder: Option<&str>,
    default_value: Option<&str>,
    options: Vec<ModOption>,
) -> ModPreference {
    ModPreference {
        property: property.to_string(),
        label: label.to_string(),
        pref_type: "dropdown".to_string(),
        placeholder: placeholder.map(str::to_string),
        default_value: default_value.map(str::to_string),
        default_bool: None,
        options,
    }
}

fn checkbox_pref(property: &str, label: &str, default_bool: Option<bool>) -> ModPreference {
    ModPreference {
        property: property.to_string(),
        label: label.to_string(),
        pref_type: "checkbox".to_string(),
        placeholder: None,
        default_value: None,
        default_bool,
        options: Vec::new(),
    }
}

fn string_pref(
    property: &str,
    label: &str,
    placeholder: Option<&str>,
    default_value: Option<&str>,
) -> ModPreference {
    ModPreference {
        property: property.to_string(),
        label: label.to_string(),
        pref_type: "string".to_string(),
        placeholder: placeholder.map(str::to_string),
        default_value: default_value.map(str::to_string),
        default_bool: None,
        options: Vec::new(),
    }
}

/// Runs the port with one handle per observed seam; B = String token, E = String
/// (event value = target token).
#[allow(clippy::too_many_arguments)]
fn run_build_mods_list(
    log: &Log,
    stores: &Stores,
    mods: &[ModEntry],
    prefs: &[ModPreference],
    cfg: &Cfg,
) {
    let l = log.clone();
    let plain = stores.plain.clone();
    let with_event = stores.with_event.clone();
    let counter = Rc::new(RefCell::new(0usize));
    let mods_vec = mods.to_vec();
    let prefs_vec = prefs.to_vec();

    let mods_list_present = cfg.mods_list_present;
    let do_not_rebuild = cfg.do_not_rebuild;
    let mods_err = cfg.mods_err;
    let prefs_err = cfg.prefs_err;
    let typed_value = cfg.typed_value.clone();
    let selected_value = cfg.selected_value.clone();
    let format_msg = cfg.format_msg.clone();
    let mod_id_attr = cfg.mod_id_attr.clone();
    let zen_pref_attr = cfg.zen_pref_attr.clone();
    let pressed_present = cfg.pressed_present;
    let checked_present = cfg.checked_present;
    let bool_pref = cfg.bool_pref;
    let confirm_ok = cfg.confirm_ok;
    let browser_elem_present = cfg.browser_elem_present;
    let fire_timeout = cfg.fire_timeout;

    build_mods_list(
        {
            let l = l.clone();
            move || {
                l.borrow_mut().push("get_mods_list".to_string());
                if mods_list_present {
                    Some("mods-list".to_string())
                } else {
                    None
                }
            }
        },
        do_not_rebuild,
        {
            let l = l.clone();
            move |value: bool| {
                l.borrow_mut().push(format!("dnrb:{value}"));
            }
        },
        {
            let l = l.clone();
            move || {
                l.borrow_mut().push("get_mods".to_string());
                if mods_err {
                    Err(())
                } else {
                    Ok(mods_vec.clone())
                }
            }
        },
        |a: &str, b: &str| a.cmp(b),
        |name: &str| name.replace(' ', "-"),
        {
            let l = l.clone();
            move |entry: &ModEntry| {
                l.borrow_mut().push(format!("get_prefs:{}", entry.id));
                if prefs_err {
                    Err(())
                } else {
                    Ok(prefs_vec.clone())
                }
            }
        },
        {
            let l = l.clone();
            let counter = counter.clone();
            move |tag: &str| {
                let mut n = counter.borrow_mut();
                *n += 1;
                let token = format!("e{}", *n);
                l.borrow_mut().push(format!("create:{tag}:{token}"));
                token
            }
        },
        {
            let l = l.clone();
            let counter = counter.clone();
            move |tag: &str| {
                let mut n = counter.borrow_mut();
                *n += 1;
                let token = format!("e{}", *n);
                l.borrow_mut().push(format!("xul:{tag}:{token}"));
                token
            }
        },
        {
            let l = l.clone();
            let counter = counter.clone();
            move |markup: &str| {
                let mut n = counter.borrow_mut();
                *n += 1;
                let token = format!("e{}", *n);
                l.borrow_mut().push(format!("fragment:{token}:{markup}"));
                token
            }
        },
        {
            let l = l.clone();
            move |parent: &String, sel: &str| {
                l.borrow_mut().push(format!("query:{parent}:{sel}"));
                format!("q:{sel}")
            }
        },
        {
            let l = l.clone();
            move |parent: &String, sel: &str| {
                l.borrow_mut().push(format!("closest:{parent}:{sel}"));
                format!("q:{sel}")
            }
        },
        {
            let l = l.clone();
            move |parent: &String, child: &String| {
                l.borrow_mut().push(format!("append:{parent}:{child}"));
            }
        },
        {
            let l = l.clone();
            move |token: &String, value: &str| {
                l.borrow_mut().push(format!("class:{token}:{value}"));
            }
        },
        {
            let l = l.clone();
            move |token: &String, value: &str| {
                l.borrow_mut().push(format!("text:{token}:{value}"));
            }
        },
        {
            let l = l.clone();
            move |token: &String, value: &str| {
                l.borrow_mut().push(format!("id:{token}:{value}"));
            }
        },
        {
            let l = l.clone();
            move |token: &String, value: bool| {
                l.borrow_mut().push(format!("pressed:{token}:{value}"));
            }
        },
        {
            let l = l.clone();
            move |token: &String, value: &str| {
                l.borrow_mut().push(format!("value:{token}:{value}"));
            }
        },
        {
            let l = l.clone();
            let typed_value = typed_value.clone();
            move |token: &String| {
                l.borrow_mut()
                    .push(format!("get_value:{token}:{typed_value}"));
                typed_value.clone()
            }
        },
        {
            let l = l.clone();
            let selected_value = selected_value.clone();
            move |token: &String| {
                l.borrow_mut()
                    .push(format!("selected_value:{token}:{selected_value}"));
                selected_value.clone()
            }
        },
        {
            let l = l.clone();
            move |token: &String, value: &str| {
                l.borrow_mut().push(format!("add_class:{token}:{value}"));
            }
        },
        {
            let l = l.clone();
            move |token: &String, name: &str, value: &str| {
                l.borrow_mut()
                    .push(format!("attr_set:{token}:{name}:{value}"));
            }
        },
        {
            let l = l.clone();
            move |token: &String, name: &str| {
                l.borrow_mut().push(format!("attr_remove:{token}:{name}"));
            }
        },
        {
            let l = l.clone();
            move |token: &String, name: &str| {
                let result = if name == "pressed" {
                    pressed_present
                } else {
                    checked_present
                };
                l.borrow_mut()
                    .push(format!("has_attr:{token}:{name}:{result}"));
                result
            }
        },
        {
            let l = l.clone();
            let mod_id_attr = mod_id_attr.clone();
            let zen_pref_attr = zen_pref_attr.clone();
            move |token: &String, name: &str| {
                let value = if name == "zen-mod-id" {
                    mod_id_attr.clone()
                } else {
                    zen_pref_attr.clone()
                };
                l.borrow_mut()
                    .push(format!("get_attr:{token}:{name}:{value}"));
                value
            }
        },
        {
            let l = l.clone();
            move |id: &str| {
                l.borrow_mut().push(format!("by_id:{id}"));
                format!("byid:{id}")
            }
        },
        {
            let l = l.clone();
            move |token: &String, id: &str| {
                l.borrow_mut().push(format!("l10n:{token}:{id}"));
            }
        },
        {
            let l = l.clone();
            move |token: &String, id: &str, name: &str| {
                l.borrow_mut()
                    .push(format!("l10n_named:{token}:{id}:{name}"));
            }
        },
        {
            let l = l.clone();
            let format_msg = format_msg.clone();
            move |id: &str| {
                l.borrow_mut()
                    .push(format!("format_l10n:{id}:{format_msg}"));
                format_msg.clone()
            }
        },
        {
            let l = l.clone();
            move |msg: &str| {
                l.borrow_mut().push(format!("confirm:{msg}:{confirm_ok}"));
                confirm_ok
            }
        },
        {
            let l = l.clone();
            move |token: &String| {
                l.borrow_mut().push(format!("dialog_close:{token}"));
            }
        },
        {
            let l = l.clone();
            move |token: &String| {
                l.borrow_mut().push(format!("show_modal:{token}"));
            }
        },
        {
            let l = l.clone();
            move |url: &str, target: &str| {
                l.borrow_mut().push(format!("open_window:{url}:{target}"));
            }
        },
        {
            let l = l.clone();
            let plain = plain.clone();
            move |token: &String, event: &str, cb: PlainListener| {
                l.borrow_mut().push(format!("listen:{token}:{event}"));
                plain
                    .borrow_mut()
                    .push((token.clone(), event.to_string(), cb));
            }
        },
        {
            let l = l.clone();
            let with_event = with_event.clone();
            move |token: &String, event: &str, cb: EventListener| {
                l.borrow_mut().push(format!("listen_event:{token}:{event}"));
                with_event
                    .borrow_mut()
                    .push((token.clone(), event.to_string(), cb));
            }
        },
        {
            let l = l.clone();
            move |handler: EventListener, delay: u64| {
                l.borrow_mut().push(format!("debounce:{delay}"));
                handler
            }
        },
        move |event: &String| event.clone(),
        {
            let l = l.clone();
            move |ms: u64, mut cb: PlainListener| {
                l.borrow_mut().push(format!("timeout:{ms}"));
                if fire_timeout {
                    cb();
                    l.borrow_mut().push("timeout_fired".to_string());
                }
            }
        },
        {
            let l = l.clone();
            move |property: &str, default: &str| {
                l.borrow_mut()
                    .push(format!("get_str_pref:{property}:{default}"));
                format!("saved:{property}")
            }
        },
        {
            let l = l.clone();
            move |property: &str, value: &str| {
                l.borrow_mut()
                    .push(format!("set_str_pref:{property}:{value}"));
            }
        },
        {
            let l = l.clone();
            move |property: &str, default: bool| {
                l.borrow_mut()
                    .push(format!("get_bool_pref:{property}:{default}:{bool_pref}"));
                bool_pref
            }
        },
        {
            let l = l.clone();
            move |key: &str, value: bool| {
                l.borrow_mut().push(format!("set_bool_pref:{key}:{value}"));
            }
        },
        {
            let l = l.clone();
            let counter = counter.clone();
            move |tag: &str| {
                let mut n = counter.borrow_mut();
                *n += 1;
                let token = format!("e{}", *n);
                l.borrow_mut().push(format!("create_browser:{tag}:{token}"));
                token
            }
        },
        {
            let l = l.clone();
            move |id: &str| {
                if browser_elem_present {
                    l.borrow_mut().push(format!("browser_by_id:{id}:true"));
                    Some(format!("be:{id}"))
                } else {
                    l.borrow_mut().push(format!("browser_by_id:{id}:false"));
                    None
                }
            }
        },
        {
            let l = l.clone();
            move |token: &String| {
                l.borrow_mut().push(format!("append_body:{token}"));
            }
        },
        {
            let l = l.clone();
            move |token: &String, value: &str| {
                l.borrow_mut().push(format!("display:{token}:{value}"));
            }
        },
        {
            let l = l.clone();
            move || {
                l.borrow_mut().push("query_root:root".to_string());
                "root".to_string()
            }
        },
        {
            let l = l.clone();
            move |token: &String, prop: &str| {
                l.borrow_mut().push(format!("style_remove:{token}:{prop}"));
            }
        },
        {
            let l = l.clone();
            move |token: &String, prop: &str, value: &str| {
                l.borrow_mut()
                    .push(format!("style_set:{token}:{prop}:{value}"));
            }
        },
        {
            let l = l.clone();
            move |id: &str| {
                l.borrow_mut().push(format!("zen_remove:{id}"));
            }
        },
        {
            let l = l.clone();
            move |id: &str| {
                l.borrow_mut().push(format!("zen_disable:{id}"));
            }
        },
        {
            let l = l.clone();
            move |id: &str| {
                l.borrow_mut().push(format!("zen_enable:{id}"));
            }
        },
        {
            let l = l.clone();
            move || {
                l.borrow_mut().push("trigger_update".to_string());
            }
        },
        {
            let l = l.clone();
            move |msg: &str| {
                l.borrow_mut().push(format!("warn:{msg}"));
            }
        },
        {
            let l = l.clone();
            move |mods_list: &String, mod_list: &String| {
                l.borrow_mut()
                    .push(format!("replace_children:{mods_list}:{mod_list}"));
            }
        },
        {
            let l = l.clone();
            move |token: &String| {
                l.borrow_mut().push(format!("remove:{token}"));
            }
        },
    );
}

/// Verbatim item template from `zen-settings.js:327-341` with the two
/// conditional button parts and the mod id interpolated.
fn item_markup(configure: &str, homepage: &str, id: &str) -> String {
    format!(
        "\n        <vbox class=\"zenThemeMarketplaceItem\">\n          <vbox class=\"zenThemeMarketplaceItemContent\">\n            <hbox flex=\"1\" id=\"zenThemeMarketplaceItemContentHeader\">\n              <label><h3 class=\"zenThemeMarketplaceItemTitle\"></h3></label>\n            </hbox>\n            <description class=\"description-deemphasized zenThemeMarketplaceItemDescription\"></description>\n          </vbox>\n          <hbox class=\"zenThemeMarketplaceItemActions\">\n            {}\n            {}\n            <button class=\"zenThemeMarketplaceItemUninstallButton\" data-l10n-id=\"zen-theme-marketplace-remove-button\" zen-mod-id=\"{}\"></button>\n          </hbox>\n        </vbox>\n      ",
        configure, homepage, id
    )
}

/// Verbatim checkbox template from `zen-settings.js:597-601`.
const CHECKBOX_MARKUP: &str = "\n                <hbox class=\"zenThemeMarketplaceItemPreference\">\n                  <checkbox class=\"zenThemeMarketplaceItemPreferenceCheckbox\"></checkbox>\n                </hbox>\n              ";

/// Independent reference model of the observed `_buildModsList()` contract
/// (`zen-settings.js:308-713`): guards, sort, per-mod skeleton, listeners,
/// preference sections, tail. Mirrors the seam-call sequence only.
#[allow(clippy::too_many_arguments)]
fn reference_build(log: &mut Vec<String>, mods: &[ModEntry], prefs: &[ModPreference], cfg: &Cfg) {
    let mut counter = 0usize;
    log.push("get_mods_list".to_string());
    if !cfg.mods_list_present {
        return;
    }
    if cfg.do_not_rebuild {
        log.push("dnrb:false".to_string());
        return;
    }
    log.push("get_mods".to_string());
    if cfg.mods_err {
        return;
    }
    let mut sorted: Vec<&ModEntry> = mods.iter().collect();
    sorted.sort_by(|a, b| a.name.cmp(&b.name));
    counter += 1;
    let mod_list = format!("e{}", counter);
    log.push(format!("create:div:{mod_list}"));

    for entry in &sorted {
        let sanitized = entry.name.replace(' ', "-");
        let is_enabled = entry.enabled.unwrap_or(true);
        let homepage: Option<&str> = entry.homepage.as_deref().filter(|u| !u.is_empty());
        let has_prefs = entry.has_preferences;

        let configure_markup = if has_prefs {
            format!(
                "<button id=\"zenThemeMarketplaceItemConfigureButton-{}\" class=\"zenThemeMarketplaceItemConfigureButton\" hidden=\"true\"></button>",
                sanitized
            )
        } else {
            String::new()
        };
        let homepage_markup = if homepage.is_some() {
            format!(
                "<button id=\"zenThemeMarketplaceItemHomePageLink-{}\" class=\"zenThemeMarketplaceItemHomepageButton\" zen-mod-id=\"{}\"></button>",
                sanitized, entry.id
            )
        } else {
            String::new()
        };
        counter += 1;
        let frag = format!("e{}", counter);
        log.push(format!(
            "fragment:{frag}:{}",
            item_markup(&configure_markup, &homepage_markup, &entry.id)
        ));
        let mod_name = format!(
            "{} (v{})",
            entry.name,
            entry.version.as_deref().unwrap_or("1.0.0")
        );

        log.push(format!("query:{frag}:.zenThemeMarketplaceItem"));
        let base = "q:.zenThemeMarketplaceItem".to_string();
        log.push(format!(
            "query:{frag}:#zenThemeMarketplaceItemContentHeader"
        ));
        let base_header = "q:#zenThemeMarketplaceItemContentHeader".to_string();

        counter += 1;
        let dialog = format!("e{}", counter);
        log.push(format!("create:dialog:{dialog}"));
        counter += 1;
        let main_dialog_div = format!("e{}", counter);
        log.push(format!("create:div:{main_dialog_div}"));
        counter += 1;
        let header_div = format!("e{}", counter);
        log.push(format!("create:div:{header_div}"));
        counter += 1;
        let header_title = format!("e{}", counter);
        log.push(format!("create:h3:{header_title}"));
        counter += 1;
        let close_button = format!("e{}", counter);
        log.push(format!("create:button:{close_button}"));
        counter += 1;
        let content_div = format!("e{}", counter);
        log.push(format!("create:div:{content_div}"));
        counter += 1;
        let moz_toggle = format!("e{}", counter);
        log.push(format!("create:moz-toggle:{moz_toggle}"));

        log.push(format!(
            "class:{main_dialog_div}:zenThemeMarketplaceItemPreferenceDialog"
        ));
        log.push(format!(
            "class:{header_div}:zenThemeMarketplaceItemPreferenceDialogTopBar"
        ));
        log.push(format!("text:{header_title}:{mod_name}"));
        log.push(format!(
            "l10n_named:{header_title}:zen-theme-marketplace-theme-header-title:{sanitized}"
        ));
        log.push(format!("class:{header_title}:zenThemeMarketplaceItemTitle"));
        log.push(format!("id:{close_button}:{sanitized}-modal-close"));
        log.push(format!(
            "l10n:{close_button}:zen-theme-marketplace-close-modal"
        ));
        log.push(format!("id:{content_div}:{sanitized}-preferences-content"));
        log.push(format!(
            "class:{content_div}:zenThemeMarketplaceItemPreferenceDialogContent"
        ));
        log.push(format!(
            "class:{moz_toggle}:zenThemeMarketplaceItemPreferenceToggle"
        ));
        log.push(format!("pressed:{moz_toggle}:{is_enabled}"));
        log.push(format!(
            "l10n:{moz_toggle}:zen-theme-marketplace-toggle-{}-button",
            if is_enabled { "enabled" } else { "disabled" }
        ));

        log.push(format!("append:{base_header}:{moz_toggle}"));
        log.push(format!("append:{header_div}:{header_title}"));
        log.push(format!("append:{header_div}:{close_button}"));
        log.push(format!("append:{main_dialog_div}:{header_div}"));
        log.push(format!("append:{main_dialog_div}:{content_div}"));
        log.push(format!("append:{dialog}:{main_dialog_div}"));
        log.push(format!("append:{base}:{dialog}"));

        log.push(format!("listen:{close_button}:click"));
        log.push(format!("listen_event:{moz_toggle}:toggle"));

        log.push(format!("query:{frag}:.zenThemeMarketplaceItemTitle"));
        let title = "q:.zenThemeMarketplaceItemTitle".to_string();
        log.push(format!("text:{title}:{mod_name}"));
        log.push(format!("query:{frag}:.zenThemeMarketplaceItemDescription"));
        let description_element = "q:.zenThemeMarketplaceItemDescription".to_string();
        log.push(format!("text:{description_element}:{}", entry.description));

        log.push(format!(
            "query:{frag}:.zenThemeMarketplaceItemUninstallButton"
        ));
        let uninstall_button = "q:.zenThemeMarketplaceItemUninstallButton".to_string();
        log.push(format!("listen_event:{uninstall_button}:click"));

        if homepage.is_some() {
            log.push(format!(
                "query:{frag}:.zenThemeMarketplaceItemHomepageButton"
            ));
            let homepage_button = "q:.zenThemeMarketplaceItemHomepageButton".to_string();
            log.push(format!("listen:{homepage_button}:click"));
        }

        if has_prefs {
            log.push(format!(
                "query:{frag}:.zenThemeMarketplaceItemConfigureButton"
            ));
            let configure_button = "q:.zenThemeMarketplaceItemConfigureButton".to_string();
            log.push(format!("listen:{configure_button}:click"));
            if is_enabled {
                log.push(format!(
                    "query:{frag}:.zenThemeMarketplaceItemConfigureButton"
                ));
                log.push(format!("attr_remove:{configure_button}:hidden"));
            }
        }

        log.push(format!("get_prefs:{}", entry.id));
        if cfg.prefs_err {
            return;
        }

        if !prefs.is_empty() {
            counter += 1;
            let wrapper = format!("e{}", counter);
            log.push(format!("xul:vbox:{wrapper}"));
            log.push(format!("attr_set:{wrapper}:flex:1"));

            for pref in prefs {
                match pref.pref_type.as_str() {
                    "dropdown" => {
                        counter += 1;
                        let container = format!("e{}", counter);
                        log.push(format!("xul:hbox:{container}"));
                        log.push(format!(
                            "add_class:{container}:zenThemeMarketplaceItemPreference"
                        ));
                        log.push(format!("attr_set:{container}:align:center"));
                        log.push(format!("attr_set:{container}:role:group"));
                        counter += 1;
                        let menulist = format!("e{}", counter);
                        log.push(format!("xul:menulist:{menulist}"));
                        counter += 1;
                        let menupopup = format!("e{}", counter);
                        log.push(format!("xul:menupopup:{menupopup}"));
                        log.push(format!("attr_set:{menulist}:sizetopopup:none"));
                        log.push(format!(
                            "attr_set:{menulist}:id:{}-popup-menulist",
                            pref.property
                        ));
                        let saved_value = format!("saved:{}", pref.property);
                        log.push(format!(
                            "get_str_pref:{}:{}",
                            pref.property,
                            pref.default_value.as_deref().unwrap_or("none")
                        ));
                        log.push(format!("attr_set:{menulist}:value:{saved_value}"));
                        log.push(format!("attr_set:{menulist}:tooltiptext:{}", pref.property));
                        counter += 1;
                        let default_item = format!("e{}", counter);
                        log.push(format!("xul:menuitem:{default_item}"));
                        log.push(format!("attr_set:{default_item}:value:none"));
                        if pref
                            .placeholder
                            .as_deref()
                            .filter(|t| !t.is_empty())
                            .is_some()
                        {
                            log.push(format!(
                                "attr_set:{default_item}:label:{}",
                                pref.placeholder.as_deref().unwrap_or("")
                            ));
                        } else {
                            log.push(format!(
                                "l10n:{default_item}:zen-theme-marketplace-dropdown-default-label"
                            ));
                        }
                        log.push(format!("append:{menupopup}:{default_item}"));
                        for opt in &pref.options {
                            if opt.value_type != "string" && opt.value_type != "number" {
                                log.push(format!(
                                    "warn:[ZenSettings:ZenMods]: Warning, invalid data type received ({}), skipping.",
                                    opt.value_type
                                ));
                                continue;
                            }
                            counter += 1;
                            let menuitem = format!("e{}", counter);
                            log.push(format!("xul:menuitem:{menuitem}"));
                            log.push(format!("attr_set:{menuitem}:value:{}", opt.value_text));
                            log.push(format!("attr_set:{menuitem}:label:{}", opt.label));
                            log.push(format!("append:{menupopup}:{menuitem}"));
                        }
                        log.push(format!("append:{menulist}:{menupopup}"));
                        log.push(format!("listen:{menulist}:command"));
                        counter += 1;
                        let name_label = format!("e{}", counter);
                        log.push(format!("xul:label:{name_label}"));
                        log.push(format!("attr_set:{name_label}:flex:1"));
                        log.push(format!(
                            "attr_set:{name_label}:class:zenThemeMarketplaceItemPreferenceLabel"
                        ));
                        log.push(format!("attr_set:{name_label}:value:{}", pref.label));
                        log.push(format!(
                            "attr_set:{name_label}:tooltiptext:{}",
                            pref.property
                        ));
                        log.push(format!("append:{container}:{name_label}"));
                        log.push(format!("append:{container}:{menulist}"));
                        log.push(format!(
                            "attr_set:{container}:aria-labelledby:{}",
                            pref.label
                        ));
                        log.push(format!("append:{wrapper}:{container}"));
                    }
                    "checkbox" => {
                        counter += 1;
                        let checkbox = format!("e{}", counter);
                        log.push(format!("fragment:{checkbox}:{CHECKBOX_MARKUP}"));
                        log.push(format!(
                            "query:{checkbox}:.zenThemeMarketplaceItemPreferenceCheckbox"
                        ));
                        let checkbox_element =
                            "q:.zenThemeMarketplaceItemPreferenceCheckbox".to_string();
                        log.push(format!("attr_set:{checkbox_element}:label:{}", pref.label));
                        log.push(format!(
                            "attr_set:{checkbox_element}:tooltiptext:{}",
                            pref.property
                        ));
                        log.push(format!(
                            "attr_set:{checkbox_element}:zen-pref:{}",
                            pref.property
                        ));
                        log.push(format!(
                            "get_bool_pref:{}:{}:{}",
                            pref.property,
                            pref.default_bool.unwrap_or(false),
                            cfg.bool_pref
                        ));
                        if cfg.bool_pref {
                            log.push(format!("attr_set:{checkbox_element}:checked:true"));
                        }
                        log.push(format!("listen_event:{checkbox_element}:click"));
                        log.push(format!("append:{wrapper}:{checkbox}"));
                    }
                    "string" => {
                        counter += 1;
                        let container = format!("e{}", counter);
                        log.push(format!("xul:hbox:{container}"));
                        log.push(format!(
                            "add_class:{container}:zenThemeMarketplaceItemPreference"
                        ));
                        log.push(format!("attr_set:{container}:align:center"));
                        log.push(format!("attr_set:{container}:role:group"));
                        let saved_value = format!("saved:{}", pref.property);
                        log.push(format!(
                            "get_str_pref:{}:{}",
                            pref.property,
                            pref.default_value.as_deref().unwrap_or("")
                        ));
                        let sanitized_property = pref.property.replace('.', "-");
                        counter += 1;
                        let input = format!("e{}", counter);
                        log.push(format!("create:input:{input}"));
                        log.push(format!("attr_set:{input}:flex:1"));
                        log.push(format!("attr_set:{input}:type:text"));
                        log.push(format!("id:{input}:{sanitized_property}-input"));
                        log.push(format!("value:{input}:{saved_value}"));
                        if pref
                            .placeholder
                            .as_deref()
                            .filter(|t| !t.is_empty())
                            .is_some()
                        {
                            log.push(format!(
                                "attr_set:{input}:placeholder:{}",
                                pref.placeholder.as_deref().unwrap_or("")
                            ));
                        } else {
                            log.push(format!(
                                "l10n:{input}:zen-theme-marketplace-input-default-placeholder"
                            ));
                        }
                        log.push(format!("debounce:500"));
                        log.push(format!("listen_event:{input}:change"));
                        counter += 1;
                        let name_label = format!("e{}", counter);
                        log.push(format!("xul:label:{name_label}"));
                        log.push(format!("attr_set:{name_label}:flex:1"));
                        log.push(format!(
                            "attr_set:{name_label}:class:zenThemeMarketplaceItemPreferenceLabel"
                        ));
                        log.push(format!("attr_set:{name_label}:value:{}", pref.label));
                        log.push(format!(
                            "attr_set:{name_label}:tooltiptext:{}",
                            pref.property
                        ));
                        log.push(format!("append:{container}:{name_label}"));
                        log.push(format!("append:{container}:{input}"));
                        log.push(format!(
                            "attr_set:{container}:aria-labelledby:{}",
                            pref.label
                        ));
                        log.push(format!("append:{wrapper}:{container}"));
                    }
                    _ => {
                        log.push(format!(
                            "warn:[ZenSettings:ZenMods]: Warning, unknown preference type received ({}), skipping.",
                            pref.pref_type
                        ));
                    }
                }
            }
            log.push(format!("append:{content_div}:{wrapper}"));
        }
        log.push(format!("append:{mod_list}:{frag}"));
    }

    log.push(format!("replace_children:mods-list:{mod_list}"));
    log.push(format!("remove:{mod_list}"));
}

fn dispatch_plain(stores: &Stores, token: &str, event: &str) {
    let idx = stores
        .plain
        .borrow()
        .iter()
        .rposition(|(t, e, _)| t == token && e == event);
    let idx = idx.unwrap_or_else(|| panic!("plain listener not found: {token}:{event}"));
    let mut cb = stores.plain.borrow_mut().remove(idx).2;
    cb();
}

fn dispatch_event(stores: &Stores, token: &str, event: &str, target: &str) {
    let idx = stores
        .with_event
        .borrow()
        .iter()
        .rposition(|(t, e, _)| t == token && e == event);
    let idx = idx.unwrap_or_else(|| panic!("event listener not found: {token}:{event}"));
    let mut cb = stores.with_event.borrow_mut().remove(idx).2;
    let ev = target.to_string();
    cb(&ev);
}

fn suffix_after_run(log: &Log, before: usize) -> Vec<String> {
    log.borrow()[before..].to_vec()
}

#[test]
fn unit_full_skeleton_sequence() {
    // Observed contract (zen-settings.js:308-713, Q0015): full skeleton for
    // two mods — guards passed, sorted by name, per-mod fragment/dialog tree,
    // listeners, dropdown preferences, tail replace+remove.
    let log = new_log();
    let stores = Stores::new();
    let cfg = Cfg::default();
    let mods = vec![
        mod_entry(
            "Alpha",
            Some("2.0"),
            Some(true),
            "id-alpha",
            "desc-alpha",
            Some("https://alpha.example"),
            true,
        ),
        mod_entry(
            "Beta",
            None,
            Some(false),
            "id-beta",
            "desc-beta",
            None,
            false,
        ),
    ];
    let prefs = vec![dropdown_pref(
        "theme.color",
        "Color",
        None,
        None,
        vec![
            option("Red", "string", "red"),
            option("Five", "number", "5"),
        ],
    )];
    run_build_mods_list(&log, &stores, &mods, &prefs, &cfg);
    let mut expected = Vec::new();
    reference_build(&mut expected, &mods, &prefs, &cfg);
    assert_eq!(log.borrow().as_slice(), expected.as_slice());
}

#[test]
fn unit_guards_shapes() {
    // Guard shapes: (:309-311) modsList falsy -> single lookup, return;
    // (:313-316) latch set -> latch reset false, return; (:318) getMods
    // failure -> return before any element work.
    let log = new_log();
    let stores = Stores::new();
    let mut cfg = Cfg::default();
    cfg.mods_list_present = false;
    run_build_mods_list(&log, &stores, &[], &[], &cfg);
    assert_eq!(log.borrow().as_slice(), ["get_mods_list"]);

    let log = new_log();
    let stores = Stores::new();
    let mut cfg = Cfg::default();
    cfg.do_not_rebuild = true;
    run_build_mods_list(&log, &stores, &[], &[], &cfg);
    assert_eq!(log.borrow().as_slice(), ["get_mods_list", "dnrb:false"]);

    let log = new_log();
    let stores = Stores::new();
    let mut cfg = Cfg::default();
    cfg.mods_err = true;
    run_build_mods_list(&log, &stores, &[], &[], &cfg);
    assert_eq!(log.borrow().as_slice(), ["get_mods_list", "get_mods"]);
}

#[test]
fn contract_pinned_literals_and_order() {
    // Literal pins (zen-settings.js:327-341, :597-601, :540-542, :700-702):
    // verbatim XUL templates (leading newline/indentation), warn messages,
    // l10n ids, append order, tail order.
    let log = new_log();
    let stores = Stores::new();
    let cfg = Cfg::default();
    let mods = vec![mod_entry(
        "Gamma",
        None,
        Some(true),
        "id-gamma",
        "desc-gamma",
        Some("https://gamma.example"),
        true,
    )];
    let prefs = vec![
        dropdown_pref(
            "theme.color",
            "Color",
            Some("ph"),
            Some("red"),
            vec![
                option("Red", "string", "red"),
                option("Bool", "boolean", "true"),
            ],
        ),
        checkbox_pref("flags.dark", "Dark", Some(false)),
        string_pref("custom.text", "Text", None, None),
        ModPreference {
            property: "x".to_string(),
            label: "X".to_string(),
            pref_type: "weird".to_string(),
            placeholder: None,
            default_value: None,
            default_bool: None,
            options: Vec::new(),
        },
    ];
    run_build_mods_list(&log, &stores, &mods, &prefs, &cfg);
    let mut expected = Vec::new();
    reference_build(&mut expected, &mods, &prefs, &cfg);
    assert_eq!(log.borrow().as_slice(), expected.as_slice());

    let lines = log.borrow();
    let expected_item = item_markup(
        "<button id=\"zenThemeMarketplaceItemConfigureButton-Gamma\" class=\"zenThemeMarketplaceItemConfigureButton\" hidden=\"true\"></button>",
        "<button id=\"zenThemeMarketplaceItemHomePageLink-Gamma\" class=\"zenThemeMarketplaceItemHomepageButton\" zen-mod-id=\"id-gamma\"></button>",
        "id-gamma",
    );
    assert!(lines.contains(&format!("fragment:e2:{expected_item}")));
    assert!(lines.contains(&format!("fragment:e17:{CHECKBOX_MARKUP}")));
    assert!(lines.iter().any(|l| l
        == "warn:[ZenSettings:ZenMods]: Warning, invalid data type received (boolean), skipping."));
    assert!(lines.iter().any(|l| l == "warn:[ZenSettings:ZenMods]: Warning, unknown preference type received (weird), skipping."));
    assert!(
        lines.contains(&"l10n_named:e6:zen-theme-marketplace-theme-header-title:Gamma".to_string())
    );
    assert!(lines.contains(&"l10n:e7:zen-theme-marketplace-close-modal".to_string()));
    assert!(lines.contains(&"l10n:e9:zen-theme-marketplace-toggle-enabled-button".to_string()));
    assert!(lines.contains(&"attr_set:e14:label:ph".to_string()));
    assert!(lines.contains(&"l10n:e19:zen-theme-marketplace-input-default-placeholder".to_string()));
    let last = lines.len() - 1;
    assert!(lines[last].starts_with("remove:e1"));
    assert!(lines[last - 1].starts_with("replace_children:mods-list:e1"));
}

#[test]
fn edge_case_domain_vs_reference() {
    // Domain edges vs reference: undefined enabled -> enabled; empty version
    // stays empty (?? only for undefined); empty homepage falsy; empty mods;
    // empty prefs; invalid option type skipped with warn only.
    let log = new_log();
    let stores = Stores::new();
    let cfg = Cfg::default();
    let mods = vec![mod_entry(
        "",
        Some(""),
        None,
        "id-empty",
        "",
        Some(""),
        false,
    )];
    let prefs: Vec<ModPreference> = Vec::new();
    run_build_mods_list(&log, &stores, &mods, &prefs, &cfg);
    let mut expected = Vec::new();
    reference_build(&mut expected, &mods, &prefs, &cfg);
    assert_eq!(log.borrow().as_slice(), expected.as_slice());
    assert!(log.borrow().contains(&"pressed:e9:true".to_string()));

    let log = new_log();
    let stores = Stores::new();
    let mods: Vec<ModEntry> = Vec::new();
    run_build_mods_list(&log, &stores, &mods, &[], &Cfg::default());
    assert_eq!(
        log.borrow().as_slice(),
        [
            "get_mods_list",
            "get_mods",
            "create:div:e1",
            "replace_children:mods-list:e1",
            "remove:e1"
        ]
    );

    let log = new_log();
    let stores = Stores::new();
    let cfg = Cfg::default();
    let mods = vec![mod_entry(
        "Delta",
        None,
        Some(false),
        "id-delta",
        "desc-delta",
        None,
        false,
    )];
    let prefs = vec![dropdown_pref(
        "theme.size",
        "Size",
        None,
        None,
        vec![
            option("Bad", "boolean", "true"),
            option("Good", "string", "good"),
        ],
    )];
    run_build_mods_list(&log, &stores, &mods, &prefs, &cfg);
    let mut expected = Vec::new();
    reference_build(&mut expected, &mods, &prefs, &cfg);
    assert_eq!(log.borrow().as_slice(), expected.as_slice());
    assert!(log.borrow().iter().any(|l| l
        == "warn:[ZenSettings:ZenMods]: Warning, invalid data type received (boolean), skipping."));
    assert!(log
        .borrow()
        .contains(&"l10n:e9:zen-theme-marketplace-toggle-disabled-button".to_string()));
}

#[test]
fn no_state_deterministic() {
    // Determinism: same inputs twice -> identical logs; input order reversed
    // -> identical logs (sort by name normalizes).
    let mods_a = vec![
        mod_entry("Beta", None, Some(true), "id-beta", "d-b", None, false),
        mod_entry(
            "Alpha",
            Some("1.0"),
            Some(false),
            "id-alpha",
            "d-a",
            None,
            false,
        ),
    ];
    let mods_b = vec![mods_a[1].clone(), mods_a[0].clone()];
    let prefs: Vec<ModPreference> = Vec::new();

    let log1 = new_log();
    let stores1 = Stores::new();
    run_build_mods_list(&log1, &stores1, &mods_a, &prefs, &Cfg::default());

    let log2 = new_log();
    let stores2 = Stores::new();
    run_build_mods_list(&log2, &stores2, &mods_a, &prefs, &Cfg::default());

    let log3 = new_log();
    let stores3 = Stores::new();
    run_build_mods_list(&log3, &stores3, &mods_b, &prefs, &Cfg::default());

    assert_eq!(log1.borrow().as_slice(), log2.borrow().as_slice());
    assert_eq!(log1.borrow().as_slice(), log3.borrow().as_slice());
    assert!(log1.borrow()[3].starts_with("fragment:e2:"));
    assert!(log1.borrow().iter().any(|l| l == "text:e6:Alpha (v1.0)"));
    assert!(log1.borrow().iter().any(|l| l == "text:e14:Beta (v1.0.0)"));
}

#[test]
fn behavioral_consumer_listeners_witness() {
    // Listener witnesses (zen-settings.js:394-485, :556-577, :615-629,
    // :662-680): close, toggle disable/enable + timeout, uninstall confirm
    // yes/no, homepage, configure, dropdown command, checkbox click, string
    // change (set/remove style).
    let build_mods = || {
        vec![mod_entry(
            "Alpha",
            None,
            Some(true),
            "id-alpha",
            "d-a",
            Some("https://alpha.example"),
            true,
        )]
    };
    let build_prefs = || {
        vec![
            dropdown_pref(
                "theme.color",
                "Color",
                None,
                None,
                vec![option("Red", "string", "red")],
            ),
            checkbox_pref("flags.dark", "Dark", Some(false)),
            string_pref("custom.text", "Text", None, None),
        ]
    };

    // close button -> dialog.close() (:394-396)
    {
        let log = new_log();
        let stores = Stores::new();
        let mods = build_mods();
        let prefs = build_prefs();
        run_build_mods_list(&log, &stores, &mods, &prefs, &Cfg::default());
        let before = log.borrow().len();
        dispatch_plain(&stores, "e7", "click");
        assert_eq!(suffix_after_run(&log, before), ["dialog_close:e3"]);
    }

    // toggle, not pressed -> disable path + timeout (:398-440)
    {
        let log = new_log();
        let stores = Stores::new();
        let mut cfg = Cfg::default();
        cfg.fire_timeout = true;
        let mods = build_mods();
        let prefs = build_prefs();
        run_build_mods_list(&log, &stores, &mods, &prefs, &cfg);
        let before = log.borrow().len();
        dispatch_event(&stores, "e9", "toggle", "e9");
        assert_eq!(
            suffix_after_run(&log, before),
            vec![
                "closest:e9:.zenThemeMarketplaceItem",
                "query:q:.zenThemeMarketplaceItem:.zenThemeMarketplaceItemUninstallButton",
                "get_attr:q:.zenThemeMarketplaceItemUninstallButton:zen-mod-id:mod-42",
                "attr_set:e9:disabled:true",
                "has_attr:e9:pressed:false",
                "zen_disable:mod-42",
                "dnrb:true",
                "trigger_update",
                "l10n:e9:zen-theme-marketplace-toggle-disabled-button",
                "by_id:zenThemeMarketplaceItemConfigureButton-Alpha",
                "attr_set:byid:zenThemeMarketplaceItemConfigureButton-Alpha:hidden:true",
                "timeout:400",
                "attr_remove:e9:disabled",
                "timeout_fired",
            ]
        );
    }

    // toggle, pressed -> enable path (:420-435)
    {
        let log = new_log();
        let stores = Stores::new();
        let mut cfg = Cfg::default();
        cfg.pressed_present = true;
        let mods = build_mods();
        let prefs = build_prefs();
        run_build_mods_list(&log, &stores, &mods, &prefs, &cfg);
        let before = log.borrow().len();
        dispatch_event(&stores, "e9", "toggle", "e9");
        assert_eq!(
            suffix_after_run(&log, before),
            vec![
                "closest:e9:.zenThemeMarketplaceItem",
                "query:q:.zenThemeMarketplaceItem:.zenThemeMarketplaceItemUninstallButton",
                "get_attr:q:.zenThemeMarketplaceItemUninstallButton:zen-mod-id:mod-42",
                "attr_set:e9:disabled:true",
                "has_attr:e9:pressed:true",
                "zen_enable:mod-42",
                "dnrb:true",
                "trigger_update",
                "l10n:e9:zen-theme-marketplace-toggle-enabled-button",
                "by_id:zenThemeMarketplaceItemConfigureButton-Alpha",
                "attr_remove:byid:zenThemeMarketplaceItemConfigureButton-Alpha:hidden",
                "timeout:400",
            ]
        );
    }

    // uninstall, confirmed -> removeMod (:447-459)
    {
        let log = new_log();
        let stores = Stores::new();
        let mods = build_mods();
        let prefs = build_prefs();
        run_build_mods_list(&log, &stores, &mods, &prefs, &Cfg::default());
        let before = log.borrow().len();
        dispatch_event(
            &stores,
            "q:.zenThemeMarketplaceItemUninstallButton",
            "click",
            "q:.zenThemeMarketplaceItemUninstallButton",
        );
        assert_eq!(
            suffix_after_run(&log, before),
            vec![
                "format_l10n:zen-theme-marketplace-remove-confirmation:remove-msg",
                "confirm:remove-msg:true",
                "get_attr:q:.zenThemeMarketplaceItemUninstallButton:zen-mod-id:mod-42",
                "zen_remove:mod-42",
                "trigger_update",
            ]
        );
    }

    // uninstall, declined -> no removal (:454-456)
    {
        let log = new_log();
        let stores = Stores::new();
        let mut cfg = Cfg::default();
        cfg.confirm_ok = false;
        let mods = build_mods();
        let prefs = build_prefs();
        run_build_mods_list(&log, &stores, &mods, &prefs, &cfg);
        let before = log.borrow().len();
        dispatch_event(
            &stores,
            "q:.zenThemeMarketplaceItemUninstallButton",
            "click",
            "q:.zenThemeMarketplaceItemUninstallButton",
        );
        assert_eq!(
            suffix_after_run(&log, before),
            vec![
                "format_l10n:zen-theme-marketplace-remove-confirmation:remove-msg",
                "confirm:remove-msg:false",
            ]
        );
    }

    // homepage -> window.open (:461-471)
    {
        let log = new_log();
        let stores = Stores::new();
        let mods = build_mods();
        let prefs = build_prefs();
        run_build_mods_list(&log, &stores, &mods, &prefs, &Cfg::default());
        let before = log.borrow().len();
        dispatch_plain(&stores, "q:.zenThemeMarketplaceItemHomepageButton", "click");
        assert_eq!(
            suffix_after_run(&log, before),
            ["open_window:https://alpha.example:_blank"]
        );
    }

    // configure -> showModal (:473-478)
    {
        let log = new_log();
        let stores = Stores::new();
        let mods = build_mods();
        let prefs = build_prefs();
        run_build_mods_list(&log, &stores, &mods, &prefs, &Cfg::default());
        let before = log.borrow().len();
        dispatch_plain(
            &stores,
            "q:.zenThemeMarketplaceItemConfigureButton",
            "click",
        );
        assert_eq!(suffix_after_run(&log, before), ["show_modal:e3"]);
    }

    // dropdown command -> create+attr+pref+update (:556-577)
    {
        let log = new_log();
        let stores = Stores::new();
        let mut cfg = Cfg::default();
        cfg.selected_value = "blue".to_string();
        let mods = build_mods();
        let prefs = build_prefs();
        run_build_mods_list(&log, &stores, &mods, &prefs, &cfg);
        let before = log.borrow().len();
        dispatch_plain(&stores, "e12", "command");
        assert_eq!(
            suffix_after_run(&log, before),
            vec![
                "selected_value:e12:blue",
                "browser_by_id:Alpha:false",
                "create_browser:div:e21",
                "display:e21:none",
                "attr_set:e21:id:Alpha",
                "append_body:e21",
                "attr_set:e21:theme-color:blue",
                "set_str_pref:theme.color:blue",
                "dnrb:true",
                "trigger_update",
            ]
        );
    }

    // dropdown command, value "none" -> empty pref string (:572-575)
    {
        let log = new_log();
        let stores = Stores::new();
        let mut cfg = Cfg::default();
        cfg.browser_elem_present = true;
        let mods = build_mods();
        let prefs = build_prefs();
        run_build_mods_list(&log, &stores, &mods, &prefs, &cfg);
        let before = log.borrow().len();
        dispatch_plain(&stores, "e12", "command");
        assert_eq!(
            suffix_after_run(&log, before),
            vec![
                "selected_value:e12:none",
                "browser_by_id:Alpha:true",
                "attr_set:be:Alpha:theme-color:none",
                "set_str_pref:theme.color:",
                "dnrb:true",
                "trigger_update",
            ]
        );
    }

    // checkbox click -> flip bool pref (:615-629)
    {
        let log = new_log();
        let stores = Stores::new();
        let mods = build_mods();
        let prefs = build_prefs();
        run_build_mods_list(&log, &stores, &mods, &prefs, &Cfg::default());
        let before = log.borrow().len();
        dispatch_event(
            &stores,
            "q:.zenThemeMarketplaceItemPreferenceCheckbox",
            "click",
            "cb-target",
        );
        assert_eq!(
            suffix_after_run(&log, before),
            vec![
                "closest:cb-target:.zenThemeMarketplaceItemPreferenceCheckbox",
                "get_attr:q:.zenThemeMarketplaceItemPreferenceCheckbox:zen-pref:pref-key",
                "has_attr:q:.zenThemeMarketplaceItemPreferenceCheckbox:checked:false",
                "attr_remove:q:.zenThemeMarketplaceItemPreferenceCheckbox:checked",
                "set_bool_pref:pref-key:true",
            ]
        );
    }

    // string change -> pref+update+style set (:662-680)
    {
        let log = new_log();
        let stores = Stores::new();
        let mut cfg = Cfg::default();
        cfg.typed_value = "hello".to_string();
        let mods = build_mods();
        let prefs = build_prefs();
        run_build_mods_list(&log, &stores, &mods, &prefs, &cfg);
        let before = log.borrow().len();
        dispatch_event(&stores, "e19", "change", "input-target");
        assert_eq!(
            suffix_after_run(&log, before),
            vec![
                "get_value:input-target:hello",
                "set_str_pref:custom.text:hello",
                "dnrb:true",
                "trigger_update",
                "query_root:root",
                "style_set:root:--custom-text:hello",
            ]
        );
    }

    // string change, empty -> style remove (:670-673)
    {
        let log = new_log();
        let stores = Stores::new();
        let mut cfg = Cfg::default();
        cfg.typed_value = String::new();
        let mods = build_mods();
        let prefs = build_prefs();
        run_build_mods_list(&log, &stores, &mods, &prefs, &cfg);
        let before = log.borrow().len();
        dispatch_event(&stores, "e19", "change", "input-target");
        assert_eq!(
            suffix_after_run(&log, before),
            vec![
                "get_value:input-target:",
                "set_str_pref:custom.text:",
                "dnrb:true",
                "trigger_update",
                "query_root:root",
                "style_remove:root:--custom-text",
            ]
        );
    }
}

#[test]
fn adversarial_payloads_verbatim_no_panic() {
    // Adversarial payloads: unicode names, quotes/newlines in ids and
    // descriptions, dotted/empty properties, empty version string, unknown
    // and case-mismatched types — verbatim literals, no panic.
    let log = new_log();
    let stores = Stores::new();
    let cfg = Cfg::default();
    let mods = vec![mod_entry(
        "Мод Тест",
        Some(""),
        Some(true),
        "we\"ird\nid",
        "desc \"quoted\" and\nnewline",
        Some("https://x.example"),
        true,
    )];
    let prefs = vec![
        dropdown_pref(
            "a.b.c",
            "",
            Some(""),
            None,
            vec![option("", "number", "1"), option("", "boolean", "true")],
        ),
        checkbox_pref("", "", None),
        string_pref("", "", None, None),
        ModPreference {
            property: "x".to_string(),
            label: "".to_string(),
            pref_type: "".to_string(),
            placeholder: None,
            default_value: None,
            default_bool: None,
            options: Vec::new(),
        },
    ];
    run_build_mods_list(&log, &stores, &mods, &prefs, &cfg);
    let mut expected = Vec::new();
    reference_build(&mut expected, &mods, &prefs, &cfg);
    assert_eq!(log.borrow().as_slice(), expected.as_slice());

    let lines = log.borrow();
    assert!(lines
        .contains(&"l10n_named:e6:zen-theme-marketplace-theme-header-title:Мод-Тест".to_string()));
    assert!(lines.contains(&"text:e6:Мод Тест (v)".to_string()));
    assert!(lines.contains(&"id:e7:Мод-Тест-modal-close".to_string()));
    assert!(lines.iter().any(|l| l
        == "warn:[ZenSettings:ZenMods]: Warning, invalid data type received (boolean), skipping."));
    assert!(lines.iter().any(|l| l
        == "warn:[ZenSettings:ZenMods]: Warning, unknown preference type received (), skipping."));
    assert!(lines.contains(&"attr_set:e12:id:a.b.c-popup-menulist".to_string()));
    assert!(lines.contains(&"attr_set:e12:value:saved:a.b.c".to_string()));
    assert!(lines.contains(&"l10n:e14:zen-theme-marketplace-dropdown-default-label".to_string()));
    assert!(lines.contains(&"attr_set:e15:value:1".to_string()));
    assert!(lines.contains(&"id:e19:-input".to_string()));
    assert!(lines.contains(&"l10n:e19:zen-theme-marketplace-input-default-placeholder".to_string()));
}

// ---- P4 RETRO browser/components: per-branch tests for _buildModsList ----
// Host: marketplace.rs :472 (Q0015, zen-settings.js:308-713 — the 406-line
// head). Branches: the three guards (:309-316 + the getMods arm), the
// enabled ternary, the version ?? default, the conditional button
// markup (preferences/homepage truthiness), the toggle listener both
// arms + the configure-hidden interaction, the uninstall confirm gate,
// the configure show-modal + build-time unhide, the getModPreferences
// arm, the dropdown/checkbox/string/default switch arms (placeholders,
// option type gate, command element create/reuse, "none" pref mapping,
// checkbox checked build + click flips, string style set/remove), the
// tail replace+remove. Gaps the existing 7 tests never assigned:
// prefs_err, checked_present, bool_pref.

fn retro_mods() -> Vec<ModEntry> {
    vec![mod_entry(
        "Alpha",
        None,
        Some(true),
        "id-alpha",
        "d-a",
        Some("https://alpha.example"),
        true,
    )]
}

fn retro_prefs() -> Vec<ModPreference> {
    vec![
        dropdown_pref(
            "theme.color",
            "Color",
            None,
            None,
            vec![option("Red", "string", "red")],
        ),
        checkbox_pref("flags.dark", "Dark", Some(false)),
        string_pref("custom.text", "Text", None, None),
    ]
}

// Branch: modsList falsy (:309-311) -> a single lookup, return.
#[test]
fn branch_guard_mods_list_missing() {
    let log = new_log();
    let stores = Stores::new();
    let mut cfg = Cfg::default();
    cfg.mods_list_present = false;
    run_build_mods_list(&log, &stores, &retro_mods(), &retro_prefs(), &cfg);
    assert_eq!(log.borrow().as_slice(), ["get_mods_list"]);
}

// Branch: the rebuild latch (:313-316) -> reset to false, return before
// getMods.
#[test]
fn branch_guard_do_not_rebuild_resets() {
    let log = new_log();
    let stores = Stores::new();
    let mut cfg = Cfg::default();
    cfg.do_not_rebuild = true;
    run_build_mods_list(&log, &stores, &retro_mods(), &retro_prefs(), &cfg);
    assert_eq!(log.borrow().as_slice(), ["get_mods_list", "dnrb:false"]);
}

// Branch: getMods failure (:318 await) -> return before any element work.
#[test]
fn branch_guard_get_mods_err() {
    let log = new_log();
    let stores = Stores::new();
    let mut cfg = Cfg::default();
    cfg.mods_err = true;
    run_build_mods_list(&log, &stores, &retro_mods(), &retro_prefs(), &cfg);
    assert_eq!(log.borrow().as_slice(), ["get_mods_list", "get_mods"]);
}

// Branch (GAP — knob never assigned before): getModPreferences failure
// (:487 await) -> the port returns from the WHOLE build (recorded
// modeling: in JS the rejection would propagate to the awaiters; the
// host shape is not modeled). The first mod's body runs to its
// get_prefs, then nothing: no second mod, no tail.
#[test]
fn branch_guard_prefs_err_aborts() {
    let log = new_log();
    let stores = Stores::new();
    let mut cfg = Cfg::default();
    cfg.prefs_err = true;
    let mods = vec![
        mod_entry("Alpha", None, Some(true), "id-alpha", "d-a", None, false),
        mod_entry("Beta", None, Some(true), "id-beta", "d-b", None, false),
    ];
    run_build_mods_list(&log, &stores, &mods, &retro_prefs(), &cfg);
    let entries = log.borrow();
    assert_eq!(
        entries.last().map(String::as_str),
        Some("get_prefs:id-alpha"),
        "first mod's body ends at get_prefs"
    );
    assert!(
        !entries.iter().any(|e| e == "get_prefs:id-beta"),
        "second mod never reached"
    );
    assert!(
        !entries
            .iter()
            .any(|e| e.starts_with("replace_children") || e.starts_with("remove:")),
        "tail never runs"
    );
}

// Branch: enabled undefined OR true (:326) -> pressed true + the
// "enabled" l10n suffix (:378-382); two inputs, one arm.
#[test]
fn branch_enabled_none_and_true_pressed() {
    let log = new_log();
    let stores = Stores::new();
    let mods = vec![
        mod_entry("Alpha", None, None, "id-alpha", "d-a", None, false),
        mod_entry("Beta", None, Some(true), "id-beta", "d-b", None, false),
    ];
    run_build_mods_list(&log, &stores, &mods, &[], &Cfg::default());
    let entries = log.borrow();
    assert_eq!(
        entries
            .iter()
            .filter(|e| e.starts_with("pressed:") && e.ends_with(":true"))
            .count(),
        2
    );
    assert_eq!(
        entries
            .iter()
            .filter(|e| e.contains("zen-theme-marketplace-toggle-enabled-button"))
            .count(),
        2
    );
}

// Branch: enabled false (:326) -> pressed false + the "disabled" l10n
// suffix; AND with preferences the configure button keeps its hidden
// attribute (the :480-484 unhide is skipped).
#[test]
fn branch_enabled_false_disabled_l10n() {
    let log = new_log();
    let stores = Stores::new();
    let mods = vec![mod_entry(
        "Alpha",
        None,
        Some(false),
        "id-alpha",
        "d-a",
        None,
        true,
    )];
    run_build_mods_list(&log, &stores, &mods, &retro_prefs(), &Cfg::default());
    let entries = log.borrow();
    assert!(entries
        .iter()
        .any(|e| e.starts_with("pressed:") && e.ends_with(":false")));
    assert!(entries
        .iter()
        .any(|e| e.contains("zen-theme-marketplace-toggle-disabled-button")));
    assert!(
        !entries
            .iter()
            .any(|e| e == "attr_remove:q:.zenThemeMarketplaceItemConfigureButton:hidden"),
        "disabled mod keeps the configure button hidden"
    );
}

// Branch: version ?? "1.0.0" (:343) — None uses the default, Some is
// verbatim; each modName reaches the header title AND the fragment title.
#[test]
fn branch_version_default_and_verbatim() {
    let log = new_log();
    let stores = Stores::new();
    let mods = vec![
        mod_entry("Alpha", None, Some(true), "id-alpha", "d-a", None, false),
        mod_entry(
            "Beta",
            Some("2.0"),
            Some(true),
            "id-beta",
            "d-b",
            None,
            false,
        ),
    ];
    run_build_mods_list(&log, &stores, &mods, &[], &Cfg::default());
    let entries = log.borrow();
    assert_eq!(
        entries
            .iter()
            .filter(|e| e.contains("Alpha (v1.0.0)"))
            .count(),
        2,
        "header title + fragment title"
    );
    assert_eq!(
        entries.iter().filter(|e| e.contains("Beta (v2.0)")).count(),
        2
    );
}

// Branch: preferences truthiness in the fragment markup (:336) —
// configure button markup only for has_preferences.
#[test]
fn branch_configure_markup_present_and_absent() {
    let log = new_log();
    let stores = Stores::new();
    let mods = vec![
        mod_entry("Alpha", None, Some(true), "id-alpha", "d-a", None, true),
        mod_entry("Beta", None, Some(true), "id-beta", "d-b", None, false),
    ];
    run_build_mods_list(&log, &stores, &mods, &[], &Cfg::default());
    let entries = log.borrow();
    assert!(
        entries
            .iter()
            .any(|e| e.contains("zenThemeMarketplaceItemConfigureButton-Alpha")),
        "Alpha markup carries the configure button"
    );
    let beta_fragment = entries
        .iter()
        .find(|e| e.starts_with("fragment:") && e.contains("id-beta"))
        .expect("Beta fragment present");
    assert!(
        !beta_fragment.contains("ConfigureButton"),
        "Beta markup has no configure button"
    );
}

// Branch: homepage truthiness (:337, :461-471) — markup button + the
// click listener opening the url in a new tab.
#[test]
fn branch_homepage_button_and_listener() {
    let log = new_log();
    let stores = Stores::new();
    run_build_mods_list(
        &log,
        &stores,
        &retro_mods(),
        &retro_prefs(),
        &Cfg::default(),
    );
    assert!(
        log.borrow()
            .iter()
            .any(|e| e.contains("zenThemeMarketplaceItemHomePageLink-Alpha")
                && e.contains("zen-mod-id=\"id-alpha\"")),
        "homepage markup carries the id"
    );
    let before = log.borrow().len();
    dispatch_plain(&stores, "q:.zenThemeMarketplaceItemHomepageButton", "click");
    assert_eq!(
        log.borrow()[before..],
        ["open_window:https://alpha.example:_blank".to_string()]
    );
}

// Branch: homepage empty string is falsy (:461) — no markup button AND
// no listener registered (the port filters empty urls like JS truthiness).
#[test]
fn branch_homepage_empty_string_falsy() {
    let log = new_log();
    let stores = Stores::new();
    let mods = vec![mod_entry(
        "Alpha",
        None,
        Some(true),
        "id-alpha",
        "d-a",
        Some(""),
        true,
    )];
    run_build_mods_list(&log, &stores, &mods, &retro_prefs(), &Cfg::default());
    let entries = log.borrow();
    assert!(
        !entries
            .iter()
            .any(|e| e.contains("zenThemeMarketplaceItemHomePageLink")),
        "empty homepage -> no markup button"
    );
    assert!(
        !stores
            .plain
            .borrow()
            .iter()
            .any(|(t, ev, _)| t == "q:.zenThemeMarketplaceItemHomepageButton" && ev == "click"),
        "empty homepage -> no listener"
    );
}

// Branch: toggle listener, NOT pressed (:405-419) on a mod WITHOUT
// preferences — disable path + timeout, and NO configure-button writes.
#[test]
fn branch_toggle_disable_without_preferences() {
    let log = new_log();
    let stores = Stores::new();
    let mut cfg = Cfg::default();
    cfg.fire_timeout = true;
    let mods = vec![mod_entry(
        "Alpha",
        None,
        Some(true),
        "id-alpha",
        "d-a",
        None,
        false,
    )];
    run_build_mods_list(&log, &stores, &mods, &retro_prefs(), &cfg);
    let before = log.borrow().len();
    dispatch_event(&stores, "e9", "toggle", "e9");
    assert_eq!(
        log.borrow()[before..],
        [
            "closest:e9:.zenThemeMarketplaceItem",
            "query:q:.zenThemeMarketplaceItem:.zenThemeMarketplaceItemUninstallButton",
            "get_attr:q:.zenThemeMarketplaceItemUninstallButton:zen-mod-id:mod-42",
            "attr_set:e9:disabled:true",
            "has_attr:e9:pressed:false",
            "zen_disable:mod-42",
            "dnrb:true",
            "trigger_update",
            "l10n:e9:zen-theme-marketplace-toggle-disabled-button",
            "timeout:400",
            "attr_remove:e9:disabled",
            "timeout_fired",
        ]
        .map(String::from),
        "no configure-button interaction without preferences"
    );
}

// Branch: toggle listener, pressed (:420-435) on a mod WITHOUT
// preferences — enable path + timeout, NO configure-button writes.
#[test]
fn branch_toggle_enable_without_preferences() {
    let log = new_log();
    let stores = Stores::new();
    let mut cfg = Cfg::default();
    cfg.pressed_present = true;
    let mods = vec![mod_entry(
        "Alpha",
        None,
        Some(true),
        "id-alpha",
        "d-a",
        None,
        false,
    )];
    run_build_mods_list(&log, &stores, &mods, &retro_prefs(), &cfg);
    let before = log.borrow().len();
    dispatch_event(&stores, "e9", "toggle", "e9");
    assert_eq!(
        log.borrow()[before..],
        [
            "closest:e9:.zenThemeMarketplaceItem",
            "query:q:.zenThemeMarketplaceItem:.zenThemeMarketplaceItemUninstallButton",
            "get_attr:q:.zenThemeMarketplaceItemUninstallButton:zen-mod-id:mod-42",
            "attr_set:e9:disabled:true",
            "has_attr:e9:pressed:true",
            "zen_enable:mod-42",
            "dnrb:true",
            "trigger_update",
            "l10n:e9:zen-theme-marketplace-toggle-enabled-button",
            "timeout:400",
        ]
        .map(String::from),
        "no configure-button interaction without preferences"
    );
}

// Branch: the uninstall confirm gate (:450-458) — confirmed removes
// (the formatted message threads through verbatim); declined stops.
#[test]
fn branch_uninstall_confirm_and_decline() {
    let click_target = "q:.zenThemeMarketplaceItemUninstallButton";

    let log = new_log();
    let stores = Stores::new();
    let mut cfg = Cfg::default();
    cfg.format_msg = "custom-msg".to_string();
    run_build_mods_list(&log, &stores, &retro_mods(), &retro_prefs(), &cfg);
    let before = log.borrow().len();
    dispatch_event(&stores, click_target, "click", click_target);
    assert_eq!(
        log.borrow()[before..],
        [
            "format_l10n:zen-theme-marketplace-remove-confirmation:custom-msg",
            "confirm:custom-msg:true",
            "get_attr:q:.zenThemeMarketplaceItemUninstallButton:zen-mod-id:mod-42",
            "zen_remove:mod-42",
            "trigger_update",
        ]
        .map(String::from)
    );

    let log = new_log();
    let stores = Stores::new();
    let mut cfg = Cfg::default();
    cfg.confirm_ok = false;
    run_build_mods_list(&log, &stores, &retro_mods(), &retro_prefs(), &cfg);
    let before = log.borrow().len();
    dispatch_event(&stores, click_target, "click", click_target);
    assert_eq!(
        log.borrow()[before..],
        [
            "format_l10n:zen-theme-marketplace-remove-confirmation:remove-msg",
            "confirm:remove-msg:false",
        ]
        .map(String::from),
        "declined -> no removal"
    );
}

// Branch: configure click -> showModal (:473-478) in BOTH enabled
// states; the build-time unhide (:480-484) happens only when enabled.
#[test]
fn branch_configure_show_modal_and_unhide_states() {
    // Enabled (None -> true): build-time unhide + show-modal on click.
    let log = new_log();
    let stores = Stores::new();
    let mods = vec![mod_entry(
        "Alpha", None, None, "id-alpha", "d-a", None, true,
    )];
    run_build_mods_list(&log, &stores, &mods, &[], &Cfg::default());
    assert!(
        log.borrow()
            .iter()
            .any(|e| e == "attr_remove:q:.zenThemeMarketplaceItemConfigureButton:hidden"),
        "enabled mod unhides the configure button at build"
    );
    let before = log.borrow().len();
    dispatch_plain(
        &stores,
        "q:.zenThemeMarketplaceItemConfigureButton",
        "click",
    );
    assert_eq!(log.borrow()[before..], ["show_modal:e3".to_string()]);

    // Disabled: no build-time unhide; show-modal still works.
    let log = new_log();
    let stores = Stores::new();
    let mods = vec![mod_entry(
        "Alpha",
        None,
        Some(false),
        "id-alpha",
        "d-a",
        None,
        true,
    )];
    run_build_mods_list(&log, &stores, &mods, &[], &Cfg::default());
    assert!(
        !log.borrow()
            .iter()
            .any(|e| e == "attr_remove:q:.zenThemeMarketplaceItemConfigureButton:hidden"),
        "disabled mod keeps it hidden"
    );
    let before = log.borrow().len();
    dispatch_plain(
        &stores,
        "q:.zenThemeMarketplaceItemConfigureButton",
        "click",
    );
    assert_eq!(log.borrow()[before..], ["show_modal:e3".to_string()]);
}

// Branch: the dropdown default-item label (:524-531) — placeholder
// truthy -> verbatim label; None/empty -> the l10n default.
#[test]
fn branch_dropdown_placeholder_and_default_label() {
    let log = new_log();
    let stores = Stores::new();
    let prefs = vec![
        dropdown_pref("a.one", "A", Some("ph"), None, vec![]),
        dropdown_pref("b.two", "B", None, None, vec![]),
        dropdown_pref("c.three", "C", Some(""), None, vec![]),
    ];
    run_build_mods_list(&log, &stores, &retro_mods(), &prefs, &Cfg::default());
    let entries = log.borrow();
    assert!(
        entries.iter().any(|e| e.ends_with(":label:ph")),
        "placeholder -> verbatim label"
    );
    assert_eq!(
        entries
            .iter()
            .filter(|e| e.ends_with(":zen-theme-marketplace-dropdown-default-label"))
            .count(),
        2,
        "None and empty placeholder -> l10n default"
    );
}

// Branch: the dropdown option type gate (:539-544) — non string/number
// types warn verbatim and skip; string AND number both become menuitems.
#[test]
fn branch_dropdown_option_type_gate() {
    let log = new_log();
    let stores = Stores::new();
    let prefs = vec![dropdown_pref(
        "theme.color",
        "Color",
        None,
        None,
        vec![
            option("Bad", "boolean", "true"),
            option("Red", "string", "red"),
            option("Five", "number", "5"),
        ],
    )];
    run_build_mods_list(&log, &stores, &retro_mods(), &prefs, &Cfg::default());
    let entries = log.borrow();
    assert!(entries.iter().any(|e| e
        == "warn:[ZenSettings:ZenMods]: Warning, invalid data type received (boolean), skipping."));
    assert!(entries.iter().any(|e| e.ends_with(":value:red")));
    assert!(entries.iter().any(|e| e.ends_with(":value:5")));
    assert!(
        !entries.iter().any(|e| e.ends_with(":value:true")),
        "boolean option skipped"
    );
}

// Branch: the dropdown command element lookup (:561-568) — missing
// browser element -> create + display none + id + body append; present
// -> reuse without creation.
#[test]
fn branch_dropdown_command_create_and_reuse() {
    let create_case = {
        let log = new_log();
        let stores = Stores::new();
        let mut cfg = Cfg::default();
        cfg.selected_value = "blue".to_string();
        run_build_mods_list(&log, &stores, &retro_mods(), &retro_prefs(), &cfg);
        let before = log.borrow().len();
        dispatch_plain(&stores, "e12", "command");
        let slice = log.borrow()[before..].to_vec();
        slice
    };
    assert_eq!(
        create_case,
        vec![
            "selected_value:e12:blue",
            "browser_by_id:Alpha:false",
            "create_browser:div:e21",
            "display:e21:none",
            "attr_set:e21:id:Alpha",
            "append_body:e21",
            "attr_set:e21:theme-color:blue",
            "set_str_pref:theme.color:blue",
            "dnrb:true",
            "trigger_update",
        ],
        "missing element -> created"
    );

    let reuse_case = {
        let log = new_log();
        let stores = Stores::new();
        let mut cfg = Cfg::default();
        cfg.selected_value = "blue".to_string();
        cfg.browser_elem_present = true;
        run_build_mods_list(&log, &stores, &retro_mods(), &retro_prefs(), &cfg);
        let before = log.borrow().len();
        dispatch_plain(&stores, "e12", "command");
        let slice = log.borrow()[before..].to_vec();
        slice
    };
    assert_eq!(
        reuse_case,
        vec![
            "selected_value:e12:blue",
            "browser_by_id:Alpha:true",
            "attr_set:be:Alpha:theme-color:blue",
            "set_str_pref:theme.color:blue",
            "dnrb:true",
            "trigger_update",
        ],
        "present element -> reused"
    );
}

// Branch: the dropdown command "none" mapping (:572-575) — selected
// "none" writes an EMPTY pref string; any other value is verbatim.
// (The dotted property also becomes the dashed attribute name :570.)
#[test]
fn branch_dropdown_command_none_pref_mapping() {
    let log = new_log();
    let stores = Stores::new();
    let mut cfg = Cfg::default();
    cfg.browser_elem_present = true;
    run_build_mods_list(&log, &stores, &retro_mods(), &retro_prefs(), &cfg);
    let before = log.borrow().len();
    dispatch_plain(&stores, "e12", "command");
    assert_eq!(
        log.borrow()[before..],
        [
            "selected_value:e12:none",
            "browser_by_id:Alpha:true",
            "attr_set:be:Alpha:theme-color:none",
            "set_str_pref:theme.color:",
            "dnrb:true",
            "trigger_update",
        ]
        .map(String::from),
        "none -> empty pref string"
    );
}

// Branch (GAP — knob never assigned before): the checkbox initial
// checked state (:611-613) — getBoolPref true writes the checked
// attribute at build; false writes nothing.
#[test]
fn branch_checkbox_checked_at_build() {
    let checked_case = {
        let log = new_log();
        let stores = Stores::new();
        let mut cfg = Cfg::default();
        cfg.bool_pref = true;
        run_build_mods_list(&log, &stores, &retro_mods(), &retro_prefs(), &cfg);
        let snapshot = log.borrow().to_vec();
        snapshot
    };
    assert!(checked_case
        .iter()
        .any(|e| e == "get_bool_pref:flags.dark:false:true"));
    assert!(
        checked_case.iter().any(|e| e.ends_with(":checked:true")),
        "true pref -> checked attribute at build"
    );

    let unchecked_case = {
        let log = new_log();
        let stores = Stores::new();
        run_build_mods_list(
            &log,
            &stores,
            &retro_mods(),
            &retro_prefs(),
            &Cfg::default(),
        );
        let snapshot = log.borrow().to_vec();
        snapshot
    };
    assert!(unchecked_case
        .iter()
        .any(|e| e == "get_bool_pref:flags.dark:false:false"));
    assert!(
        !unchecked_case.iter().any(|e| e.ends_with(":checked:true")),
        "false pref -> no checked attribute"
    );
}

// Branch (GAP — knob never assigned before): the checkbox click flip
// (:615-629) — unchecked: remove checked + setBoolPref(true); checked:
// set checked + setBoolPref(false).
#[test]
fn branch_checkbox_click_flips_both_directions() {
    let target = "q:.zenThemeMarketplaceItemPreferenceCheckbox";

    let unchecked_case = {
        let log = new_log();
        let stores = Stores::new();
        run_build_mods_list(
            &log,
            &stores,
            &retro_mods(),
            &retro_prefs(),
            &Cfg::default(),
        );
        let before = log.borrow().len();
        dispatch_event(&stores, target, "click", "cb-target");
        let slice = log.borrow()[before..].to_vec();
        slice
    };
    assert_eq!(
        unchecked_case,
        vec![
            "closest:cb-target:.zenThemeMarketplaceItemPreferenceCheckbox",
            "get_attr:q:.zenThemeMarketplaceItemPreferenceCheckbox:zen-pref:pref-key",
            "has_attr:q:.zenThemeMarketplaceItemPreferenceCheckbox:checked:false",
            "attr_remove:q:.zenThemeMarketplaceItemPreferenceCheckbox:checked",
            "set_bool_pref:pref-key:true",
        ],
        "unchecked -> remove + true"
    );

    let checked_case = {
        let log = new_log();
        let stores = Stores::new();
        let mut cfg = Cfg::default();
        cfg.checked_present = true;
        run_build_mods_list(&log, &stores, &retro_mods(), &retro_prefs(), &cfg);
        let before = log.borrow().len();
        dispatch_event(&stores, target, "click", "cb-target");
        let slice = log.borrow()[before..].to_vec();
        slice
    };
    assert_eq!(
        checked_case,
        vec![
            "closest:cb-target:.zenThemeMarketplaceItemPreferenceCheckbox",
            "get_attr:q:.zenThemeMarketplaceItemPreferenceCheckbox:zen-pref:pref-key",
            "has_attr:q:.zenThemeMarketplaceItemPreferenceCheckbox:checked:true",
            "attr_set:q:.zenThemeMarketplaceItemPreferenceCheckbox:checked:true",
            "set_bool_pref:pref-key:false",
        ],
        "checked -> set + false"
    );
}

// Branch: the string input placeholder (:653-660) — placeholder truthy
// -> verbatim attribute; None/empty -> the l10n default.
#[test]
fn branch_string_placeholder_and_l10n() {
    let log = new_log();
    let stores = Stores::new();
    let prefs = vec![
        string_pref("a.one", "A", Some("ph"), None),
        string_pref("b.two", "B", None, None),
        string_pref("c.three", "C", Some(""), None),
    ];
    run_build_mods_list(&log, &stores, &retro_mods(), &prefs, &Cfg::default());
    let entries = log.borrow();
    assert!(
        entries.iter().any(|e| e.ends_with(":placeholder:ph")),
        "placeholder -> verbatim attribute"
    );
    assert_eq!(
        entries
            .iter()
            .filter(|e| e.ends_with(":zen-theme-marketplace-input-default-placeholder"))
            .count(),
        2,
        "None and empty placeholder -> l10n default"
    );
}

// Branch: the string change handler (:662-680) — non-empty value sets
// the dashed custom property; empty value removes it; the handler is
// wrapped in the 500 ms debounce.
#[test]
fn branch_string_change_style_set_and_remove() {
    let log = new_log();
    let stores = Stores::new();
    let mut cfg = Cfg::default();
    cfg.typed_value = "hello".to_string();
    run_build_mods_list(&log, &stores, &retro_mods(), &retro_prefs(), &cfg);
    assert!(
        log.borrow().iter().any(|e| e == "debounce:500"),
        "change handler debounced"
    );
    let before = log.borrow().len();
    dispatch_event(&stores, "e19", "change", "input-target");
    assert_eq!(
        log.borrow()[before..],
        [
            "get_value:input-target:hello",
            "set_str_pref:custom.text:hello",
            "dnrb:true",
            "trigger_update",
            "query_root:root",
            "style_set:root:--custom-text:hello",
        ]
        .map(String::from)
    );

    let log = new_log();
    let stores = Stores::new();
    let mut cfg = Cfg::default();
    cfg.typed_value = String::new();
    run_build_mods_list(&log, &stores, &retro_mods(), &retro_prefs(), &cfg);
    let before = log.borrow().len();
    dispatch_event(&stores, "e19", "change", "input-target");
    assert_eq!(
        log.borrow()[before..],
        [
            "get_value:input-target:",
            "set_str_pref:custom.text:",
            "dnrb:true",
            "trigger_update",
            "query_root:root",
            "style_remove:root:--custom-text",
        ]
        .map(String::from),
        "empty value -> style remove"
    );
}

// Branch: the switch default arm (:699-703) — unknown type warns
// verbatim and skips; no preference container is built for it.
#[test]
fn branch_unknown_pref_type_warn_skip() {
    let log = new_log();
    let stores = Stores::new();
    let prefs = vec![ModPreference {
        property: "x".to_string(),
        label: "X".to_string(),
        pref_type: "weird".to_string(),
        placeholder: None,
        default_value: None,
        default_bool: None,
        options: Vec::new(),
    }];
    run_build_mods_list(&log, &stores, &retro_mods(), &prefs, &Cfg::default());
    let entries = log.borrow();
    assert!(entries.iter().any(|e| e
        == "warn:[ZenSettings:ZenMods]: Warning, unknown preference type received (weird), skipping."));
    assert!(
        !entries.iter().any(|e| e.starts_with("add_class:")),
        "no container for the unknown type"
    );
}

// Branch: the tail (:711-712) — empty mods: create the mod list,
// replace children with nothing, remove it; empty preferences: no
// wrapper element at all (:489).
#[test]
fn branch_empty_mods_and_prefs_tail() {
    let log = new_log();
    let stores = Stores::new();
    run_build_mods_list(&log, &stores, &[], &[], &Cfg::default());
    assert_eq!(
        log.borrow().as_slice(),
        [
            "get_mods_list",
            "get_mods",
            "create:div:e1",
            "replace_children:mods-list:e1",
            "remove:e1",
        ]
    );

    let log = new_log();
    let stores = Stores::new();
    let mods = vec![mod_entry(
        "Alpha",
        None,
        Some(true),
        "id-alpha",
        "d-a",
        None,
        false,
    )];
    run_build_mods_list(&log, &stores, &mods, &[], &Cfg::default());
    assert!(
        !log.borrow().iter().any(|e| e.starts_with("xul:vbox")),
        "empty preferences -> no wrapper"
    );
}
