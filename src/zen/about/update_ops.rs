// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Clean-room `isRollingVersion()`. Original `src/zen/about/zen-about.js:65`
/// details: FUNCTIONS.md (is_rolling_version).
#[must_use]
pub fn is_rolling_version(version: &str) -> bool {
    version.contains('t')
}

/// Clean-room `buildDate()`. Original `src/zen/about/zen-about.js:73`; details: FUNCTIONS.md (build_date).
#[must_use]
pub fn build_date(build_id: &str) -> String {
    let units: Vec<u16> = build_id.encode_utf16().collect();
    let part = |from: usize, to: usize| -> String {
        let end = to.min(units.len());
        if from >= end {
            return String::new();
        }
        String::from_utf16_lossy(&units[from..end])
    };
    format!("{}-{}-{}", part(0, 4), part(4, 6), part(6, 8))
}

/// Clean-room `checkForUpdates()`. Original `src/zen/about/zen-about.js:221-223`
/// details: FUNCTIONS.md (check_for_updates).
pub fn check_for_updates(updater: Option<&dyn Fn()>) {
    if let Some(check) = updater {
        check();
    }
}

/// Clean-room `startDownload()`. Original `src/zen/about/zen-about.js:225-227`
/// details: FUNCTIONS.md (start_download).
pub fn start_download(updater: Option<&dyn Fn()>) {
    if let Some(allow) = updater {
        allow();
    }
}

/// Clean-room `get update()`. Original `src/zen/about/zen-about.js:205-207`;
/// details: FUNCTIONS.md (update, B067).
#[must_use]
pub fn update<B>(updater: Option<B>, get_update: impl FnOnce(&B) -> B) -> Option<B> {
    updater.map(|value| get_update(&value))
}

/// Seam tuple for stopUpdateChecks: (removeListener, stop, null-assign).
type UpdateCheckSeams<'a> = (&'a dyn Fn(), &'a dyn Fn(), &'a dyn Fn());

/// Clean-room `stopUpdateChecks()`. Original `src/zen/about/zen-about.js:196-203`;
/// details: FUNCTIONS.md (stop_update_checks, B067).
pub fn stop_update_checks(updater: Option<UpdateCheckSeams<'_>>) {
    if let Some((remove_listener, stop, clear_updater)) = updater {
        remove_listener();
        stop();
        clear_updater();
    }
}

/// Listener record for the version element: event type + boxed activation handler.
pub struct VersionKeyListener<E> {
    pub event_type: String,
    pub handler: Box<dyn FnMut(&mut E)>,
}

/// Clean-room `version.addEventListener("keydown", ...)` + Enter/Space handler.
/// Original `src/zen/about/zen-about.js:104-109`; details: FUNCTIONS.md (B067).
pub fn add_event_listener<E>(
    listeners: &mut Vec<VersionKeyListener<E>>,
    event_type: impl Into<String>,
    key_of: impl Fn(&E) -> String + 'static,
    prevent_default: impl Fn(&mut E) + 'static,
    copy_build_info: impl Fn() + 'static,
) {
    listeners.push(VersionKeyListener {
        event_type: event_type.into(),
        handler: Box::new(move |event: &mut E| {
            let key = key_of(event);
            if key == "Enter" || key == " " {
                prevent_default(event);
                copy_build_info();
            }
        }),
    });
}

/// Clean-room `destroy()`. Original `src/zen/about/zen-about.js:45-48`;
/// details: FUNCTIONS.md (destroy, B068).
pub fn destroy(updater: Option<UpdateCheckSeams<'_>>, clear_copied_timer: impl FnOnce()) {
    stop_update_checks(updater);
    clear_copied_timer();
}

/// Clean-room `openLink(url)`. Original `src/zen/about/zen-about.js:173-178`;
/// details: FUNCTIONS.md (open_link, B068).
pub fn open_link(url: Option<&str>, open_trusted_link_in: impl FnOnce(&str, &str)) {
    match url {
        Some(value) if !value.is_empty() => open_trusted_link_in(value, "tab"),
        _ => {}
    }
}

/// Clean-room private getter `updateVersion`. Original
/// `src/zen/about/zen-about.js:209-219`; details: FUNCTIONS.md (update_version, B068).
#[must_use]
pub fn update_version<B>(
    update: Option<B>,
    get_display_version: impl FnOnce(&B) -> String,
    get_build_id: impl FnOnce(&B) -> String,
) -> String {
    match update {
        Some(value) => {
            let mut version = get_display_version(&value);
            if is_rolling_version(&version) {
                let date = build_date(&get_build_id(&value));
                version = format!("{version} ({date})");
            }
            version
        }
        None => String::new(),
    }
}

/// Copy-hint display duration. Original `src/zen/about/zen-about.js:24`.
pub const COPIED_HINT_MS: u64 = 1500;

/// Clean-room `copyBuildInfo()`. Original `src/zen/about/zen-about.js:124-132`;
/// details: FUNCTIONS.md (copy_build_info, B069).
pub fn copy_build_info<H>(
    build_info: &str,
    mut hint: H,
    copy_string: impl FnOnce(&str),
    set_hint_hidden: impl Fn(&mut H, bool) + 'static,
    clear_copied_timer: impl FnOnce(),
    arm_timeout: impl FnOnce(u64, Box<dyn FnOnce() + 'static>),
) where
    H: 'static,
{
    copy_string(build_info);
    set_hint_hidden(&mut hint, false);
    clear_copied_timer();
    arm_timeout(
        COPIED_HINT_MS,
        Box::new(move || set_hint_hidden(&mut hint, true)),
    );
}

/// Clean-room private `initUpdater()`. Original `src/zen/about/zen-about.js:180-194`;
/// details: FUNCTIONS.md (init_updater, B069).
#[allow(clippy::too_many_arguments)]
pub fn init_updater<M, B, U>(
    moz_updater: bool,
    update_section: &mut M,
    set_section_hidden: impl FnOnce(&mut M, bool),
    button: &mut B,
    add_click_listener: impl FnOnce(&mut B, Box<dyn FnMut() + 'static>),
    current_button_action: impl Fn() -> Option<Box<dyn FnMut() + 'static>> + 'static,
    create_updater: impl FnOnce() -> U,
    make_update_listener: impl FnOnce() -> Box<dyn FnMut() + 'static>,
    add_update_listener: impl FnOnce(&mut U, Box<dyn FnMut() + 'static>),
    check_updater: impl FnOnce(&mut U),
) -> Option<U> {
    if !moz_updater {
        set_section_hidden(update_section, true);
        return None;
    }
    add_click_listener(
        button,
        Box::new(move || {
            if let Some(mut action) = current_button_action() {
                action();
            }
        }),
    );
    let mut updater = create_updater();
    let update_listener = make_update_listener();
    add_update_listener(&mut updater, update_listener);
    check_updater(&mut updater);
    Some(updater)
}

/// Clean-room private `initLinks()`. Original `src/zen/about/zen-about.js:153-171`;
/// details: FUNCTIONS.md (init_links, B069).
#[allow(clippy::too_many_arguments)]
pub fn init_links<R, C, E>(
    release_notes_url: &str,
    release_notes: &mut R,
    set_release_notes_href: impl FnOnce(&mut R, &str),
    remove_release_notes: impl FnOnce(&mut R),
    content: &mut C,
    add_click_listener: impl FnOnce(&mut C, Box<dyn FnMut(&mut E) + 'static>),
    closest_link: impl Fn(&E) -> Option<String> + 'static,
    event_button: impl Fn(&E) -> i32 + 'static,
    prevent_default: impl Fn(&mut E) + 'static,
    open_trusted_link_in: impl Fn(&str, &str) + 'static,
) {
    if release_notes_url.is_empty() {
        remove_release_notes(release_notes);
    } else {
        set_release_notes_href(release_notes, release_notes_url);
    }
    add_click_listener(
        content,
        Box::new(move |event: &mut E| {
            let Some(href) = closest_link(event) else {
                return;
            };
            if event_button(event) != 0 {
                return;
            }
            prevent_default(event);
            open_link(Some(&href), &open_trusted_link_in);
        }),
    );
}

/// Show-options carrier — zen-about.js:387 destructuring; JSDoc :380-386.
/// text_args passes opaquely to the l10n seam (Fluent args object).
pub struct ShowOptions<'a, A> {
    pub text_id: Option<&'a str>,
    pub text_args: &'a A,
    pub button_id: Option<&'a str>,
    pub action: Option<Box<dyn FnMut() + 'static>>,
    pub primary: bool,
}

/// Clean-room private `show`. Original `src/zen/about/zen-about.js:387-411`;
/// details: FUNCTIONS.md (show, B070).
#[allow(clippy::too_many_arguments)]
pub fn show<S, T, B, A>(
    state: &str,
    options: ShowOptions<'_, A>,
    section: &mut S,
    set_section_hidden: impl FnOnce(&mut S, bool),
    set_section_state: impl FnOnce(&mut S, &str),
    text: &mut T,
    set_text_hidden: impl FnOnce(&mut T, bool),
    set_text_l10n: impl FnOnce(&mut T, &str, &A),
    clear_text: impl FnOnce(&mut T),
    button: &mut B,
    button_action: &mut Option<Box<dyn FnMut() + 'static>>,
    set_button_hidden: impl FnOnce(&mut B, bool),
    set_button_l10n: impl FnOnce(&mut B, &str),
    toggle_primary: impl FnOnce(&mut B, bool),
    focus_button: impl FnOnce(&mut B),
) {
    // Section: always unhidden, dataset.state = state (:388-390).
    set_section_hidden(section, false);
    set_section_state(section, state);
    // Destructure the options (:387; defaults: textArgs = {}, primary = false).
    let ShowOptions {
        text_id,
        text_args,
        button_id,
        action,
        primary,
    } = options;
    // Text: hidden = !textId (:393); l10n set or element cleared (:394-399).
    let text_present = matches!(text_id, Some(value) if !value.is_empty());
    set_text_hidden(text, !text_present);
    if text_present {
        set_text_l10n(text, text_id.expect("present text id"), text_args);
    } else {
        clear_text(text);
    }
    // Button: #buttonAction = buttonId ? action : null (:402) — the slot is
    // consumed by the init_updater click listener (B069, :185-187).
    let button_present = matches!(button_id, Some(value) if !value.is_empty());
    *button_action = if button_present { action } else { None };
    set_button_hidden(button, !button_present);
    if button_present {
        set_button_l10n(button, button_id.expect("present button id"));
    }
    toggle_primary(button, primary);
    if primary {
        focus_button(button);
    }
}

/// Clean-room private getter `arch`. Original `src/zen/about/zen-about.js:50-56`;
/// details: FUNCTIONS.md (arch, B071).
#[must_use]
pub fn arch(get_sysinfo_arch: impl FnOnce() -> String, is_64_bit: bool) -> String {
    let arch = get_sysinfo_arch();
    // The family list and the bit labels are verbatim (:52-53); JS
    // Array.includes is a case-sensitive exact match.
    if ["x86", "x86-64"].contains(&arch.as_str()) {
        let label = if is_64_bit { "64-bit" } else { "32-bit" };
        return label.to_string();
    }
    arch
}

/// Clean-room getter `manualUpdateURL`. Original
/// `src/zen/about/zen-about.js:145-151`; details: FUNCTIONS.md (B072).
#[must_use]
pub fn manual_update_url<E>(format_url_pref: impl FnOnce(&str) -> Result<String, E>) -> String {
    // The pref id is verbatim (:147); the catch path returns the empty
    // string (:148-150) — String::default() is ""; the JS catch payload `e`
    // is unused, so E is ignored.
    format_url_pref("app.update.url.manual").unwrap_or_default()
}

/// Clean-room getter `buildInfo`. Original
/// `src/zen/about/zen-about.js:115-122`; details: FUNCTIONS.md (B073).
#[must_use]
pub fn build_info(
    app_name: &str,
    version_display: &str,
    firefox_version: &str,
    arch: &str,
    app_build_id: &str,
    sysinfo_name: &str,
    sysinfo_version: &str,
) -> String {
    // Four lines joined with "\n" (:116-121): the templates, the "Firefox "
    // / "Build ID " prefixes and the separator are verbatim; every value
    // passes through unescaped (JS template literals do not escape either).
    [
        format!("{app_name} {version_display} ({arch})"),
        format!("Firefox {firefox_version}"),
        format!("Build ID {app_build_id}"),
        format!("{sysinfo_name} {sysinfo_version}"),
    ]
    .join("\n")
}

/// Clean-room getter `releaseNotesURL`. Original
/// `src/zen/about/zen-about.js:134-143`; details: FUNCTIONS.md (B074).
#[must_use]
pub fn release_notes_url(
    get_pref_type: impl FnOnce(&str) -> u32,
    pref_invalid: u32,
    format_url_pref: impl FnOnce(&str) -> String,
) -> String {
    // The pref id is verbatim (:135); PREF_INVALID is a host-side value
    // (house style B071 is64Bit); the "about:blank" filter is an exact
    // match (:138); there is NO try/catch here (unlike manualUpdateURL) —
    // a throwing seam propagates.
    let pref = "app.releaseNotesURL.aboutDialog";
    if get_pref_type(pref) != pref_invalid {
        let url = format_url_pref(pref);
        if url != "about:blank" {
            return url;
        }
    }
    String::new()
}

/// Clean-room method `restartToUpdate`. Original
/// `src/zen/about/zen-about.js:229-259`; details: FUNCTIONS.md (B075).
#[allow(clippy::too_many_arguments)]
pub fn restart_to_update(
    aus_current_state: u32,
    state_pending: u32,
    show_restarting: impl FnOnce(&str, &str),
    notify_quit_requested: impl FnOnce(&str, &str, &str) -> bool,
    in_safe_mode: bool,
    e_attempt_quit: u32,
    e_restart: u32,
    restart_in_safe_mode: impl FnOnce(u32),
    startup_quit: impl FnOnce(u32) -> bool,
    ready_for_restart_status: u32,
    on_update_status: impl FnOnce(u32),
) {
    // :231-233: the state guard — anything but STATE_PENDING returns early.
    if aus_current_state != state_pending {
        return;
    }
    // :234: the restarting row (family show B070).
    show_restarting("restarting", "zen-about-update-restarting");
    // :236-247: the cancelQuit carrier — the host creates the PRBool
    // instance, notifies observers and reports whether .data was set;
    // .data set -> READY_FOR_RESTART and stop.
    if notify_quit_requested(
        "@mozilla.org/supports-PRBool;1",
        "quit-application-requested",
        "restart",
    ) {
        on_update_status(ready_for_restart_status);
        return;
    }
    // :248-251: safe mode restarts instead of quitting.
    if in_safe_mode {
        restart_in_safe_mode(e_attempt_quit);
        return;
    }
    // :252-258: the quit flags are OR-ed verbatim; a failed quit ->
    // READY_FOR_RESTART.
    if !startup_quit(e_attempt_quit | e_restart) {
        on_update_status(ready_for_restart_status);
    }
}

/// Clean-room l10n args carrier for initVersion (zen-about.js:78-82, :85):
/// Fluent argument names version / firefoxVersion / arch / isodate.
pub struct VersionArgs<'a> {
    pub version: &'a str,
    pub firefox_version: &'a str,
    pub arch: &'a str,
    pub isodate: Option<&'a str>,
}

/// Clean-room private `initVersion()`. Original
/// `src/zen/about/zen-about.js:77-103`; details: FUNCTIONS.md (B076).
/// The keydown listener (:104-109) is family add_event_listener (B067/Q0401).
#[allow(clippy::too_many_arguments)]
pub fn init_version(
    version_display: &str,
    firefox_version: &str,
    arch: &str,
    app_version: &str,
    app_build_id: &str,
    is_rolling_version: impl FnOnce(&str) -> bool,
    build_date: impl FnOnce(&str) -> String,
    set_attributes: impl Fn(&str, &str, &VersionArgs),
    add_click_listener: impl FnOnce(&str, Box<dyn FnMut() + 'static>),
    selection_collapsed: impl Fn() -> bool + 'static,
    copy_build_info: impl Fn() + 'static,
) {
    // :78-82: the args carrier (version/firefoxVersion/arch).
    let mut args = VersionArgs {
        version: version_display,
        firefox_version,
        arch,
        isodate: None,
    };
    // :83-87: the default version id; the rolling branch adds the isodate
    // (family build_date) and switches to the twilight id.
    let mut version_id = "zen-about-version";
    let isodate;
    if is_rolling_version(app_version) {
        isodate = build_date(app_build_id);
        args.isodate = Some(&isodate);
        version_id = "zen-about-version-twilight";
    }
    // :88-92: the version-text row; :93-97: the firefox-version row
    // (static id, the same args).
    set_attributes("zen-about-version-text", version_id, &args);
    set_attributes(
        "zen-about-firefox-version",
        "zen-about-firefox-version",
        &args,
    );
    // :98-103: the click listener — a collapsed selection copies the
    // build info (family copy_build_info B069).
    add_click_listener(
        "zen-about-version",
        Box::new(move || {
            if selection_collapsed() {
                copy_build_info();
            }
        }),
    );
}

/// AppUpdater.STATUS constants — host-side values (the `lazy.AppUpdater`
/// destructure at `src/zen/about/zen-about.js:268`); the port compares
/// against them, never against hard-coded numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UpdateStatusIds {
    pub never_checked: u32,
    pub checking: u32,
    pub no_updates_found: u32,
    pub download_and_install: u32,
    pub downloading: u32,
    pub staging: u32,
    pub ready_for_restart: u32,
    pub download_failed: u32,
    pub checking_failed: u32,
    pub internal_error: u32,
    pub manual_update: u32,
    pub unsupported_system: u32,
    pub update_disabled_by_policy: u32,
    pub other_instance_handling_updates: u32,
    pub no_updater: u32,
}

/// Deferred action target of a status row — the opaque mapping the host
/// wires onto the ported family (check_for_updates :30, start_download :38,
/// manual_update_url :301 + open_link :100, restart_to_update :357).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateAction {
    CheckForUpdates,
    StartDownload,
    OpenManualUpdateUrl,
    RestartToUpdate,
    OpenDetailsUrl(Option<String>),
}

/// textArgs carrier — `version` (:296), `transfer` (:310-312) or the empty
/// default object; the host maps each variant onto the Fluent args.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateTextArgs {
    None,
    Version(String),
    Transfer(String),
}

/// One `show(...)` row — the options shape of ShowOptions (B070, :387).
pub struct UpdateRow<'a> {
    pub text_id: Option<&'a str>,
    pub text_args: UpdateTextArgs,
    pub button_id: Option<&'a str>,
    pub action: Option<UpdateAction>,
    pub primary: bool,
}

/// Minimum checking display duration. Original `src/zen/about/zen-about.js:23`.
pub const CHECKING_MIN_DISPLAY_MS: u64 = 1500;

/// Clean-room `onUpdateStatus(updateStatus, ...args)`. Original
/// `src/zen/about/zen-about.js:267-376`; details: FUNCTIONS.md (B077).
/// STATUS constants are host values (:268); the deferred up-to-date guard
/// (:284-291) reads the fire-time lastStatus delivered by resolve_delay.
#[allow(clippy::too_many_arguments)]
pub fn on_update_status<D>(
    update_status: u32,
    ids: UpdateStatusIds,
    args: &[i64],
    last_status: &mut Option<u32>,
    checking_delay: &mut Option<D>,
    selected_patch_size: Option<i64>,
    details_url: Option<String>,
    get_update_version: impl FnOnce() -> String,
    get_transfer_total: impl FnOnce(i64, Option<i64>) -> String,
    make_delay: impl FnOnce(u64) -> D,
    resolve_delay: impl FnOnce(&mut D, Box<dyn FnOnce(Option<u32>) + 'static>),
    mut show_row: impl FnMut(&str, UpdateRow<'_>) + 'static,
    hide_update_section: impl FnOnce(&str),
) {
    // :268-269: the STATUS destructure is a host value; lastStatus is set
    // before the switch.
    *last_status = Some(update_status);
    match update_status {
        // :271-276: never-checked — button only, no textId (text hidden).
        value if value == ids.never_checked => {
            show_row(
                "never-checked",
                UpdateRow {
                    text_id: None,
                    text_args: UpdateTextArgs::None,
                    button_id: Some("zen-about-update-check"),
                    action: Some(UpdateAction::CheckForUpdates),
                    primary: false,
                },
            );
        }
        // :277-282: checking — the minimum-display delay first, then the row.
        value if value == ids.checking => {
            *checking_delay = Some(make_delay(CHECKING_MIN_DISPLAY_MS));
            show_row(
                "checking",
                UpdateRow {
                    text_id: Some("zen-about-update-checking"),
                    text_args: UpdateTextArgs::None,
                    button_id: None,
                    action: None,
                    primary: false,
                },
            );
        }
        // :283-292: the deferred up-to-date guard. A null checkingDelay
        // (no prior CHECKING) throws in JS — modelled as a panic.
        value if value == ids.no_updates_found => {
            let needle = ids.no_updates_found;
            let delay = checking_delay.as_mut().expect("checkingDelay is null");
            resolve_delay(
                delay,
                Box::new(move |current: Option<u32>| {
                    if current != Some(needle) {
                        return;
                    }
                    show_row(
                        "up-to-date",
                        UpdateRow {
                            text_id: Some("zen-about-update-up-to-date"),
                            text_args: UpdateTextArgs::None,
                            button_id: None,
                            action: None,
                            primary: false,
                        },
                    );
                }),
            );
        }
        // :293-301: download-and-install — the version arg is evaluated at
        // show time (family update_version getter, B068).
        value if value == ids.download_and_install => {
            let version = get_update_version();
            show_row(
                "available",
                UpdateRow {
                    text_id: Some("zen-about-update-available"),
                    text_args: UpdateTextArgs::Version(version),
                    button_id: Some("zen-about-update-download"),
                    action: Some(UpdateAction::StartDownload),
                    primary: true,
                },
            );
        }
        // :302-315: downloading — rest-args destructuring; empty args fall
        // back to progress 0 and the selected-patch size (?? -1).
        value if value == ids.downloading => {
            let (progress, max) = if args.is_empty() {
                (0, Some(selected_patch_size.unwrap_or(-1)))
            } else {
                (args[0], args.get(1).copied())
            };
            let transfer = get_transfer_total(progress, max);
            show_row(
                "downloading",
                UpdateRow {
                    text_id: Some("zen-about-update-downloading"),
                    text_args: UpdateTextArgs::Transfer(transfer),
                    button_id: None,
                    action: None,
                    primary: false,
                },
            );
        }
        // :316-318: staging.
        value if value == ids.staging => {
            show_row(
                "applying",
                UpdateRow {
                    text_id: Some("zen-about-update-applying"),
                    text_args: UpdateTextArgs::None,
                    button_id: None,
                    action: None,
                    primary: false,
                },
            );
        }
        // :319-326: ready-for-restart (family restart_to_update, B075).
        value if value == ids.ready_for_restart => {
            show_row(
                "ready",
                UpdateRow {
                    text_id: Some("zen-about-update-ready"),
                    text_args: UpdateTextArgs::None,
                    button_id: Some("zen-about-update-restart"),
                    action: Some(UpdateAction::RestartToUpdate),
                    primary: true,
                },
            );
        }
        // :327-333: download-failed — manualUpdateURL stays lazy inside the
        // action (family manual_update_url B072 + open_link B068).
        value if value == ids.download_failed => {
            show_row(
                "failed",
                UpdateRow {
                    text_id: Some("zen-about-update-download-failed"),
                    text_args: UpdateTextArgs::None,
                    button_id: Some("zen-about-update-download-manually"),
                    action: Some(UpdateAction::OpenManualUpdateUrl),
                    primary: false,
                },
            );
        }
        // :334-340: checking-failed.
        value if value == ids.checking_failed => {
            show_row(
                "failed",
                UpdateRow {
                    text_id: Some("zen-about-update-checking-failed"),
                    text_args: UpdateTextArgs::None,
                    button_id: Some("zen-about-update-try-again"),
                    action: Some(UpdateAction::CheckForUpdates),
                    primary: false,
                },
            );
        }
        // :341-347: internal-error.
        value if value == ids.internal_error => {
            show_row(
                "failed",
                UpdateRow {
                    text_id: Some("zen-about-update-internal-error"),
                    text_args: UpdateTextArgs::None,
                    button_id: Some("zen-about-update-download-manually"),
                    action: Some(UpdateAction::OpenManualUpdateUrl),
                    primary: false,
                },
            );
        }
        // :348-355: manual-update.
        value if value == ids.manual_update => {
            show_row(
                "available",
                UpdateRow {
                    text_id: Some("zen-about-update-manual"),
                    text_args: UpdateTextArgs::None,
                    button_id: Some("zen-about-update-download-manually"),
                    action: Some(UpdateAction::OpenManualUpdateUrl),
                    primary: true,
                },
            );
        }
        // :356-364: unsupported-system — detailsURL truthy -> learn-more id;
        // the action always carries the URL (eager :357, open_link family).
        value if value == ids.unsupported_system => {
            let learn_more = if matches!(
                details_url.as_deref(),
                Some(value) if !value.is_empty()
            ) {
                Some("zen-about-update-learn-more")
            } else {
                None
            };
            show_row(
                "blocked",
                UpdateRow {
                    text_id: Some("zen-about-update-unsupported"),
                    text_args: UpdateTextArgs::None,
                    button_id: learn_more,
                    action: Some(UpdateAction::OpenDetailsUrl(details_url)),
                    primary: false,
                },
            );
        }
        // :365-367: policy-disabled.
        value if value == ids.update_disabled_by_policy => {
            show_row(
                "blocked",
                UpdateRow {
                    text_id: Some("zen-about-update-policy-disabled"),
                    text_args: UpdateTextArgs::None,
                    button_id: None,
                    action: None,
                    primary: false,
                },
            );
        }
        // :368-370: other-instance.
        value if value == ids.other_instance_handling_updates => {
            show_row(
                "blocked",
                UpdateRow {
                    text_id: Some("zen-about-update-other-instance"),
                    text_args: UpdateTextArgs::None,
                    button_id: None,
                    action: None,
                    primary: false,
                },
            );
        }
        // :371-374: NO_UPDATER falls through to default — the shared body
        // hides the update section (any unknown status lands here too).
        _ => hide_update_section("zen-about-update"),
    }
}
