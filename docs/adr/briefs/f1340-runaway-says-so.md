# Brief: a run that ran away does not look finished (the open part of F-1340)

From the lead, 2026-12-25. ADR 1534, branch `f1340-runaway-says-so`.

**The gap.** A run whose turbulence quantities ran away still ends as finished with exit code 0, so a script that reads only
the exit code does not see it; low values and the stresses of the Reynolds stress model have no limit.

**To do.** (1) List every place where the end of a run is read, and what each says today for a runaway, a run that did not
converge and a good run. (2) The smallest change by which the end itself says it, in one field owned by the engine that all
readers get, with its limits. Fields, residuals and files of a healthy run stay bit-identical. (3) If another exit code than
0 for a runaway changes a documented default or an existing test, it is not done: an opt-in, and the question for the
maintainer with a recommendation and the exact consequences for scripts. (4) A limit for low values and for the Reynolds
stresses only if it can be derived or cited, with proof that no committed case trips it. (5) Tests with a real runaway, a
healthy run and one that only did not converge as controls, and planted faults, each caught by its own test.

**Rules.** `docs/process/agent-rules.md`. Tests run hosted, in the pull request or by `gate.yml`. Edits of existing tests,
goldens and mutation patches need the maintainer.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1415-f1340-registration-a-runaway-of-the-turbulence-quantities-is-reported.md 21368
- docs/adr/1425-f1349-registration-a-runaway-of-the-turbulence-quantities-can-end-the-run.md 13619
- docs/adr/1436-f1357-registration-the-service-reports-a-diverged-run-as-diverged.md 11898
- docs/adr/1456-f1369-registration-the-lists-of-sessions-and-runs-say-diverged.md 10886
- crates/rcfd-api/src/turbulence_range.rs 7922
- crates/rcfd-api/tests/turbulence_range_f1340.rs 15233
- crates/rcfd-workspace/src/queries.rs 31105

The lead gave no size: the line below is the agent's own of ADR 1534, except its last value, the sum of the reading list.
Size (lead): partial; 0; 0; 1; 126372
