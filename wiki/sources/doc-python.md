---
type: source
tags: [interface, python]
sources: []
origin: docs/python.md
origin_commit: d9f1af34a
created: 2026-11-22
updated: 2026-12-22
status: draft
---

# Python access

**Origin:** [docs/python.md](../../docs/python.md) at `origin/main` 2e94e5ef (F-083, ADR 0034) Re-read at d9f1af34a on 2026-12-22: the whole page (its difference in full, the unchanged text by the earlier reading).
**Kind:** reference page

## Summary

The `python/rcfd` package scripts cases, runs and studies by driving the `rcfd` command line (argument lists, no shell). It is not an in-process extension; ~~F-083 stays `partial`~~ that is `rcfd_py`, a separate wheel (F-083, done, ADR 1171). See [[rcfd-python]].

## Key points

- Pure Python (standard library; numpy optional for fields). "The Rust binary does all validation and all computation, so the Python object, `rcfd run --set` and `rcfd check` agree by construction."
- Binary lookup `rcfd.find_binary()`: argument, `RCFD_BIN`, then `target*/release` or `debug`. No wheel; use from a checkout.
- API: `Case.load` / `from_text` / `from_dict`, `case.set` (raises `SettingsError(.path, .message)`), `case.get`, `case.check()`, `case.run()` -> `RunResult`, `rcfd.study(...)` -> `StudyResult`, `rcfd.schema()`.
- Non-zero run-control codes are outcomes in `RunResult.exit_code`, not exceptions; a case that cannot start raises `RcfdError`.
- Fields are read from the ASCII `solution.vtu`; settings sent as `--set path=<JSON>` ("Python floats round-trip exactly").
- Tests `python -I python/tests/run_tests.py`, run by `crates/rcfd-cli/tests/python_w20c.rs` (prints `SKIPPED` without Python).
- **The in-process extension `rcfd_py`** (ADR 1171): `python/rcfd-py/` is a PyO3 extension that links `rcfd-api` into Python, with no subprocess and no VTU round trip: `Case.load`, `case.set`, `Simulation(case)`, `sim.run()`, `sim.field("ux")` as a numpy array. It is a Cargo workspace of its own, so the root build, tests and gate do not see it. It depends on pyo3 0.30 and numpy 0.30, the one exception to agent rule 5 (the maintainer's answer to ADR 1170), and forbids unsafe code. The `abi3` wheel is built with maturin and was tested on Python 3.9.13 and 3.14.11, on Windows only; no CI job builds it.
- Its cavity test checks that the arrays equal the CLI's `solution.vtu` bit for bit and that the centreline velocity is within 2 % of the lid speed of Ghia et al.
- ~~Not delivered: the PyO3 route~~ Before ADR 1171 the PyO3 route was not delivered (the workspace forbids `unsafe_code` and PyO3's macros expand to unsafe code; PyO3/maturin not in the offline cache; "the only Python here is a Microsoft Store 3.9 install"), service access, live field access, commands other than run/check/study.

## Contradictions with the wiki

_None found at ingest._

## Pages this source informs

- [[rcfd-python]], [[parametric-study]], [[exit-codes]]
