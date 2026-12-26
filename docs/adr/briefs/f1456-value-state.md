# Brief: every value of a run says whether it can be trusted yet (F-1456, ADR 1595)

From the lead, 2026-12-26. The lead gave no size: the Size (lead) line is the agent's, from its registration, and its last value is the
sum of the reading list.

Size (lead): done; 0; 0; 0; 386842

## Reading list

- AGENTS.md 1851
- docs/process/agent-rules.md 15042
- crates/rcfd-workspace/src/queries.rs 31937
- crates/rcfd-workspace/src/runs.rs 37278
- crates/rcfd-workspace/src/derive.rs 26359
- crates/rcfd-workspace/src/windows.rs 61516
- crates/rcfd-workspace/src/windows/probes.rs 38701
- crates/rcfd-workspace/src/windows/stage.rs 53522
- crates/rcfd-mcp/src/project.rs 77160
- docs/adr/1534-f1340-registration-a-runaway-is-said-wherever-the-end-is-read.md 20266
- docs/adr/1579-f1439-registration-the-mean-over-a-long-time-behind-the-free-standing-fan.md 23210

## Task

Every tool answer that carries a value of a run also carries one state worked out by the engine, right on at least eight registered runs, with
only additive fields and one planted fault caught; in a draft pull request with green hosted checks.

1. Build on what exists: the runaway watch (F-1340; its default is an open question and is not touched), `solver.residual_norm = "balance"`
   (F-1428), the notices of F-1346 and F-1443, the status of a run.
2. A small fan run stood still with residuals of 1e-11 and was 2.7 Pa wrong (ADR 1579, addendum 1). So "finished and converged" must not read as
   "right"; the words are chosen with that in mind.
3. The trial's limit "a value from an unfinished, unconverged or runaway run is shown without a mark" hangs on this: name what a window would
   need to show the mark; if it is small and only additive, include it, else propose it as a follow-up.
4. An existing test or golden that must change stops the work and goes to the lead; purely additive golden fields are listed.
