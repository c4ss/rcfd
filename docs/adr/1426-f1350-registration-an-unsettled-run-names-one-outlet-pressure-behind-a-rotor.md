# ADR 1426: F-1350 registration: a steady run with a rotor that does not settle names one outlet pressure as a possible cause

Status: **REGISTERED 2026-12-23, written before any code of F-1350 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1350-rotor-outlet-diagnosis.md` ([the brief](briefs/f1350-rotor-outlet-diagnosis.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1350-rotor-outlet-diagnosis`, base a16e85d69 (B). Scratch folder `E:/projects/cfd/w49i-work/f1350-scratch`.

Size (agent): done; 0; 2; 0; 200000

## Why

The small 120 mm fan with one outlet pressure cycles for ever, and with `radial_equilibrium_outlet` it settles ([ADR 1402](1402-f1326-registration-the-cycle-of-the-small-fan-outlet-or-blade.md)). Today such a run ends with "iteration limit reached without meeting the residual targets", which leads the user to more iterations. Those did not help. [ADR 1412](1412-f1338-registration-the-small-fan-with-an-outlet-in-radial-equilibrium.md) also has runs that cycle with the radial outlet, so the outlet is a **possible** cause, and the text says "possible".

## What was read and what is known already

The code: `runctl::drive`, which forms the reason at the end of a run and adds the finding of F-1315 (ADR 1387) and F-1340 (ADR 1415) to it; `service.rs`; the status, the report page and the watches of `sim.rs`; `bc_cat.rs`; `sources.rs`; `frame_motion.rs`; `sim/sliding.rs`.

**Not blind.** The residual histories of ADR 1381, 1397, 1402 and 1412 lie in scratch folders, and limits D1 were chosen with them in view. Of the runs of at least 2000 iterations, the settled ones hold at most 2.5e-4 over their last 500 iterations and the ones that did not settle at least 1.1e-3. With B's program I also looked for a small fan that cycles, for check S: the fan of ADR 1402 on 4376 cells does not settle with either outlet, in bursts, and air enters through 92 of its 276 outlet cells at iteration 1300.

**A steady run with a sliding rotor does not exist**: `mesh.sliding` takes `piso` and `pimple` only. The code counts it as a rotor, as the acceptance says, and only its judge can be checked (row U). A frame whose speed comes from a motion needs time steps too.

## The design

**D1. Not settled.** Let `m` be the larger of the two flow residuals of an iteration. The run has not settled when it has at least 1000 iterations since its start or restart; the largest `m` of the last 500 is above **5e-4**; and it is at least **a tenth** of the largest `m` of the 500 before them. The last part leaves out a run that is still falling and needs only more iterations. 500 is 2.5 times the longest cycle seen (194 iterations, ADR 1412). 5e-4 is the geometric mean of the two numbers above, 5.2e-4, rounded. A tenth is the factor of ADR 1387 the other way round. A run that has converged is settled. A run whose residuals have grown (ADR 1387) or whose turbulence quantities ran away (ADR 1415) has a diagnosis of its own, and nothing is added to it.

**D2. The outlet.** All of these, on the state at the end:

1. The case has a source `rotating_frame` or `mrf` with a rate other than 0 or a motion, or `mesh.sliding`.
2. The patch holds one pressure: `velocity = "zero_gradient"` with `pressure = "fixed"` and no `bc_kind`; or `bc_kind` is `pressure_outlet` with `pressure_average = "none"`, `opening` or `target_mass_flow_outlet`. The upstream patch of an enabled mixing plane is left out: the plane sets its pressure band by band.
3. The patch is a ring about the axis of the rotor or a periodic sector of one: at least 99 % of its area faces along the axis, its inner radius is above 1 % of the outer, and its area is 0.75 to 1.05 of that of the ring. Only there does "over all radii" have a meaning and is the other outlet possible.
4. More air leaves through the patch than enters, and what enters is at least **1e-3** of what leaves.
5. `bc_cat::check` has nothing against `radial_equilibrium_outlet` on this patch that it did not have before. A start with `initial.method = "potential"` refuses it; that alone does not silence the text, which then names the start too.

With more than one such patch, the one through which the largest share enters is named.

**D3. The text.** One sentence with the residual level, the patch, its rotor, the share that enters, "possible cause", the keys to write with their values for this case, and that a cycle can also have another cause (ADR 1412). `radial_frame_rate` is given when a `rotating_frame` covers the patch. It is added where the two earlier findings are shown: the reason of the outcome, the `finish` event (`rotor_outlet`), the status of a run that is done, the report page, the last line of `rcfd run`, and one `warning` event of a background run of the service. The state and the exit code do not change. A run that ends as `diverged` or `failed` keeps its reason to the letter.

**D4. Nothing else.** The watch reads the two residuals that the run already hands out. The module writes no field, and no key and no default is added.

The ring test is the one that the branch of F-1345 has for a check before the run. That branch waits for the maintainer and is no dependency, so the test is written here again. When both are on main, one of the two can go.

## Checks

New file `crates/rcfd-api/tests/rotor_outlet_f1350.rs` (F).

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| A1 run `base` of ADR 1402 (43305 cells) from rest, 2000 iterations, by `rcfd run`: the reason, the `finish` event and the last line name the patch `outlet`, `sources.frame`, "possible cause" and `radial_equilibrium_outlet`; state `not_converged`, exit 5 | as said | acceptance | said | exact | code verification |
| A2 run `radial` of ADR 1402 likewise | nothing said | acceptance | silent | exact | code verification (negative control) |
| A3 the judge D1 on every recorded history of ADR 1381, 1397, 1402 and 1412 with at least 2000 iterations: "not settled" for the runs that their ADR calls not settled and for no other | all | acceptance; the verdicts of those ADRs | all | exact | code verification |
| S that fan on 4376 cells with one pressure, 1200 iterations, in the suite: said in the reason, in the `finish` event, in the status and on the report page, once each; the reason starts with B's text; state and exit code of B | as said | D3 | said | exact | code verification |
| V the same case in the service: one `warning` event of a background run, and the sentence in the answer of `run.headless` | as said | D3 | said | exact | code verification |
| J the judge on made-up histories: 999 iterations; a level just below and just above 5e-4; a fall just more and just less than tenfold; a value that is not finite | 6 of 6 | D1 | 6 | exact | code verification |
| U D2 with a given flux on a small mesh. Silent: no rotor; rate 0; `radial_equilibrium_outlet`; `pressure_average = "area"`; no air enters; more enters than leaves; an outlet that is no ring; the mixing plane; `coupled`. Said: `pressure_outlet`, `opening`, `target_mass_flow_outlet`, an `mrf` zone, `mesh.sliding`, a potential start | 9 silent, 6 said | acceptance; D2 | 15 | exact | code verification |
| K the keys of the text written into the case of S: accepted by the case check, and D2 is silent | as said | D3 | accepted | exact | code verification |
| C every shipped steady case with a rotor (`axial_fan_cgrid`, `axial_fan_sector`, `fan01-passage-upwind`), run to its end by `rcfd run` with B's program and this one | no new message | acceptance | none | exact | unchanged default output |
| B1 the output files, stdout, stderr and exit code of C, A1 and A2 (A1 and A2 at 200 iterations) with B's program and this one | equal bytes but for times | rule 3 | equal | exact | unchanged default output |
| T existing tests, unedited: `residual_growth_f1315` (api and mcp), `turbulence_range_f1340`, `steep_faces_f1316`, `runctl`, `run_control`, `turbulent_restart_f1314`, `transient_sources`, `mixing_plane_run`, `w35b_steady_guard`, `wall_motion`, `setup_graph_f1076`, `shipped_store_f834`, `shipped_store_adr0748`, `--lib` of rcfd-api, `docs_site` | 0 failed | rule 3 | 0 | exact | unchanged default output |
| Q rustfmt, clippy with `-D warnings`, `process_report.py --check` | clean, but for generated pages | rules 7, 9 | clean | exact | code verification |

If a history of A3 is judged wrongly, D1 is not moved to fit it: the item is partial.

### Mutations

On a copy: MU1 the kind `radial_equilibrium_outlet` counts as one pressure: U or K must fail (committed). MU2 the condition on entering air is left out: U. MU3 the fall of D1 is left out: J. MU4 the sentence is not added to the reason: S.

## Decision rule

**Done** when every row is met in its one registered run and every mutation is caught. A row that misses gives **partial**. If an existing test moves, it is not edited; its file, line, old and new text go to the lead and the work stops there.

## Not covered

Whether the outlet is the cause in a given run, which only a second run shows; how strong the swirl at the outlet is; an outlet without a hub (a disc), where the other outlet can be singular on the axis; a run shorter than 1000 iterations; a run that stands above 5e-4 for another reason and has such an outlet, which gets the sentence too and is why it says "possible"; the check before the run (F-1345).

## Open questions for the maintainer

None.
