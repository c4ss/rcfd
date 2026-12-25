# Brief: F-1315 (lead, 2026-12-23)

Branch: f1315-steady-growth-message
Items: F-1315
ADR: 1387
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal Meet the item's acceptance: a user whose steady run has left its solution learns it from the run, not from a wrong torque after 6000 iterations.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then `crates/rcfd-api/src/runctl.rs`, the steady guard in `sim.rs`, `docs/run-control.md`, ADR 1377 on the branch `f1310-default-passage-runaway` (fad788d73), and the branch `f1281-engine-cancel` (2ebcb16e6), which changes the same files.

## Task, in the lead's words

> Your evidence: exit 5 and +0.186 N m reported without a word.
>
> Acceptance (mine, the item is not on main): for a steady run, `rcfd run`, its result record and the MCP answer on the run say in words that the residuals (or the monitors) have grown since their lowest value, from which iteration, by which factor, and that the reported numbers are not a solution; with the advice your ADR 1377 supports (velocity_correction = "face_flux" for simplec on steep faces, only where the mesh has such faces). It must also be decided whether the run stops early: that changes the exit code or the iteration count of existing runs, so only as an opt-in key; the message alone is the default. Limit: the default 120 mm passage of ADR 1377 is reported within 300 iterations of the minimum; none of the shipped steady cases and none of the runs of ADR 1377 that settle or cycle harmlessly (FAN-01) gets the message. Register the measure and its threshold before the runs, with cases on both sides.
>
> Bits: results, hashes, journals and exit codes of existing runs unchanged; a new additive field in the result record only if no golden pins that record: if one does, stop and give me the exact text.
>
> Base lead-batch17-1223 a018fda6e, worktree and branch f1315-steady-growth-message, own target dir. Brief and registration alone before code. The machine carries many builders now: cargo check locally with 2 jobs, longer runs hosted on gate branches as before; run scripts/fmt_check.py over all crates before each. Report by hand-back.

The standing rules are those of `docs/adr/briefs/f1271-wall-velocity-consumers.md`, section Task. Scratch folder: `E:/projects/cfd/w49i-work/f1315-steady-growth-message-scratch`.
