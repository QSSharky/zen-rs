// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

use std::cmp::Ordering;

use crate::zen::settings::trigger_build_update_without_rebuild;

/// Clean-room `observe()` of `gZenMarketplaceManager`. Original `src/browser/components/preferences/zen-settings.js:144-146` (Q0004,Q0411,Q0417,Q0447,Q0613,Q0660,Q0980,Q1264,Q1286,Q1479,Q1984)
/// details: archive/FINDINGS_early_per_function.md.
pub fn observe(build_mods_list: impl FnOnce()) {
    build_mods_list();
}

/// Clean-room `removeMod(modId)` of `gZenMarketplaceManager` (`src/browser/components/preferences/zen-settings.js:167-171`, Q0009)
/// details: FUNCTIONS.md (remove_mod).
pub fn remove_mod(
    mod_id: &str,
    zen_mods_remove: impl FnOnce(&str),
    trigger_mods_update: impl FnOnce(),
) {
    zen_mods_remove(mod_id);
    trigger_mods_update();
}

/// Clean-room `disableMod(modId)` of `gZenMarketplaceManager` (`src/browser/components/preferences/zen-settings.js:173-177`, Q0010)
/// details: FUNCTIONS.md (disable_mod).
pub fn disable_mod(
    mod_id: &str,
    zen_mods_disable: impl FnOnce(&str),
    set_do_not_rebuild_mods_list: impl FnOnce(bool),
    trigger_mods_update: impl FnOnce(),
) {
    zen_mods_disable(mod_id);
    trigger_build_update_without_rebuild(set_do_not_rebuild_mods_list, trigger_mods_update);
}

/// Clean-room `enableMod(modId)` of `gZenMarketplaceManager` (`src/browser/components/preferences/zen-settings.js:179-183`, Q0011)
/// details: FUNCTIONS.md (enable_mod).
pub fn enable_mod(
    mod_id: &str,
    zen_mods_enable: impl FnOnce(&str),
    set_do_not_rebuild_mods_list: impl FnOnce(bool),
    trigger_mods_update: impl FnOnce(),
) {
    zen_mods_enable(mod_id);
    trigger_build_update_without_rebuild(set_do_not_rebuild_mods_list, trigger_mods_update);
}

/// Clean-room `checkForUpdateClick` local closure of `init()` (`src/browser/components/preferences/zen-settings.js:47-53`, Q0002)
/// details: FUNCTIONS.md (check_for_update_click).
pub fn check_for_update_click<E: ?Sized>(
    target_is_check_updates: bool,
    event: &E,
    prevent_default: impl FnOnce(),
    check_for_theme_updates: impl FnOnce(&E),
) {
    if target_is_check_updates {
        prevent_default();
        check_for_theme_updates(event);
    }
}

/// Clean-room `_checkForThemeUpdates(event)` member of `gZenMarketplaceManager` (`src/browser/components/preferences/zen-settings.js:148-153`, Q0006)
/// details: FUNCTIONS.md (check_for_theme_updates).
pub fn check_for_theme_updates<E: ?Sized>(
    event: &E,
    set_event_target_disabled: impl FnOnce(&E, bool),
    dispatch_event: impl FnOnce(&str),
) {
    set_event_target_disabled(event, true);
    dispatch_event("ZenCheckForModUpdates");
}

/// Clean-room `get modsList()` lazy-cache member of `gZenMarketplaceManager` (`src/browser/components/preferences/zen-settings.js:155-160`, Q0007)
/// details: FUNCTIONS.md (mods_list).
pub fn mods_list<E: Clone>(
    read_cache: impl FnOnce() -> Option<E>,
    write_cache: impl FnOnce(Option<E>),
    get_element_by_id: impl FnOnce(&str) -> Option<E>,
) -> Option<E> {
    match read_cache() {
        Some(cached) => Some(cached),
        None => {
            let element = get_element_by_id("zenThemeMarketplaceList");
            write_cache(element.clone());
            element
        }
    }
}

/// Clean-room `_initImportExport()` member of `gZenMarketplaceManager` (`src/browser/components/preferences/zen-settings.js:96-107`, Q0003)
/// details: FUNCTIONS.md (init_import_export).
pub fn init_import_export<B>(
    mut get_element_by_id: impl FnMut(&str) -> Option<B>,
    add_import_click_listener: impl FnOnce(B, &str),
    add_export_click_listener: impl FnOnce(B, &str),
) {
    let import_button = get_element_by_id("zenThemeMarketplaceImport");
    let export_button = get_element_by_id("zenThemeMarketplaceExport");

    if let Some(button) = import_button {
        add_import_click_listener(button, "click");
    }

    if let Some(button) = export_button {
        add_export_click_listener(button, "click");
    }
}

/// Clean-room `_importThemes()` member of `gZenMarketplaceManager` (`src/browser/components/preferences/zen-settings.js:185-257`, Q0012)
/// details: FUNCTIONS.md (import_themes).
#[allow(clippy::too_many_arguments)]
pub fn import_themes<B, T>(
    mut get_element_by_id: impl FnMut(&str) -> Option<B>,
    set_box_hidden: impl Fn(&B, bool),
    create_input: impl FnOnce(&str) -> B,
    set_input_type: impl FnOnce(&B, &str),
    set_input_accept: impl FnOnce(&B, &str),
    set_input_display: impl FnOnce(&B, &str),
    mut set_input_attribute: impl FnMut(&B, &str, &str),
    mut add_listener: impl FnMut(&B, &str, Box<dyn FnMut()>),
    arm_timeout: impl FnOnce(u64, Box<dyn FnMut()>) -> T,
    clear_timeout: impl Fn(&T) + 'static,
    click_input: impl FnOnce(&B),
    warn: impl Fn(&str) + 'static,
    error: impl FnOnce(&str),
    remove_input: impl FnOnce(&B),
    event: FileImportEvent,
    run_import: impl FnOnce() -> Result<(), ()>,
) where
    T: 'static,
{
    let error_box = get_element_by_id("zenThemeMarketplaceImportFailure");
    let success_box = get_element_by_id("zenThemeMarketplaceImportSuccess");
    if let Some(success) = &success_box {
        set_box_hidden(success, true);
    }
    if let Some(err_box) = &error_box {
        set_box_hidden(err_box, true);
    }
    let input = create_input("input");
    set_input_type(&input, "file");
    set_input_accept(&input, ".json");
    set_input_display(&input, "none");
    set_input_attribute(&input, "moz-accept", ".json");
    set_input_attribute(&input, "accept", ".json");
    let timeout_slot = std::rc::Rc::new(std::cell::RefCell::new(None));
    let warn_fn = std::rc::Rc::new(warn);
    let clear_fn = std::rc::Rc::new(clear_timeout);
    add_listener(&input, "change", {
        let slot = std::rc::Rc::clone(&timeout_slot);
        let clear = std::rc::Rc::clone(&clear_fn);
        Box::new(move || {
            if let Some(timeout) = slot.borrow().as_ref() {
                clear(timeout);
            }
        })
    });
    let handle = arm_timeout(
        IMPORT_TIMEOUT_MS,
        Box::new({
            let warn_fn = std::rc::Rc::clone(&warn_fn);
            move || {
                warn_fn("[ZenSettings:ZenMods]: Import timeout reached, aborting.");
            }
        }),
    );
    *timeout_slot.borrow_mut() = Some(handle);
    add_listener(&input, "cancel", {
        let slot = std::rc::Rc::clone(&timeout_slot);
        let warn_fn = std::rc::Rc::clone(&warn_fn);
        let clear = std::rc::Rc::clone(&clear_fn);
        Box::new(move || {
            warn_fn("[ZenSettings:ZenMods]: Import cancelled by user.");
            if let Some(timeout) = slot.borrow().as_ref() {
                clear(timeout);
            }
        })
    });
    click_input(&input);
    match promise(event).resolution {
        FileImportResolution::ResolveNullAbort => return,
        FileImportResolution::PendingForever => return,
        FileImportResolution::ResolveFile => {
            if run_import().is_err() {
                error("[ZenSettings:ZenMods]: Error while importing mods:");
                if let Some(err_box) = &error_box {
                    set_box_hidden(err_box, false);
                }
            }
        }
    }
    remove_input(&input);
}

/// Clean-room `_initDisableAll()` member of `gZenMarketplaceManager` (`src/browser/components/preferences/zen-settings.js:109-142`, Q0004)
/// details: FUNCTIONS.md (init_disable_all).
#[allow(clippy::too_many_arguments)]
pub fn init_disable_all<E: Clone + 'static>(
    get_bool_pref: impl FnOnce(&str, bool) -> bool,
    create_toggle: impl FnOnce(&str) -> E,
    set_class_name: impl FnOnce(&E, &str),
    set_pressed: impl FnOnce(&E, bool),
    set_l10n_attributes: impl Fn(&E, &str) + 'static,
    add_toggle_listener: impl FnOnce(&E, Box<dyn FnMut(bool)>),
    set_mods_list_display: impl Fn(&str) + 'static,
    set_bool_pref: impl Fn(&str, bool) + 'static,
) -> E {
    let are_mods_disabled = get_bool_pref("zen.themes.disable-all", false);
    let toggle = create_toggle("moz-toggle");
    set_class_name(
        &toggle,
        "zenThemeMarketplaceItemPreferenceToggle zenThemeMarketplaceDisableAllToggle",
    );
    set_pressed(&toggle, !are_mods_disabled);
    set_l10n_attributes(
        &toggle,
        &format!(
            "zen-theme-disable-all-{}",
            if !are_mods_disabled {
                "enabled"
            } else {
                "disabled"
            }
        ),
    );
    let display_fn = std::rc::Rc::new(set_mods_list_display);
    let toggle_for_listener = toggle.clone();
    let display_for_listener = std::rc::Rc::clone(&display_fn);
    add_toggle_listener(
        &toggle,
        Box::new(move |pressed| {
            display_for_listener(if pressed { "" } else { "none" });
            set_bool_pref("zen.themes.disable-all", !pressed);
            set_l10n_attributes(
                &toggle_for_listener,
                &format!(
                    "zen-theme-disable-all-{}",
                    if pressed { "enabled" } else { "disabled" }
                ),
            );
        }),
    );
    if are_mods_disabled {
        display_fn("none");
    }
    toggle
}

/// Clean-room `_exportThemes()` member of `gZenMarketplaceManager` (`src/browser/components/preferences/zen-settings.js:259-306`, Q0014)
/// details: FUNCTIONS.md (export_themes).
#[allow(clippy::too_many_arguments)]
pub fn export_themes<B, P, R, D>(
    mut get_element_by_id: impl FnMut(&str) -> Option<B>,
    set_box_hidden: impl Fn(&B, bool),
    get_mods_json: impl FnOnce(usize) -> Result<String, ()>,
    create_file_picker: impl FnOnce(&str) -> Result<P, ()>,
    init_picker: impl FnOnce(&P, &str) -> Result<(), ()>,
    set_default_string: impl FnOnce(&P, &str) -> Result<(), ()>,
    set_default_extension: impl FnOnce(&P, &str) -> Result<(), ()>,
    append_filter: impl FnOnce(&P, &str, &str) -> Result<(), ()>,
    append_filters: impl FnOnce(&P) -> Result<(), ()>,
    open_picker: impl FnOnce(&P) -> Result<R, ()>,
    picker_file: impl FnOnce(&P) -> Option<D>,
    write_utf8: impl FnOnce(&P, &D, &str) -> Result<(), ()>,
    error: impl FnOnce(&str),
    return_ok: R,
    return_replace: R,
) where
    R: PartialEq,
{
    let error_box = get_element_by_id("zenThemeMarketplaceExportFailure");
    let success_box = get_element_by_id("zenThemeMarketplaceExportSuccess");
    if let Some(success) = &success_box {
        set_box_hidden(success, true);
    }
    if let Some(err_box) = &error_box {
        set_box_hidden(err_box, true);
    }
    let body: Result<(), ()> = (|| {
        let mods_json = get_mods_json(2)?;
        let picker = create_file_picker("@mozilla.org/filepicker;1")?;
        init_picker(&picker, "Export Zen Mods")?;
        set_default_string(&picker, "zen-mods-export")?;
        set_default_extension(&picker, "json")?;
        append_filter(&picker, "JSON Files", "*.json")?;
        append_filters(&picker)?;
        let result = open_picker(&picker)?;
        if result == return_ok || result == return_replace {
            if let Some(path) = picker_file(&picker) {
                write_utf8(&picker, &path, &mods_json)?;
                if let Some(success) = &success_box {
                    set_box_hidden(success, false);
                }
            }
        }
        Ok(())
    })();
    if body.is_err() {
        error("[ZenSettings:ZenMods]: Error while exporting mods:");
        if let Some(err_box) = &error_box {
            set_box_hidden(err_box, false);
        }
    }
}

/// Clean-room `init()` member of `gZenMarketplaceManager` (`src/browser/components/preferences/zen-settings.js:12-94`, Q0001)
/// details: FUNCTIONS.md (init).
#[allow(clippy::too_many_arguments)]
pub fn init<B, E>(
    mut get_element_by_id: impl FnMut(&str) -> Option<B> + 'static,
    has_initialized_events: bool,
    g_zen_mods_missing: bool,
    bootstrap_g_zen_mods: impl FnOnce(),
    build_disable_all_toggle: impl FnOnce() -> B,
    append_header_child: impl FnOnce(&B, &B),
    call_init_import_export: impl FnOnce(),
    set_has_initialized_events: impl Fn(bool) + 'static,
    add_prefs_observer: impl FnOnce(),
    remove_prefs_observer: impl Fn() + 'static,
    mut add_window_unload_listener: impl FnMut(&str, bool, Box<dyn FnMut()>),
    build_mods_list: impl FnOnce() -> Result<(), ()>,
    target_is_check_updates: impl Fn(&E) -> bool + 'static,
    prevent_default: impl Fn() + 'static,
    set_event_target_disabled: impl Fn(&E, bool) + 'static,
    dispatch_event: impl Fn(&str) + 'static,
    add_click_listener: impl FnOnce(&B, &str, Box<dyn FnMut(&E)>),
    add_document_listener: impl FnOnce(&str, Box<dyn FnMut(bool)>),
    set_check_updates_disabled: impl Fn(&B, bool) + 'static,
    set_box_hidden: impl Fn(&B, bool) + 'static,
    remove_document_listener: impl Fn(&str) + 'static,
    remove_click_listener: impl Fn(&B, &str) + 'static,
    set_mods_list_html: impl Fn(&str) + 'static,
    set_do_not_rebuild_mods_list: impl Fn(bool) + 'static,
) where
    B: Clone + 'static,
    E: ?Sized,
{
    let check_for_updates = get_element_by_id("zenThemeMarketplaceCheckForUpdates");
    let header = get_element_by_id("zenMarketplaceHeader");
    let (Some(check_for_updates), Some(header)) = (check_for_updates, header) else {
        return;
    };
    if has_initialized_events {
        return;
    }
    if g_zen_mods_missing {
        bootstrap_g_zen_mods();
    }
    let toggle = build_disable_all_toggle();
    append_header_child(&header, &toggle);
    call_init_import_export();
    set_has_initialized_events(true);
    add_prefs_observer();
    add_window_unload_listener(
        "unload",
        true,
        Box::new(move || {
            remove_prefs_observer();
        }),
    );
    if build_mods_list().is_err() {
        return;
    }
    add_click_listener(
        &check_for_updates,
        "click",
        Box::new(move |event: &E| {
            check_for_update_click(
                target_is_check_updates(event),
                event,
                || prevent_default(),
                |event| check_for_theme_updates(event, &set_event_target_disabled, &dispatch_event),
            );
        }),
    );
    let check_for_updates_finished = check_for_updates.clone();
    add_document_listener(
        "ZenModsMarketplace:CheckForUpdatesFinished",
        Box::new(move |updates: bool| {
            set_check_updates_disabled(&check_for_updates_finished, false);
            let success = get_element_by_id("zenThemeMarketplaceUpdatesSuccess");
            let error = get_element_by_id("zenThemeMarketplaceUpdatesFailure");
            if updates {
                if let Some(success) = &success {
                    set_box_hidden(success, false);
                }
                if let Some(error) = &error {
                    set_box_hidden(error, true);
                }
            } else {
                if let Some(success) = &success {
                    set_box_hidden(success, true);
                }
                if let Some(error) = &error {
                    set_box_hidden(error, false);
                }
            }
        }),
    );
    let check_for_updates_cleanup = check_for_updates.clone();
    add_window_unload_listener(
        "unload",
        false,
        Box::new(move || {
            set_has_initialized_events(false);
            remove_document_listener("ZenModsMarketplace:CheckForUpdatesFinished");
            remove_document_listener("ZenCheckForModUpdates");
            remove_click_listener(&check_for_updates_cleanup, "click");
            set_mods_list_html("");
            set_do_not_rebuild_mods_list(false);
        }),
    );
}

/// Mod entry as consumed by `_buildModsList()` (`src/browser/components/preferences/zen-settings.js:322-326`, `:343`, `:446`, `:461`, `:473`);
/// host shapes (gZenMods) are not modeled — details: FUNCTIONS.md (build_mods_list).
#[derive(Clone)]
pub struct ModEntry {
    /// `mod.name`: sort key (`:322-324`), `modName` template (`:343`), sanitize input (`:325`).
    pub name: String,
    /// `mod.version ?? "1.0.0"` (`:343`).
    pub version: Option<String>,
    /// `mod.enabled === undefined || mod.enabled` (`:326`).
    pub enabled: Option<bool>,
    /// `mod.id` — `zen-mod-id` interpolation (`:337-338`).
    pub id: String,
    /// `mod.description` — description textContent (`:446`).
    pub description: String,
    /// `mod.homepage` truthy (`:337`, `:461`) + `window.open` url (`:467-469`).
    pub homepage: Option<String>,
    /// `mod.preferences` truthy (`:336`, `:413`, `:428`, `:473`).
    pub has_preferences: bool,
}

/// One dropdown option (`zen-settings.js:535-552`): typeof gate + `toString()` form.
#[derive(Clone)]
pub struct ModOption {
    /// `option.label` — menuitem label attribute (`:549`).
    pub label: String,
    /// `typeof value` (`:537`) — gate `["string", "number"]` (`:539`).
    pub value_type: String,
    /// `value.toString()` (`:548`) — used only for string/number types.
    pub value_text: String,
}

/// One mod preference entry (`zen-settings.js:494-705`): switch on `type` (`:497`).
#[derive(Clone)]
pub struct ModPreference {
    /// `entry.property` — pref name; dotted form at `:570`/`:645`/`:650`/`:673`/`:677`.
    pub property: String,
    /// `entry.label` — name label + `aria-labelledby` (`:585`, `:590`, `:606`, `:688`, `:693`).
    pub label: String,
    /// `entry.type` — switch discriminator (`:497`).
    pub pref_type: String,
    /// `entry.placeholder` truthy (`:524`, `:653`); dead `"-"` fallback inside (`:525`, `:654`).
    pub placeholder: Option<String>,
    /// `defaultValue ?? "none"` (`:514`) / `defaultValue ?? ""` (`:643`) — string contexts.
    pub default_value: Option<String>,
    /// `defaultValue ?? false` (`:611`) — checkbox context.
    pub default_bool: Option<bool>,
    /// `entry.options` — dropdown options (`:499`).
    pub options: Vec<ModOption>,
}

/// Clean-room `_buildModsList()` member of `gZenMarketplaceManager` (`src/browser/components/preferences/zen-settings.js:308-713`, Q0015)
/// details: FUNCTIONS.md (build_mods_list).
#[allow(clippy::too_many_arguments)]
pub fn build_mods_list<B, E>(
    get_mods_list_element: impl FnOnce() -> Option<B>,
    do_not_rebuild: bool,
    set_do_not_rebuild_mods_list: impl Fn(bool) + 'static,
    get_mods: impl FnOnce() -> Result<Vec<ModEntry>, ()>,
    compare_mod_names: impl Fn(&str, &str) -> Ordering,
    sanitize_mod_name: impl Fn(&str) -> String,
    get_mod_preferences: impl Fn(&ModEntry) -> Result<Vec<ModPreference>, ()>,
    create_element: impl Fn(&str) -> B,
    create_xul_element: impl Fn(&str) -> B,
    parse_xul_to_fragment: impl Fn(&str) -> B,
    query_selector: impl Fn(&B, &str) -> B + 'static,
    closest: impl Fn(&B, &str) -> B + 'static,
    append_child: impl Fn(&B, &B),
    set_class_name: impl Fn(&B, &str),
    set_text_content: impl Fn(&B, &str),
    set_element_id: impl Fn(&B, &str),
    set_pressed: impl Fn(&B, bool),
    set_element_value: impl Fn(&B, &str),
    get_element_value: impl Fn(&B) -> String + 'static,
    get_menulist_selected_value: impl Fn(&B) -> String + 'static,
    add_class: impl Fn(&B, &str),
    set_element_attribute: impl Fn(&B, &str, &str) + 'static,
    remove_element_attribute: impl Fn(&B, &str) + 'static,
    has_element_attribute: impl Fn(&B, &str) -> bool + 'static,
    get_attribute: impl Fn(&B, &str) -> String + 'static,
    get_element_by_id: impl Fn(&str) -> B + 'static,
    set_l10n_attributes: impl Fn(&B, &str) + 'static,
    set_l10n_attributes_named: impl Fn(&B, &str, &str),
    format_l10n_value: impl Fn(&str) -> String + 'static,
    confirm_message: impl Fn(&str) -> bool + 'static,
    dialog_close: impl Fn(&B) + 'static,
    show_modal: impl Fn(&B) + 'static,
    open_window: impl Fn(&str, &str) + 'static,
    add_listener: impl Fn(&B, &str, Box<dyn FnMut()>),
    add_listener_with_event: impl Fn(&B, &str, Box<dyn FnMut(&E)>),
    debounce_handler: impl Fn(Box<dyn FnMut(&E)>, u64) -> Box<dyn FnMut(&E)>,
    event_target_element: impl Fn(&E) -> B + 'static,
    arm_timeout: impl Fn(u64, Box<dyn FnMut()>) + 'static,
    get_string_pref: impl Fn(&str, &str) -> String,
    set_string_pref: impl Fn(&str, &str) + 'static,
    get_bool_pref: impl Fn(&str, bool) -> bool,
    set_bool_pref: impl Fn(&str, bool) + 'static,
    create_browser_element: impl Fn(&str) -> B + 'static,
    get_browser_element_by_id: impl Fn(&str) -> Option<B> + 'static,
    append_browser_body_child: impl Fn(&B) + 'static,
    set_element_display: impl Fn(&B, &str) + 'static,
    query_root_element: impl Fn() -> B + 'static,
    remove_style_property: impl Fn(&B, &str) + 'static,
    set_style_property: impl Fn(&B, &str, &str) + 'static,
    zen_mods_remove: impl Fn(&str) + 'static,
    zen_mods_disable: impl Fn(&str) + 'static,
    zen_mods_enable: impl Fn(&str) + 'static,
    trigger_mods_update: impl Fn() + 'static,
    warn: impl Fn(&str),
    replace_children_from: impl FnOnce(&B, &B),
    remove_element: impl FnOnce(&B),
) where
    B: Clone + 'static,
    E: ?Sized,
{
    let mods_list = match get_mods_list_element() {
        Some(list) => list,
        None => return,
    };
    if do_not_rebuild {
        set_do_not_rebuild_mods_list(false);
        return;
    }
    let mods = match get_mods() {
        Ok(entries) => entries,
        Err(()) => return,
    };
    let mut sorted = mods;
    sorted.sort_by(|a, b| compare_mod_names(&a.name, &b.name));
    let mod_list = create_element("div");

    let set_do_not_rebuild_mods_list_rc = std::rc::Rc::new(set_do_not_rebuild_mods_list);
    let query_selector_rc = std::rc::Rc::new(query_selector);
    let closest_rc = std::rc::Rc::new(closest);
    let set_element_attribute_rc = std::rc::Rc::new(set_element_attribute);
    let remove_element_attribute_rc = std::rc::Rc::new(remove_element_attribute);
    let has_element_attribute_rc = std::rc::Rc::new(has_element_attribute);
    let get_attribute_rc = std::rc::Rc::new(get_attribute);
    let get_element_by_id_rc = std::rc::Rc::new(get_element_by_id);
    let set_l10n_attributes_rc = std::rc::Rc::new(set_l10n_attributes);
    let format_l10n_value_rc = std::rc::Rc::new(format_l10n_value);
    let confirm_message_rc = std::rc::Rc::new(confirm_message);
    let dialog_close_rc = std::rc::Rc::new(dialog_close);
    let show_modal_rc = std::rc::Rc::new(show_modal);
    let open_window_rc = std::rc::Rc::new(open_window);
    let arm_timeout_rc = std::rc::Rc::new(arm_timeout);
    let set_string_pref_rc = std::rc::Rc::new(set_string_pref);
    let set_bool_pref_rc = std::rc::Rc::new(set_bool_pref);
    let create_browser_element_rc = std::rc::Rc::new(create_browser_element);
    let get_browser_element_by_id_rc = std::rc::Rc::new(get_browser_element_by_id);
    let append_browser_body_child_rc = std::rc::Rc::new(append_browser_body_child);
    let set_element_display_rc = std::rc::Rc::new(set_element_display);
    let query_root_element_rc = std::rc::Rc::new(query_root_element);
    let remove_style_property_rc = std::rc::Rc::new(remove_style_property);
    let set_style_property_rc = std::rc::Rc::new(set_style_property);
    let zen_mods_remove_rc = std::rc::Rc::new(zen_mods_remove);
    let zen_mods_disable_rc = std::rc::Rc::new(zen_mods_disable);
    let zen_mods_enable_rc = std::rc::Rc::new(zen_mods_enable);
    let trigger_mods_update_rc = std::rc::Rc::new(trigger_mods_update);
    let event_target_element_rc = std::rc::Rc::new(event_target_element);
    let get_menulist_selected_value_rc = std::rc::Rc::new(get_menulist_selected_value);
    let get_element_value_rc = std::rc::Rc::new(get_element_value);

    for entry in &sorted {
        let sanitized_name = sanitize_mod_name(&entry.name);
        let is_mod_enabled = entry.enabled.unwrap_or(true);
        let homepage_url = entry.homepage.as_deref().filter(|url| !url.is_empty());
        let has_preferences = entry.has_preferences;

        let configure_markup = if has_preferences {
            format!(
                "<button id=\"zenThemeMarketplaceItemConfigureButton-{}\" class=\"zenThemeMarketplaceItemConfigureButton\" hidden=\"true\"></button>",
                sanitized_name
            )
        } else {
            String::new()
        };
        let homepage_markup = if homepage_url.is_some() {
            format!(
                "<button id=\"zenThemeMarketplaceItemHomePageLink-{}\" class=\"zenThemeMarketplaceItemHomepageButton\" zen-mod-id=\"{}\"></button>",
                sanitized_name, entry.id
            )
        } else {
            String::new()
        };
        let fragment = parse_xul_to_fragment(&format!(
            "\n        <vbox class=\"zenThemeMarketplaceItem\">\n          <vbox class=\"zenThemeMarketplaceItemContent\">\n            <hbox flex=\"1\" id=\"zenThemeMarketplaceItemContentHeader\">\n              <label><h3 class=\"zenThemeMarketplaceItemTitle\"></h3></label>\n            </hbox>\n            <description class=\"description-deemphasized zenThemeMarketplaceItemDescription\"></description>\n          </vbox>\n          <hbox class=\"zenThemeMarketplaceItemActions\">\n            {}\n            {}\n            <button class=\"zenThemeMarketplaceItemUninstallButton\" data-l10n-id=\"zen-theme-marketplace-remove-button\" zen-mod-id=\"{}\"></button>\n          </hbox>\n        </vbox>\n      ",
            configure_markup, homepage_markup, entry.id
        ));
        let mod_name = format!(
            "{} (v{})",
            entry.name,
            entry.version.as_deref().unwrap_or("1.0.0")
        );

        let base = query_selector_rc(&fragment, ".zenThemeMarketplaceItem");
        let base_header = query_selector_rc(&fragment, "#zenThemeMarketplaceItemContentHeader");

        let dialog = create_element("dialog");
        let main_dialog_div = create_element("div");
        let header_div = create_element("div");
        let header_title = create_element("h3");
        let close_button = create_element("button");
        let content_div = create_element("div");
        let moz_toggle = create_element("moz-toggle");

        set_class_name(&main_dialog_div, "zenThemeMarketplaceItemPreferenceDialog");
        set_class_name(&header_div, "zenThemeMarketplaceItemPreferenceDialogTopBar");
        set_text_content(&header_title, &mod_name);
        set_l10n_attributes_named(
            &header_title,
            "zen-theme-marketplace-theme-header-title",
            &sanitized_name,
        );
        set_class_name(&header_title, "zenThemeMarketplaceItemTitle");
        set_element_id(&close_button, &format!("{}-modal-close", sanitized_name));
        set_l10n_attributes_rc(&close_button, "zen-theme-marketplace-close-modal");
        set_element_id(
            &content_div,
            &format!("{}-preferences-content", sanitized_name),
        );
        set_class_name(
            &content_div,
            "zenThemeMarketplaceItemPreferenceDialogContent",
        );
        set_class_name(&moz_toggle, "zenThemeMarketplaceItemPreferenceToggle");
        set_pressed(&moz_toggle, is_mod_enabled);
        set_l10n_attributes_rc(
            &moz_toggle,
            &format!(
                "zen-theme-marketplace-toggle-{}-button",
                if is_mod_enabled {
                    "enabled"
                } else {
                    "disabled"
                }
            ),
        );

        append_child(&base_header, &moz_toggle);
        append_child(&header_div, &header_title);
        append_child(&header_div, &close_button);
        append_child(&main_dialog_div, &header_div);
        append_child(&main_dialog_div, &content_div);
        append_child(&dialog, &main_dialog_div);
        append_child(&base, &dialog);

        let dialog_close_fn = dialog_close_rc.clone();
        add_listener(
            &close_button,
            "click",
            Box::new({
                let dialog_for_close = dialog.clone();
                move || {
                    dialog_close_fn(&dialog_for_close);
                }
            }),
        );

        add_listener_with_event(
            &moz_toggle,
            "toggle",
            Box::new({
                let target_for_event = event_target_element_rc.clone();
                let closest_for_chain = closest_rc.clone();
                let query_for_chain = query_selector_rc.clone();
                let attr_for_chain = get_attribute_rc.clone();
                let attr_set = set_element_attribute_rc.clone();
                let attr_has = has_element_attribute_rc.clone();
                let attr_remove = remove_element_attribute_rc.clone();
                let timeout = arm_timeout_rc.clone();
                let l10n_for_toggle = set_l10n_attributes_rc.clone();
                let element_by_id_for_config = get_element_by_id_rc.clone();
                let disable_mods = zen_mods_disable_rc.clone();
                let enable_mods = zen_mods_enable_rc.clone();
                let do_not_rebuild_for_toggle = set_do_not_rebuild_mods_list_rc.clone();
                let trigger_for_toggle = trigger_mods_update_rc.clone();
                let toggle_for_l10n = moz_toggle.clone();
                let sanitized_for_toggle = sanitized_name.clone();
                move |event: &E| {
                    let target = target_for_event(event);
                    let item = closest_for_chain(&target, ".zenThemeMarketplaceItem");
                    let uninstall_button =
                        query_for_chain(&item, ".zenThemeMarketplaceItemUninstallButton");
                    let mod_id = attr_for_chain(&uninstall_button, "zen-mod-id");
                    attr_set(&target, "disabled", "true");
                    if !attr_has(&target, "pressed") {
                        let zmd = disable_mods.clone();
                        let dnrb = do_not_rebuild_for_toggle.clone();
                        let trig = trigger_for_toggle.clone();
                        disable_mod(
                            &mod_id,
                            move |id: &str| zmd(id),
                            move |value: bool| dnrb(value),
                            move || trig(),
                        );
                        l10n_for_toggle(
                            &toggle_for_l10n,
                            "zen-theme-marketplace-toggle-disabled-button",
                        );
                        if has_preferences {
                            let configure_button = element_by_id_for_config(&format!(
                                "zenThemeMarketplaceItemConfigureButton-{}",
                                sanitized_for_toggle
                            ));
                            attr_set(&configure_button, "hidden", "true");
                        }
                    } else {
                        let zme = enable_mods.clone();
                        let dnrb = do_not_rebuild_for_toggle.clone();
                        let trig = trigger_for_toggle.clone();
                        enable_mod(
                            &mod_id,
                            move |id: &str| zme(id),
                            move |value: bool| dnrb(value),
                            move || trig(),
                        );
                        l10n_for_toggle(
                            &toggle_for_l10n,
                            "zen-theme-marketplace-toggle-enabled-button",
                        );
                        if has_preferences {
                            let configure_button = element_by_id_for_config(&format!(
                                "zenThemeMarketplaceItemConfigureButton-{}",
                                sanitized_for_toggle
                            ));
                            attr_remove(&configure_button, "hidden");
                        }
                    }
                    timeout(
                        TOGGLE_REENABLE_TIMEOUT_MS,
                        Box::new({
                            let target_for_timeout = target.clone();
                            let attr_remove_timeout = attr_remove.clone();
                            move || {
                                attr_remove_timeout(&target_for_timeout, "disabled");
                            }
                        }),
                    );
                }
            }),
        );

        let title = query_selector_rc(&fragment, ".zenThemeMarketplaceItemTitle");
        set_text_content(&title, &mod_name);
        let description_element =
            query_selector_rc(&fragment, ".zenThemeMarketplaceItemDescription");
        set_text_content(&description_element, &entry.description);

        let uninstall_button =
            query_selector_rc(&fragment, ".zenThemeMarketplaceItemUninstallButton");
        add_listener_with_event(
            &uninstall_button,
            "click",
            Box::new({
                let target_for_uninstall = event_target_element_rc.clone();
                let attr_for_uninstall = get_attribute_rc.clone();
                let format_for_uninstall = format_l10n_value_rc.clone();
                let confirm_for_uninstall = confirm_message_rc.clone();
                let remove_mods = zen_mods_remove_rc.clone();
                let trigger_for_uninstall = trigger_mods_update_rc.clone();
                move |event: &E| {
                    let message = format_for_uninstall("zen-theme-marketplace-remove-confirmation");
                    if !confirm_for_uninstall(&message) {
                        return;
                    }
                    let target = target_for_uninstall(event);
                    let mod_id = attr_for_uninstall(&target, "zen-mod-id");
                    let zmr = remove_mods.clone();
                    let trig = trigger_for_uninstall.clone();
                    remove_mod(&mod_id, move |id: &str| zmr(id), move || trig());
                }
            }),
        );

        if let Some(url) = homepage_url {
            let homepage_button =
                query_selector_rc(&fragment, ".zenThemeMarketplaceItemHomepageButton");
            let url_for_listener = url.to_string();
            let open_window_fn = open_window_rc.clone();
            add_listener(
                &homepage_button,
                "click",
                Box::new(move || {
                    open_window_fn(&url_for_listener, "_blank");
                }),
            );
        }

        if has_preferences {
            let configure_button =
                query_selector_rc(&fragment, ".zenThemeMarketplaceItemConfigureButton");
            let dialog_for_modal = dialog.clone();
            let show_modal_fn = show_modal_rc.clone();
            add_listener(
                &configure_button,
                "click",
                Box::new(move || {
                    show_modal_fn(&dialog_for_modal);
                }),
            );
            if is_mod_enabled {
                let configure_button_visible =
                    query_selector_rc(&fragment, ".zenThemeMarketplaceItemConfigureButton");
                remove_element_attribute_rc(&configure_button_visible, "hidden");
            }
        }

        let preferences = match get_mod_preferences(entry) {
            Ok(entries) => entries,
            Err(()) => return,
        };

        if !preferences.is_empty() {
            let preferences_wrapper = create_xul_element("vbox");
            set_element_attribute_rc(&preferences_wrapper, "flex", "1");

            for pref in &preferences {
                match pref.pref_type.as_str() {
                    "dropdown" => {
                        let container = create_xul_element("hbox");
                        add_class(&container, "zenThemeMarketplaceItemPreference");
                        set_element_attribute_rc(&container, "align", "center");
                        set_element_attribute_rc(&container, "role", "group");
                        let menulist = create_xul_element("menulist");
                        let menupopup = create_xul_element("menupopup");
                        set_element_attribute_rc(&menulist, "sizetopopup", "none");
                        set_element_attribute_rc(
                            &menulist,
                            "id",
                            &format!("{}-popup-menulist", pref.property),
                        );
                        let saved_value = get_string_pref(
                            &pref.property,
                            pref.default_value.as_deref().unwrap_or("none"),
                        );
                        set_element_attribute_rc(&menulist, "value", &saved_value);
                        set_element_attribute_rc(&menulist, "tooltiptext", &pref.property);
                        let default_item = create_xul_element("menuitem");
                        set_element_attribute_rc(&default_item, "value", "none");
                        if let Some(label_text) =
                            pref.placeholder.as_deref().filter(|text| !text.is_empty())
                        {
                            set_element_attribute_rc(&default_item, "label", label_text);
                        } else {
                            set_l10n_attributes_rc(
                                &default_item,
                                "zen-theme-marketplace-dropdown-default-label",
                            );
                        }
                        append_child(&menupopup, &default_item);
                        for option in &pref.options {
                            if !["string", "number"].contains(&option.value_type.as_str()) {
                                warn(&format!(
                                    "[ZenSettings:ZenMods]: Warning, invalid data type received ({}), skipping.",
                                    option.value_type
                                ));
                                continue;
                            }
                            let menuitem = create_xul_element("menuitem");
                            set_element_attribute_rc(&menuitem, "value", &option.value_text);
                            set_element_attribute_rc(&menuitem, "label", &option.label);
                            append_child(&menupopup, &menuitem);
                        }
                        append_child(&menulist, &menupopup);
                        let menulist_for_command = menulist.clone();
                        let sanitized_for_command = sanitized_name.clone();
                        let property_for_command = pref.property.clone();
                        let element_by_id_browser = get_browser_element_by_id_rc.clone();
                        let create_browser = create_browser_element_rc.clone();
                        let append_body = append_browser_body_child_rc.clone();
                        let display_for_command = set_element_display_rc.clone();
                        let attr_set_command = set_element_attribute_rc.clone();
                        let string_pref_for_command = set_string_pref_rc.clone();
                        let trigger_for_command = trigger_mods_update_rc.clone();
                        let do_not_rebuild_for_command = set_do_not_rebuild_mods_list_rc.clone();
                        let selected_value_for_command = get_menulist_selected_value_rc.clone();
                        add_listener(
                            &menulist_for_command.clone(),
                            "command",
                            Box::new(move || {
                                let value = selected_value_for_command(&menulist_for_command);
                                let element = match element_by_id_browser(&sanitized_for_command) {
                                    Some(element) => element,
                                    None => {
                                        let created = create_browser("div");
                                        display_for_command(&created, "none");
                                        attr_set_command(&created, "id", &sanitized_for_command);
                                        append_body(&created);
                                        created
                                    }
                                };
                                let attribute_name = property_for_command.replace('.', "-");
                                attr_set_command(&element, &attribute_name, &value);
                                let string_value = if value == "none" {
                                    String::new()
                                } else {
                                    value
                                };
                                string_pref_for_command(&property_for_command, &string_value);
                                let dnrb = do_not_rebuild_for_command.clone();
                                let trig = trigger_for_command.clone();
                                trigger_build_update_without_rebuild(
                                    move |v: bool| dnrb(v),
                                    move || trig(),
                                );
                            }),
                        );
                        let name_label = create_xul_element("label");
                        set_element_attribute_rc(&name_label, "flex", "1");
                        set_element_attribute_rc(
                            &name_label,
                            "class",
                            "zenThemeMarketplaceItemPreferenceLabel",
                        );
                        set_element_attribute_rc(&name_label, "value", &pref.label);
                        set_element_attribute_rc(&name_label, "tooltiptext", &pref.property);
                        append_child(&container, &name_label);
                        append_child(&container, &menulist);
                        set_element_attribute_rc(&container, "aria-labelledby", &pref.label);
                        append_child(&preferences_wrapper, &container);
                    }
                    "checkbox" => {
                        let checkbox = parse_xul_to_fragment(
                            "\n                <hbox class=\"zenThemeMarketplaceItemPreference\">\n                  <checkbox class=\"zenThemeMarketplaceItemPreferenceCheckbox\"></checkbox>\n                </hbox>\n              ",
                        );
                        let checkbox_element = query_selector_rc(
                            &checkbox,
                            ".zenThemeMarketplaceItemPreferenceCheckbox",
                        );
                        set_element_attribute_rc(&checkbox_element, "label", &pref.label);
                        set_element_attribute_rc(&checkbox_element, "tooltiptext", &pref.property);
                        set_element_attribute_rc(&checkbox_element, "zen-pref", &pref.property);
                        if get_bool_pref(&pref.property, pref.default_bool.unwrap_or(false)) {
                            set_element_attribute_rc(&checkbox_element, "checked", "true");
                        }
                        let target_for_checkbox = event_target_element_rc.clone();
                        let closest_for_checkbox = closest_rc.clone();
                        let attr_get_checkbox = get_attribute_rc.clone();
                        let attr_has_checkbox = has_element_attribute_rc.clone();
                        let attr_set_checkbox = set_element_attribute_rc.clone();
                        let attr_remove_checkbox = remove_element_attribute_rc.clone();
                        let bool_pref_for_checkbox = set_bool_pref_rc.clone();
                        add_listener_with_event(
                            &checkbox_element,
                            "click",
                            Box::new(move |event: &E| {
                                let event_target = target_for_checkbox(event);
                                let target = closest_for_checkbox(
                                    &event_target,
                                    ".zenThemeMarketplaceItemPreferenceCheckbox",
                                );
                                let key = attr_get_checkbox(&target, "zen-pref");
                                let checked = attr_has_checkbox(&target, "checked");
                                if !checked {
                                    attr_remove_checkbox(&target, "checked");
                                } else {
                                    attr_set_checkbox(&target, "checked", "true");
                                }
                                bool_pref_for_checkbox(&key, !checked);
                            }),
                        );
                        append_child(&preferences_wrapper, &checkbox);
                    }
                    "string" => {
                        let container = create_xul_element("hbox");
                        add_class(&container, "zenThemeMarketplaceItemPreference");
                        set_element_attribute_rc(&container, "align", "center");
                        set_element_attribute_rc(&container, "role", "group");
                        let saved_value = get_string_pref(
                            &pref.property,
                            pref.default_value.as_deref().unwrap_or(""),
                        );
                        let sanitized_property = pref.property.replace('.', "-");
                        let input = create_element("input");
                        set_element_attribute_rc(&input, "flex", "1");
                        set_element_attribute_rc(&input, "type", "text");
                        set_element_id(&input, &format!("{}-input", sanitized_property));
                        set_element_value(&input, &saved_value);
                        if let Some(placeholder_text) =
                            pref.placeholder.as_deref().filter(|text| !text.is_empty())
                        {
                            set_element_attribute_rc(&input, "placeholder", placeholder_text);
                        } else {
                            set_l10n_attributes_rc(
                                &input,
                                "zen-theme-marketplace-input-default-placeholder",
                            );
                        }
                        let target_for_change = event_target_element_rc.clone();
                        let element_value_for_change = get_element_value_rc.clone();
                        let string_pref_for_change = set_string_pref_rc.clone();
                        let trigger_for_change = trigger_mods_update_rc.clone();
                        let do_not_rebuild_for_change = set_do_not_rebuild_mods_list_rc.clone();
                        let root_for_change = query_root_element_rc.clone();
                        let remove_style_for_change = remove_style_property_rc.clone();
                        let set_style_for_change = set_style_property_rc.clone();
                        let sanitized_for_style = sanitized_property.clone();
                        let property_for_change = pref.property.clone();
                        let handler: Box<dyn FnMut(&E)> = Box::new(move |event: &E| {
                            let event_target = target_for_change(event);
                            let value = element_value_for_change(&event_target);
                            string_pref_for_change(&property_for_change, &value);
                            let dnrb = do_not_rebuild_for_change.clone();
                            let trig = trigger_for_change.clone();
                            trigger_build_update_without_rebuild(
                                move |v: bool| dnrb(v),
                                move || trig(),
                            );
                            if value.is_empty() {
                                let root = root_for_change();
                                remove_style_for_change(
                                    &root,
                                    &format!("--{}", sanitized_for_style),
                                );
                            } else {
                                let root = root_for_change();
                                set_style_for_change(
                                    &root,
                                    &format!("--{}", sanitized_for_style),
                                    &value,
                                );
                            }
                        });
                        let debounced = debounce_handler(handler, DEBOUNCE_DELAY_MS);
                        add_listener_with_event(&input, "change", debounced);
                        let name_label = create_xul_element("label");
                        set_element_attribute_rc(&name_label, "flex", "1");
                        set_element_attribute_rc(
                            &name_label,
                            "class",
                            "zenThemeMarketplaceItemPreferenceLabel",
                        );
                        set_element_attribute_rc(&name_label, "value", &pref.label);
                        set_element_attribute_rc(&name_label, "tooltiptext", &pref.property);
                        append_child(&container, &name_label);
                        append_child(&container, &input);
                        set_element_attribute_rc(&container, "aria-labelledby", &pref.label);
                        append_child(&preferences_wrapper, &container);
                    }
                    _ => {
                        warn(&format!(
                            "[ZenSettings:ZenMods]: Warning, unknown preference type received ({}), skipping.",
                            pref.pref_type
                        ));
                        continue;
                    }
                }
            }
            append_child(&content_div, &preferences_wrapper);
        }
        append_child(&mod_list, &fragment);
    }

    replace_children_from(&mods_list, &mod_list);
    remove_element(&mod_list);
}

/// File-import picker timeout, milliseconds.
///
/// Original `src/browser/components/preferences/zen-settings.js:219`:
/// `setTimeout(() => { ... }, 60000)` inside the `_importThemes()` promise
/// executor.
pub const IMPORT_TIMEOUT_MS: u64 = 60_000;

/// Toggle re-enable timeout (ms) — `zen-settings.js:439` `setTimeout(..., 400)`; details: FUNCTIONS.md (build_mods_list).
pub const TOGGLE_REENABLE_TIMEOUT_MS: u64 = 400;

/// Debounce delay (ms) — `zen-settings.js:679` `gZenMods.debounce(handler, 500)`; details: FUNCTIONS.md (build_mods_list).
pub const DEBOUNCE_DELAY_MS: u64 = 500;

/// Event observed on the file-import picker promise; the three outcomes the
/// executor arms listeners/timer for (`zen-settings.js:206-226`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileImportEvent {
    /// The `change` listener fired on the file input (`:208-214`).
    FileSelected,
    /// The 60000 ms timeout callback ran (`:216-221`).
    TimeoutReached,
    /// The `cancel` listener fired on the file input (`:223-226`).
    Cancelled,
}

/// Resolution of the file-import promise for an observed event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileImportResolution {
    /// `resolve(file)` — the awaiting side proceeds with the chosen file
    /// (`:213`).
    ResolveFile,
    /// `resolve(null)` after the warn "Import timeout reached, aborting."
    /// (`:217-220`); the awaiting side aborts via `if (!file) { return; }`
    /// (`:231-233`).
    ResolveNullAbort,
    /// No resolution: the timeout is cleared and the promise stays pending —
    /// the awaiting side never wakes (recorded observation quirk of the
    /// original `:223-226`: the cancel listener calls `clearTimeout(timeout)`
    /// but never `resolve`).
    PendingForever,
}

/// Outcome of one observed event on the import promise: the resolution plus
/// whether a pending timeout was cleared on this path (`timeout_cleared`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileImportOutcome {
    pub resolution: FileImportResolution,
    pub timeout_cleared: bool,
}

/// Clean-room `Promise` construction inside `gZenMarketplaceManager._importThemes()`. Original `src/browser/components/preferences/zen-settings.js:206-221`
/// details: FUNCTIONS.md (promise).
#[must_use]
pub fn promise(event: FileImportEvent) -> FileImportOutcome {
    match event {
        FileImportEvent::FileSelected => FileImportOutcome {
            resolution: FileImportResolution::ResolveFile,
            timeout_cleared: true,
        },
        FileImportEvent::TimeoutReached => FileImportOutcome {
            resolution: FileImportResolution::ResolveNullAbort,
            timeout_cleared: false,
        },
        FileImportEvent::Cancelled => FileImportOutcome {
            resolution: FileImportResolution::PendingForever,
            timeout_cleared: true,
        },
    }
}
