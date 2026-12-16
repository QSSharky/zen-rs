// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the two `ZenPinnedTabManager` DONE rows backed by
//! `println!` mocks in `pinned_tab_manager.rs` (user decision
//! 2026-12-16, P4 welcome/spaces precedent): `_onPinnedTabEvent`
//! (queue Q2996, original `ZenPinnedTabManager.mjs:143-165`) and
//! `editPinnedUrl` (queue Q3007, `ZenPinnedTabManager.mjs:246-294`).
//! Pure data in/out: no DOM, no `Services`, no async — the two `await`s
//! of `editPinnedUrl` (l10n formatValues, favicon fetch) become value
//! inputs. Dependencies whose queue rows are NOT_STARTED (Q3025
//! `resetPinChangedUrl`, Q3008 `#getCachedFavicon`, Q3013
//! `#resetTabToStoredState`) are modeled as recorded seams / value
//! inputs, NOT ported (batch scope, P5).
//!
//! Numeric fidelity notes: JS `||`/`??` truthiness is modeled with
//! empty-string filtering (an empty url falls through like JS falsy);
//! `===` string equality is `Option<String>` equality.

/// Modeled inputs of one `_onPinnedTabEvent(action, event)` call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinnedTabEventInput {
    /// `this.enabled` — the guard field
    pub enabled: bool,
    /// `action` — the `switch` value ("TabPinned"/"TabUnpinned"/other)
    pub action: String,
    /// `tab._zenClickEventListener` — truthy when a previous
    /// TabPinned assigned it (the manager's own
    /// `this._zenClickEventListener` identity is host plumbing: the
    /// assignment and the addEventListener call are recorded regardless
    /// of what value the field holds)
    pub tab_click_listener: bool,
}

/// Modeled outcome of one `_onPinnedTabEvent` call.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct PinnedTabEventResult {
    /// `!this.enabled` → silent return before the switch
    pub enabled_guard_returned: bool,
    /// TabPinned: `tab._zenClickEventListener = this._zenClickEventListener`
    pub click_listener_assigned: bool,
    /// TabPinned: `tab.addEventListener("click", tab._zenClickEventListener)`
    pub click_listener_added: bool,
    /// TabUnpinned with a listener: `tab.removeEventListener("click", ...)`
    pub click_listener_removed: bool,
    /// TabUnpinned with a listener: `delete tab._zenClickEventListener`
    pub click_listener_deleted: bool,
    /// TabUnpinned: `this.resetPinChangedUrl(tab)` — recorded seam
    /// (Q3025 NOT_STARTED, body not ported); runs with OR without the
    /// listener guard
    pub reset_pin_changed_url_called: bool,
    /// default arm: `console.warn("ZenPinnedTabManager: Unhandled tab
    /// event", action)` — the action is the caller's own input
    pub warned_unhandled_event: bool,
}

/// Clean-room `_onPinnedTabEvent(action, event)`. Original
/// `ZenPinnedTabManager.mjs:143-165`: enabled guard, switch on the
/// action with the TabPinned listener attach, the TabUnpinned guarded
/// detach + `resetPinChangedUrl`, and the default warn. The original's
/// `// [Fall through]` comment after the TabPinned `break;` is stale
/// (there is no actual fall-through) — recorded, not reproduced.
/// details: FUNCTIONS.md (on_pinned_tab_event).
#[must_use]
pub fn on_pinned_tab_event(input: &PinnedTabEventInput) -> PinnedTabEventResult {
    let mut result = PinnedTabEventResult::default();

    // `if (!this.enabled) { return; }`
    if !input.enabled {
        result.enabled_guard_returned = true;
        return result;
    }

    // `const tab = event.target;` — the tab identity is host plumbing;
    // the switch arms record their side effects.
    match input.action.as_str() {
        // `case "TabPinned":` — attach the bound click listener.
        "TabPinned" => {
            result.click_listener_assigned = true;
            result.click_listener_added = true;
        }
        // `case "TabUnpinned":` — guarded detach, then the unguarded
        // `resetPinChangedUrl(tab)`.
        "TabUnpinned" => {
            if input.tab_click_listener {
                result.click_listener_removed = true;
                result.click_listener_deleted = true;
            }
            result.reset_pin_changed_url_called = true;
        }
        // `default:` — the verbatim warn (the message and its action
        // argument are host-side console; the flag pins the arm).
        _ => {
            result.warned_unhandled_event = true;
        }
    }
    result
}

/// Modeled `tab` of `editPinnedUrl` — the argument or the
/// `TabContextMenu.contextTab` fallback.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditPinnedTab {
    /// `tab.pinned` — the guard field
    pub pinned: bool,
    /// `tab._zenPinnedInitialState?.entry?.url` — None = the optional
    /// chain broke somewhere (state, entry, or url falsy)
    pub pinned_initial_state_url: Option<String>,
    /// `tab.linkedBrowser?.currentURI?.spec` — None = the chain broke
    pub linked_browser_spec: Option<String>,
    /// `tab.zenStaticIcon` — None = falsy
    pub zen_static_icon: Option<String>,
}

/// Modeled inputs of one `editPinnedUrl(tab = undefined)` call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditPinnedUrlInput {
    /// the `tab` argument (None = `undefined` → the `??=` fallback)
    pub tab: Option<EditPinnedTab>,
    /// `TabContextMenu.contextTab` — the `??=` fallback source
    pub context_tab: Option<EditPinnedTab>,
    /// `document.l10n.formatValues` resolved title (id
    /// "zen-pinned-tab-edit-url-title")
    pub l10n_title: String,
    /// resolved label (id "zen-pinned-tab-edit-url-label")
    pub l10n_label: String,
    /// the user-edited `result.value` (None = the prompt left the
    /// prefilled `{ value: initialUrl ?? "" }` untouched)
    pub prompt_edited_value: Option<String>,
    /// the `Services.prompt.prompt` return value (true = OK; the
    /// `window`/`null`/`{ value: false }` arguments are constants)
    pub prompt_confirmed: bool,
    /// `getFixupURIInfo(value.trim(), Ci.nsIURIFixup.FIXUP_FLAG_FIX_SCHEME_TYPOS)
    /// .preferredURI.spec` — None covers BOTH the throw (the empty
    /// `catch (_) {}` swallows it) and a null preferredURI (the
    /// `!uri` outcome is observationally identical)
    pub fixup_preferred_uri_spec: Option<String>,
    /// `#getCachedFavicon(uri)` resolved value — `favicon?.dataURI?.spec`
    /// or null on its catch (Q3008 NOT_STARTED, body not ported); only
    /// consulted when `zenStaticIcon` is falsy
    pub cached_favicon: Option<String>,
}

/// The recorded `window.gZenWindowSync.setPinnedUrl(tab, url, image)`
/// call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetPinnedUrlCall {
    /// the `url` argument (`uri.spec` — non-empty and different from
    /// the initial url by the time the call happens)
    pub url: String,
    /// the `image` argument (`zenStaticIcon` or the cached favicon;
    /// None = null)
    pub image: Option<String>,
}

/// Modeled outcome of one `editPinnedUrl` call.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct EditPinnedUrlResult {
    /// the `??=`-resolved tab absent → silent return (no l10n, no prompt)
    pub guard_missing_tab: bool,
    /// resolved but `!tab.pinned` → silent return
    pub guard_not_pinned: bool,
    /// `document.l10n.formatValues` awaited with the two verbatim ids
    pub l10n_format_values_called: bool,
    /// the computed `initialUrl` (state url `||` linked-browser spec;
    /// None = both falsy)
    pub initial_url: Option<String>,
    /// the prefilled `result.value` handed to the prompt
    /// (`initialUrl ?? ""`)
    pub prompt_prefill: String,
    /// `Services.prompt.prompt` returned false → silent return
    pub prompt_cancelled: bool,
    /// the trimmed `result.value` handed to `getFixupURIInfo`
    /// (None = the prompt was cancelled)
    pub fixup_input: Option<String>,
    /// the toast id (`zen-pinned-tab-url-invalid` /
    /// `zen-pinned-tab-url-edited`); None = no toast
    pub toast: Option<String>,
    /// `!url || url === initialUrl` → silent return (no toast, no sync)
    pub skipped_unchanged: bool,
    /// `window.gZenWindowSync.setPinnedUrl(tab, url, image)` recorded
    pub set_pinned_url: Option<SetPinnedUrlCall>,
    /// `this.#resetTabToStoredState(tab)` recorded (Q3013 NOT_STARTED,
    /// body not ported)
    pub reset_tab_to_stored_state_called: bool,
}

/// Clean-room `editPinnedUrl(tab = undefined)`. Original
/// `ZenPinnedTabManager.mjs:246-294`: `??=` context-tab fallback,
/// pinned guard, initial-url `||` chain, awaited l10n, the prompt
/// dialog, the uriFixup try/catch, the invalid-toast early return, the
/// unchanged skip, the static-icon-or-favicon image choice, the
/// setPinnedUrl sync, the stored-state reset, and the edited toast.
/// details: FUNCTIONS.md (edit_pinned_url).
#[must_use]
pub fn edit_pinned_url(input: &EditPinnedUrlInput) -> EditPinnedUrlResult {
    let mut result = EditPinnedUrlResult::default();

    // `tab ??= TabContextMenu.contextTab;`
    let tab = input.tab.clone().or_else(|| input.context_tab.clone());
    // `if (!tab || !tab.pinned) { return; }`
    let Some(tab) = tab else {
        result.guard_missing_tab = true;
        return result;
    };
    if !tab.pinned {
        result.guard_not_pinned = true;
        return result;
    }

    // `const initialUrl = tab._zenPinnedInitialState?.entry?.url ||
    // tab.linkedBrowser?.currentURI?.spec;` — JS `||` truthiness: an
    // empty-string url falls through to the browser spec.
    let initial_url = tab
        .pinned_initial_state_url
        .filter(|url| !url.is_empty())
        .or_else(|| tab.linked_browser_spec.clone());
    result.initial_url = initial_url.clone();

    // `const [title, label] = await document.l10n.formatValues([...]);`
    // — the two ids are verbatim constants; the resolved values are
    // inputs. A rejection would propagate (no catch) — recorded, not
    // modeled.
    result.l10n_format_values_called = true;

    // `const result = { value: initialUrl ?? "" };` +
    // `Services.prompt.prompt(window, title, label, result, null,
    // { value: false })`.
    let prefill = initial_url.clone().unwrap_or_default();
    result.prompt_prefill = prefill.clone();
    if !input.prompt_confirmed {
        result.prompt_cancelled = true;
        return result;
    }

    // `let uri; try { uri = Services.uriFixup.getFixupURIInfo(
    // result.value.trim(), Ci.nsIURIFixup.FIXUP_FLAG_FIX_SCHEME_TYPOS
    // ).preferredURI; } catch (_) {}` — the user-edited value wins over
    // the prefill; the trim is JS `String.prototype.trim`.
    let value = input.prompt_edited_value.clone().unwrap_or(prefill);
    let trimmed = value.trim().to_string();
    result.fixup_input = Some(trimmed);

    // `const url = uri.spec;` — None covers the swallowed throw and the
    // null preferredURI alike.
    // `if (!uri) { gZenUIManager.showToast("zen-pinned-tab-url-invalid");
    // return; }`
    let Some(url) = input.fixup_preferred_uri_spec.clone() else {
        result.toast = Some("zen-pinned-tab-url-invalid".to_string());
        return result;
    };

    // `if (!url || url === initialUrl) { return; }` — JS truthiness on
    // the spec, strict equality against the initial url.
    if url.is_empty() || Some(url.clone()) == initial_url {
        result.skipped_unchanged = true;
        return result;
    }

    // `const image = tab.zenStaticIcon || (await this.#getCachedFavicon(uri));`
    let image = tab
        .zen_static_icon
        .filter(|icon| !icon.is_empty())
        .or_else(|| input.cached_favicon.clone());

    // `window.gZenWindowSync.setPinnedUrl(tab, url, image);`
    result.set_pinned_url = Some(SetPinnedUrlCall { url, image });

    // `this.#resetTabToStoredState(tab);`
    result.reset_tab_to_stored_state_called = true;

    // `gZenUIManager.showToast("zen-pinned-tab-url-edited");`
    result.toast = Some("zen-pinned-tab-url-edited".to_string());
    result
}
