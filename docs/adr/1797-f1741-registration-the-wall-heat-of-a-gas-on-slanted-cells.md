# ADR 1797: F-1741 registration: the wall heat of a gas without species on slanted cells

Status: **REGISTERED 2026-12-31, before the code and the runs.**

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Branch `f1741-slanted-wall-heat`, on top of F-1697 (ADR 1782).

Size (agent): small, one pull request

## Why

`reports.<name>.type = "heat_flow"` with `fluid.density = "ideal_gas"` or `"real_gas"` sums `k dT/dn |S|` over the faces of the patch, with the slope from the cell centre to the face. Where the line from the centre to the face is not normal to it, as on nearly every tetrahedron at a wall, that slope holds a part along the wall. The energy equation takes this part out with the gradient of the cell; the report does not. **So the run is right and the number printed for it is not, and nothing says so.** The error was found while the balance of ADR 1780 (amendment 5) was made exact: there it was 1.7e-4 of the energy. F-1555 (ADR 1693, amendment 8) has repaired it for a gas of several species.

## Decision

**D1.** `heat_flow_out` takes the slanted part into account as the energy equation does: on faces with a given temperature, with the least-squares gradient of the temperature.

**D2.** Only with an energy scheme for which the equation has this part (`linear_upwind`, the TVD schemes, `quick`). With `upwind`, `central` and `blended` the equation leaves it out as well, so there the report agrees with a flow that is itself wrong on slanted cells. That is another fault, in the equation; it is not repaired here, and the page says so.

**D3.** A face whose slant is below 1e-12 of its area counts as straight, so on boxes no bit moves.

**D4.** No existing test, stored value or golden is edited. If the hosted run shows one that moves, the repair stops and the list goes to the maintainer.

## What can move, by reading

A value moves only if it is a wall heat of this solver, on cells slanted at the wall, with one of the schemes of D1.

| Reader of `heat_flow_out` in main | Mesh | Expected |
|---|---|---|
| `varden_cavity.rs` | graded box | no change (D3) |
| `varden_limits.rs`, `linear_upwind` | graded box | no change (D3) |
| `varden_transient.rs`, `central` | box | no change (D2, D3) |
| `varden_transient_cavity.rs` | graded box | no change (D3) |
| `report_conductivity_vd.rs` | nozzle | reads the case only, no number |
| goldens and examples with `ideal_gas` and a `heat_flow` report | none found | |

The fields of a run do not depend on this function. The balance of ADR 1780 does, and keeps its own sum.

| Row | Check | Limit | Source of the limit | Estimate | Kind |
|---|---|---|---|---|---|
| H1 | box of tetrahedra, two walls at given temperatures, the exact linear temperature put in: heat through both walls against `k dT/L A`, `linear_upwind` | 1e-10 | a gradient by least squares is exact for a linear field | 1e-14 | code verification |
| H1c | the same with `upwind`, which D2 leaves alone: relative error | at least 1e-3 | shows that H1 can fail | unknown | control |
| H2 | the same box closed, gas of 300 K, walls 400 K, 20 steps in time: the heat reported at the end of each step times its length against the energy gained | 1e-5 | the balance of ADR 1780 reached 2.6e-8 with the slope of the total enthalpy; the slope of the temperature leaves out the kinetic energy | 1e-7 | code verification |
| H3 | every test in the table above and the hash tables of the solver | unedited, green | D4 | green | no regression |

**Planted fault:** the slanted part with the other sign. H1 must fail.

**Not claimed:** that the gradient at the wall is well resolved, or anything about measured heat transfer.

## Amendment 1, 2026-12-31: H1 and H1c with a temperature that changes along the wall too

The run with the planted faults (53044023686) showed that H1 cannot fail and H1c cannot hold: with the fault planted H1 passed, and H1c, which asks for an error of 1e-3, read 6.7e-16. The slanted part of a wall face lies in the plane of the wall. A temperature that changes along x alone has no slope there, so at the two walls normal to x the part is zero with either sign and with either scheme. H2 failed with the fault, as it should.

Both rows now put `T = 300 + 100 x + 50 y` in. The heat through the two walls stays `k 100 A`. The slope from the cell centre alone is then 25 percent off on this mesh (computed from the mesh, without the solver). Limits, scheme and mesh stay, and the planted fault too. This is written before the changed test ran.

## Amendment 2, 2027-01-01: the energy in H2 was written wrongly

On the repaired code H2 failed (run 53080362740): 4938.9 J reported, 790.2 J gained. The test is at fault, not the solver. The inner energy of a cell is `p V cv / R = p V (cp / R - 1)`, and the test divided by `cp / R - 1 = 2.5` instead. Heat over gain is 6.25 = 2.5 x 2.5 in every step, for two conductivities, two time steps and with `upwind` too (probe in run 53082042286). The solver's own balance of each step (ADR 1780) closed to 7e-6 J of 264 J there.

So amendment 1 was wrong to say that H2 failed with the fault planted "as it should": it failed whatever the code did. The formula is corrected; the limit of 1e-5, the case and the other rows stay. Written before the corrected test ran.

## Results, first rows, 2027-01-01

Run 53082902344 (Windows), after amendment 2.

| Row | Result | Limit | Verdict |
|---|---|---|---|
| H1 | 2.2e-16 and 1.7e-15 | 1e-10 | passed |
| H1c | 0.247 and 0.253 | at least 1e-3 | passed |
| H2 | 4938.9171 J reported, 4938.9170 J gained, 2.2e-8 apart | 1e-5 | passed |
| H3 | not run yet | unedited, green | open |

The planted fault is caught: H1 reads 0.51.

**Without the repair**, same tests, the code of `c856f5e42`: the linear temperature is off by 25 percent, and in H2, walls of one temperature around cold gas, 5318.3 J are reported for 4938.9 J gained: **7.7 percent too much**. That mesh is coarse (4 bricks to a side, each cut into tetrahedra) and the heating is at its start. The 1.7e-4 under "Why" was one case and no measure of how large the error can be.

## Amendment 3, 2027-01-01: on its own, on main

The repair goes to `main` before F-1555, F-1695 and F-1697, on the lead's word, since it corrects a printed value of today. The branch is `f1741-gas-wall-heat`, from `9900b228d`, with the commits of this item alone. The code of D1 to D3 is the same. What differs: the vector of the slanted part is formed in `heat_flow_out` itself, because the function that the older branch borrowed belongs to F-1555, and the balance of ADR 1780, which the older branch kept apart, does not exist on `main` yet. Rows, limits, tests and the planted fault are unchanged and run again on this branch. ADR 1693, 1780 and 1782 are named in this record and are not on `main` yet.

## Results on main, 2027-01-01

Run 53088875303 (Windows) on `083f7d92a`: 44 test files, 252 passed, 0 failed, 32 ignored as before. H1, H1c and H2 pass on this branch too. **H3 passed:** every reader of the table above and the hash tables of the solver are green and unedited, so no stored value moved. Clippy of `rcfd-fv` and `rcfd-api` with their tests is clean on the branch of F-1745, which contains this one. The planted fault was caught on the older branch (run 53082902344); on this one it runs in the pull request.

What moves for users: the printed `heat_flow` of a gas at walls of slanted cells, with `linear_upwind` or a TVD scheme. 7.7 and 25 percent are two measured cases, not a bound.

## Amendment, 2027-01-01, before the run: a warm turbulent gas on slanted cells

#1572 (F-1503, ADR 1646: k-omega SST in the variable-density solver) changes `VarDensitySolver::heat_flow_out` too. Git joins the two without a clash, and the join is wrong, found by reading: the energy equation takes the eddy part of the conductivity for the whole flow through a wall face, but the reported heat took it for the straight part only and the laminar conductivity for the part along the wall. The temperatures are right, the reported wall heat of a turbulent gas on slanted cells is not. Both parts now take the same conductivity. Without a turbulence model nothing changes, not even in the last bit.

Two functions of #1572 stand before `heat_flow_out` now instead of behind it, so that the planted fault of this item applies unedited.

The rows. The heated channel of row K2 of ADR 1646: 20 by 1, 60 by 40 cells, Reynolds 25,000, gas at 2, walls at 3, SST with the law of the wall, `linear_upwind`, 3000 iterations. Once with straight cells, once with every inner point moved along the channel by `0.6 y (1 - y) sin(pi x / 20)`. Walls and ends stay where they are, and the cells at the walls lean by up to 31 degrees.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S8 | slanted cells: heat of the two walls and the two ends against what the gas carries away, over the heat of the walls | 1e-6 | K2 of ADR 1646 holds 1e-8 on straight cells; the gradient here is iterated | 1e-8 | 100 | code verification |
| S9 | heat of the walls, slanted against straight cells | 5 percent | the least that the missing part cost on tetrahedra in F-1745 (5 to 18 percent, ADR 1801) | 2 percent | 2.5 | solution verification |

`linear_upwind` carries the part along the wall in the energy equation by itself, so this state needs nothing of F-1745. With `upwind`, `central` and `blended` that part is missing until F-1745; the same two rows with `upwind` belong there. k, omega and momentum keep their own missing part on slanted cells, and S9 holds their share as well.

**Planted fault:** the part along the wall with no more than the laminar conductivity, as the plain join had it. S8 must fail.
