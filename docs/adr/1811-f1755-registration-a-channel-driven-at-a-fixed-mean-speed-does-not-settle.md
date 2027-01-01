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
