# ADR 1841: F-1785 registration: mass of single cells left open by `pressure_upwind = "predicted"`

- Status: registered 2027-01-01, before any measurement of F-1785
- Item: F-1785
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Brief: `docs/adr/briefs/f1785-mass-of-single-cells.md` ([the brief](briefs/f1785-mass-of-single-cells.md))
- Branch `f1778-two-answers`, with F-1778

Size (agent): small; measurements, no code that ships

## What is known

In compressible mode the default `predicted` lets a run settle with mass open between two neighbouring cells; the total balances ([ADR 1705](1705-f1624-registration-the-old-upwind-pressure-of-the-variable-density-solver.md)). Since then, from [ADR 1834](1834-f1778-registration-two-settled-answers-of-one-step.md), so **not blind**:

| Case | `predicted` | `flux` | Effect on the result |
|---|---|---|---|
| closed box in time, turbulent: open mass of the worst cell over the largest face flux | 2.6e-4 | 4.1e-11 | friction 6.9e-4, heat 2.1e-4; with upwind 2.7e-3 and 4.0e-4 |
| widening, steady, laminar, 100 by 20: open mass over the flow | 1.9e-5 | 3.7e-14 | loss of total pressure 6.2e-6, heat 5.0e-6 |

The passes of a step and the iterations of the steady run were about the same. Nothing was measured above a Mach number of about 0.15 at the inlet.

## Can `predicted` be made to close?

Read in the code: only by turning it into `flux`. The pressure equation has the term `phi_d (p_up - p_up_old)`. The mass closes if both pressures are of the same cell. The matrix takes its cell by the sign of `phi_d`, which is what `flux` does for the old pressure too. The other way is to let the matrix take the cell by the predicted flux. Where the signs differ, that is a downwind cell, its coefficient gets the wrong sign, and the matrix loses what keeps its solution bounded. So there is no third value to build. The question for the maintainer is the default alone.

## Measurements

A run-only branch; nothing that ships. Boxes only. Every row with `predicted` and `flux`.

| Row | Measured | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| M1 | Laminar channel, 60 by 20 cells, 0.3 by 0.1 m, viscosity 0.02 Pa s, steady, inlet at Mach 0.1, 0.5 and 0.8 with fixed outlet pressure, and at 1.5 and 2.5 with everything fixed at the inlet and nothing at the outlet: open mass of the worst cell over the largest face flux, with `flux`, in runs that converged | 1e-8 | D1 of ADR 1834 | 1e-11 | 1000 | code verification |
| M2 | Shock tube, 200 cells, pressure 10 to 1 and density 8 to 1, 100 steps at a flow Courant number of at most 0.5, inner tolerance 1e-11: the same in steps that settled | 1e-8 | D1 of ADR 1834 | 1e-10 | 100 | code verification |
| M3 | Runs of M1 and steps of M2 that settle with `predicted` and not with `flux` | none | a default must not lose a run | none | exact | code verification |
| M4 | Iterations of M1 and passes of M2: `flux` over `predicted` | at most 1.2 | this record: a fifth more time is the most I would propose as a default | 1.0 | 1.2 | code verification |
| M5 | M1 and M2: how far pressure, speed and temperature move, over the largest; in M1 also pressure loss and wall heat | reported | | 1e-5 to 1e-3, most where the flow turns round | - | solution verification |
| M6 | The widening of row D10 of ADR 1834 again, laminar and with the model, 100 by 20 and 200 by 40 cells: loss of total pressure, wall heat, gas that flows back | reported | | below 1e-4 | - | solution verification |
| M7 | The committed tests of the variable-density solver, with the default turned to `flux` on the run-only branch: every test that fails, with its numbers | reported | | only tests of bits and of the defaults | - | code verification |

M6 differs from D10, where four of eight runs diverged: `convective_diagonal = "kept"`, which ADR 1704 made for this kind of flow, and a start at 25 m/s in the whole duct instead of gas at rest. If it still diverges, the row has no second mesh and says so.

A run of M1 and M6 counts as converged when no cell's speed changes by more than 1e-9 m/s in an iteration, at most 6000 iterations.

## What each outcome means

M1 to M4 hold: `flux` costs nothing that was measured, and the maintainer is asked whether it becomes the default, with M5 to M7 as the price. M3 or M4 misses: the default stays, and the docs say where `flux` is to be used. M1 or M2 misses: a second leak, which comes first.

No default changes in this item.

## Amendment 1 (2027-01-01, before the hosted run): set-ups that run

Each set-up was tried small with the program on this machine. Two did not run, with either value, and are changed. What was seen on the way is given, since these rows are **no longer blind**.

- **M1.** Run to a steady state, at Mach 0.5 and above 35 of 36 tries of the channel diverged or did not settle, with SIMPLE and SIMPLEC, `net` and `kept`. The one that settled was at Mach 0.5 with SIMPLEC, `kept`, boundary compensation and `flux`; the same with `predicted` did not. So M1 runs **in time** now: 200 steps from the uniform stream, `alpha_u = 1`, steps of 4e-5, 2e-5, 1.5e-5, 8e-6 and 5e-6 s for Mach 0.1, 0.5, 0.8, 1.5 and 2.5, tolerance 1e-10, at most 400 passes. M3 counts steps, M4 passes. In tries of 40 steps both values took the same passes, and the worst cell was open by 3e-5, 1.4e-4, 0.02 and 0.1 m/s with `predicted` at Mach 0.5, 0.8, 1.5 and 2.5, and by at most 3e-8 m/s with `flux`. Pressure loss and heat are taken at the end.
- **M2.** Runs as registered, with steps of 8e-6 s. Both values give almost the same there.
- **M6.** With `kept` and SIMPLE the finer mesh still diverged. It converges with SIMPLEC, `alpha_u = 0.8`, `kept` and `solver.simplec_boundary_compensation = true`, laminar on the finer mesh and with the model on the coarser one; with the model on the finer mesh it was still settling after 2000 iterations. So M6 uses that, with at most 12000 iterations.
- **Steady runs near and above the speed of sound stay open.** That this solver does not reach them in so plain a channel is a finding of its own, with either value. It is not looked into here.

## Amendment 2 (2027-01-02): results of M1 to M6

Hosted run 53185557452. M7 is still to come.

**A deviation of mine:** M2 was registered with an inner tolerance of 1e-11 and ran with 1e-10.

| Row | Result | Limit | |
|---|---|---|---|
| M1, `flux`, Mach 0.1, 0.5, 0.8, 1.5, 2.5 | 3.6e-10, 1.4e-10, 1.2e-10, 9.9e-11, 9.1e-11; `predicted` 8.2e-5 to 6.8e-4 | 1e-8 | met |
| **M2**, shock tube, `flux` | **2.9e-5**; `predicted` 3.2e-5. Every step settled, in 9 passes | 1e-8 | **missed** |
| **M3**, steps that settle with `predicted` and not with `flux` | Mach 0.8: 1 step does not settle with `predicted`, 2 with `flux`, so at least one. Elsewhere `flux` is as good or better: 5 against 3 steps at Mach 1.5, 11 against 1 at 2.5, none at 0.1, 0.5 and in the tube | none | **missed** |
| M4, passes `flux` over `predicted` | 1.00, 1.00, 1.06, 0.92, 0.67; tube 1.00 | 1.2 | met |
| M5, largest difference of pressure, speed or temperature | 7e-8 at Mach 0.1 and 0.5, 4e-7 at 0.8, 1e-4 at 1.5, 1.3e-3 at 2.5; tube 4e-9 | reported | |
| M5, pressure loss; heat | at most 9.2e-5; 3.4e-4, both at Mach 2.5 | reported | |
| M6, laminar, both meshes | loss 2.4e-5 and 2.6e-5 apart, heat 3.3e-5 and 1.0e-6; 261 against 262 and 616 against 610 iterations | reported | |
| M6, model, 100 by 20 | loss 2.4e-5, heat 4.5e-6 apart; 576 against 578 iterations | reported | |
| M6, model, 200 by 40 | neither converged in 12000 iterations (last change 0.058 and 0.024 m/s), so there is **no second mesh with the model** | reported | open |

No gas flows back through the plane looked at, in any run of M6.

**M2 is a second leak, and by this record it comes first.** It is there with both values alike, so `pressure_upwind` is not its cause. The cause is not known. Reading one pass of the solver did not show it, and the run prints only the worst step, not which one it is. Three candidates: the first step from the jump, the tolerance of the pressure solve (1e-8 of its own start) in a step whose passes stop early, or the way the test forms the balance, although the same function gives 1e-10 in M1. To be measured next: the open mass step by step and by its cell, with an inner tolerance of 1e-10, 1e-11 and 1e-12 and a pressure tolerance of 1e-8 and 1e-12. That is not registered here; it needs its own rows before it runs.

**What follows.** `flux` is not proposed as the default: M2 and M3 missed. It stays the choice where the mass of single cells counts; the docs say so, and no longer that it closes every cell in every flow.

## Amendment 3 (2027-01-02), before the second half of M7 has ended: what fails with today's default

The half with `predicted`, today's default, of hosted run 53185557452 has ended. Its job is green whatever its tests do, so the counts are read from its log. Four tests fail there, for reasons that have nothing to do with the default:

| Test | Reason |
|---|---|
| `varden_sst_moving_f1585`, `t1_...` | known miss T1 of ADR 1774, a step does not settle |
| `mesh_list_f1509`, `w4_...` | expects the refusal of `k_omega_sst` on a moving mesh, which F-1585 lifts |
| `vd_moving_mesh_f1504`, `r1_what_stays_refused_says_so` | the same |
| `vd_sst_case_f1503`, `r_what_is_refused_says_so` | the same |

The last three rows are changed on the branch of F-1585. So M7 counts only what fails with `flux` and is not in this list, and T1 is compared by how far its step gets.

## Amendment 4 (2027-01-02): M7 with `flux`, not complete

The half with `flux` of hosted run 53185557452 was cancelled by its time limit after 5 hours 50 minutes. The tests of the gas solver and of its turbulence model ended; those of the cases did not.

| Part | With `predicted` | With `flux` |
|---|---|---|
| tests in `rcfd-fv` | none fails | one: `varden_ideal_hash`, `ideal_gas_nozzle_matches_registered_hash`. It compares bits, and was expected |
| tests in `rcfd-turb` | T1 | T1, and it stops at the same place: 2.4e-5 after 400 passes |
| tests in `rcfd-api` | the three of amendment 3 | **not known.** The job prints this part only when all of it has ended |

When the job was cancelled, the test program `field_units_f1435` was running. With `predicted` each of the first programs of this part, this one among them, took less than two minutes. So with `flux` a test there seems to run without end, or very slowly. Which test it is and why is not known, and that `flux` is the cause is likely but not shown. Its one case with a gas of variable density is a small heated box, closed on all sides, in compressible mode, three steps in time. That case is to be run with both values and a time limit before anything else of `flux` is measured.

**What follows.** M7 is reported as incomplete. `flux` stays an option and is not proposed as the default, as in amendment 2, now for one reason more.

## Amendment 5 (2027-01-02): amendment 4 suspected the wrong thing

`flux` does not hang. The small heated box was run on this machine with both values, in both sets of units of the test: each run ends in about a second, and the residuals printed for its last two steps are the same.

The fault was in the set-up of M7. It turned the default in the solver and in the schema, but `crates/rcfd-api/src/vd.rs` holds a list of default values of its own and refuses any other value when the density is constant. So in the build with `flux` every case of constant density was refused. The same refusal was seen here with the key set by hand. The test `u5_the_units_are_those_of_this_store_or_none` runs such a case while a second thread reads its store until a mark is set. A refused case ends in a panic before the mark is set, and the thread then never stops. This last step is read in the code; the test was not run again.

**What this changes.** The `rcfd-api` part of M7 with `flux` is not valid, whatever it would have printed. The parts in `rcfd-fv` and `rcfd-turb` do not go through that check and stand. The "one reason more" at the end of amendment 4 is withdrawn: `flux` is not proposed as the default because M2 and M3 missed, and for no other reason. A repeat has to turn the default in all three places, print the result of each file as it ends, and give each file a time limit.

**The `rcfd-api` part is not repeated** (the lead, 2027-01-02), since `flux` is not proposed as the default. Its result with `flux` is unknown, because the set-up was wrong. Whoever proposes `flux` as the default later runs it first, with the default turned in all three places: `VdSettings` in `crates/rcfd-fv/src/varden.rs`, the key in `crates/rcfd-api/src/schema.rs`, and `FLUID_DEFAULT_STRINGS` in `crates/rcfd-api/src/vd.rs`. The same holds for the other `fluid` keys in the two lists there.
