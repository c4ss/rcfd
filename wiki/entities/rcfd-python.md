---
type: entity
tags: [interface, python]
sources: [doc-python, doc-run-control, doc-studies, adr-thread-python-module-and-fmu]
created: 2026-11-22
updated: 2026-12-22
status: draft
---

# rcfd Python package (the Python driver)

**What it is:** A pure-Python package that drives the `rcfd` command line to script cases, runs and studies; not an in-process extension ~~(F-083 `partial`)~~. The in-process extension is `rcfd_py` (F-083 done, ADR 1171) ([[doc-python]]).
**Where:** `python/rcfd/`; tests `python/tests/run_tests.py` via `crates/rcfd-cli/tests/python_w20c.rs` ([[doc-python]]).

## Details

- Calls `rcfd` with argument lists (no shell); validation and computation stay in the Rust binary, so Python, `rcfd run --set` and `rcfd check` agree by construction ([[doc-python]]).
- API: `Case`, `RunResult`, `rcfd.study(...)` with `rcfd.List` / `rcfd.Linspace`, `StudyResult`, `rcfd.schema()`; errors `SettingsError`, `RcfdError`, `StudyError` ([[doc-python]]).
- Drives `run`, `check` and `study` only ([[doc-run-control]], [[doc-python]]); a study's exit codes are those of [[doc-studies]].
- Reads no environment variable except `RCFD_BIN` ([[doc-python]]).
- **`rcfd_py`** (`python/rcfd-py/`, ADR 1171): a PyO3 extension with its own Cargo workspace and an `abi3` wheel; it runs a case in the Python process and returns fields as numpy arrays. Tested on Windows only, and no CI job builds the wheel ([[doc-python]]).
- Before that the PyO3 route was not delivered because "the workspace forbids `unsafe_code` and PyO3's macros expand to unsafe code" (ADR 0034 D5) ([[doc-python]]).
- **Built outside the workspace, one wheel for several Python versions** (ADRs 1170, 1171); no CI job builds it ([[adr-thread-python-module-and-fmu]]).

## Related

- [[parametric-study]], [[exit-codes]], [[rcfd-cli]]
