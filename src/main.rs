// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
//! CLI entry point: dispatches the verification tooling subcommands
//! (`check-duplicates`, `check-network`, `audit-functions`, `compare-progress`,
//! `verify-all`) implemented in the `tools` module. Exit codes: 0 ok / 1
//! duplicates, network violations, or assertion failure / 2 usage or self-test
//! failure (see `tools::USAGE`).
fn main() {
    let code = rewritten_rust::tools::cli_main();
    // Documented forbidden-scan hit: this is the ONE `std::process` use in
    // the tooling surface (the Python gates likewise exited via `SystemExit`).
    // The tools themselves never exit, panic, or run commands.
    std::process::exit(i32::from(code));
}
