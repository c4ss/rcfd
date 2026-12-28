# ADR 1671: F-1588 registration: boundary values over time, from a table or an expression, in the compressible and the variable-density solver

Status: **REGISTERED 2026-12-27, written before any code of F-1588 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 10. Branch `boundary-values-over-time`. The brief is the lead's message of 2026-12-27; the
item stands in `rm20/scope-1661.py` and enters the roadmap with pull request 1521, which is not on main yet. Read at 6cfc9aefe.

Size (agent): done; 0; 0; 0; 250000

## The question

Acceptance of F-1588, shortened: pressure, total pressure, temperature, velocity and mass flow of a boundary can be an expression of x, y, z and t or a table over time, in both solvers. A pressure that rises evenly at the mouth of a closed volume gives the closed form of the
filling within 0.5 percent. A table with two points and the expression of the same line give equal bits. A periodic table repeats without a jump when that is asked for. A time outside the table ends the run with the table, the time and the range, before the step. Constant values keep
every bit. A planted fault, the value of the start at every time, is caught.

What is there (read, not run):

- At constant density `velocity_expression_*` is evaluated at every step; tables are callable in every expression (F-104, F-105, `crates/rcfd-api/src/exprs.rs`).
- The variable-density solver takes `velocity_expression_*` and `temperature_expression` at t = 0 only. It has no expression for pressure or total pressure and no mass flow inlet.
- The compressible solver refuses velocity expressions (`comp.rs:195`), knows one state per patch and no mass flow inlet.
- A value outside a table is not a number, and nothing says which table it was.

## Design

**D1 Keys.** Three new ones per boundary, all empty by default and left out of hashes and of the written case: `pressure_expression` [Pa], `total_pressure_expression` [Pa], `mass_flow_expression` [kg/s, into the domain]. `temperature_expression` and `velocity_expression_*` are the existing keys. A table is used by calling it,
`pressure_expression = "ramp(t)"`; no second way is added. An expression replaces the constant beside it.

| Solver | Condition | Expressions it takes |
|---|---|---|
| compressible | `compressible_bc = "fixed"` | pressure, temperature, velocity |
| | `pressure_outlet`, `nonreflecting` | pressure |
| | `farfield` | pressure, temperature |
| | `total_inlet` | total pressure, total temperature |
| | `mass_flow` (new) | mass flow, total temperature |
| variable density | `pressure = "fixed"` | pressure |
| | `velocity = "fixed"` | velocity (as before) |
| | `temperature = "fixed"` | temperature (as before) |
| | `inlet = "stagnation"` | total pressure, total temperature |
| | `inlet = "mass_flow"` (new) | mass flow; the static temperature by `temperature = "fixed"` |

A new key on any other condition or solver is an error at the key. A temperature expression beside a set `density_value` is an error. The refusal of velocity expressions stays for every compressible condition but `fixed`, with the words it has today.

**D2 Time.** The compressible step is explicit: the values are taken once per step, at its middle, `t + dt/2`, and held for all stages. For a flux that is linear in time this is exact, else of second order. The variable-density step is implicit: values at the new time, as at constant density. Steady runs of both take t = 0.
Values are taken at the face centres the mesh has at the start of the step.

**D3 Mass flow.** The flow `m(t)` is spread evenly over the patch, `G = m / A` with `A` the sum of the face areas; it may depend on time only, and it may not be negative.

- *Compressible.* The face state must carry `rho v = G`, with `v` the inflow speed, and the total temperature `T0`. The wave that leaves the domain gives the third equation. Along it `dp + rho a du_n = 0`; with the cell's `rho_i a_i = z` and `u_n = -v` the face pressure is `p = C + z v`, `C = p_i + z u_n,i`. With `v = G R T / p`:
  `p^2 - C p - z G R T = 0`, so `p = (C + sqrt(C^2 + 4 z G R T)) / 2`, and `T = T0 - v^2 / (2 cp)`, repeated until it stands still. `T` is held at or above the sonic value `2 T0 / (gamma + 1)`. The relation holds across a change of temperature at the face, since `p` and `u_n` do not jump there. The solver uses the physical flux of this state, so
  the mass that enters is `m dt` to rounding. An outflow at or above the speed of sound takes the state of the cell. On a moving face the state is formed in the frame of the face.
- *Variable density.* The face velocity is `-n G / rho_b` with the density of the face at the start of each inner iteration, so it follows the pressure; when the iteration stands still the flux is `G`.

**D4 Tables.** `tables.<name>.extrapolation = "periodic"` is a new value. The table must have an input column `t` and lie on a grid; the first and the last value along `t` must be equal, else the table is refused with both. A time outside is moved into the range by whole periods. Inside the range nothing changes.

**D5 Outside the table.** Before the step every value is checked. If one is not finite, the run ends with the key, the time, and for each table the expression uses its name and range; the state is that before the step. A pressure or temperature that is not positive and a negative mass flow end the run in the same way.

**D6 Where.** `rcfd-core/src/table.rs` (D4); `rcfd-fv/src/compressible.rs` conditions by face beside those by patch, `compressible_bc.rs` the state of D3, `varden.rs` total values by face and the mass flow inlet, both only in `update_inlets` and where a stagnation patch sets its enthalpy; a new module `rcfd-api/src/bc_time.rs`; one call each in
`comp.rs`, `vd.rs` and the step in `sim.rs`.

**One result changes on purpose.** A transient variable-density case whose velocity or temperature expression uses `t` was held at t = 0; it now follows the time. That is what the item asks for. The page said "evaluated once at the start". No case or test of the repository has such an expression (searched by text). Expressions without `t` keep their bits.

## Closed forms

- **Filling.** A closed volume `V` at `p0`, `T0`, with a mouth whose gas has the same total temperature `T0`, no heat loss, slow against the travel time of sound. Energy: `V dp / (gamma - 1) = cp T0 dm`, so `dm / V = dp / (gamma R T0)`, whatever the course in time. With slow filling the pressure inside is that at the mouth.
- **Mass flow.** `m(t) = m1 t / tau` brings `m1 tau / 2` by `tau`. The middle of the step gives this sum exactly. Values at the new time give `m1 (tau + dt) / 2`.

**Why slow enough.** Box 20 x 4 x 4 mm, 10 x 2 x 2 cells, 300 K, 1e5 Pa plus 20 percent in 0.1 s. The gas enters at `u = L p' / (gamma p) = 0.029 m/s`. A fixed state at rest outside drives it by `2 rho a u = 23 Pa`, 0.12 percent of the 20 000 Pa.
The total inlet of ADR 0006 is **not** used for this: it takes the outgoing invariant from a cell whose gas is hotter than `T0` after compression, and by reading it then lets nothing in. That is a limit of the old condition, not part of this item; it is named in the results.

## Checks

Test file `crates/rcfd-api/tests/boundary_values_over_time_f1588.rs`, unit tests in `rcfd-core` and `rcfd-fv`. "c" compressible, "v" variable density with `pimple`, Euler, 400 steps, viscosity 1e-9 so that no heat is conducted out of the mouth.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| F1c | filling through `fixed`, `pressure_expression` rising: mean pressure rise and mass gained against the closed form | 5e-3 | acceptance | 1.5e-3 | 3.3 | code verification |
| F1v | filling through `inlet = "stagnation"`, `total_pressure_expression`: the same two | 5e-3 | acceptance | 5e-4 | 10 | code verification |
| F2 | F1c and F1v with a table of two points against the expression of the same line, written with the operations of the table | equal bits | acceptance | equal | exact | code verification |
| F3 | a triangle of period 0.02 s, three periods: `periodic` against the same table written out; c and v; largest relative difference of pressure and density | 1e-10 | tolerance table, "same discrete problem by two routes" (1e-8), tightened | 1e-13 | 1000 | code verification |
| F4 | a table to 0.01 s in a run to 0.02 s: the run ends, the reason names key, table, time and range, the simulated time is at most 0.01 s and every field is finite; c and v | yes | acceptance | yes | | code verification |
| F5 | each expression of the table in D1 that is constant in space and time against the constant key: all fields | equal bits | acceptance | equal | exact | code verification |
| F6c | mass flow rising from 0: mass gained | 1e-10 | tolerance table, closed form exact for the discrete problem (1e-9), tightened | 1e-13 | 1000 | code verification |
| F6v | the same against `m1 (tau + dt) / 2` | 1e-6 | the same row | 1e-8 | 100 | code verification |
| F6p | both: pressure rise against `gamma R T0 dm / V` | 5e-3 | acceptance (the closed form of the filling) | 1.5e-3 | 3.3 | code verification |
| F7c | supersonic inflow through `fixed`, pressure, temperature and velocity rising 10 percent in 20 ms: the first cell at the end against the expressions | 5e-3 | acceptance | 1e-3 | 5 | code verification |
| F7v | channel, `velocity_expression_x` and `temperature_expression` rising: mass flow at the inlet at the end against `p u / (R T)` | 5e-3 | acceptance | 1e-3 | 5 | code verification |
| F8 | F7c with a velocity that depends on y: every first cell against the expression at its y | 5e-3 | acceptance ("x, y, z and t") | 1e-3 | 5 | code verification |
| F9 | refused at the key: a new key at constant density, on a condition that does not take it, a mass flow that uses x, a temperature expression beside `density_value`, a periodic table whose ends differ; a pressure that falls below zero on the way ends the run with key and time | yes | D1, D4, D5 | yes | | code verification |
| F10 | unedited: `baseline_hashes`, the case and mesh hash tables, the tests of both solvers and of tables | pass | rule 3 | pass | | unchanged default output |

**Planted faults.** M1 (committed, `boundary_values_over_time_f1588.mutation.patch`): the values of t = 0 at every time in the compressible solver; F1c must fail. M2: the same in the variable-density solver, F1v. M3: `t + dt` in place of `t + dt/2`, F6c. M2 and M3 run once on a gate branch.

**Decision rule.** Done if every row is met. Partial if a row is missed or one of the two solvers cannot take one of the five values.

## Not covered

- Heat flux, impedance and spring walls, `mach_value` and flow angles over time. A user function (`velocity_udf`) in the variable-density solver stays at t = 0. The temperature expression at constant density stays at t = 0 as well; it is another solver.
- A mass flow that leaves the domain, and a mass flow with a profile over the patch.
- A time step that follows the steps of a table: a corner inside a step is averaged by the middle of the step.
- The limit of the total inlet named above.
- No comparison with a measurement.

## Addendum 1, 2026-12-27: built, not run

The brief is filed as [docs/adr/briefs/f1588-boundary-values-over-time.md](briefs/f1588-boundary-values-over-time.md).

**No check of the table has run.** The rules forbid tests on the maintainer's machine. `cargo check` and `clippy` with warnings as errors are clean on the three crates. F1 to F10 and the planted faults wait for the hosted checks of the pull request; M2 and M3 are not in them and still need a gate branch.

Choices made while building, before any run; no limit changed:

- D2, compressible: the values are asked for at the end of the step first and then at its middle. Otherwise a step could reach half its length beyond a table before the run ends.
- D3, variable density: the flux of a mass flow inlet leaves out the implicit part that follows the pressure (ADR 0009 has it for a given velocity), so the flux is `G` in every inner iteration.
- F2 and F9: the table of F1 goes on to twice the run time on the same line, so that the rounding of the last time does not meet its edge; the pressure of F9 falls below zero in one step, since a slow fall to zero would test the flow solver.
- F7v starts at the first inlet velocity; the page of the case schema says that a start against an imposed velocity diverges.
- A `profile` table of a compressible `fixed` patch now gives `ux`, `uy`, `uz` and `T`; it was read and not used before.

**Open, one point for the maintainer.** The feature registry repeats two refusals for stagnation inlets, `bp_vd_stagnation_pressure` and `bp_vd_stagnation_temperature`. With an expression and no positive constant the case is accepted and runs, but `validate_case` still reports these two entries. Their
lines are context of the existing `feature_registry_f1140.mutation.patch`, which I may not edit. The exact change of both files is written as a patch for the maintainer (`f1588-registry-stagnation-expressions.patch`). Until then a positive `total_pressure_value` beside the expression silences the report; it has no effect on the run.
The six entries of the compressible conditions are adapted here; no committed mutation patch holds their lines.

Not tested by any row: `inlet = "mass_flow"` in the low-Mach mode and with a real gas, values over time on a moving mesh, and a mass flow inlet in a steady run. The limit of the total inlet named under "Closed forms" stays.

## Addendum 2, 2026-12-27: the two registry entries, before any run

The maintainer approved the patch `f1588-registry-stagnation-expressions.patch` (sha256 `43fd97a84dfe72df9b79b36e8a8c0c4d0cf7c53366b6541d2310259505760694`) on 2026-12-27; the lead passed the approval on. It is applied exactly: `bp_vd_stagnation_pressure` and
`bp_vd_stagnation_temperature` fire only without an expression, and the same two context lines of `feature_registry_f1140.mutation.patch` follow. That patch and every other committed mutation patch still apply (`git apply --check`). The open point of addendum 1 is closed.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| F11 | `validate_case` on a stagnation inlet with only expressions gives none of the two reports, and the case is accepted; with neither constant nor expression it gives one at least | yes | D1 | yes | | code verification |

## Addendum 3, 2026-12-27: a rule sees no key that an entry leaves at its default

In the hosted run of the batch, `feature_registry_f1140::y2a_registry_fires_on_the_seeds_the_schema_holds` found 70 of 74 seeds: `bp_co_fixed_pressure`, `bp_co_total_pressure`, `bp_co_char_pressure` and `bp_vd_stagnation_pressure` did not fire for a pressure of zero. The checks themselves (`comp.rs`, `vd.rs`) refused those cases as before.

Cause: `pressure_expression` and `total_pressure_expression` are written only when they are set, so that present case files keep their bytes. The rules read the written settings, and a comparison with a path that is not there was false, `is_empty` too. Repaired in `rules.rs`: `is_empty` holds for a key that an entry of a list (`@.`) does not write. The other paths compared with `is_empty` in an entry are always written, so no other condition changes. The registry entries, the seeds and the limit stay as they are; a unit test in `rules.rs` holds the rule.

## Amendment 1, 2026-12-28: a mass flow inlet on a moving mesh, before the code of the repair and before the run of its check

Addendum 1 names a mass flow inlet on a moving mesh as tested by no row. A check of F-1509, on a branch of its own, met it: in the first step only 4/9 of the mass entered, because five of the nine faces of the inlet let nothing in.

**Cause.** `sealed_faces` of ADR 1663 takes a fixed face without a velocity for a wall at rest, through which no swept flux may leak. The velocity of a mass flow inlet is found inside the step (D3), so before the first one it is zero. Each face whose swept flux is rounding and not exactly zero was then shut for that step. Later steps have a velocity and are right. It takes the variable-density solver, `inlet = "mass_flow"` and a moving mesh; the state of the gas is wrong from the first step on by the mass that did not enter.

**Repair.** A face with a given mass flow is never taken for a wall. Runs without such an inlet, or on a mesh at rest, take the same values as before.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| F12 | gas at rest in a box of 12 x 3 x 3 cells, a mass flow inlet at one end, once by its value and once by an expression that rises from 0, the other end moving in at 1 m/s, steps of 1 ms, first and second step: mass flux of each of the nine inlet faces against its part of the area times the given flow | 1e-9 of it | tolerance table, closed form exact for the discrete problem | 1e-13 | 1e4 | code verification |
| F12m | the same runs: mass gained in each step against the given flow times the step | 1e-9 of it | the same row | 1e-13 | 1e4 | code verification |

**Planted fault M4**, committed as `mass_flow_inlet_moving_mesh_f1588.mutation.patch`: such a face is taken for a wall again. F12 must fail in the first step.

The rows join those of the decision rule. Still tested by no row: other values over time on a moving mesh, and a mass flow inlet in the low-Mach mode, with a real gas and in a steady run.

## Addendum 4, 2026-12-28: results of amendment 1

Hosted runs 52261192922 (Linux) and 52262718830 (Windows), at 560d9aacf.

| Row | Limit | Linux | Windows |
|---|---|---|---|
| F12, both inlets, both steps | 1e-9 | met, 2.2e-16; no face shut | met, 2.2e-16; no face shut |
| F12m | 1e-9 | met, 8.0e-14 | met, 8.0e-14 |
| M4, planted fault | F12 must fail | fails in the first step: 5 of 9 faces shut, 0.556 of the mass missing | not run |

The other rows of `boundary_values_over_time_f1588.rs` were run on Linux with it, all ten tests pass. The first run is red for another reason: two cases of F-1504 without any inlet, which fail in the same way without the repair (ADR 1663, addendum 1).
