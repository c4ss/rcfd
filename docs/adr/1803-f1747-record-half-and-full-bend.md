# ADR 1803: F-1747 record: a symmetric bend as a half and as a full model

Status: **RECORD, 2027-01-01.** The item F-1747 (friction on tetrahedra) is parked as partial. This record keeps what its runs showed about half and full models of a bend, and adds one sentence to the docs. Nothing in the program changes.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead.

## The case

A square duct (side 1, mean speed 1, Reynolds 1e5) with a bend of 90 degrees on the centre line's radius `R`, length 1 before it and 3 behind it, uniform inflow. `k_omega_sst`, `simplec`, `linear_upwind` with `barth_jespersen`, `turbulence.convection = "upwind"`, 22 layers from 2e-4 on the walls. "Half": a symmetry plane in the middle. "Full": four walls. Tetrahedra have prisms on the walls. The loss is the difference of the mean pressure between inlet and outlet over `rho U^2 / 2`; it holds the wall friction, so it is no bend coefficient of a handbook.

## The loss

Half models, run [53077081758](https://github.com/c4ss/rcfd/actions/runs/53077081758), cells over the height:

| | 20 | 30 | 40 |
|---|---|---|---|
| `R` 1.0, bricks | 0.4192 | 0.4117 | 0.4062 |
| `R` 1.0, tetrahedra | 0.4229 | 0.4215 | not run |
| `R` 1.2, bricks | 0.2891 | 0.2865 | 0.2847 |
| `R` 1.2, tetrahedra | 0.2905 | 0.2888 | not run |

Full against half, `R` 1.0, 20 cells, runs [53064297505](https://github.com/c4ss/rcfd/actions/runs/53064297505) and [53096843117](https://github.com/c4ss/rcfd/actions/runs/53096843117), mean of the last 300 iterations:

| | half | full | |
|---|---|---|---|
| bricks | 0.4192 | 0.4320 | +3.0 percent |
| tetrahedra | 0.4229 | 0.4394 | +3.9 percent |

## The full model leans to one side

Its flow is not its own mirror image across the middle plane. The distance from the mirror image is rms 0.25 (bricks) and 0.27 (tetrahedra) of the mean speed, largest 1.4 and 1.55, 0.8 behind the start of the bend. It is as large in the mean of 15 states (tetrahedra) as in each of them.

**Both sides exist, and they are equal.** Run [53112368938](https://github.com/c4ss/rcfd/actions/runs/53112368938) repeated the bricks with a starting flow across the duct of +0.05 and -0.05. "Lean" is the speed along the duct at `z > 0.5` less that at `z < 0.5`, behind the bend.

| Starting flow across | lean | loss | leaves the half model's loss by 1 percent at iteration |
|---|---|---|---|
| 0 | -0.153 | 0.43193 | 839 |
| +0.05 | +0.152 | 0.43195 | 711 |
| -0.05 | +0.151 | 0.43188 | 791 |

The first is the mirror image of the other two: rms 0.006 and 0.010 apart after mirroring, about as far as the second is from the third (0.007), and that is the swing below. Before the bend they agree to 1e-5.

**What chooses the side is not the sign of the start.** Written down before the run was: opposite starts that lean to opposite sides mean that the start chooses; the same side for both means that the program pushes, a fault; anything else is reported as it is. The two opposite starts do lean to the same side, but the start without a flow across leans to the other one. So it is the third case:

- A fixed push of the program to one side is not seen: it would have to send all three to the same side, and it would make the two leans unequal.
- The program is not out of it either. The case and its mesh are symmetric, and a start without a flow across holds no side. That run can only have got its side from the program: the order of the cells, the direction of a sweep, the tolerance of the linear solvers. Likewise an exactly mirrored start would otherwise give the exactly mirrored flow.
- How large that unevenness is before the flow amplifies it has not been measured.

All three runs follow the half model's loss for 700 to 800 iterations before they leave it, so the symmetric flow is a solution that does not hold.

## The full model does not come to rest

| | bricks, half | bricks, full (three starts) | tetrahedra, half | tetrahedra, full |
|---|---|---|---|---|
| velocity residual at the end | 1.4e-7 | 5.0e-3 | 1.3e-4 | 5.6e-3 |
| loss in the last 1000 iterations, lowest to highest | at rest after 857 | 1.3 percent | below 0.01 percent | 2.8 percent |
| strongest period, iterations | | 29 | | 20 |

The mean does not drift: means over 250 iterations agree within 0.05 percent. In bricks the residual first falls to 1.3e-4 (iteration 1000 to 1130), when the flow already leans, and then rises and stays. Lean and swing are therefore two things.

**Where it swings.** Bricks: the two runs that lean to the same side, at different points of the swing. Tetrahedra: one run after 4000 and 4300 iterations. Rms of the change of velocity in the core:

| | bricks, core | its inner half | its outer half | tetrahedra, core |
|---|---|---|---|---|
| bend, second half | 0.0007 | 0.0010 | 0.0004 | 0.010 |
| 0 to 0.5 behind | 0.010 | 0.014 | 0.002 | 0.030 |
| 0.5 to 1 behind | 0.013 | 0.018 | 0.003 | 0.016 |
| 1 to 2 behind | 0.011 | 0.016 | 0.004 | 0.005 |
| 2 to 3 behind | 0.006 | 0.008 | 0.002 | 0.001 |

Before the bend it is 1e-5 or less in bricks. So both swing behind the inner side of the bend, bricks further downstream and less.

These are iterations of a steady solver, not times. Whether their mean is the mean of the flow in time is F-1789 (ADR 1845).

## What a user should take from it

A symmetry plane forbids the lean. Here the half model gives 3 to 4 percent less loss, and it comes to rest where the full one does not. That is this tight square bend; other parts may differ by less, and nothing here says by how much. The docs say so at the symmetry planes.

## Not covered

One Reynolds number, one turbulence model, full models only at `R` 1.0 and 20 cells. No measurement says which of the two is nearer to a real bend. The round pipe of F-1781 with the same radius and 40 diameters of inflow came to rest as a full model.
