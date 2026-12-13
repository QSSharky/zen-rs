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
