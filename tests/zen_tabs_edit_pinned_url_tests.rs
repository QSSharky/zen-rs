// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// P4 RETRO tabs: per-branch tests for the clean-room `editPinnedUrl`
// port (queue Q3007, original `ZenPinnedTabManager.mjs:246-294`). The
// port replaced the println mock that previously backed this DONE row
// (user decision 2026-12-16, spaces/welcome precedent). Baseline
// categories plus one test per guard/skip/toast/image branch.

use rewritten_rust::zen::tabs::{
    edit_pinned_url, EditPinnedTab, EditPinnedUrlInput, EditPinnedUrlResult, SetPinnedUrlCall,
};

fn pinned_tab() -> EditPinnedTab {
    EditPinnedTab {
        pinned: true,
        pinned_initial_state_url: Some("https://old.example".to_string()),
        linked_browser_spec: Some("https://browser.example".to_string()),
        zen_static_icon: None,
    }
}

fn base_input() -> EditPinnedUrlInput {
    EditPinnedUrlInput {
        tab: Some(pinned_tab()),
        context_tab: None,
        l10n_title: "title".to_string(),
        l10n_label: "label".to_string(),
        prompt_edited_value: None,
        prompt_confirmed: true,
        fixup_preferred_uri_spec: Some("https://new.example".to_string()),
        cached_favicon: None,
    }
}

fn happy() -> EditPinnedUrlResult {
    edit_pinned_url(&base_input())
}

#[test]
fn unit_happy_path_full_sequence() {
    // Confirmed edit to a different url: initial from the state url,
    // prefill mirrors it, fixup input trimmed, sync + reset + edited
    // toast; the favicon is null (no static icon, no cached value).
    let result = happy();
    assert!(!result.guard_missing_tab);
    assert!(!result.guard_not_pinned);
    assert!(result.l10n_format_values_called);
    assert_eq!(
        result.initial_url.as_deref(),
        Some("https://old.example"),
        "state url wins over the browser spec"
    );
    assert_eq!(result.prompt_prefill, "https://old.example");
    assert!(!result.prompt_cancelled);
    assert_eq!(result.fixup_input.as_deref(), Some("https://old.example"));
    assert_eq!(result.toast.as_deref(), Some("zen-pinned-tab-url-edited"));
    assert!(!result.skipped_unchanged);
    assert_eq!(
        result.set_pinned_url,
        Some(SetPinnedUrlCall {
            url: "https://new.example".to_string(),
            image: None,
        })
    );
    assert!(result.reset_tab_to_stored_state_called);
}

#[test]
fn contract_toast_ids_verbatim() {
    // The two toast ids verbatim and mutually exclusive.
    let invalid = {
        let mut input = base_input();
        input.fixup_preferred_uri_spec = None;
        edit_pinned_url(&input)
    };
    assert_eq!(invalid.toast.as_deref(), Some("zen-pinned-tab-url-invalid"));
    assert_eq!(happy().toast.as_deref(), Some("zen-pinned-tab-url-edited"));
}

#[test]
fn edge_context_tab_fallback_resolves() {
    // `tab ??= TabContextMenu.contextTab` — the argument undefined,
    // the context tab pinned: the flow proceeds.
    let mut input = base_input();
    input.tab = None;
    input.context_tab = Some(pinned_tab());
    let result = edit_pinned_url(&input);
    assert!(!result.guard_missing_tab);
    assert!(result.l10n_format_values_called);

    // Both sources absent: the silent guard.
    input.context_tab = None;
    let result = edit_pinned_url(&input);
    assert!(result.guard_missing_tab);
    assert!(
        !result.l10n_format_values_called,
        "the guard precedes the l10n await"
    );
}

#[test]
fn edge_trim_applied_to_fixup_input() {
    // The user-edited value reaches getFixupURIInfo trimmed (JS
    // String.prototype.trim).
    let mut input = base_input();
    input.prompt_edited_value = Some("  https://edited.example  ".to_string());
    let result = edit_pinned_url(&input);
    assert_eq!(
        result.fixup_input.as_deref(),
        Some("https://edited.example")
    );
}

#[test]
fn behavioral_independent_reference_over_domain() {
    // Independent reference over targeted domain cases, written in a
    // different style; every observable compared.
    fn reference(
        tab: Option<EditPinnedTab>,
        context: Option<EditPinnedTab>,
        confirmed: bool,
        edited: Option<String>,
        fixup: Option<String>,
        favicon: Option<String>,
    ) -> EditPinnedUrlResult {
        let mut out = EditPinnedUrlResult::default();
        let resolved = match tab {
            Some(t) => Some(t),
            None => context,
        };
        let tab = match resolved {
            Some(t) => t,
            None => {
                out.guard_missing_tab = true;
                return out;
            }
        };
        if !tab.pinned {
            out.guard_not_pinned = true;
            return out;
        }
        let mut initial: Option<String> = None;
        if let Some(url) = &tab.pinned_initial_state_url {
            if !url.is_empty() {
                initial = Some(url.clone());
            }
        }
        if initial.is_none() {
            initial = tab.linked_browser_spec.clone();
        }
        out.l10n_format_values_called = true;
        let prefill = match &initial {
            Some(url) => url.clone(),
            None => String::new(),
        };
        out.prompt_prefill = prefill.clone();
        out.initial_url = initial.clone();
        if !confirmed {
            out.prompt_cancelled = true;
            return out;
        }
        let raw = match edited {
            Some(v) => v,
            None => prefill,
        };
        out.fixup_input = Some(raw.trim().to_string());
        let spec = match fixup {
            Some(s) => s,
            None => {
                out.toast = Some("zen-pinned-tab-url-invalid".to_string());
                return out;
            }
        };
        if spec.is_empty() {
            out.skipped_unchanged = true;
            return out;
        }
        if Some(spec.clone()) == initial {
            out.skipped_unchanged = true;
            return out;
        }
        let mut image: Option<String> = None;
        if let Some(icon) = &tab.zen_static_icon {
            if !icon.is_empty() {
                image = Some(icon.clone());
            }
        }
        if image.is_none() {
            image = favicon;
        }
        out.set_pinned_url = Some(SetPinnedUrlCall { url: spec, image });
        out.reset_tab_to_stored_state_called = true;
        out.toast = Some("zen-pinned-tab-url-edited".to_string());
        out
    }

    let cases: Vec<(
        Option<EditPinnedTab>,
        Option<EditPinnedTab>,
        bool,
        Option<String>,
        Option<String>,
        Option<String>,
    )> = vec![
        (
            Some(pinned_tab()),
            None,
            true,
            None,
            Some("https://new.example".into()),
            None,
        ),
        (
            Some(pinned_tab()),
            None,
            true,
            Some("  x  ".into()),
            Some("https://x.example".into()),
            None,
        ),
        (None, Some(pinned_tab()), true, None, None, None),
        (None, None, true, None, Some("x".into()), None),
        (
            Some(EditPinnedTab {
                pinned: false,
                ..pinned_tab()
            }),
            None,
            true,
            None,
            Some("x".into()),
            None,
        ),
        (
            Some(pinned_tab()),
            None,
            false,
            None,
            Some("x".into()),
            None,
        ),
        (
            Some(pinned_tab()),
            None,
            true,
            None,
            Some(String::new()),
            None,
        ),
        (
            Some(pinned_tab()),
            None,
            true,
            None,
            Some("https://old.example".into()),
            None,
        ),
        (
            Some(EditPinnedTab {
                pinned_initial_state_url: Some(String::new()),
                ..pinned_tab()
            }),
            None,
            true,
            None,
            Some("https://browser.example".into()),
            None,
        ),
        (
            Some(EditPinnedTab {
                pinned_initial_state_url: None,
                linked_browser_spec: None,
                zen_static_icon: Some("icon.svg".into()),
                ..pinned_tab()
            }),
            None,
            true,
            None,
            Some("https://new.example".into()),
            Some("fav".into()),
        ),
    ];

    for (tab, context, confirmed, edited, fixup, favicon) in cases {
        let input = EditPinnedUrlInput {
            tab: tab.clone(),
            context_tab: context.clone(),
            l10n_title: "title".to_string(),
            l10n_label: "label".to_string(),
            prompt_edited_value: edited.clone(),
            prompt_confirmed: confirmed,
            fixup_preferred_uri_spec: fixup.clone(),
            cached_favicon: favicon.clone(),
        };
        assert_eq!(
            edit_pinned_url(&input),
            reference(tab, context, confirmed, edited, fixup, favicon)
        );
    }
}

#[test]
fn security_no_panic_over_extremes() {
    // Exotic values never panic; structural invariants hold.
    let exotic = ["", " ", "\t\n", "ünïcödé", &"x".repeat(10_000), "://bad"];
    for value in exotic {
        for fixup in [None, Some(value.to_string()), Some(String::new())] {
            let mut input = base_input();
            input.prompt_edited_value = Some(value.to_string());
            input.fixup_preferred_uri_spec = fixup;
            let result = edit_pinned_url(&input);
            // The invalid toast and the edited sync never coexist.
            assert!(
                !(result.toast.as_deref() == Some("zen-pinned-tab-url-invalid")
                    && result.set_pinned_url.is_some())
            );
            // The edited toast implies the sync.
            if result.toast.as_deref() == Some("zen-pinned-tab-url-edited") {
                assert!(result.set_pinned_url.is_some());
                assert!(result.reset_tab_to_stored_state_called);
            }
            // fixup input exists exactly when the prompt was confirmed.
            assert_eq!(result.fixup_input.is_some(), !result.prompt_cancelled);
        }
    }
}

// Branch: the `!tab` guard — both sources absent, silent return before
// the l10n await.
#[test]
fn branch_missing_tab_guard_silent() {
    let mut input = base_input();
    input.tab = None;
    input.context_tab = None;
    let result = edit_pinned_url(&input);
    assert_eq!(
        result,
        EditPinnedUrlResult {
            guard_missing_tab: true,
            ..EditPinnedUrlResult::default()
        }
    );
}

// Branch: the `!tab.pinned` guard — the resolved tab exists but is not
// pinned.
#[test]
fn branch_not_pinned_guard_silent() {
    let mut input = base_input();
    input.tab = Some(EditPinnedTab {
        pinned: false,
        ..pinned_tab()
    });
    let result = edit_pinned_url(&input);
    assert!(result.guard_not_pinned);
    assert!(!result.l10n_format_values_called, "guard precedes l10n");
    assert!(!result.prompt_cancelled);
}

// Branch: the `??=` true arm — the argument present wins over the
// context tab even when both are pinned.
#[test]
fn branch_argument_wins_over_context_tab() {
    let mut input = base_input();
    input.tab = Some(EditPinnedTab {
        pinned: true,
        pinned_initial_state_url: Some("https://arg.example".into()),
        ..pinned_tab()
    });
    input.context_tab = Some(EditPinnedTab {
        pinned: false,
        ..pinned_tab()
    });
    let result = edit_pinned_url(&input);
    assert!(!result.guard_not_pinned, "the argument tab is used");
    assert_eq!(result.initial_url.as_deref(), Some("https://arg.example"));
}

// Branch: the initial-url `||` chain — empty state url falls through
// to the browser spec (JS truthiness).
#[test]
fn branch_empty_state_url_falls_to_browser_spec() {
    let mut input = base_input();
    input.tab = Some(EditPinnedTab {
        pinned_initial_state_url: Some(String::new()),
        ..pinned_tab()
    });
    let result = edit_pinned_url(&input);
    assert_eq!(
        result.initial_url.as_deref(),
        Some("https://browser.example"),
        "empty state url is falsy"
    );
}

// Branch: both chain links falsy — initialUrl undefined, the prefill
// becomes the empty string (`?? ""`).
#[test]
fn branch_both_falsy_prefill_empty() {
    let mut input = base_input();
    input.tab = Some(EditPinnedTab {
        pinned_initial_state_url: None,
        linked_browser_spec: None,
        ..pinned_tab()
    });
    let result = edit_pinned_url(&input);
    assert_eq!(result.initial_url, None);
    assert_eq!(result.prompt_prefill, "", "initialUrl ?? \"\"");
    assert_eq!(result.fixup_input.as_deref(), Some(""));
}

// Branch: the prompt cancellation — silent return; no fixup, no toast,
// no sync.
#[test]
fn branch_prompt_cancelled_silent_return() {
    let mut input = base_input();
    input.prompt_confirmed = false;
    let result = edit_pinned_url(&input);
    assert!(result.prompt_cancelled);
    assert!(result.fixup_input.is_none());
    assert_eq!(result.toast, None);
    assert!(result.set_pinned_url.is_none());
    assert!(!result.reset_tab_to_stored_state_called);
}

// Branch: the `!uri` arm — the fixup threw (or null preferredURI): the
// invalid toast, no skip, no sync.
#[test]
fn branch_uri_invalid_toasts_and_returns() {
    let mut input = base_input();
    input.fixup_preferred_uri_spec = None;
    let result = edit_pinned_url(&input);
    assert_eq!(result.toast.as_deref(), Some("zen-pinned-tab-url-invalid"));
    assert!(!result.skipped_unchanged);
    assert!(result.set_pinned_url.is_none());
    assert!(!result.reset_tab_to_stored_state_called);
}

// Branch: the `!url` skip — the uri object exists but its spec is
// empty: NO toast (the invalid toast belongs to `!uri` only).
#[test]
fn branch_empty_spec_skips_without_toast() {
    let mut input = base_input();
    input.fixup_preferred_uri_spec = Some(String::new());
    let result = edit_pinned_url(&input);
    assert!(result.skipped_unchanged);
    assert_eq!(result.toast, None, "!url is not !uri");
    assert!(result.set_pinned_url.is_none());
}

// Branch: the `url === initialUrl` skip — the edited value round-trips
// to the prefill: silent, no toast.
#[test]
fn branch_unchanged_spec_skips_silently() {
    let mut input = base_input();
    input.fixup_preferred_uri_spec = Some("https://old.example".to_string());
    let result = edit_pinned_url(&input);
    assert!(result.skipped_unchanged);
    assert_eq!(result.toast, None);
    assert!(result.set_pinned_url.is_none());
}

// Branch: the image choice — the static icon wins over the cached
// favicon (the favicon is not consulted).
#[test]
fn branch_static_icon_wins_over_favicon() {
    let mut input = base_input();
    input.tab = Some(EditPinnedTab {
        zen_static_icon: Some("icon.svg".to_string()),
        ..pinned_tab()
    });
    input.cached_favicon = Some("fav".to_string());
    let result = edit_pinned_url(&input);
    assert_eq!(
        result
            .set_pinned_url
            .as_ref()
            .and_then(|call| call.image.as_deref()),
        Some("icon.svg")
    );
}

// Branch: the image fallback — an empty static icon is falsy; the
// cached favicon (or null) becomes the image.
#[test]
fn branch_empty_static_icon_falls_to_favicon() {
    let mut input = base_input();
    input.tab = Some(EditPinnedTab {
        zen_static_icon: Some(String::new()),
        ..pinned_tab()
    });
    input.cached_favicon = Some("fav".to_string());
    let result = edit_pinned_url(&input);
    assert_eq!(
        result
            .set_pinned_url
            .as_ref()
            .and_then(|call| call.image.as_deref()),
        Some("fav")
    );

    // No icon, no favicon: the image stays null.
    input.cached_favicon = None;
    let result = edit_pinned_url(&input);
    assert_eq!(
        result
            .set_pinned_url
            .as_ref()
            .and_then(|call| call.image.as_deref()),
        None
    );
}
