/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

// Changed: clean-room rewrite in Rust; no original code copied.
//
// Tests for `ZenSpacesSyncApplier::resolve_container_id`
// (rewritten-rust/src/zen/sync/applier.rs).
//
// Clean-room port of the original `#resolveContainerId` in
// src/zen/sync/ZenSpacesSyncApplier.sys.mjs lines 56-65 (NOT executed here;
// behavior is asserted from reading the source + the task contract).
//
// Reference contract (observation vs inference vs unknown is documented per test):
//   OBSERVED (original source, cited by line):
//     - L56: `#resolveContainerId(containerGuid)`.
//     - L50-55: doc comment: maps `?string` containerGuid to `number` userContextId.
//     - L57-59: `if (!containerGuid) { return 0; }`. In JS `!""`, `!null`,
//       `!undefined` are true; a non-empty string (incl. " ", "0", "false") is
//       truthy. Our Rust port receives `Option<&str>`; `None` maps to "no guid".
//     - L60: `ZenSpacesSyncModel.ensureBuiltinContainer(containerGuid)`.
//     - L61-63: `if (mapped === null) throw new Error(\`unknown container guid ${containerGuid}\`)`.
//       `=== null`, not falsy: a `0` return would NOT throw. Rust port uses
//       `Option<u64>`; `Some(0)` -> `Ok(0)`, `None` -> `Err`.
//     - L64: `return mapped;`.
//     - Call sites: `#applySpaces` `containerTabId` L328; `#createTab`
//       `userContextId` L557. (The `try/catch` -> `fail(record, e)` handling at
//       those sites is NOT part of this pure function.)
//   OBSERVED (collaborator, `src/zen/sync/ZenSpacesSyncModel.sys.mjs`, read only,
//   NOT executed; NOT ported here because this task implements ONE function):
//     - `ensureBuiltinContainer(guid)` L295-320: `contextIdForGuid` L296-299;
//       built-in `builtin-N` `#builtinIdForGuid` L300-303; `BUILTIN_CONTAINERS`
//       L304 + creation L308-319; returns `null` when nothing resolves L301-303.
//     - `#builtinIdForGuid` L250-258: `guid.startsWith(BUILTIN_GUID_PREFIX)`
//       `"builtin-"`; `Number(...)`; `Number.isSafeInteger(id) && id > 0 &&
//       id <= BUILTIN_CONTAINER_MAX`; `BUILTIN_CONTAINER_MAX = 4` L58;
//       `BUILTIN_GUID_PREFIX = "builtin-"` L59. NOTE: numeric safety lives in
//       the COLLABORATOR, not in `#resolveContainerId`; our `resolve_container_id`
//       does no parsing and `u64` return cannot overflow.
//     - `contextIdForGuid` L260-285: `typeof guid !== "string" || !guid` -> null;
//       numeric-string key match; `getPublicIdentityFromId`; drops stale mapping.
//   INFERENCE:
//     - `#resolveContainerId` itself performs no trimming, no case folding, no
//       numeric parsing, no length checks; `guid` is passed verbatim to
//       `ensureBuiltinContainer`. We mirror that: `impl Fn(&str) -> Option<u64>`
//       receives the exact `&str`; `Some("")` short-circuits like JS `!""`.
//     - Error message `unknown container guid {guid}` embeds the guid verbatim;
//       no sanitization in original; no sanitization here; `format!` cannot panic.
//   UNKNOWN (not determinable from source reading; not asserted):
//     - Whether real `ContextualIdentityService`/`ZenSpacesSyncModel` ever
//       returns `0`, `NaN`, non-integer, negative, or `> 2^53` for a real guid,
//       and what `userContextId` concrete values occur in a real profile. We do
//       NOT test the collaborator; we stub it. Our function's own contract holds
//       for ANY `Option<u64>` the callback returns.
//     - Whether callers treat `Err` like the original `throw` (`fail(record,e)`
//       L329/L554-ish / `#applyTabs` catch). Not part of this pure function.

#![forbid(unsafe_code)]

use rewritten_rust::zen::sync::applier::ZenSpacesSyncApplier;
use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};

// ============================ UNIT ============================

// UNIT: no guid (None) -> Ok(0); callback MUST NOT be called.
// OBSERVED original L57-59 `if (!containerGuid) return 0;` (null/undefined falsy).
// Task contract: "no guid -> Ok(0)".
#[test]
fn unit_none_returns_zero_and_skips_callback() {
    let called = Cell::new(0usize);
    let r = ZenSpacesSyncApplier::resolve_container_id(None, |_| {
        called.set(called.get() + 1);
        Some(999)
    });
    assert_eq!(r, Ok(0));
    assert_eq!(called.get(), 0, "callback must not run for no guid");
}

// UNIT: known guid -> Ok(mapped userContextId); callback receives exact guid once.
// OBSERVED original L60-64.
#[test]
fn unit_known_guid_returns_mapped_id() {
    let seen = Cell::new(String::new());
    let calls = Cell::new(0usize);
    let r = ZenSpacesSyncApplier::resolve_container_id(Some("builtin-1"), |g| {
        calls.set(calls.get() + 1);
        seen.set(g.to_string());
        Some(1)
    });
    assert_eq!(r, Ok(1));
    assert_eq!(calls.get(), 1);
    assert_eq!(seen.take(), "builtin-1");
}

// UNIT: unknown guid (callback None) -> Err("unknown container guid <guid>").
// OBSERVED original L61-62 `mapped === null` -> `throw new Error(...)`.
// Task contract: "unknown -> Err(unknown container guid ...)".
#[test]
fn unit_unknown_guid_returns_err_verbatim_message() {
    let r = ZenSpacesSyncApplier::resolve_container_id(Some("no-such-container"), |_| None);
    assert_eq!(
        r,
        Err("unknown container guid no-such-container".to_string())
    );
}

// UNIT: `Some(0)` from callback -> Ok(0); `=== null`, NOT falsy check (original L61).
// OBSERVED original checks `mapped === null`, not `!mapped`.
#[test]
fn unit_callback_some_zero_is_ok_not_unknown() {
    let r = ZenSpacesSyncApplier::resolve_container_id(Some("weird"), |_| Some(0));
    assert_eq!(r, Ok(0));
}

// UNIT: callback `Some(u64::MAX)` -> Ok; no overflow (no arithmetic performed).
// INFERENCE: our fn never mutates the returned id.
#[test]
fn unit_callback_some_u64_max_is_ok_no_overflow() {
    let r = ZenSpacesSyncApplier::resolve_container_id(Some("huge"), |_| Some(u64::MAX));
    assert_eq!(r, Ok(u64::MAX));
}

// UNIT: `Ok(0)` for no-guid is independent of callback output.
#[test]
fn unit_none_zero_regardless_of_callback() {
    assert_eq!(
        ZenSpacesSyncApplier::resolve_container_id(None, |_| Some(u64::MAX)),
        Ok(0)
    );
    assert_eq!(
        ZenSpacesSyncApplier::resolve_container_id(None, |_| None),
        Ok(0)
    );
}

// ============================ EDGE ============================

// EDGE: `Some("")` empty string -> Ok(0), callback not called.
// OBSERVED original L57 `!containerGuid`: `!""` is true in JS -> `return 0`.
// Task contract reading: an empty guid is "no guid".
#[test]
fn edge_empty_string_is_no_guid_returns_zero() {
    let called = Cell::new(false);
    let r = ZenSpacesSyncApplier::resolve_container_id(Some(""), |_| {
        called.set(true);
        None
    });
    assert_eq!(r, Ok(0));
    assert!(!called.get(), "callback must not run for empty string");
}

// EDGE: whitespace-only " " -> NOT no-guid; passed verbatim; unknown -> Err.
// OBSERVED original: `!" "` is false in JS (non-empty string truthy); no trim.
#[test]
fn edge_whitespace_only_guid_is_passed_through_unknown() {
    let r = ZenSpacesSyncApplier::resolve_container_id(Some(" "), |_| None);
    assert_eq!(r, Err("unknown container guid  ".to_string()));
    // exact: message = "unknown container guid " + " "
    assert_eq!(r.unwrap_err(), format!("unknown container guid {}", " "));
}

// EDGE: string "0" is truthy in JS; passed verbatim; `=== null` check applies.
// OBSERVED original: `!"0"` is false; NOT the numeric `!0`.
#[test]
fn edge_string_zero_is_truthy_passed_through() {
    let called = Cell::new(String::new());
    let unknown = ZenSpacesSyncApplier::resolve_container_id(Some("0"), |g| {
        called.set(g.to_string());
        None
    });
    assert_eq!(called.take(), "0");
    assert_eq!(unknown, Err("unknown container guid 0".to_string()));
    // if collaborator maps it, Ok; our fn adds no numeric interpretation.
    assert_eq!(
        ZenSpacesSyncApplier::resolve_container_id(Some("0"), |_| Some(0)),
        Ok(0)
    );
}

// EDGE: no trimming / no case folding; `Builtin-1` != `builtin-1` for us;
// collaborator decides; we pass bytes verbatim.
// OBSERVED original: no `.trim()`, no `.toLowerCase()`; `#builtinIdForGuid`
// `startsWith("builtin-")` is case-sensitive (model L251).
#[test]
fn edge_no_trim_no_case_folding_verbatim_passthrough() {
    let padded = "  builtin-1  ";
    let r = ZenSpacesSyncApplier::resolve_container_id(Some(padded), |g| {
        assert_eq!(g, padded);
        None
    });
    assert_eq!(r, Err(format!("unknown container guid {padded}")));
    let upper = ZenSpacesSyncApplier::resolve_container_id(Some("BUILTIN-1"), |_| None);
    assert_eq!(upper, Err("unknown container guid BUILTIN-1".to_string()));
}

// EDGE: `builtin-N` guid passed verbatim to callback; number parsing/safety is
// the COLLABORATOR's job (model `#builtinIdForGuid` L250-258,
// `Number.isSafeInteger && id>0 && id<=4`, BUILTIN_CONTAINER_MAX=4 L58).
// Our fn does no parsing: a stub decides; `builtin-999999...` -> unknown unless
// stub says known; no overflow in OUR code. (UNKNOWN: real service behavior.)
#[test]
fn edge_builtin_guid_passthrough_and_no_numeric_parsing() {
    // realistic built-ins 1..=4 (model BUILTIN_CONTAINERS L60-65); stubbed here.
    for n in 1u64..=4 {
        let guid = format!("builtin-{n}");
        let r = ZenSpacesSyncApplier::resolve_container_id(Some(&guid), |g| {
            assert_eq!(g, guid.as_str());
            Some(n)
        });
        assert_eq!(r, Ok(n));
    }
    // `builtin-0`, `builtin-5`, `builtin-99999999999999999999999999` (overflow
    // in a hypothetical parser) are passed verbatim; WE don't parse; unknown->Err.
    for guid in [
        "builtin-0",
        "builtin-5",
        "builtin-99999999999999999999999999",
        "builtin--1",
        "builtin-",
        "builtin-1.5",
        "builtin-1e3",
        "builtin-+1",
        "builtin- 1",
        "Builtin-1",
    ] {
        // INERT PAYLOAD (not executed; only string-matched).
        let r = ZenSpacesSyncApplier::resolve_container_id(Some(guid), |_| None);
        assert_eq!(
            r,
            Err(format!("unknown container guid {guid}")),
            "guid={guid:?}"
        );
    }
}

// EDGE: arbitrary long guid; no bounds, no slicing, no panic.
// INFERENCE: no length limits; `format!` owns the string.
#[test]
fn edge_very_long_guid_no_panic_no_bounds() {
    let guid = "a".repeat(1_000_000);
    let r = ZenSpacesSyncApplier::resolve_container_id(Some(&guid), |_| None);
    assert_eq!(r, Err(format!("unknown container guid {guid}")));
}

// EDGE: Unicode / multibyte / NUL / replacement char; no panic; verbatim.
#[test]
fn edge_unicode_and_nul_no_panic_verbatim() {
    // INERT PAYLOADS (inert strings only; nothing executed).
    let payloads = [
        "\u{0}",          // NUL
        "\u{FFFD}",       // REPLACEMENT CHARACTER
        "\u{1F600}",      // emoji
        "é",              // combining-less precomposed
        "e\u{301}",       // combining acute
        "\u{202E}guid",   // RTL override (display-only; no effect here)
        "builtin-1\u{0}", // NUL after a plausible prefix
    ];
    for p in payloads {
        let r = ZenSpacesSyncApplier::resolve_container_id(Some(p), |_| None);
        assert_eq!(
            r,
            Err(format!("unknown container guid {p}")),
            "payload={p:?}"
        );
        // callback receives exact bytes when called
        let _ = ZenSpacesSyncApplier::resolve_container_id(Some(p), |g| {
            assert_eq!(g, p);
            None
        });
    }
}

// EDGE: callback that maps ANY guid to a fixed id; still called once with verbatim guid.
#[test]
fn edge_callback_called_once_verbatim() {
    let calls = Cell::new(0usize);
    let guid = "some unknown-but-mapped guid";
    let r = ZenSpacesSyncApplier::resolve_container_id(Some(guid), |g| {
        assert_eq!(g, guid);
        calls.set(calls.get() + 1);
        Some(42)
    });
    assert_eq!(r, Ok(42));
    assert_eq!(calls.get(), 1);
}

// ==================== BEHAVIORAL EQUIVALENCE ====================
// Assert outputs match the ORIGINAL `#resolveContainerId` contract read from
// src/zen/sync/ZenSpacesSyncApplier.sys.mjs L56-65. The original is NOT run;
// `ensureBuiltinContainer` is replaced by a stub with equivalent documented
// semantics (model L295-320 returns `?number`, `null` when nothing resolves).
// (Not a byte-for-byte copy; semantic equivalence only. Clean-room.)

/// A minimal documented-semantics stub for `ensureBuiltinContainer`, used ONLY
/// in tests to check our wrapper's behavior. Mirrors model L295-320 at a high
/// level: known guid -> Some(id); else None. (UNKNOWN: real impl side effects.)
fn stub_ensure(guid: &str) -> Option<u64> {
    match guid {
        "guid-alice" => Some(1),
        "guid-bob" => Some(2),
        // built-ins model `builtin-1`..`builtin-4` (L250-258, L60-65):
        "builtin-1" => Some(1),
        "builtin-2" => Some(2),
        "builtin-3" => Some(3),
        "builtin-4" => Some(4),
        _ => None,
    }
}

// BEHAVIORAL EQUIVALENCE: truth table vs original L57-64 semantics.
#[test]
fn behavioral_equivalence_truth_table() {
    // (input, stub, expected) pairs derived from original reading.
    struct Case {
        name: &'static str,
        input: Option<&'static str>,
        expected: Result<u64, String>,
    }
    let cases = [
        Case {
            name: "None ~ JS null/undefined -> 0 (L57-59)",
            input: None,
            expected: Ok(0),
        },
        Case {
            name: "empty string ~ JS '' falsy -> 0 (L57)",
            input: Some(""),
            expected: Ok(0),
        },
        Case {
            name: "known guid -> mapped (L60,L64)",
            input: Some("guid-alice"),
            expected: Ok(1),
        },
        Case {
            name: "known guid -> mapped (L60,L64)",
            input: Some("guid-bob"),
            expected: Ok(2),
        },
        Case {
            name: "builtin-1 (L250-258,L295-320)",
            input: Some("builtin-1"),
            expected: Ok(1),
        },
        Case {
            name: "builtin-2",
            input: Some("builtin-2"),
            expected: Ok(2),
        },
        Case {
            name: "builtin-3",
            input: Some("builtin-3"),
            expected: Ok(3),
        },
        Case {
            name: "builtin-4",
            input: Some("builtin-4"),
            expected: Ok(4),
        },
        Case {
            name: "unknown non-empty -> throw/Err (L61-62)",
            input: Some("ghost"),
            expected: Err("unknown container guid ghost".to_string()),
        },
        Case {
            name: "whitespace not trimmed -> unknown (L57 truthy + verbatim L60)",
            input: Some(" guid-alice"),
            expected: Err("unknown container guid  guid-alice".to_string()),
        },
        Case {
            name: "case-sensitive -> unknown (L251 startsWith; verbatim L60)",
            input: Some("BUILTIN-1"),
            expected: Err("unknown container guid BUILTIN-1".to_string()),
        },
    ];
    for c in cases {
        let got = ZenSpacesSyncApplier::resolve_container_id(c.input, stub_ensure);
        assert_eq!(got, c.expected, "case: {}", c.name);
    }
}

// BEHAVIORAL EQUIVALENCE: `=== null`, not falsy (original L61).
// If collaborator returns 0, original does NOT throw. We can't prove real
// collaborator returns 0 (UNKNOWN); we assert OUR wrapper passes `Some(0)`
// through. `None` (original `null`) is the only unknown signal.
#[test]
fn behavioral_equivalence_null_check_not_falsy() {
    assert_eq!(
        ZenSpacesSyncApplier::resolve_container_id(Some("x"), |_| Some(0)),
        Ok(0)
    );
    assert_eq!(
        ZenSpacesSyncApplier::resolve_container_id(Some("x"), |_| None).is_err(),
        true
    );
    // `Some(u64::MAX)` not null -> Ok; no overflow.
    assert_eq!(
        ZenSpacesSyncApplier::resolve_container_id(Some("x"), |_| Some(u64::MAX)),
        Ok(u64::MAX)
    );
}

// BEHAVIORAL EQUIVALENCE: error message format `unknown container guid ${containerGuid}` (L62).
#[test]
fn behavioral_equivalence_error_message_format() {
    for guid in ["a", "builtin-9", "unknown container guid", "x y z", "\u{0}"] {
        let err = ZenSpacesSyncApplier::resolve_container_id(Some(guid), |_| None).unwrap_err();
        assert_eq!(err, format!("unknown container guid {guid}"));
        assert!(err.starts_with("unknown container guid "));
        // message length == prefix + verbatim guid length; no panic.
        assert_eq!(err.len(), "unknown container guid ".len() + guid.len());
    }
}

// BEHAVIORAL EQUIVALENCE: callback called iff guid is Some(non-empty); exactly once; verbatim.
#[test]
fn behavioral_equivalence_callback_invocation() {
    // not called for None / ""
    let c = Cell::new(0usize);
    let _ = ZenSpacesSyncApplier::resolve_container_id(None, |_| {
        c.set(c.get() + 1);
        None
    });
    let _ = ZenSpacesSyncApplier::resolve_container_id(Some(""), |_| {
        c.set(c.get() + 1);
        None
    });
    assert_eq!(c.get(), 0);
    // called once for any non-empty
    let _ = ZenSpacesSyncApplier::resolve_container_id(Some("x"), |_| {
        c.set(c.get() + 1);
        None
    });
    assert_eq!(c.get(), 1);
}

// ============================ SECURITY ============================
// All payloads below are INERT STRINGS. They are only matched/stored/formatted;
// NOTHING is executed, no shell, no FFI, no network, no filesystem, no eval.
// The test file `#![forbid(unsafe_code)]`; the impl has no `unsafe`.
// No panic (wrapped in `catch_unwind`), no bounds checks triggered, no overflow.

/// Inert payloads: shell metacharacters, injection-style strings, markup,
/// URLs, NUL, Unicode tricks. (LABELED INERT — not executed.)
const INERT_PAYLOADS: &[&str] = &[
    "<script>alert(1)</script>", // INERT: HTML/JS markup, not executed
    "javascript:alert(1)",       // INERT: pseudo-URL scheme, not opened
    "JaVaScRiPt:alert(1)",       // INERT: case variant, not opened
    "; rm -rf /",                // INERT: shell separator + command, not executed
    "$(rm -rf /)",               // INERT: command substitution, not executed
    "`id`",                      // INERT: backticks, not executed
    "| cat /etc/passwd",         // INERT: pipe, not executed
    "&& echo pwned",             // INERT: &&, not executed
    "\n; rm -rf /\n",            // INERT: newline injection, not executed
    "unknown container guid x",  // INERT: error-prefix spoof in guid, no effect
    "\u{0}",                     // INERT: NUL
    "\u{0}builtin-1",            // INERT: NUL + prefix
    "builtin-1\u{0}",            // INERT
    "builtin-1\u{0};rm -rf /",   // INERT
    "\u{FFFD}",                  // INERT: U+FFFD
    "../../etc/passwd",          // INERT: path traversal, no fs access
    "file:///etc/passwd",        // INERT: URL, not opened
    "{{7*7}}",                   // INERT: template injection-style, not evaluated
    "${containerGuid}",          // INERT: template syntax in guid, not re-expanded
    "%n%n%n",                    // INERT: format-string style, `format!` safe
    "%s%s%s",                    // INERT
    "\u{202E}\u{202D}",          // INERT: bidi overrides, no effect
    "builtin-99999999999999999999999999999", // INERT: huge number string, no parse/overflow
    "builtin-4294967296",        // INERT: > u32::MAX, no parse
    "builtin-18446744073709551615", // INERT: u64::MAX-ish, no parse
    "builtin-18446744073709551616", // INERT: > u64::MAX, no parse, no overflow
];

// SECURITY: inert payloads -> no panic, no execution, no bounds/overflow;
// unknown -> Err verbatim OR callback decides; we assert no-panic + shape.
#[test]
fn security_inert_payloads_no_panic_no_execution() {
    for &p in INERT_PAYLOADS {
        // unknown variant: callback returns None
        let r1 = catch_unwind(AssertUnwindSafe(|| {
            ZenSpacesSyncApplier::resolve_container_id(Some(p), |_| None)
        }));
        let r1 = r1.expect("must not panic");
        assert_eq!(
            r1,
            Err(format!("unknown container guid {p}")),
            "payload={p:?}"
        );
        // `=== null` check: no panic on error construction.
        assert!(r1.is_err());

        // known variant: callback returns Some(u64::MAX) -> Ok, no overflow.
        let r2 = catch_unwind(AssertUnwindSafe(|| {
            ZenSpacesSyncApplier::resolve_container_id(Some(p), |g| {
                assert_eq!(g, p); // verbatim; inert
                Some(u64::MAX)
            })
        }));
        assert_eq!(r2.expect("must not panic"), Ok(u64::MAX), "payload={p:?}");
    }
}

// SECURITY: callback receives exact inert bytes; nothing rewrites/parses guid;
// we cannot inject via message; no `unsafe`.
#[test]
fn security_verbatim_passthrough_no_rewriting() {
    for &p in INERT_PAYLOADS {
        let _ = ZenSpacesSyncApplier::resolve_container_id(Some(p), |g| {
            assert_eq!(g, p);
            // can't sneak a different guid into our matching; we don't re-call
            None
        });
    }
}

// SECURITY: no-panic for every Option shape incl. empty; no bounds; no overflow.
#[test]
fn security_no_panic_no_bounds_no_overflow() {
    let inputs: Vec<Option<String>> = vec![
        None,
        Some(String::new()),
        Some(" ".to_string()),
        Some("\u{0}".to_string()),
        Some("x".repeat(10_000_000)), // huge; no bounds check triggers
        Some("builtin-99999999999999999999999999".to_string()), // no overflow
        Some(format!("unknown container guid {}", "y".repeat(1000))),
    ];
    for inp in &inputs {
        let opt = inp.as_deref();
        let r = catch_unwind(AssertUnwindSafe(|| {
            ZenSpacesSyncApplier::resolve_container_id(opt, |_| None)
        }));
        assert!(r.is_ok(), "must not panic for {opt:?}");
    }
}

// SECURITY: `u64` return space extremes; no arithmetic => no overflow; no panic.
#[test]
fn security_return_space_extremes_no_overflow() {
    for id in [0u64, 1, u64::MAX - 1, u64::MAX] {
        let r = catch_unwind(AssertUnwindSafe(|| {
            ZenSpacesSyncApplier::resolve_container_id(Some("g"), |_| Some(id))
        }));
        assert_eq!(r.expect("no panic"), Ok(id));
    }
    // NOTE: no `id + 1` anywhere in impl; cannot overflow. No `unsafe`.
}

// SECURITY: no `unsafe` in impl; pure; no IO/FFI/shell/eval; deterministic.
// (Enforced by `#![forbid(unsafe_code)]` above + reviewing impl.)
// Determinism: same input + same stub => same output.
#[test]
fn security_deterministic_no_side_effects_in_impl() {
    let a = ZenSpacesSyncApplier::resolve_container_id(Some("guid-alice"), stub_ensure);
    let b = ZenSpacesSyncApplier::resolve_container_id(Some("guid-alice"), stub_ensure);
    assert_eq!(a, b);
    assert_eq!(a, Ok(1));
    // callback side effects are the caller's; impl itself calls it exactly once.
    let count = Cell::new(0usize);
    let _ = ZenSpacesSyncApplier::resolve_container_id(Some("g"), |_| {
        count.set(count.get() + 1);
        None
    });
    assert_eq!(count.get(), 1);
}
