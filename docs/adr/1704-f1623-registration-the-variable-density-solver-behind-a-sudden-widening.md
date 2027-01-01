# ADR 1704: F-1623 registration: the variable-density solver behind a sudden widening

Status: **DIAGNOSED AND REGISTERED 2026-12-28, before any code of F-1623.** Amendment 1 (the answers, the moving mesh, what a miss of W7
means) is of the same day, before any code as well. **PARTIAL:** W6 is missed (addendum 2); every other check holds (addendum 3). As the default `kept`
is not fit (addendum 4).

There is no brief file: the lead gave the task as a message. Rules: [agent-rules.md](../process/agent-rules.md), version 10. Read: `varden.rs`,
`simple.rs`, `convection.rs`, ADR 0005, ADR 0042.

Size (agent): done; 0; 0; 0; 120000

## The case

Air at 40 m/s through a duct of 2 x 2 cells into one of 6 x 6 cells (232 cells of 1 cm, first-order upwind, slip walls, fixed pressure at the outlet).
With `fluid.density = "ideal_gas"` the steady run diverges within some ten iterations, with constant density it stays bounded. At viscosity 0.006 and
above the gas run is bounded too, at 0.0018 and below it is not.

## Cause

The **momentum equation** goes first, and it is not the gas. `mode = "low_mach"` at one temperature, where the density is the same everywhere, diverges
in the same way. So do SIMPLE and SIMPLEC, every density scheme, `relax_density` 0.1 and 0.5, `energy.relax` 0.1, `alpha_u` 0.3 and 0.5, `alpha_p` 0.1
to 0.7, linear solvers converged to 1e-10, walls with friction, a stagnation inlet, and a start from rest.

One set-up holds today: `algorithm = "simple"`, `convection = "upwind"` and `h_operator = "previous_iterate"` stayed bounded for 1000 iterations in all
six gas runs (open, narrow, the two other outlets, friction, rest) and for 2000 in the `low_mach` run. SIMPLEC with it diverges after 31 to 168 iterations, and
`linear_upwind` with it in the first ten.

In a cell, upwind convection puts the outflow on the diagonal. Two terms take it off again, and then only viscosity is left (2e-4 of the largest diagonal
at the viscosity of air). The predictor divides the pressure force by that and throws the cell to 1e4 m/s and more.

1. **Flow that comes back in through the outlet.** With a zero-gradient velocity, `convection` puts `phi_b < 0` on the diagonal. ADR 0042 found this for
   constant density and moved the term to the right-hand side (`lag_boundary_inflow`, in `simple.rs` and `coupled.rs`). It listed the variable-density
   kernel as not examined. `varden.rs` does not call it.
2. **Net outflow of a cell that is not yet balanced.** `varden.rs` subtracts `div(m) u` on the diagonal (ADR 0005), `simple.rs` does not. In the cells
   behind the step a uniform start has outflow and no inflow, so outflow minus `div(m)` is zero. With `linear_upwind`, the default scheme, the first
   iteration then gives 6e4 m/s, also when the outlet takes nothing back.

### Evidence from the program

Runs of an existing build, 300 or 1000 iterations. "Open": the case above. "Narrow": the same widening with an outlet of 2 x 2 cells, which takes nothing
back once the flow is set up.

| Set-up | Constant density | `low_mach` | ideal gas |
|---|---|---|---|
| open, upwind, SIMPLE and SIMPLEC, slip and friction | bounded | diverges | diverges |
| open, 24 cells longer, or an outlet of 4 x 4 cells | bounded | diverges | diverges |
| narrow, upwind, SIMPLE and SIMPLEC, slip and friction | bounded | bounded | bounded |
| open and narrow, `linear_upwind` | bounded | diverges | diverges |
| `pimple`, open, upwind, steps 1e-5 to 1e-2 s | bounded (to 1e-3) | bounded | bounded |
| `pimple`, open, upwind, step 0.1 s | not run | diverges | diverges |
| `pimple`, open, `linear_upwind`, steps 1e-4 and 1e-3 s | not run | not run | bounded |
| `pimple`, open, `linear_upwind`, step 1e-2 s | not run | not run | diverges |

In time the accumulation fills the diagonal. A step of 1e-2 s is a Courant number of 40, so runs that resolve a valve or a port are not affected.

### Evidence term by term

A copy of the iteration in a script, for this mesh, in which single terms can be switched. It gives the program's velocity maximum of the first two
iterations to 0.2 percent (84.219 and 139.31 against 84.218 and 139.08 m/s; first iteration with `linear_upwind` 59631 against 59632 m/s). Later iterates differ, because the growing ones amplify
the difference of the linear solvers.

| Changed in the copy | open, upwind | open, `linear_upwind` | narrow, `linear_upwind` |
|---|---|---|---|
| nothing | diverges | diverges | diverges |
| energy equation only, term 1 | diverges | not run | not run |
| `div(m) u` left out | diverges | diverges | bounded |
| term 1 to the right-hand side | bounded | diverges | diverges |
| term 2 to the right-hand side where it weakens the diagonal | diverges | diverges | bounded |
| both | **bounded** | **bounded** | **bounded** |

Each entry holds for `low_mach` and ideal gas, SIMPLE and SIMPLEC. "Bounded" is not "settled": like constant density, the flow keeps moving by some m/s
between iterations. Whether it has a steady state was not examined.

### What it is not

* A turbulence model was not run: the case checker refuses one with variable density. Judging by the viscosity, an eddy viscosity above 100 to 330 times
  that of air in the cells concerned would hide the fault. The equations of a model that is coupled later have the same two terms.
* From rest with 375 Pa between the start and the outlet, both solvers run away (constant density reaches 8e4 m/s in 300 iterations). With both terms
  changed the gas run still does. That is the start, not this fault. From rest at the pressure of the outlet the repair holds.
* A second, smaller fault, found on the way: the pressure equation takes the old upwind pressure by the sign of the predicted flux, but its matrix takes
  it by the sign of the previous flux. Where the two differ, the corrected flux does not close (the worst cell keeps 1e-3 to 9e-2 m/s times the
  largest face, up to 0.2 percent of the inlet speed, in the gas runs, and 1e-9 with one sign). It is not the cause: with one sign the case still diverges. It is not part of this item.

## Decision proposed

It is a fault of the kernel, not a set-up. Relaxation does not help, and the one set-up that holds is first order.

**D1.** One switch, `VdSettings::keep_diagonal`, case key `fluid.convective_diagonal = "net" | "kept"`. With `kept`, the momentum and the energy equation
take to the right-hand side, with the previous value, (a) the inflow through zero-gradient boundary faces, by the existing `lag_boundary_inflow`, and
(b) `div(m)` of cells where it is positive. Where it is negative it strengthens the diagonal and stays. Steady and in time.

**D2.** Default `net`, bit-identical. The repair changes results that exist: in the copy at viscosity 0.018, where both converge, the pressure extremes move by 5 Pa
of a range of 207 Pa from (a), and by 0.002 Pa from (b). The first is a segregated solver whose fixed point depends on the diagonal; which part of
it does so was not separated.

**D3.** The message of a diverged variable-density run now says to lower the relaxation factors. If flow comes in through a zero-gradient face, or the
convection is second order, it also names the key. No result changes.

Not proposed: leaving out `div(m) u` as `simple.rs` does. In a gas run the corrected flux does not close exactly, so that would leave a false source.

## Checks

`crates/rcfd-api/tests/sudden_widening_f1623.rs`, on a mesh written by the test. Hosted runs only.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| W1 | open, `kept`: ideal gas and `low_mach`, SIMPLE and SIMPLEC, `upwind` and `linear_upwind`, 300 iterations: largest speed of the last 50 | at most 60 m/s | inlet speed 40 m/s, 1.5 times | 46 | 1.3 | code verification |
| W2 | W1 with friction at the walls | at most 60 m/s | as W1 | 46 | 1.3 | code verification |
| W3 | narrow, `linear_upwind`, `kept`, gas | at most 60 m/s | as W1 | 41 | 1.4 | code verification |
| W4 | W1 without the key | every run diverges | this record | as stated | exact | code verification |
| W5 | W1, gas: temperature of the last 50 iterations | 297 to 303 K | total temperature 300.8 K at the inlet | 299.8 to 300.7 | 3 | code verification |
| W6 | viscosity 0.018, open, `kept` against `net`, both converged: pressure extremes | at most 5 percent of the range | this record | 2.5 percent | 2 | code verification |
| W7 | `pimple`, step 0.1 s, `upwind`, 50 steps, `kept` | at most 60 m/s | as W1 | not known | - | code verification |
| W8 | `net` against a case without the key; the hashes of `varden_ideal_hash.rs` | same bits | D2 | equal | exact | code verification |
| W9 | the message of W4 names the key | exact | D3 | as stated | exact | code verification |

Committed mutations: (a) left out, W1 must fail; (b) left out, W3 must fail.

Done if every row holds. W7 has no estimate, a miss there is reported and does not stop the item.

## Open points for the lead

1. The default stays `net` by the rule that present results keep their bits. The default case (steady, `linear_upwind`) then still diverges here. Recommended:
   accept now, and decide the default separately, with a count of the hashes that move.
2. The sign of the old upwind pressure: recommended as an item of its own.

## Amendment 1 (2026-12-28, before any code)

The lead's answers: the default stays `net`; what `kept` as a default would move is counted here and nothing of it is changed; the sign of the old
upwind pressure is F-1624 (ADR 1705). The branch starts from the state of batch 41, which holds the moving mesh of ADR 1663 and the inlet values of
ADR 1671. The diagnosis above was made with a build that has the moving mesh and not the inlet values; the lines of the two terms are the same.

**A moving mesh.** There `div(m)` is the sum of the fluxes through the moving faces, `-(rho1 V1 - rho0 V0)/dt`, and the old level enters with its old
volume. In a step in time `div(m)` is therefore not an error that goes to zero: it is positive in a cell that shrinks or loses gas. `kept` moves it to
the right-hand side with the value of the previous inner iteration. The equation that the inner iterations converge to is the same, volume change
included, and so are the sums of mass and energy; only the way there differs. A flow that is even gives `div(m) u` on both sides, so it stays even at
every inner iteration. A wall that follows the mesh has no flux through it, so (a) does not touch it. A mass flow or a stagnation inlet
prescribes its velocity and enthalpy, so (a) does not touch those either.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| M1 | even flow through a box whose inner points move for 10 steps (check U1 of ADR 1663) with `kept`, both modes; the test also shows that some cell has `div(m) > 0` | 1e-12, the limit of U1 | ADR 1663 | 1e-14, the estimate of U1 | 100 | code verification |

**W7.** If it is missed, the test does not get another limit. The result names the largest of the steps 1e-2, 3e-2 and 1e-1 s that holds, the row counts as
missed and the item as partial.

**D3, the words.** The message says that the key may help and when: gas came in through a boundary with zero-gradient velocity while its speed was
still below that of sound, or the convection scheme is above first order. It does not promise a cure. With `kept` it does not name the key.

## Addendum 1: the code, and what `kept` as the default would move (2026-12-28)

**Built** as registered: `VdSettings::keep_diagonal`, the key, the message, the tests `sudden_widening_f1623.rs` (W1 to W9) and `widening_moving_f1623.rs`
(M1), two planted faults. A case with constant density refuses the key like the other keys of the gas. The feature registry holds no conditions for those, so no
row and no pinned count changes. No existing test, golden or patch was edited. **No test has run**; the results follow with the pull request.

**Stored hashes that `kept` as the default can move**, counted by reading. All other tests that compare bits make both sides in the same run.

| Test | Rows with a state of the variable-density solver | Expected |
|---|---|---|
| `varden_ideal_hash.rs` | 1 | moves: a steady nozzle whose start does not balance the mass |
| `end_time_landing_w48k.rs` | 4 (`variable_density-E`, `-T`, `-J`, `-N`) | move: a heated closed box, its cells near the walls lose gas in every step |
| `end_time_snap_w48z.rs` | 2 (`s1-variable_density-state`, `-monitor-y`) | move: the same box; the third row holds times only |

That is 7 values in 3 tests. `baseline_hashes.rs` has no variable-density case. The two files `w48` are compared on Windows only.

**Tests with limits.** 14 test files are about this solver (`varden_*` without the hash above, `variable_density`, `transient_variable_density`, `real_gas`,
the two `vd_*_f1504`), with 58 tests. All of them would run through other iterates. How many leave their limits cannot be read from the text. It needs one
hosted run of these files with the default changed, which is open.

## Addendum 2: results of the hosted run, and why W6 is missed (2026-12-28)

Hosted Windows run 52195160951 on the code of this record and of ADR 1705. **W6 is missed.** The other rows hold.

| Row | Result | Limit |
|---|---|---|
| W1, W2, W3 | largest speed 47.8, 49.6 and 40.5 m/s, no run diverges | 60 m/s |
| W4, W9 | all 8 runs diverge after 7 to 17 iterations, and the message names the key | as stated |
| W5 | 299.50 to 300.78 K | 297 to 303 K |
| **W6** | **the extremes move by 9.57 percent of the range: missed** | 5 percent |
| W7 | 40.1, 40.1 and 40.8 m/s at steps of 1e-2, 3e-2 and 1e-1 s | 60 m/s |
| W8, `varden_ideal_hash.rs` | same bits | same bits |
| M1 | 5.6e-14 (`compressible`), 3.3e-15 (`low_mach`) | 1e-12 |

The limit of W6 stays. In that run `net` also ended at the limit of 600 iterations without meeting its targets, so the row did not have the converged pair it
asks for.

**Cause.** Measured with local runs of a scratch build with switches in the face fluxes. They were made to find the cause and **were not registered before**;
none of them counts as a check. Residual targets 1e-11. Range of the pressure in Pa, 1 cm cells, viscosity 0.018, `compressible`:

| | `net` | `kept` | moves by | `kept`, old diagonal in the face fluxes |
|---|---|---|---|---|
| SIMPLE | 205.98 | 202.94 | 1.0 percent | 205.98, both extremes equal to `net` in all printed digits |
| SIMPLEC (the case of W6) | 143.68 | 119.10 | 9.6 percent | 119.10 |
| SIMPLEC with the outlet term below | 185.13 | 182.87 | 0.9 percent | 185.13, equal to `net` with that term |

"Moves by" is the largest move of one extreme over the range of `net`, as in W6. `low_mach` gives the same picture.

* Not the convergence: 9.6 percent stays with tight targets.
* About 1 percent is the pressure term of the face fluxes, `rAU = V / a_P`. `kept` changes `a_P` in the cells beside the outlet where gas comes in. With the
  old `a_P` in this term alone, the result is that of `net`.
* The rest is a fault that the solver had before: that of [ADR 0102](0102-wave41b-simplec-boundary-compensation-forward-vent.md). With SIMPLEC the flux
  of a fixed-pressure face carries `rAtU = V / (a_P - sum|a_nb|)`, where the inner faces and the cell carry `rAU`. Nothing takes the difference out at the
  boundary. So SIMPLEC converges to another flow than SIMPLE, and that flow depends strongly on `a_P`. The constant-density solver has the key
  `solver.simplec_boundary_compensation` for it; the variable-density solver refuses that key.

**Finer cells.** Mean pressure at the inlet in Pa, `low_mach`. The extremes are no measure here: the largest and smallest pressure do not settle with the
cells (range 206, 452, 373 and 484 Pa for SIMPLE).

| Cells | SIMPLE `net` / `kept` | SIMPLEC `net` / `kept` | SIMPLEC with the outlet term, `net` / `kept` |
|---|---|---|---|
| 1 cm | 45.25 / 43.38 | 13.65 / 7.72 | 35.13 / 33.77 |
| 1/2 cm | not converged | 39.03 / 39.03 | 82.81 / 80.51 |
| 1/3 cm | 71.93 / 71.96 | 60.15 / 60.20 | 61.55 / 61.58 |
| 1/4 cm | 87.71 / 87.73 | 76.53 / 76.57 | 77.32 / 77.34 |

At 1/3 and 1/4 cm `net` and `kept` differ by less than 0.1 percent. At 1/2 cm the state reached depends on the path, and other tolerances gave another one, so
that row shows no order. The mean pressure itself has not settled at 1/4 cm. At 1 cm `net` is nearer to the finer cells than `kept`, but the outlet term
brings SIMPLEC nearer by four times as much.

**The old diagonal in the face fluxes, while the momentum equation takes the new one**, is not a repair by itself. In the runs of W1 to W3 it diverges, because at
the viscosity of air the old diagonal goes to zero or below it. With a floor of 0.3 or 0.5 times the new diagonal all those runs stay below 60 m/s, with 0.1
six of the 18 do not. In the case of W6 the smallest ratio is 0.308 (SIMPLE), just above such a floor, so a stronger backflow would move converged results all the same. The
floor would be a tuned number without a reason behind it.

## Amendment 2 (proposed 2026-12-28; accepted by the lead the same day as part of this item, before any code of it)

**D4.** The variable-density solver takes the existing key `solver.simplec_boundary_compensation` with `simplec`, as the constant-density solver does. Default
`false`, bit-identical. `kept` stays as it is.

The estimates of W10 to W12 were measured before with the scratch build of addendum 2. **These three rows confirm measured numbers; they predict nothing.**

| Id | Check | Limit | Estimate |
|---|---|---|---|
| W10 | W6 with SIMPLE, targets 1e-9, both runs converged | 5 percent | 1.0 percent, measured |
| W11 | W6 with SIMPLEC and the key in both runs, both converged | 5 percent | 0.9 percent, measured |
| W12 | the SIMPLEC runs of W1 to W3 with `kept` and the key | 60 m/s | 50 m/s, measured |
| W13 | SIMPLE against SIMPLEC with the key, same `alpha_u`, both converged: pressure extremes | 1e-3 of the range | equal at the fixed point |
| W14 | the key `false` against a case without it | same bits | equal |

W6 stays on record as missed, for both reasons of addendum 2, and its test is ignored with its limit intact. The item is **partial**.

Set-ups, fixed before the run: `compressible`, `upwind`, viscosity 0.018 and at most 4000 iterations in W10, W11 and W13. W13 runs both algorithms with
`alpha_u = 0.7` and with `fluid.pressure_upwind = "flux"`, because the default takes the sign of a flux that is not the same in the two algorithms. "Converged"
means that the program says so. Committed mutation: the outlet term left out; W13 must fail.

**The words.** Where a steady `simplec` run with a face of fixed pressure diverges without the key, the message says in one sentence that `simplec`
settles to another flow there without it. The documentation of `fluid.convective_diagonal` says the same. Neither promises a cure.

None of the pressures in addendum 2 is accurate. The state at 1/2 cm depends on the path, and the mean pressure at the inlet still changes by a quarter between
1/3 and 1/4 cm. The numbers compare the variants on one mesh and say nothing about the true pressure.

## Addendum 3: results of amendment 2 (2026-12-28)

Hosted Windows run 52202451619. **W10 to W14 hold**, and W1 to W5, W7 to W9 and M1 hold again. W6 is ignored as the known miss.

**W13, the only row that predicts something new.** SIMPLE and SIMPLEC with the outlet term settle to the same extremes within 8.5e-5 of the range, limit 1e-3:

| | Smallest | Largest |
|---|---|---|
| SIMPLE | 101180.573 Pa | 101386.549 Pa |
| SIMPLEC with the key | 101180.556 Pa | 101386.550 Pa |

The prediction was "equal at the fixed point". The 0.02 Pa left at the smallest pressure were not looked into. The targets of 1e-9 and the upwind density, which still
goes by the sign of a flux that differs between the two algorithms (ADR 1705 D3), are both possible.

| Row | Result | Limit |
|---|---|---|
| W10 (confirms) | 1.00 percent | 5 percent |
| W11 (confirms) | 0.87 percent | 5 percent |
| W12 (confirms) | largest speed 49.2 m/s in 9 runs, none diverges | 60 m/s |
| W14 | `false`: same bits; `true` changes the result; refused with `pimple` | as stated |

**Not covered by a test:** the outlet term together with gravity. The committed mutations have not run yet.

### For the lead: roadmap entries

Proposed status: partial.

> ADR 1704, 2026-12-28, partial: the variable-density solver gets through a sudden widening at the viscosity of air with fluid.convective_diagonal = "kept", and with solver.simplec_boundary_compensation simplec settles where simple does; a run in time whose steps the key holds back says so. Off by default.

> Gap: With simplec and without solver.simplec_boundary_compensation a converged result moves by 9.6 percent of the pressure range between "net" and "kept" on 1 cm cells, against 5 percent registered (W6). The committed mutations have not run yet.

## Addendum 4: `kept` as the default, counted (2026-12-28)

Hosted Windows run 52205572911: the code with `kept` as the default, `solver.simplec_boundary_compensation` still `false`, and the 17 test files of addendum 1.
45 of the 58 tests with limits ran; the other 13 are ignored on main as well. **Six tests fail.** All six pass in the last green full gate of main,
52078297273, so none is a known failure.

| Test | With `kept` | Limit |
|---|---|---|
| `varden_transient` `t6_couette_viscous_heating_compressible` | profile error 23.6 percent, heat flow at the bottom 0.36 of the exact one | 1 percent |
| `varden_transient` `t6_couette_viscous_heating_low_mach` | 23.7 percent, 0.36 | 1 percent |
| `transient_variable_density` `couette_viscous_heating_from_a_case_file_...` | 23.6 percent (`compressible`; the test stops there) | 1 percent |
| `varden_ideal_hash`, `end_time_landing_w48k`, `end_time_snap_w48z` | 6 stored hashes move: 1, 3 and 2 | same bits |

Three tests leave a physical limit and three move bits. Addendum 1 expected 7 hashes. The test does not
compare the seventh, `variable_density-T`, because the last step is absorbed there; whether `kept` moves it is not known.

**Cause of the 23.6 percent.** Not a small shift but a result that lags in time. The gas enters this channel through ends with zero-gradient temperature, at a flow
Courant number of 5e4. `kept` takes the temperature of that gas from the previous inner iteration, so a cell gets rid of its old value only after about as
many inner iterations as its Courant number. The test allows 40. Local runs of the case file on the present code, made for the cause and not registered, largest
temperature above the wall (exact: 0.8648 K):

| Diagonal | Step | Inner iterations | End time | Result |
|---|---|---|---|---|
| `net` | 0.5 s | 40 | 20 s | 0.8654 K |
| `kept` | 0.5 s | 40 | 20 s | 0.1002 K |
| `kept` | 0.5 s | 400 | 20 s | 0.4349 K |
| `kept` | 0.05 s | 40 | 20 s | 0.4349 K |
| `kept` | 0.5 s | 1000 | 20 s | 0.6951 K |
| `kept` | 0.005 s | 40 | 20 s | 0.8638 K |
| `kept` | 0.5 s | 1000 | 100 s | 0.8647 K |

The steady state is the right one; the way there is too slow. The runs end with exit status 0 and no warning, and the change between two inner iterations
is small although the step has not converged.

**Corrections.** Amendment 1 says that `kept` solves the same converged equation in time. That holds only when the inner iterations converge. W7 shows that a
long step stays bounded, and **not that it is right in time**. The documentation of the key now says both.

**Recommendation:** the default stays `net`.

## Addendum 5: which of the numbers of addendum 4 is what (2026-12-28)

"23.6 percent" and "0.1002 K" are two quantities of the same wrong run.

* The tests give the **largest departure of any cell from the exact profile, over the scale** `mu U^2 / (2 k) = 3.4615 K`. The exact profile rises by at most a
  quarter of that scale, so 23.6 percent of the scale is 0.82 K. That is 95 percent of the largest exact rise.
* The table gives the **largest temperature rise above the wall** in the channel at the end: 0.1002 K where 0.8648 K is exact. It is 12 percent of the right value.

## Amendment 3 (2026-12-28, before any code of it): a run in time with `kept` says when it lags

**What was measured first**, with local runs of the present code to choose the measure; not registered and no check. Largest temperature rise in the Couette case in K:

| Diagonal | Step | Courant number | Inner iterations | at 0.5 s | at 20 s |
|---|---|---|---|---|---|
| `net` | 0.005 s | 500 | 40 | 0.6464 | 0.8654 |
| `kept` | 0.005 s | 500 | 40 | **0.1775** | 0.8638 |
| `kept` | 0.005 s | 500 | 1000 | 0.6390 | |
| `kept` | 0.0005 s | 50 | 40 | 0.5589 | |
| `kept` | 0.0005 s | 50 | 400 | 0.6463 | |

So the run with steps of 0.005 s, whose end looked right in addendum 4, is wrong in time by a factor of 3.6. The lead asked for a check that it does **not**
warn. **That check would register a false statement**, so H2 below asks for the opposite, and H3 takes steps that are right in time.

**D5, the measure.** `kept` adds `d >= 0` to the diagonal of a cell and `d` times the value before to the right side. After an inner iteration the
equation without this part has the residual `d (x_new - x_before)`, exactly, with the coefficients of that iteration. Divided by the time term it is

`left = d |x_new - x_before| / (rho V c0)`, with `c0` the coefficient of the new level (`1 / dt` for Euler).

The rows of the equation without the held-back part sum to `rho V c0`, or more at a fixed value. With off-diagonals of one sign, as for upwind and diffusion, `left` is
therefore an upper bound of the change that part still keeps back. It is the change of one iteration times about the Courant number. It is taken for the
temperature and for the velocity, over the same references as the inner change (largest temperature, largest speed of sound).

**A step lags** when `left` of one of the two is above `fluid.inner_tolerance` and above 1 percent of the change of that quantity over the step.

**D6, the inner loop.** With `kept` the inner change that is compared with `fluid.inner_tolerance` is the larger of the present one and `left`. Without this the
loop can stop on a small change per iteration, and more inner iterations would not help. `net` is not touched.

**D7, where it is said.** Once at the first step that lags, as a `warning` event with `kind = "held_back"`: standard error, the record of the run, and the log and events of a
session. At the end, with the number of such steps: the `reason` and the field `held_back` of the `finish` event, the last line of `rcfd run`, the
report page, the status of a session, and the replies about a project run. The sentence has the number of steps, the largest change left with its
quantity and step, what to do (more `fluid.inner_iterations` or a shorter `solver.dt`), and that the values in time are not to be used until it is
gone. Exit code and state stay.

`crates/rcfd-api/tests/kept_in_time_f1623.rs`, the Couette case of `transient_variable_density.rs`, `compressible`:

| Id | Check | Limit | Estimate |
|---|---|---|---|
| H1 | `kept`, 40 inner iterations, steps of 0.5 s, to 20 s | one warning event, at step 1; `reason`, `finish` and status have the number of steps, at least 10 | all or nearly all of 40 |
| H2 | `kept`, 40, 0.005 s, to 0.5 s | warns; the rise is below half of that with `net` | 0.27, measured |
| H3 | `kept`, 40, 5e-5 s, to 0.02 s, and 400, 5e-4 s, to 0.1 s | no warning; the rise within 0.5 percent of `net` | 0.02 percent, measured |
| H4 | `net`, 40, 0.5 s | no warning, no field; the stored hashes keep their bits | equal |
| H5 | H1 in a session of the service | one warning event, and the status has the field | as stated |
| H6 | `kept`, 400, 5e-4 s, to 0.1 s, `fluid.inner_tolerance = 1e-7` | the rise within 1 percent of `net` | 0.02 percent; without D6 the loop stops after one iteration |
| H7 | a project run with the field in its finish event: status, and notices of its values (`rcfd-workspace`) | both have the sentence | as stated |

Committed mutation: `d / (rho V c0)` left out of `left`; H6 must fail.

**Follow-up, named and not built.** `net` has a held-back part of its own in time: the under-relaxation, `(1 - alpha) / alpha` times the diagonal. The same
expression with that `d` costs one pass over the cells and would tell the same of every run in time, but its bound is far less sharp, because that diagonal
holds the neighbours as well. It needs its own item with its own limit.

## Addendum 6: the code of amendment 3 (2026-12-28)

Built as registered: `HeldBack` in `varden.rs`, `held_back.rs`, the tests `kept_in_time_f1623.rs` in `rcfd-api` (H1 to H6) and `rcfd-mcp` (H7), one planted
fault. The code was tried locally on the cases of H1 to H4 before the hosted run: it warned at step 1 in H1 (40 of 40 steps, 0.84 K left at most) and H2 (100 of
100), and said nothing in H3 and H4. For these rows the hosted run confirms; H5, H6 and H7 are new to it. The patches of F-1623 and F-1624 were made
again for the moved lines, with the same faults. No existing test, golden or patch of another item was edited.

## Results of hosted run 52220456106 (2026-12-28), Windows

H1 to H5 hold (H1 40 of 40 steps, H2 0.1775 against 0.6464 K, H3 4.0e-5 and 1.4e-5 against 5e-3), and so do W1 to W5, W7 to W14, S1 to S5, M1 and
the hash of `varden_ideal_hash`. The lead accepted H2 as a run that must warn, and D6. (Run 52217373903 before it stopped at the format check.)
**Two missed:**

* **H6: 1.33e-2, limit 1e-2.** D6 worked as registered, and is too weak. The tolerance is relative to 300 K, so 1e-7 lets 3e-5 K go in a step whose whole change
  is 1e-3 K: 3 percent. The estimate of 0.02 percent had been measured at a tolerance of 1e-10. **D5 excused it as well**, since a step whose rest is
  below the tolerance did not count.
* **H7:** the notice of the values is there, but such a notice keeps the first sentence of a message, at most 300 characters, and "not to be used" was in the second.

Local runs of that code, 400 inner iterations, steps of 5e-4 s, to 0.1 s; error of the rise against `net` at 1e-10. Nothing was said in any of them:

| `fluid.inner_tolerance` | 1e-5 | 1e-6 | 1e-7 | 1e-8 (default) | 1e-10 |
|---|---|---|---|---|---|
| `kept` | -88 % | -25 % | -1.33 % | -0.064 % | 0.001 % |
| `net` | -30 % | -8.6 % | -0.67 % | not run | 0 |

## Amendment 4 (2026-12-28, before its code is committed)

The limits of H1 to H7 stay, and so do their tests.

* **D5a.** A step lags when `left` of one of the two quantities is above 1 percent of the larger of its change over the step and `fluid.inner_tolerance` times its
  reference. The tolerance no longer excuses more than a hundredth of itself; that rest keeps a steady flow, whose change is nothing, from being reported for round-off.
* **D6a.** With `kept` the inner loop ends when D6 is met **and** the step does not lag. It never ends earlier than with D6 alone.
* **D7a.** The message is one sentence. What it means for the values comes first and what to do stands within the first 300 characters.

| Id | Check | Limit | Estimate |
|---|---|---|---|
| H8 | `kept`, 40, 5e-4 s, to 0.1 s, `fluid.inner_tolerance = 1e-5` | warns | silent before |
| H9 | `kept`, 400, 5e-4 s, to 0.05 s, 1e-8, without viscous heating: the start is the steady state | no warning | none |

Tried locally before this was written (a trial of D5a with the loop ending on D5a alone): H6 0.31 percent, H1, H2 and H3 as before, H9 silent. That loop made the default
tolerance worse, 0.31 for 0.064 percent, hence the "and" in D6a. The mutation of amendment 3 stays.

`net` at a loose tolerance is wrong in time without a word too (table). That is the follow-up named in amendment 3, now with numbers.

## Addendum 7: the code of amendment 4 (2026-12-28)

Built as registered; the tests of H1 to H7 are unchanged. Local runs of the program, no hosted run yet: H6 0.31 percent (limit 1), H8 warns, H9 silent, H1 to H3 as
before; the default tolerance stays at 0.064 percent. With the planted fault H6 is off by 15 percent. With 1000 inner iterations and steps of 0.005 s, 672 steps lag up to 4 s
and still 672 up to 6 s: once the flow has settled no more are counted.

## Results of hosted run 52228373468 (2026-12-28), Windows: every check of amendments 3 and 4 holds

H1 to H9 are green, H6 at 3.06e-3 (limit 1e-2) as measured before, H7 with the whole sentence in the notice, and so are W1 to W5, W7 to W14, S1 to S5, M1 and the hash of
`varden_ideal_hash`. W6 stays the known miss (0.0957, limit 0.05), so F-1623 stays partial. No mutation patch has run; they run with the pull request.

## Addendum: the two keys and every other case (2026-12-31)

`fluid.convective_diagonal` and `fluid.pressure_upwind` ([ADR 1705](1705-f1624-registration-the-old-upwind-pressure-of-the-variable-density-solver.md)) were first added without `hash_omit_default` and `write_omit_default`. So the settings hash and the written text of every case changed, also of cases that do not use them. The hosted runs of batch 43 did not include the tests that would have shown it; run 52986924180 found it by chance, run 52992762614 the second half. Both keys now stay out of hash and text at their defaults, and the recorded values hold again unedited. `crates/rcfd-api/tests/default_hash_f1623.rs` holds hash and text of a case that says nothing, so that the next such key is caught at once.
