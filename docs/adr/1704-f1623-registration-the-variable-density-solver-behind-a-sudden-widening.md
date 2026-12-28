# ADR 1704: F-1623 registration: the variable-density solver behind a sudden widening

Status: **DIAGNOSED AND REGISTERED 2026-12-28, before any code of F-1623.** Amendment 1 (the answers, the moving mesh, what a miss of W7
means) is of the same day, before any code as well. Results go in an addendum at the end.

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
