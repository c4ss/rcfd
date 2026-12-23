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

## Addendum 1 (2026-12-23): results

| id | Limit | Result | Met |
|---|---|---|---|
| A1 | said, as registered | `base`, 2000 iterations: said in the reason, the `finish` event and the last line; residuals up to 5.1e-3, 16.8 % of the outflow comes back in; `not_converged`, exit 5 | yes |
| A2 | nothing said | `radial`, 2000 iterations: B's reason and last line | yes |
| A3 | all | 42 histories: the 19 runs not settled stand at 1.1e-3 or more, the 23 settled ones (one of them a copy) are silent | yes |
| S | as said | said once in each of the four places; the reason starts with B's text; `not_converged`, exit 5; 10.2 % comes back in | yes |
| V | as said | one warning of the background run; the sentence in the answer of `run.headless` (checked in S) | yes |
| J | 6 of 6 | 6 of 6, and the pressure residual counts too | yes |
| U | 9 silent, 6 said | 9 and 6 | yes |
| K | accepted, silent | both | yes |
| C | no new message | none in 3 cases; two converge in 352 and 356 iterations, `fan01-passage-upwind` stops at its 1500 with residuals of 4.7e-6 | yes |
| B1 | equal bytes but for times | 5 of 5 runs equal, every output file, stdout, stderr, exit code and status event | yes |
| T | 0 failed | **1 failed, and it fails on B in the same way**: `steep_faces_f1316`, test `s1_every_shipped_case_is_silent`; all others pass, `docs_site` too | **no** |
| Q | clean, but for generated pages | clean; `docs/adr/index.md` is not current | yes |

**Mutations.** All four were caught by the expected test: MU1 by U and K, MU2 by U, MU3 by J, MU4 by S. MU1 is committed.

### The test that fails without this branch

`crates/rcfd-api/tests/steep_faces_f1316.rs`, line 100, asks for at least 7 shipped `simplec` cases with steep faces and finds 6. At B (a16e85d69) it fails with the same words, "20 cases, 6 with steep faces". The seventh was `cases/axial_fan_cgrid`: ADR 1393 recorded 700 steep faces for it, and it has none since b1bbf6018 (F-1267) gave it `c_grid_construction = "smoothed"`. It was not edited. The edit it needs, for the maintainer: old `seen >= 20 && steep >= 7`, new `seen >= 20 && steep >= 6`.

### What this does not prove

- That the outlet is the cause in a given run. On the 4376 cells of row S the fan does not settle with the radial outlet either, so there the advice does not cure the run. The text says "possible" and names ADR 1412.
- That the limits of D1 hold for other machines than the two fans. They were chosen with the histories of A3 in view, so A3 is a check of the code and no independent test of the limits.
- Anything about `mesh.sliding`: no steady run with it exists, and only the judge was asked (U).

**Deviations.** Row V's `run.headless` part is asserted in the test of S, to save a run. **Not run**: nothing that was registered.

**Decision by the rule: partial**, because row T is missed as written. Every clause of the acceptance is met, and the missing test is not touched by this branch.

Actual size: partial; 0; 2; 0; 200000

### For the lead: roadmap entries

Status: partial

> ADR 1426, 2026-12-23, partial: a steady run that ends unsettled, with a rotor and an annular outlet that holds one pressure and lets flow back in, names that outlet as a possible cause and gives the keys of radial_equilibrium_outlet. It says so for the run base of ADR 1402 and not for radial, not for the 23 recorded runs that settled, and in no shipped case; results are bit-identical. Every clause of the acceptance is met; one registered row, the existing tests, is missed by a test that fails on the base in the same way.

Gap:

> Row T of ADR 1426: the existing test steep_faces_f1316 s1_every_shipped_case_is_silent fails with and without this work, since the shipped case axial_fan_cgrid became smoothed (b1bbf6018, F-1267) and has no steep faces any more. It needs the maintainer's edit of line 100, steep >= 7 to steep >= 6. Nothing of the acceptance is missing.

## Addendum 2 (2026-12-23): row C for the shipped case that the registration missed

Row C says "every shipped steady case with a rotor" and lists three. There is a fourth, `cases/rotating_channel`: a channel in a `rotating_frame`, periodic along the flow, so it has no outlet at all. Run to its end with B's program and this one, as in rows C and B1:

| id | Limit | Result | Met |
|---|---|---|---|
| C, `rotating_channel` | no new message | none; it converges after 875 iterations | yes |
| B1, the same runs | equal bytes but for times | equal: output files, stdout, stderr, exit code and status events | yes |

So row C now covers all four. The decision of addendum 1 does not change.
