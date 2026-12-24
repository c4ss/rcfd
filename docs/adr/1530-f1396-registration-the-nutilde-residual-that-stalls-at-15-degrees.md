# ADR 1530: F-1396 registration: the nuTilde residual that stalls at 15 degrees with the exact destruction derivative

Status: **REGISTERED 2026-12-24, written before any code of F-1396 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1396-sa-stalled-residual.md` ([the brief](briefs/f1396-sa-stalled-residual.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1396-sa-stalled-residual` on cf79fc2f5 ("the base").

Size (agent): done; 0; 1; 1; 180000

## The question

[ADR 1484](1484-f1384-registration-sa-destruction-term-with-the-derivative-of-fw.md) ran the case SA-a15 of [ADR 0760](0760-f868-registration-naca0012-lift-curve-against-ladson.md) with `turbulence.sa.destruction = "newton"`. After 8000 iterations the lift stands still at 1.4932 and the residuals of momentum and pressure are near 1e-10, but the target of the turbulence equation is not met. That target is on `res_nut`, the largest relative change of the eddy viscosity in one sweep, `|new - old|/(old + nu)`; it has to fall below 1e-6. The item asks for the cell and the term that keep it up, by runs that hold one term at a time, as in [ADR 1476](1476-f1221-registration-sa-flat-plate-mesh-study-that-converges.md).

## What is known beforehand

No solver ran for this text. The output of ADR 1484's own run (`D-NW-a15`, kept outside the repository) was read by a script, so the hypothesis below was formed with knowledge of these numbers:

- `res_nut` repeats with period 4 from about iteration 1000 to 8000: 0.2234, 0.1044, 0.0990, 0.0609.
- In the final state the eddy viscosity is far from its target `nuTilda fv1` in one cell only: cell 28, a wall cell on the upper side at x = 0.8652, y = -0.1482 in the turned mesh, 5.7e-2 against 9.7e-4 in the next one. **Its y+ is 4.9973.**
- The next wall cell towards the trailing edge has y+ 4.12, the one upstream 5.77. Elsewhere along the wall y+ passes 5 between 4.88 and 5.27 (cells 20 and 19) and between 4.47 and 5.12 (cells 7 and 8).

**The hypothesis.** In the wall mode `auto` a wall cell has two states. At y+ above 5 (`fix_y_plus`) its nuTilde is fixed to the value of Spalding's law, nut/nu = 0.10 at y+ = 5. At or below 5 the cell solves the transport equation, which gives about 1.1 in cell 28. The step between the two is not small and the momentum equation answers to it. If the cell's y+ settles above 5 in the free state and below 5 in the fixed one, neither state is a solution, and the iteration has to alternate.

The recorded numbers fit this. Take the four changes back from the final nut/nu = 0.9909 with the relaxation 0.5: the values before are 0.8767, 0.7076 and 0.5462, with targets of 1.105, 1.046 and 0.869, and before them the step from 0.9909 to 0.5462, whose target is 0.1015. That is Spalding's value at y+ = 5: dy+/du+ - 1 = 0.101. So one sweep in four fixes the cell. This is arithmetic on one record, not a run that holds a term.

## Design

### The runs

Everything runs on the case text `docs/investigations/f1384-sa-destruction/cases/D-NW-a15.toml` and the mesh M1w-far500 built by `scripts/w49d_aoa_sweep_fixed.py mesh`; its sha256 is recorded. Two keys differ, so that a run is not ended by the solver: `max_iterations` 100000 and residual targets of 1e-14. The checks use the case's own targets, 1e-6.

The base run makes 2000 iterations from the uniform start. Its state S is stored. Every other run starts from S, holds one thing and makes at most 2000 iterations more.

**Converged** means: `res_u`, `res_p` and `res_nut` below 1e-6 in 200 consecutive iterations. (K1 has no `res_nut`, K2 no `res_u` and `res_p`.)

The model cannot hold a term, so the runs use a probe: a patch of `sa.rs` and a test, committed as `docs/investigations/f1396-sa-stall/probe.patch`, applied on a gate branch only and never to the product. A term that is held keeps, in every cell, the value it had in the last sweep before S.

| Id | Held | It asks |
|---|---|---|
| C0 | nothing | the stall itself, 1000 iterations |
| K1 | the eddy viscosity | does the flow alone go on? |
| K2 | the flow | does the model alone go on? |
| S | the wall switch of every wall cell, in its state at S | the switch at y+ 5 |
| S1 | the switch of cell c alone, free | is this state a solution? |
| S2 | the switch of cell c alone, fixed | and this one? |
| N1 | the switch of every wall cell but c | negative control: the other cells |
| T1 | S~ in the production | |
| T2 | fw | |
| T3 | the cb2 term | |
| T4 | the diffusivity | |
| T5 | the vorticity | |
| T6 | the whole production | |
| T7 | the whole destruction coefficient, the addition of ADR 1484 included | |
| T8 | T1 to T5 together, with the switch alive | are they needed at all? |
| R1 | nothing, `relax_nut` 0.2 | does relaxation help? |
| R2 | nothing, `destruction` `lagged` | is the exact derivative needed? |
| E1 | nothing, but a fixed cell is freed only below y+ 4.5 | would a hysteresis end it? |

Cell c is the one that C0 finds.

### Reading, fixed now

1. *The cell*: the one that holds the largest change of the eddy viscosity most often in the last 400 iterations of C0, and its share.
2. *The term*: every single hold among S, S1, S2 and T1 to T7 that converges names its term. If several do, all are named.
3. *The equation*: K1 and K2 as in ADR 1476: if both converge, the coupling of the two is needed.
4. *Is there a solution*: the settled y+ of cell c in S1 and S2. Above 5 in S1 and at or below 5 in S2: neither state of the switch is a solution next to this flow, and no relaxation can cure it. If one of them is consistent with its own state, a solution exists and the iteration does not find it.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| G0 | the stall | C0 | does not converge; largest `res_nut` of the last 400 iterations above 1e-6 | acceptance; the case's target | 0.22 | 2e5 | solution verification |
| G1 | the cell | share of one cell in the last 400 iterations of C0 | 0.5 or more | ADR 1476, G1 | 1 | 2 | solution verification |
| G2 | the term | single holds that converge | one or more | acceptance; ADR 1476, G1 | S, S1, S2 | exact | solution verification |
| G3 | negative control | N1 | does not converge | the reading: if it converges, cell c is not the cause | cycles | exact | solution verification |
| G4 | the stored state | the first 8 values of `res_nut` after S is restored against the base run going on | equal bit for bit | tolerances.md, "Bit-identity" | equal | exact | code verification |
| G5 | without the probe | the heavy test on the unchanged product: 2400 iterations; the same cell c, its share in the last 400, and its y+ on both sides of 5 | same cell; 0.5; both sides | as G1 | met | exact | solution verification |
| X1 | report | the other runs, the settled y+ of S1 and S2, R1, R2 and E1 | reported | the reading | above 5 in S1, below in S2 | none (reported) | solution verification |
| X2 | report | the case with `turbulence.sa.wall_mode = "auto_sa_law"`, which has no switch, from the uniform start, at most 8000 iterations | reported | a way out that a user has today | converges | none (reported) | solution verification |
| F1 | the step in the model | a channel with a fixed flow, two runs whose wall y+ is 5 (1 - 1e-6) and 5 (1 + 1e-6): relative difference of the settled nuTilde of the wall cell | 0.1 or more | the negative form of F2 (tolerances.md, "A negative control states its limit the other way round"), 1000 times its limit | above 0.5 | 5 | code verification |
| F2 | control | the same pair around y+ 4.5 and around 5.5 | 1e-4 or less | nuTilde follows y+ to a power of a few, so a change of 2e-6 gives about 1e-5; tolerances.md, "Agreement with a closed form", weakened to it | 1e-5 | 10 | code verification |
| F3 | the fixed value | nuTilde of the wall cell above 5 against the inverse of nut/nu = dy+/du+ - 1 | 1e-6 relative | tolerances.md, "Agreement with a closed form"; the row is held by a factor of 1e8 | 1e-7 | 10 | code verification |
| D1 | defaults | diff of `crates/*/src` and of every existing test, golden and mutation patch against the base | empty | rule 3 | empty | exact | unchanged default output |
| Q1 | rule 7 | fmt of the new files, clippy `-D warnings` of `rcfd-turb` and `rcfd-api`, `docs_site`, every mutation patch applies, `process_report.py --check` | pass, but for a generated file that is not current | rule 7 | met | exact | code verification |

**Tests.** `crates/rcfd-turb/tests/sa_wall_switch_f1396.rs`: F1 to F3, fast. `crates/rcfd-api/tests/sa_wall_switch_aerofoil_f1396.rs`: G5 and X2, ignored heavy records that need `F1396_MESH_DIR`.

F1's channel is the one of ADR 1484's C9 with a linear velocity profile, no convection, nuTilde fixed at 50 nu on the far side, `newton`, run until the change is below 1e-10 or 5000 sweeps; a run that does not get there fails the test.

**Mutations.** V1 (committed): the switch acts at 2 `fix_y_plus`; F1 must fail. V2: the fixed value times 1.01; F3 must fail.

**Where.** Everything runs in one hosted job on `windows-latest` (the system of the records of ADR 0760 and 1484), from a gate branch that is deleted afterwards. Estimate: 1.5 job hours (0.15 s an iteration and about 35000 iterations in four processes, one thread each, after a release build).

**Decision rule.** Done if G0 to G5, F1 to F3, D1 and Q1 hold and V1 and V2 are caught. Partial otherwise. A missed limit stays, as a known miss. The hypothesis does not enter: if another term is named, the item is done all the same.

**No repair here.** A repair would change where a wall cell is fixed. As an opt-in it needs a case key and so an edit of the schema golden, and it needs a choice between a hysteresis, whose answer depends on the path, and a continuous passage, which changes the converged solution in every cell near y+ 5. That is not small. It is proposed as a follow-up; E1 is made to inform it.

**Not covered.** Other angles, meshes and models. The cycles of `lagged`. Whether the lift that ADR 0760 records at 15 degrees should count as converged. The accuracy of either state of the switch.

## Amendment 1 (2026-12-24, before the corrected run of F1 to F3)

The hosted run 51634006371 gave G0 to G5, X1 and X2 (addendum 1) and a defective set-up of the channel of F1 to F3. In every one of its runs nuTilde grew to about 1e8 nu. F2 missed its limit (3.7e-4 around y+ 4.5) and F3 too; F1 met its limit (0.101), but on a state that means nothing, and the failures of V1 and V2 rest on the same state.

The likely cause is the far side. The linear profile keeps the full shear over the whole height, for which the model wants nuTilde of the order of S kappa^2 d^2, about 2000 nu there. The registered value of 50 nu forces a steep fall in the last cell. There the explicit cb2 term sees the gradient, while the diffusivity of the boundary face is formed with the small fixed value and lets little out. The runs counted as settled because the change is measured on the eddy viscosity, which the model caps at 1e5 nu.

The corrected set-up, with every limit unchanged:

1. The far side has a zero gradient of nuTilde, as in ADR 1484's C9.
2. A run has settled when the largest relative change of **nuTilde** in one sweep is below 1e-10, within 5000 sweeps. The largest nuTilde must lie below 1e5 nu.

The old set-up stays as the ignored record `first_set_up_known_miss`. V1 and V2 are judged again on the corrected tests.
