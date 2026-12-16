// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the two welcome DONE rows that were backed by
//! `println!` mocks in `lib.rs` (user decision 2026-12-16, P4 spaces
//! precedent): `initializeZenWelcome` (queue Q3140, original
//! `ZenWelcome.mjs:81-109`) and `centerWindowOnScreen` (queue Q3197,
//! `ZenWelcome.mjs:1010-1030`) with the faithful dependency
//! `lockWindowSize` (Q3195, `:995-1001`) — the `lib.rs` mock passed
//! `width` for all four style properties while the JS maps
//! min/max-height to `height` (recorded in FINDINGS, not fixed in the
//! mock). Pure data in/out: no DOM, no `MozXULElement`, no XPCOM —
//! outcomes are recorded as data. The anonymous `MozAfterPaint` handler
//! of `centerWindowOnScreen` is the named pure function
//! `center_window_on_paint`; the `addEventListener` registration is the
//! data returned by `center_window_on_screen`.
//!
//! Numeric fidelity: f64 throughout (JS number semantics native —
//! `(availWidth - width) / 2` yields `.5` halves, `${...}px`
//! stringification matches); JS `Math.min` NaN-poisoning is modeled
//! explicitly because Rust `f64::min` ignores NaN (divergence recorded).

/// The XUL fragment handed to `parseXUL` (`:83-101`), verbatim.
pub const ZEN_WELCOME_XUL: &str = "
      <html:video id=\"zen-welcome-video\" autoplay=\"\" loop=\"\" muted=\"\"
                    disablepictureinpicture=\"\" tabindex=\"-1\"
                    src=\"chrome://browser/content/zen-videos/welcome-background.mp4\"></html:video>
      <html:div id=\"zen-welcome\">
        <html:div id=\"zen-welcome-start\">
          <html:h1 id=\"zen-welcome-title\"></html:h1>
          <button class=\"footer-button primary\" id=\"zen-welcome-start-button\">
          </button>
        </html:div>
        <html:div id=\"zen-welcome-pages\">
          <html:div id=\"zen-welcome-page-sidebar\">
            <html:button id=\"zen-welcome-back\" data-l10n-id=\"zen-welcome-back\"></html:button>
            <html:div id=\"zen-welcome-page-sidebar-content\"></html:div>
            <html:div id=\"zen-welcome-page-sidebar-buttons\"></html:div>
          </html:div>
          <html:div id=\"zen-welcome-page-content\"></html:div>
        </html:div>
      </html:div>
    ";

/// The three `insertFTLIfNeeded` paths (`:105-107`), in order.
pub const FTL_PATHS: [&str; 3] = [
    "browser/zen-welcome.ftl",
    "browser/migrationWizard.ftl",
    "browser/zen-migration.ftl",
];

/// Modeled inputs of one `initializeZenWelcome` call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitializeInput {
    /// `document.getElementById("browser")` (false = null: the TypeError
    /// lands on the `.appendChild` property access — the receiver is
    /// evaluated before the `parseXUL(XUL)` argument)
    pub browser_present: bool,
    /// `document.getElementById("zen-welcome-video")` (false = null: the
    /// TypeError lands on `.play()`; the element normally exists because
    /// the XUL above carries it — modeled for the divergence pin)
    pub video_present: bool,
    /// `video.play()` promise rejection flag: true = the rejection lands
    /// in the empty `.catch(() => {})` (`:105`); false = it resolves
    pub video_play_rejects: bool,
}

/// Modeled outcome of one `initializeZenWelcome` call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitializeResult {
    /// `document.documentElement.setAttribute("zen-welcome-stage",
    /// "true")` (`:82`) — the first statement, always executed
    pub stage_attribute_set: bool,
    /// TypeError flag: `null.appendChild` (`:103`). JS has no catch —
    /// the error is unhandled there; recorded here, not fixed
    pub errored_missing_browser: bool,
    /// `parseXUL(XUL)` called (`:77-79` seam =
    /// `window.MozXULElement.parseXULToFragment`); false when the browser
    /// guard threw first (receiver-before-argument evaluation order)
    pub fragment_parsed: bool,
    /// `browser.appendChild(fragment)` executed (`:103`)
    pub fragment_appended: bool,
    /// TypeError flag: `null.play()` (`:105`) — JS unhandled; recorded
    pub errored_missing_video: bool,
    /// `video.play()` called (`:105`)
    pub video_play_called: bool,
    /// the empty `.catch(() => {})` (`:105`) absorbed the rejection
    /// (meaningful only when `video_play_called`)
    pub play_rejection_swallowed: bool,
    /// paths handed to `insertFTLIfNeeded` (`:105-107`), in order
    pub ftl_inserted: Vec<String>,
}

/// Clean-room `initializeZenWelcome()`. Original `ZenWelcome.mjs:81-109`:
/// stage attribute, XUL fragment parse+append into `#browser`, video
/// play with empty catch, three FTL insertions. details: FUNCTIONS.md
/// (initialize_zen_welcome).
#[must_use]
pub fn initialize_zen_welcome(input: &InitializeInput) -> InitializeResult {
    let mut result = InitializeResult {
        stage_attribute_set: false,
        errored_missing_browser: false,
        fragment_parsed: false,
        fragment_appended: false,
        errored_missing_video: false,
        video_play_called: false,
        play_rejection_swallowed: false,
        ftl_inserted: Vec::new(),
    };

    // `document.documentElement.setAttribute("zen-welcome-stage", "true")`
    // — the first statement; every path executes it.
    result.stage_attribute_set = true;

    // `document.getElementById("browser").appendChild(parseXUL(XUL))` —
    // JS evaluates the receiver first: a null browser throws the
    // TypeError before `parseXUL` ever runs.
    if !input.browser_present {
        result.errored_missing_browser = true;
        return result;
    }
    result.fragment_parsed = true;
    result.fragment_appended = true;

    // `const video = document.getElementById("zen-welcome-video");
    // video.play().catch(() => {});`
    if !input.video_present {
        result.errored_missing_video = true;
        return result;
    }
    result.video_play_called = true;
    if input.video_play_rejects {
        // The rejection is absorbed by the empty catch; execution
        // continues with the FTL insertions.
        result.play_rejection_swallowed = true;
    }

    // `window.MozXULElement.insertFTLIfNeeded(...)` ×3, verbatim paths.
    result.ftl_inserted = FTL_PATHS.iter().map(|path| (*path).to_string()).collect();
    result
}

/// Registration record of `centerWindowOnScreen()` — the
/// `window.addEventListener` seam (`:1011-1027`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CenterRegistration {
    /// the event name handed to `addEventListener`
    pub event: &'static str,
    /// the `{ once: true }` option — the handler never fires twice
    pub once: bool,
}

/// Clean-room `centerWindowOnScreen()`. Original `ZenWelcome.mjs:1010-1030`:
/// registers the one-shot `MozAfterPaint` listener whose body is
/// `center_window_on_paint`. details: FUNCTIONS.md (center_window_on_screen).
#[must_use]
pub fn center_window_on_screen() -> CenterRegistration {
    CenterRegistration {
        event: "MozAfterPaint",
        once: true,
    }
}

/// Modeled `screen.*` metrics read by the handler (`:1014-1015`,
/// `:1023-1024`). f64: the halving division yields `.5` halves natively.
#[derive(Clone, Debug, PartialEq)]
pub struct ScreenMetrics {
    /// `screen.availWidth`
    pub avail_width: f64,
    /// `screen.availHeight`
    pub avail_height: f64,
    /// `screen.availLeft`
    pub avail_left: f64,
    /// `screen.availTop`
    pub avail_top: f64,
}

/// One `document.documentElement.style.setProperty` call of
/// `lockWindowSize` (`:996-999`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StyleProperty {
    /// the property name
    pub name: &'static str,
    /// the JS `` `${value}px` `` stringification
    pub value: String,
    /// the priority argument ("important" on all four calls)
    pub priority: &'static str,
}

/// Modeled outcome of one `MozAfterPaint` handler run.
#[derive(Clone, Debug, PartialEq)]
pub struct CenterResult {
    /// `Math.min(1200, screen.availWidth)` (`:1014`)
    pub width: f64,
    /// `Math.min(720, screen.availHeight)` (`:1015`)
    pub height: f64,
    /// `window.resizeTo(width, height)` executed (`:1016`)
    pub resize_called: bool,
    /// `window.focus()` executed (`:1017`)
    pub focus_called: bool,
    /// `appWin.rollupAllPopups()` executed (`:1018-1020`) — the
    /// `docShell.treeOwner.QueryInterface(...).getInterface(...)` XPCOM
    /// chain is host plumbing with no observable data; modeled as the
    /// single rollup call (the handler has no catch: a throw there is
    /// unhandled in JS, recorded, not modeled)
    pub rollup_all_popups_called: bool,
    /// `window.moveTo(...)` coordinates (`:1021-1024`):
    /// `(availLeft + (availWidth - width) / 2, availTop + (availHeight - height) / 2)`
    pub moved_to: (f64, f64),
    /// the `lockWindowSize(width, height)` outcome (`:1025`)
    pub size_lock: Vec<StyleProperty>,
}

/// Clean-room `MozAfterPaint` handler of `centerWindowOnScreen`. Original
/// `ZenWelcome.mjs:1012-1026`: size clamp via `Math.min`, resize, focus,
/// XPCOM popup rollup, centered `moveTo`, size lock. details:
/// FUNCTIONS.md (center_window_on_paint).
#[must_use]
pub fn center_window_on_paint(screen: &ScreenMetrics) -> CenterResult {
    let width = js_min(1200.0, screen.avail_width);
    let height = js_min(720.0, screen.avail_height);

    // Straight-line body: resizeTo → focus → rollup → moveTo → lock.
    let moved_to = (
        screen.avail_left + (screen.avail_width - width) / 2.0,
        screen.avail_top + (screen.avail_height - height) / 2.0,
    );

    CenterResult {
        width,
        height,
        resize_called: true,
        focus_called: true,
        rollup_all_popups_called: true,
        moved_to,
        size_lock: lock_window_size(width, height),
    }
}

/// Clean-room `lockWindowSize(width, height)`. Original
/// `ZenWelcome.mjs:995-1001`: four `setProperty` calls — min/max-width
/// from `width`, min/max-height from `height`, all "important". The
/// `lib.rs` mock passed `width` for all four (fidelity bug recorded in
/// FINDINGS; the mock itself is untouched). details: FUNCTIONS.md
/// (lock_window_size).
#[must_use]
pub fn lock_window_size(width: f64, height: f64) -> Vec<StyleProperty> {
    vec![
        StyleProperty {
            name: "min-width",
            value: px(width),
            priority: "important",
        },
        StyleProperty {
            name: "max-width",
            value: px(width),
            priority: "important",
        },
        StyleProperty {
            name: "min-height",
            value: px(height),
            priority: "important",
        },
        StyleProperty {
            name: "max-height",
            value: px(height),
            priority: "important",
        },
    ]
}

/// The JS `` `${value}px` `` template-literal stringification: Rust's
/// f64 `Display` matches JS number-to-string for the px range ("1200px",
/// "800.5px", "NaNpx").
fn px(value: f64) -> String {
    format!("{}px", value)
}

/// JS `Math.min`: NaN poisons the result. Rust `f64::min` returns the
/// non-NaN operand instead — the divergence is modeled away here and
/// pinned in tests.
fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}
