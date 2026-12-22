---
type: source
tags: [adr-thread, python, fmi, co-simulation]
sources: []
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: the Python module and a transcribed mock-up unit (F-083, F-242)

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a.
**Kind:** ADR thread (one scoping record and two registrations), December 2026.
**How read:** the result sections, amendments and addenda were read in full, and the numbers here come from them; the designs were read by a script-made digest only.

Two ways for other software to meet rcfd. The Python module lets a script run a case inside its own process. A functional mock-up unit (FMU) is a packaged model in the open FMI format, which could drive a boundary value.

## Current state

- **The Python module `rcfd_py` is built** (F-083 done, ADR 1171, [[rcfd-python]]). It lies outside the workspace, so that the main build does not need Python. One wheel serves several Python versions (the stable ABI). It was tested on Windows with Python 3.9.13 and 3.14.11, and no CI job builds it.
- **A user's FMU cannot be run** (F-242 partial, ADR 1160). What exists is the bouncing ball of the public Reference FMUs written again as an inlet function. Loading a binary FMU needs unsafe code, or a separate process. The ADR recommends a third reviewed unsafe module, and the maintainer has not answered.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [1160](../../docs/adr/1160-f242-registration-bouncing-ball-fmu-as-an-inlet-function.md) | 2026-12-16 | registration | F-242 | An FMU as an inlet function | partial: transcribed, not loaded |  |
| [1170](../../docs/adr/1170-f083-record-python-bindings-scoping.md) | 2026-12-16 | scoping record, answers | F-083 | How are Python bindings built? | a crate outside the workspace; Python 3.14 |  |
| [1171](../../docs/adr/1171-f083-registration-a-pyo3-wheel-and-the-cavity-in-process.md) | 2026-12-16 | registration | F-083 | The Python module | done |  |

## Key numbers and limits

- **ADR 1171:** the cavity run from Python equals the command line bit for bit, and lies within 0.00316 of Ghia's velocities (limit 0.02).
- **ADR 1160:** the bounce times agree within 1.998e-14, and the FMI 2.0 and 3.0 forms give equal results.
- The mutation patch of ADR 1171 is kept as `.mutation-record.patch`, a name the script that checks patches does not look for.

## Open questions

- ADR 1160: question 1 (how a binary is loaded), 2 (whether the transcribed route meets the acceptance) and 3 (inputs, events and a case key).
- ADR 1171 question 1: a CI job for the wheel.

## Related

- [[rcfd-python]], [[doc-python]], [[cosimulation-protocol]], [[doc-cosimulation-protocol]], [[doc-reference-data-f242-bouncing-ball-fmu]], [[lid-driven-cavity]]
- [[roadmap-command-line-python-and-api]], [[roadmap-moving-meshes-rotors-and-coupling]]
