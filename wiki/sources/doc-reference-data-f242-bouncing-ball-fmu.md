---
type: source
tags: [reference-data, fmu]
sources: []
origin: docs/reference-data.md
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# Reference data: ADR 1160 (F-242): the Reference FMUs' bouncing ball, its published standalone output

**Origin:** [docs/reference-data.md](../../docs/reference-data.md), section "ADR 1160 (F-242): the Reference FMUs' bouncing ball, its published standalone output" (lines 2684-2690) at d9f1af34a. The doc is generated from `docs/reference-data.d/*.part`.
**Kind:** repo doc section (reference-value audit record). Part of the hub [[doc-reference-data]].

## Summary

The published standalone output of the Reference FMUs' bouncing ball.

## Key points

The section text follows verbatim so that every value, citation and verification label is quoted exactly. Headings are demoted and relative links rebased to the repo.

Read 2026-12-16 for ADR 1160, from files fetched that day; nothing here is from memory.

| Quantity | Source | Value and use |
| --- | --- | --- |
| Height h and velocity v of the bouncing ball at 0, 0.01, ..., 3 s (301 rows), from the FMU's co-simulation (forward Euler at 1e-3 s, g -9.81 m/s^2, e 0.7, v_min 0.1 m/s, h(0) 1 m) | Modelica Association, Reference FMUs, tag v0.0.42 (commit `75d16f87da2fba3c552c99cd683128a9591c1fa3`), BSD 2-clause: `BouncingBall/BouncingBall_out.csv` (sha256 `7123af5e548a120e20a8167a7ece4df442474b7788a31bf57d2c0c177702a150`), with `BouncingBall/model.c`, `src/cosimulation.c` and `src/fmi3Functions.c` | copied unchanged to `crates/rcfd-api/tests/fmi_bouncing_ball_f242/`; ADR 1160, checks A1 to A3 (`crates/rcfd-api/tests/fmi_bouncing_ball_f242.rs`) |

## Contradictions with the wiki

_None recorded at ingest. The text was copied by a script; the ADR it names was not read for this page._

## Pages this source informs

- [[doc-reference-data]] (hub)
- [[roadmap-moving-meshes-rotors-and-coupling]]
- [[adr-thread-python-module-and-fmu]]
