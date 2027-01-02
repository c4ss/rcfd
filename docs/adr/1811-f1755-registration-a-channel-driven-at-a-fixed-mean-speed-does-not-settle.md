# ADR 1811: F-1755 registration: a channel driven at a fixed mean speed does not settle

- Status: registered 2027-01-01. The fault is recorded; no repair is chosen or written
- Item: F-1755
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`

Size (agent): small now, the record alone; the repair is not sized

Brief: [docs/adr/briefs/f1755-drive-at-a-given-mean-speed.md](briefs/f1755-drive-at-a-given-mean-speed.md)

## The fault

In a turbulent channel driven at a given mean speed the speed looks right while the friction can be 1.5 to 4.4 times too high, because the run never settles. `solver.bulk_velocity` sets such a speed: after every iteration the solver changes the driving force until the speed is right. In a turbulent channel with `simplec` the force and the speed swing for as long as the run lasts. The same case with a given force settles.

Channel of height 1, periodic, walls at rest, k-omega SST with wall functions, `nu` 5e-4, mesh of bricks split into six tetrahedra, 8 cells across, `simplec`, `convection = "linear_upwind"` with `linear_upwind_gradient = "point_neighbours"`, all relaxation at its default. Friction is given over its value for the friction velocity 1; the mean speed asked for is 19.647, the one of bricks at that friction.

| Keys beside these | Given force 2: velocity residual, iterations | Given speed: velocity residual at the end | Given speed: friction, and how far it still moved over the last quarter |
|---|---|---|---|
| none | 3.2e-8, 8000 | 0.50 | 1.55, 8 % |
| `face_velocity = "face_centre"` | 1.0e-8, 6842 | 0.53 | 3.00, 6 % |
| the same with `change_along_wall = "wall"` | 1.0e-8, 6126 | 0.52 | 4.39, 9 % |
| `face_centre`, `turbulence.convection = "linear_upwind"` | 1.0e-8, 7942 | stopped at iteration 105, omega had run away | - |
| all three | 1.0e-8, 6996 | 0.43 | 3.89, 1 % |

`face_velocity` and `change_along_wall` belong to F-1747 and F-1752, which are not merged; the first row needs neither. The smallest residual in any of the five runs was 0.19. The mean speed itself stays within 1.1 % of the one asked for. That makes the fault easy to miss, since the friction is what one runs such a case for.

The program does say that the run stopped without meeting its tolerances.

## What is not known

- Whether bricks, laminar flow, `simple`, or a mesh with layers swing too. The existing tests drive small laminar channels this way and settle.
- The cause.

**A guess, from reading the code only.** After each iteration the force is raised by `(target - mean speed) / rAU`, where `rAU` is volume over the diagonal of the momentum equation. That is the answer of one cell whose neighbours stand still. A uniform force moves all cells together, and then only the under-relaxation and the walls hold them back. The speed answers about `1 / (1 - alpha_u)` times as strongly, ten times at the default `alpha_u = 0.9`, as long as the walls are weak. A correction more than twice too strong swings instead of settling. Where laminar friction reaches every cell the walls hold the flow, which would explain why the existing tests settle.

What would speak for the guess: the swing ends when `alpha_u` is lowered to about 0.5 or below, and bricks swing as well. What would speak against it: bricks settle at the default.

## To be measured before a repair is chosen

Each with a given speed and with a given force; a run counts as settled when the velocity residual is below 1e-5 and friction and mean speed moved by less than 1e-3 over the last quarter.

| Row | Case |
|---|---|
| M1 | turbulent, 8 cells: bricks, split bricks, free tetrahedra |
| M2 | laminar, 8 cells: bricks, split bricks |
| M3 | turbulent, split bricks: `alpha_u` 0.9, 0.7, 0.5, 0.3 |
| M4 | turbulent, split bricks: `simple` with `alpha_u` 0.7 and `alpha_p` 0.3 |

## Limits for a later repair

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| R1 | every case of M1 and M2 at the default relaxation settles | as above | the runs with a given force meet it | not stated | code verification |
| R2 | its friction against the run with a given force that has the same mean speed | 1e-3 | the limit of settling above | not stated | code verification |
| R3 | iterations to settle against the run with a given force | at most twice as many | chosen | not stated | code verification (effort) |
| R4 | runs without `bulk_velocity` | the same bits | nothing in them changes | not stated | unchanged default output |
| R5 | the existing tests with `bulk_velocity` | unedited, green | rule 2 | not stated | unchanged default output |

A repair that changes runs which settle today changes their path and their last digits. Whether it may be the default is the maintainer's decision.

## Until then

Drive a turbulent channel with `physics.body_force`. The friction is known beforehand, and the mean speed is the result.

## Note on the form, 2027-01-01

The lines "Size (agent)" and "Brief" and the columns "Source of the limit", "Margin" and "Kind" were added after the registration, for the form of `docs/process/agent-rules.md`, before any of the rows ran. No check or limit was changed.

## Amendment 1 (2027-01-01, before rows M1 to M4 are run): another cause than the guess above

Read in `crates/rcfd-fv/src/simple.rs`, and seen in one run that was there already (split bricks, 8 cells, no other key).

**The guess does not fit the code.** It takes the answer of the solved momentum equation. While the drive is on, that answer is thrown away: the neighbour part `H` is formed from the velocity of the last iteration, whatever `solver.h_operator` says (`h_from_solution && self.driver.is_none()`). A cell then does answer with `rAU` times the force, and the size of the correction, one over the mean `rAU`, is right.

**What is wrong is the kind of the correction.** Let `e` be the mean speed less the one asked for, `f` the force less the friction of the moment, `r` the mean `rAU`, and `w` how much the friction grows with the mean speed. An iteration does

    e' = (1 - r w) e + r F,    F' = F - e' / r.

The speed already sums up the force. The correction sums up the error once more. The eigenvalues solve `x^2 - q x + q = 0` with `q = 1 - r w`: their size is `sqrt(q)`, and for weak friction they lie at 60 degrees. The mean speed swings with a **period of 6 iterations**, and friction alone damps it. In a laminar channel `r w` is large enough. Behind wall functions it is nearly 0, and anything that feeds the swing keeps it alive.

The run at hand has a period of 6.01 iterations over its last 2000.

**A second suspect.** `H` from the last iteration is itself known to be barely stable with second-order convection (`docs/bfs-convergence-findings.md`), which is why it is no longer the default. The drive brings it back without a word.

| Row | Run | What it says |
|---|---|---|
| M5 | given force with `solver.h_operator = "previous_iterate"`, the meshes of M1 | settles: the second suspect is none here. Does not settle: two causes |
| M6 | the period of the mean speed in every run of M1 to M4 that swings | 6 within 0.3 whatever `alpha_u` and mesh: the derivation holds. Otherwise it does not |

By this derivation a lower `alpha_u` makes `r w` smaller, so M3 should **not** cure it, against the first guess.

## Amendment 2 (2027-01-01, rows M1, M2 and M5 measured on bricks and split bricks; before any code): two causes, and the cure

Run by hand on Windows with a program of 42571d2fc, all its new keys off. 8 cells across, 8000 iterations at most, tolerance 1e-8. Friction over its value for friction velocity 1 (turbulent). `prev` is `solver.h_operator = "previous_iterate"` with a given force.

| Mesh | Given force | Given speed | `prev`, given force |
|---|---|---|---|
| bricks, turbulent | settles in 3591 | residual 0.61, friction 1.31, mean speed swings by 1.9 of 19.6, **period 6.01** | **runs away**: speed beyond 1e4 |
| split bricks, turbulent | residual 2.3e-8 | residual 0.50, friction 1.46, **period 6.01** | **runs away**: residual 0.49, mean speed 362 |
| bricks, laminar | 223 iterations | 408, period 6.00 while it dies out | 787 |
| split bricks, laminar | 515 | 1233, period 5.92 | 3470 |

- **M6 holds so far**: the period is 6. The drive sums up the error twice.
- **M5: there are two causes.** `H` from the last iteration runs away in this channel without any drive. The drive holds the mean speed and so hides the runaway: what is left is a false flow with the right mean. So a better correction alone would not cure it.
- Bricks swing as well, and harder. Only laminar flow settles, at about twice the iterations.

The free mesh of M1 failed on a mistake in the case and is run with the cure. M3 and M4 follow.

**The cure, `solver.bulk_velocity_control` = `plain` (default, today's bits) | `damped`.**

1. `H` comes from the solved momentum equation, as without a drive, or as `solver.h_operator` says.
2. The size of the correction. With a solved equation a uniform force moves all cells together. Only what the under-relaxation (and a pseudo time step) adds to the diagonal resists, besides the walls: `m = sum_c [(1 - alpha_u) a_P + V/dt] / sum_c V`, in each cell at least a thousandth of `a_P`.
3. The kind of the correction. With `q = m / (m + w)` the mean speed does `e' = q (e + F / m)`. The correction now takes back the step that the speed has just made:

        F' = F + m [(target - U') - (U' - U)].

   The eigenvalues are 0 and `1 - q`. With weak walls both are nearly 0, with strong walls the larger one stays below 1 and real: no swing for any `w`.

The fixed point is the same as today's: the force stands still only where the mean speed is the one asked for. No new state is kept, so a continued run needs nothing more.

**Checks.** R1 to R5 stand, with the key at `damped` for R1 to R3 and absent for R4 and R5. Made exact here: R1 also takes `simple` with `alpha_u` 0.7 and `alpha_p` 0.3, and `simplec` with `alpha_u` 0.7. R2 asks for the mean speed that the run with the given force ends with. R3 counts iterations until the velocity residual is below 1e-5 and the friction stays within 1e-3 of its last value.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| R6 | `plain` written out against the key absent | same bits, same case hash | the default does not change | exact | unchanged default output |
| R7 | the key without `bulk_velocity` | the same bits as without the key | it acts on the drive alone | exact | code verification |
| R8 | the laminar channel of 20 bricks across, `damped`: force against `12 nu U / H^2` | 5e-3, as the existing test of `plain` | `periodic.rs` | not stated | code verification |

**Planted faults,** as patches: P1, without the term `U' - U` (R1 must fail); P2, `H` from the last iteration kept (R1 must fail).

**Done** if R1 to R8 are met and both faults are caught; **partial** if R3 alone misses; otherwise the key is not offered.

### Rows M3 and M4, measured the same day, before the cure was run

Split bricks, given speed 19.647, 8000 iterations. Friction over its value for friction velocity 1.

| Relaxation | Residual at the end | Friction | Friction still moved by | Period |
|---|---|---|---|---|
| `simplec`, `alpha_u` 0.9 | 0.50 | 1.46 | 30 % | 6.01 |
| 0.7 | 0.30 | 1.68 | 1.8 % | 5.48 |
| 0.5 | 0.17 | 1.18 | 8 % | 6.01 |
| 0.3 | 2.2e-5 | 0.81 | 1.2 % | 6.01 |
| `simple`, 0.7 and 0.3 | 0.30 | 1.66 | 2.1 % | 5.52 |

- **My prediction for M3 was wrong in part:** at 0.3 the swing does die out, slowly. `H` from the last iteration is then held back enough. None of the five counts as settled.
- M6 misses its 0.3 in two runs: periods of 5.48 and 5.52 instead of 6.
- **The friction is further off than the tables above say.** Split bricks carry more flow than bricks at the same friction: 22.58 against 20.38 at the force 2. At 19.647 their right friction is near 0.8, not 1, as the run at 0.3 shows. The 1.46 is then about 1.8 times too high. R2 compares at the same mean speed and is not touched by this.
- `simple` with a given force has not settled after 8000 iterations either (residual 5.9e-6, friction still moves by 0.8 %). Its rows R1 and R2 get 24000 iterations for both runs, set here before the cure has run once.

## Amendment 3 (2027-01-01): the cure, run by hand on Windows; the hosted run decides

`solver.bulk_velocity_control = "damped"`, asked for the mean speed that the run with the force 2 (laminar: 1) ends with. Friction over its value for friction velocity 1.

| Case | Given force: iterations, friction | `plain` | `damped`: iterations, friction |
|---|---|---|---|
| bricks | 3591, 0.9992 | swings | **1082**, 0.9992 |
| split bricks | 8000 (2.3e-8), 0.9992 | swings | **2380**, 0.9992 |
| free tetrahedra | 8000 (3.5e-7), 1.0012 | swings, 2.05 | 8000 (3.1e-7), 1.0012 |
| split bricks, `alpha_u` 0.7 | 8000 (5.9e-6), 0.992, still moving | swings | **4126**, 0.995 |
| split bricks, `simple` | 20994, 0.9994 | swings | **4137**, 0.9994 |
| bricks, laminar | 223 | 408 | 160 |
| split bricks, laminar | 515 | 1233 | 173 |

Every `damped` run settles, and the mean speed stands still to 1e-9 or better. It needs fewer iterations than the given force, because the slow part of such a run is the mean speed itself.

- **The reference at `alpha_u` 0.7 was not settled after 8000 iterations,** like the one of `simple`. Its test gets 24000 too. This was set after the cure had been seen to work, and it lengthens the reference, not a limit.
- On free tetrahedra both runs stay near 3e-7, whatever drives them. That is below the 1e-5 of R1.
- Added here, before the hosted run: **R9**, a run continued from a restart file keeps every bit with `damped` (limit: exact; source: the claim of amendment 2 that no new state is needed; kind: code verification).

A turbulent channel can now be driven either way. Whether `damped` becomes the default is the maintainer's decision: it would change the path and the last digits of every run with `bulk_velocity`, and take half or less of the iterations.

## First hosted run (53100857750, Linux, 2027-01-01): no test ran

The test file did not pass clippy, which the run treats as an error: R9 dropped a value that is only copied. I had reported clippy as clean before; that run most likely took older build output for up to date. The line is changed, nothing else in the test.

## Second hosted run (53107639457, Windows, ccbbadadb, 2027-01-01): all rows hold

| Row | Result |
|---|---|
| R1, R2, R3 | held on turbulent bricks, split bricks and free tetrahedra, laminar, with `alpha_u` 0.7 and with `simple` |
| R4, R6, R7 | held: the same bits and the same case hash without the key |
| R5 | the existing tests `periodic`, `physics_schema`, `rules_w19c`, both registry tests and both restart tests are green, unedited |
| R8 | held: the laminar force within 5e-3 |
| R9 | held: a continued run keeps every bit |

Nine test files were selected; this was no full gate. **Open:** whether `damped` becomes the default, for the maintainer.

## Amendment 4 (2027-01-02, before the run): the turbulent bricks are judged by another residual

On the join with `main` the row of the turbulent bricks failed on Windows ([run 53185158762](https://github.com/c4ss/rcfd/actions/runs/53185158762)): its first run, with a given force and without the drive of this ADR, kept a residual of 0.55 for 8000 iterations, while mean speed and friction stood still. The same channel with programs of `main`, one thread:

| Program | Iterations | `res_u` at the end | continuity | force on the two walls (exact: 0.25) |
|---|---|---|---|---|
| 144527190 | 4075, converged | 1.0e-8 | 1.5e-3 | 0.24989 and 0.24966 |
| 44160f1e2 and 04f537b22 | 8000, not converged | 0.547 | 2e-12 | 0.2500000000 both |
| 04f537b22 with `solver.residual_norm = "balance"` | 5005, converged | 5.6e-10 | 7e-13 | 0.2500000000 both |

So the flow has become better: the changes at periodic sides that came in between (not separated here) made this channel exact. Its cross-flow is then only round-off, and the default residual divides by the size of each component.

**Change.** Both runs of `r1_r2_r3_turbulent_bricks` take `solver.residual_norm = "balance"` (ADR 1565). R1 to R3 and their limits stay. The drive with this norm has not been run before.

**The other rows stay.** With 04f537b22 and a given force `res_u` ends at 4.6e-16 (laminar bricks), 9.8e-9 (laminar split bricks), 3.0e-8 (turbulent split bricks) and 8.7e-7 (free tetrahedra), where the rows ask for 1e-5. On the laminar bricks `res_p` stands at 0.075 for the same reason; the row does not read it. The other new tests of this join that run a channel run a fixed number of iterations and read no residual.
