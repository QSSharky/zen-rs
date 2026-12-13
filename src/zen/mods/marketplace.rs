// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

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

/// File-import picker timeout, milliseconds.
///
/// Original `src/browser/components/preferences/zen-settings.js:219`:
/// `setTimeout(() => { ... }, 60000)` inside the `_importThemes()` promise
/// executor.
pub const IMPORT_TIMEOUT_MS: u64 = 60_000;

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
