# ADR 1810: F-1754 registration: two walls equally near a cell

- Status: registered 2027-01-01, before any measurement and any code of this item
- Item: F-1754
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`

Size (agent): a diagnosis and one setting in four models; 0; 0; 0; 160892

Brief: [docs/adr/briefs/f1754-two-equally-near-walls.md](briefs/f1754-two-equally-near-walls.md)

## The fault

A cell in a corner touches two walls. The turbulence models take one of them, the nearer one, for the law of the wall in that cell. In a corner of square cells both are equally near, and the last digit of the distance decides. Shifting the mesh, or renumbering it, can change the choice and with it the result.

It was found in F-1585, in the k-omega SST model of the solver with variable density: a closed box of 32 x 32 square cells that moves through gas at rest, against the same box at rest in moving gas. The friction of the two differed by 20 % and the heat by 6 %. With a choice that does not depend on rounding they agreed to 2e-11. Those are numbers of a run by hand.

## Which models, on which cells (read in the code)

| Model | Chosen where | What the chosen wall decides |
|---|---|---|
| `k_epsilon`, all variants | once, at the start | production and epsilon of the wall cell |
| `spalart_allmaras`, wall modes `auto` and `auto_sa_law` | once | vorticity and the fixed `nuTilda` of the wall cell |
| `k_omega_sst` | once | strain, production and omega of the wall cell |
| `k_omega_sst` on a sliding mesh | again at every move | the same; the choice can change during a run |
| van Driest damping (`smagorinsky`, `mixing_length`) | once, by the distance to the centre of the wall face | the friction velocity in the damping, in every cell halfway between two walls, not in corners alone |

The comparison is `<` in all of them. In an exact tie the wall that comes first in the mesh wins, so the numbering decides.

**Cells:** each cell with two or more wall faces whose distances agree to about 1e-10 of themselves. Square cells in a corner have that; cells stretched towards one wall do not.

**Not affected:** the eddy viscosity on wall faces, `y+`, and the wall omega of `k_omega_wilcox`, which are formed for each wall face on its own; models that are integrated to the wall without a law there. The solver with variable density has the fault but is not part of this item: F-1585 brings the choice there.

## To be measured before a repair

Periodic square duct, side 1, walls on all four sides, 12 x 12 square cells across, 2 along the flow, force 4 (friction velocity 1 on average), `nu` 5e-4, `simplec` to 1e-8. The exact flow is the same at all four walls and mirrored at the diagonals. Each model with its default wall treatment; the SST model with `low_re` as a case that must not react.

| Row | Against the duct at the origin | Measures |
|---|---|---|
| D1 | the duct itself | friction of the four walls: largest less smallest, over the mean |
| D2 | the same mesh shifted across the flow by (0.1, 0.3), (1/3, 1/7) and (10.1, 20.7) | largest difference of a wall's friction, of the mean speed, and of `nut` in the corner cells |
| D3 | the cells and the wall patches numbered the other way round | the same |
| D4 | the duct 1000 times as large, with the same Reynolds number | the same, without dimension |

A difference above 1e-6 that the 1e-8 of the solver does not explain counts as the fault. **Expected:** all four rows react for `k_epsilon`, `spalart_allmaras` and `k_omega_sst`, and only in the corner cells' surroundings. I expect a few per cent there and less than 1 % in the mean speed.

## Which wall should be taken

The rule, if the measurement calls for a repair:

1. Two walls count as equally near when their distances agree to 1e-6 of the smaller one. Rounding is far below that; a ratio has no unit of length.
2. Among them the cell takes **the wall along which it moves faster**, relative to that wall.

Why this one: at equal distance and equal `k` the faster wall has the greater friction, and the corner cell's turbulence comes mostly from there. The speeds belong to the flow, so neither the numbering nor the rounding of the mesh nor the direction of the axes enters. When the two speeds are equal the law gives the same numbers for both, so a change from one wall to the other makes no jump. Taking the first wall in the list would be repeatable too, but would depend on the numbering. The mean over both walls is another fair rule; it changes more of each model, and the exact corner gives no reason to prefer it.

For the damping by distance, the friction velocity is the larger one of the equally near faces.

One gap stays: `non_equilibrium` walls of `k_epsilon` also use the pressure gradient along the wall, which can differ between two walls with the same speed.

## The setting and its checks

`turbulence.corner_wall` = `first` (default, today's bits) | `faster`.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| C1 | D2 and D3 with `faster`, each model of the table | 1e-6 | a hundred times the tolerance of the solver | not stated | code verification |
| C2 | D1 with `faster`: the four walls | 1e-6 | symmetry of the exact flow | not stated | code verification |
| C3 | D4 with `faster` | 1e-6 | the rule has no unit | not stated | code verification |
| C4 | `first` written out against the key absent | same bits, same case hash | the default does not change | exact | unchanged default output |
| C5 | `faster` on a channel with two walls and no corner | the same bits as `first` | no cell has two walls | exact | code verification |

**Planted faults,** as patches: P1, the slower wall instead of the faster one (a check of the value in one corner cell must fail); P2, the tolerance set to 0 (C1 must fail).

**Done** if C1 to C5 are met for all models and both faults are caught; **partial** if a model is left out by name. Whether `faster` becomes the default is the maintainer's decision. If D1 to D4 show no difference above 1e-6 in a model, it gets no setting.

## Amendment 1 (2027-01-01, after the first run of the duct, before the box below): the duct cannot show the fault

The first run (`k_omega_sst`, duct at the origin) gives four walls that agree in 12 digits. That is no surprise on a second look: the flow runs along both walls of a corner at the same speed, both walls are equally far, so the law of the wall gives the same numbers whichever wall is taken. **My expectation above, that the duct reacts in D1 to D4, was wrong.** The rows are run to the end and recorded.

The choice matters only where the cell moves along its two walls at different speeds: where a flow turns in a corner, runs into one, or where one wall moves. So the same measurement is added on such a flow.

**D5:** closed square box, side 1, 32 x 32 square cells, one layer, the lid moving along itself at speed 1, the other walls at rest, `nu` 2e-5, `simplec`. Each model against itself with the shifts of D2, the numbering of D3 and the scale of D4. Measured: the friction force of each of the four walls, largest change over the friction of the lid, and the change of the volume mean of the speed. The run ends at 1e-8 or after 6000 iterations, and how far it still moved over the last quarter is given beside the change; a change below that says nothing.

C1 and C3 use the box as well as the duct. C2 stays with the duct and is met by today's program already, so it checks only that the new choice breaks nothing.

## Amendment 2 (2027-01-01, before D5 is run): a box with flow through it

Only `k_omega_sst` takes a moving wall; the other models refuse the case of D5. So D5 uses the same box with all walls at rest and flow through it, for every model alike: in through the left side between the heights 12/32 and 20/32 at speed 1, out through the right side between 4/32 and 12/32. All four corners then have two walls at rest and a flow that turns in them. Measured as in D5, over the friction of the lower wall; the rest of D5 stands.

## Amendment 3 (2027-01-01, D5 measured; before D6): the shifts turn only some corners

D5, by hand with a program of 42571d2fc, largest change of a wall's friction over that of the lower wall. Every run settled; `spalart_allmaras` and `mixing_length` with `upwind`, since the first swung with `linear_upwind`.

| Model | shift (0.1, 0.3) | shift (1/3, 1/7) | shift (10.1, 20.7) | numbered the other way | 1000 times as large |
|---|---|---|---|---|---|
| `k_epsilon` | 7e-14 | 8.7e-8 | 6e-13 | 7e-10 | 2.6e-5 |
| `k_omega_sst` | 2e-14 | 8.0e-9 | 1e-13 | 8e-10 | **4.8e-3** |
| `k_omega_sst`, `wall_omega = "low_re"` | 2e-14 | 2e-14 | 1e-13 | 1e-10 | 6e-9 |
| `spalart_allmaras` | 4e-15 | **5.6e-6** | 1e-13 | 7e-10 | 1.1e-6 |
| `mixing_length`, `van_driest` | 9e-15 | **1.1e-5** | 3e-13 | 5e-10 | 3.5e-5 |

The choice does react to a shift, and the model without a law at the wall does not. But a shift turns only the corners that rounding happens to turn, so these numbers say nothing about the worst case. Renumbering the mesh changes nothing: the walls are taken in the order of the case file, not of the mesh. And a larger box may differ for another reason than the choice.

**D6, the whole span:** the box with its width times `1 + 1e-9` against the same with `1 - 1e-9`. All corners then take the one pair of walls, or all the other; the flow itself changes by about 1e-9. The same pair at 1000 times the size, and each size against the other with the same pair of walls, separates the size from the choice.

What D6 gives is the number by which the fault matters on this flow.

D6, measured the same day, largest change of a wall's friction over that of the lower wall, and of the mean speed:

| Model | other walls chosen | mean speed | 1000 times as large, same walls chosen |
|---|---|---|---|
| `k_omega_sst` | **4.8e-3** | 2.0e-4 | 1.4e-9 |
| `mixing_length`, `van_driest` | 4.4e-5 | 2.7e-6 | 2.7e-9 |
| `k_epsilon` | 2.4e-5 | 4.1e-7 | 7.6e-10 |
| `spalart_allmaras` | 6.0e-6 | 8.4e-8 | 1.3e-9 |
| `k_omega_sst`, `wall_omega = "low_re"` | 1.2e-9 | 4.3e-10 | 5.8e-9 |

- **The size plays no part.** The 4.8e-3 of D5 in the larger box was the choice: rounding had turned the corners there.
- **k-omega SST is the one that matters**: half a per cent of a wall's friction on 32 cells, as a whole wall; the corner cell itself differs more. The others stay below 1e-4 on this flow, but above the 1e-6 that counts as the fault, so each gets the setting, as registered.
- My guess of a few per cent was too high by a factor of ten and more. F-1585 saw 20 % in the friction of single faces, in a flow where the corner sets the largest friction.

C1 is made sharper: with `faster`, D6 as well must agree to 1e-6, with all corners turned at once.

## The setting, run by hand (2027-01-01, Windows); the hosted run decides

`turbulence.corner_wall = "faster"` on the box, largest change of a wall's friction over that of the lower wall:

| Model | all corners turned (D6) | shifted by (1/3, 1/7) | 1000 times as large | `faster` against `first` at the origin |
|---|---|---|---|---|
| `k_omega_sst` | 1.5e-9 | 2e-14 | 1.4e-9 | 1e-11 |
| `k_epsilon` | 7e-10 | 4e-13 | 8e-10 | 1e-13 |
| `spalart_allmaras` | 1.6e-9 | 1e-14 | 1.3e-9 | 5.8e-6 |
| `mixing_length`, `van_driest` | 2.2e-9 | 2e-14 | 2.7e-9 | 2.6e-5 |

The limit is 1e-6. Without the setting, turning the corners moved k-omega SST by 4.8e-3.

**Implementation.** `crates/rcfd-turb/src/corner.rs` lists the cells with equally near walls once, and again when a sliding mesh moves; the models choose at the start of every update from the speed of that moment. Nothing new goes into a restart file. Models that do not choose a wall refuse the key. The ADR's sentence on the C1 table "each model" means the four models above; `smagorinsky` shares the code of `mixing_length` and is not run on its own. The sliding mesh is not run on its own either.

## First hosted run (53089398457, Linux, 2027-01-01)

C1 and C3 are met by all four models, and the two checks of the choice itself pass. **C2, C4 and C5 did not run:** the case text of the duct was refused, because `box_3d` cannot be periodic. That was a mistake in the test, not in the program. The duct is now a mesh file written by the test, as in the hand runs. C2 takes 6000 iterations as registered for D1; 300 would compare a flow that is still starting.

## Second hosted run (53099633243, Linux, 2027-01-01)

Everything passes: C1 and C3 for the four models, C2 on the duct, C4 and C5 (the default and a channel keep every bit), the refusal by models that do not choose a wall, and the unit tests of `rcfd-turb` with the two checks of the choice. The planted faults have not run yet; the checks of the pull request run them.

**State:** partial. Results are repeatable with `turbulence.corner_wall = "faster"`, but the default is still `"first"`, with which rounding chooses. Whether the default changes is the maintainer's decision. The variable-density solver gets its own choice with F-1585.
