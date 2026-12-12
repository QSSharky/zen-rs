# zen-rs

🌐 Читать на русском: [Русский](README.md)

**zen-rs** is a clean-room rewrite of the Zen Browser frontend logic in Rust.
The original is written in JavaScript (XPCOM/chrome code, Firefox/Gecko); the
goal of the project is provable behavior equivalence, function by function.

The project lives in the ZenBrowserOnRust workspace: the original sources
(`src/`, `engine/`) are never executed or copied — only code observation and
semantic porting.

## Methodology

- **Clean-room**: no copying of the original; every function is ported from
  observing the source code, with MPL-2.0 headers and a `Changed: clean-room`
  marker.
- **Function equivalence**: every function ships with seven tests
  (unit, exhaustive domain / independent oracle, edge, purity, family pin,
  security, seam).
- **Batches**: work proceeds in batches of 2–3 heads of the pending queue
  (batches B001–B050 are closed — see `agent-docs/`).
- **Nine gates** before closing each batch: compare-progress, fmt, check,
  test, clippy, audit-functions (×2, byte-identical), cargo audit + cargo deny,
  check-duplicates, originals cleanliness.

## Progress

| Metric | Value |
|---|---|
| Closed batches | B001–B050 |
| Function queue | 815 / 3213 DONE |
| Rust functions | 702 |
| compare-progress | 26.44% |
| Tests | 1724 (284 test binaries, 0 failures) |

## Repository structure

```
src/          — ported Rust modules
tests/        — tests (7 per function)
scripts/      — verification tools (audit_functions.py, check_duplicates.py,
                compare_progress.py)
agent-docs/   — working documents: GOAL, TODO, FINDINGS, FUNCTIONS,
                FUNCTION_QUEUE, batch archives
```

## Build and test

```bash
cargo build --offline
cargo test --offline
cargo clippy --offline
```

## Verification tools

- `compare-progress` — compares the function counts of the original and the port;
- `audit-functions` — audits the function queue and its statuses;
- `check-duplicates` — searches for duplicate functions in the port.

## Documentation

The `agent-docs/` directory holds the full history of the port: goal, task
queue, per-batch notes, descriptions of ported modules, and archives.

## License

MPL-2.0 — see [LICENSE](LICENSE).