// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::migration::brand_image;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn unit_returns_dia_brand_image() {
    // The original body: `static get brandImage() { return
    // "chrome://browser/content/zen-images/migration/dia.png"; }` —
    // the chrome URI of the Dia brand image, verbatim.
    assert_eq!(
        brand_image(),
        "chrome://browser/content/zen-images/migration/dia.png"
    );
}

#[test]
fn unit_is_chrome_uri_png() {
    // Observed shape: a `chrome://` package URI ending in `.png`, under
    // the zen-images/migration/ directory of the browser content
    // package — the URI form the wizard's CSS `url(...)` consumes.
    let value = brand_image();
    assert!(value.starts_with("chrome://"));
    assert!(value.ends_with(".png"));
    assert!(value.contains("/zen-images/migration/"));
}

#[test]
fn domain_no_parameters_single_point() {
    // The getter takes no receiver state and no arguments: the domain
    // is a single point. The oracle below is the literal observed
    // string, independent of the port body.
    let oracle = "chrome://browser/content/zen-images/migration/dia.png";
    for _ in 0..16 {
        assert_eq!(brand_image(), oracle);
    }
}

#[test]
fn edge_constant_no_side_effects() {
    // Boundary: a constant getter has no state to boundary — no
    // mutation, no allocation beyond the static literal, and the
    // returned reference is stable across calls (same address).
    let a = brand_image();
    let b = brand_image();
    assert!(std::ptr::eq(a, b));
    assert_eq!(a.chars().count(), 53);
}

#[test]
fn purity_repeats_agree() {
    // No hidden state: repeated calls agree, and interleaving other
    // operations cannot change the result (nothing is stored).
    for _ in 0..3 {
        assert_eq!(
            brand_image(),
            "chrome://browser/content/zen-images/migration/dia.png"
        );
        let _ = brand_image().len();
        assert_eq!(
            brand_image(),
            "chrome://browser/content/zen-images/migration/dia.png"
        );
    }
}

#[test]
fn family_wizard_icon_oracle() {
    // Measured family: one definition position (:203, DiaProfileMigrator
    // — the only `static get brandImage` in the file; the base does not
    // throw but returns a default: `FileMigrators.sys.mjs:56-58` returns
    // "chrome://global/skin/icons/defaultFavicon.svg"). Consumers:
    // `ZenWelcome.mjs:578` `brandImage || kDefaultBrandImage` (the
    // fallback constant `:532` equals the base default) and
    // `migration-wizard.mjs:544-547` CSS `content: url(...)`. The oracle
    // below models the fallback independently: Dia always supplies a
    // non-empty image, so the fallback never fires for it.
    fn oracle_icon(override_image: Option<&'static str>, default: &'static str) -> &'static str {
        override_image.unwrap_or(default)
    }
    let base_default = "chrome://global/skin/icons/defaultFavicon.svg";
    assert_eq!(
        oracle_icon(Some(brand_image()), base_default),
        "chrome://browser/content/zen-images/migration/dia.png"
    );
    assert_ne!(brand_image(), base_default);
    assert!(!brand_image().is_empty()); // the `||` fallback never fires for Dia
}

#[test]
fn security_total_constant_never_unwinds() {
    // Totality: the getter has no input and no seam — it cannot panic
    // for any call; catch_unwind always succeeds (the original static
    // getter has no try/catch either).
    let result = catch_unwind(AssertUnwindSafe(|| brand_image()));
    assert!(result.is_ok());
    assert_eq!(
        result.unwrap(),
        "chrome://browser/content/zen-images/migration/dia.png"
    );
}
