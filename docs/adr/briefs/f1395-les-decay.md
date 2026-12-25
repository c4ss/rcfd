# Brief: F-1395 (lead, 2026-12-24)

Branch: f1395-les-decay
Items: F-1395
ADR: 1502
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): partial; 0; 1; 2; 70972

Written down by the agent from the lead's message of 2026-12-24, which is the order. The size line is the agent's; the message gave none.

## Goal

/goal The cause of the too fast decay of the developed-start 64^3 LES of ADR 1486 is sought by switching one thing at a time (sourced subgrid viscosity, no subgrid model with a dissipation budget, convection scheme, preparation of the start, box), with the meaning of every outcome and every limit written before the run.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1486-f1218-registration-causes-of-the-decaying-turbulence-miss.md 17526
- crates/rcfd-turb/tests/f1218_decaying_hit_causes.rs 20901
- crates/rcfd-turb/src/les.rs 13528

## Task

> Question 2: yes: F-1395, ADR 1502: "Why the LES of decaying isotropic turbulence loses energy too fast". Start from the developed-start 64^3 case, ensemble mean, one switch at a time: first a Smagorinsky constant from a source that is read (open literature, cited with page; do not tune it to the data and register the value before the run), then the subgrid model off as a control with the resolved dissipation budget (how much of the loss is model, how much the scheme and the pressure-velocity coupling), then the convection scheme, then the preparation of the start, then the box. Say beforehand what each outcome would mean. Rules as before: brief and registration alone first, no edit of an existing test, golden or mutation patch, defaults keep their bits, a miss stays on record, all patches checked, at least two mutations, proposal JSON, hand-back with tip and what is not proven. New branch f1395-les-decay from lead-batch20-1223 once F-1218's merge is in (a few minutes); the ensembles hosted on a gate branch of your own, at most 2 jobs at a time. No push to main.
