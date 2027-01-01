# ADR 1837: F-1781 registration: the loss of a 90 degree pipe bend against measurements

Status: **REGISTERED 2027-01-01, before any mesh, case or run of this item.** The numbers below are from the sources and by hand.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Branch `f1781-pipe-bends`, on `main` 3fea4f6cc. Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): medium, one pull request. Nothing in the program changes.

## Question

In the square bends of ADR 1803 and ADR 1820 the scheme of `turbulence.convection` moves the loss by 6 to 8 percent, and nothing there says which scheme is right. Measured losses of smooth round bends are published. Can they decide it, and how far may the loss of a bend be trusted?

## Which loss

**The bend coefficient `K`** is the whole loss between a point upstream and a point downstream, at both of which the flow is that of a long straight pipe, *less* the friction of a straight pipe of the same axial length, over `rho U^2 / 2`. The axial length goes along the centre line and includes the bend. So the excess loss in the pipe behind the bend is in `K`, and the friction of the bend's own length is not.

This is equation (6) of source 1. Source 2 measures the same: the distance between the two straight lines of the pressure before and behind the elbow, where the gradient is that of the straight pipe (its figure 2).

How far behind the bend that is: source 1 found no effect of the bend beyond its piezometer 7, 23 diameters behind the first one after the bend (its figure 3), and measured the straight pipe after it. Source 3 states at least 50 diameters for Ito's tests. **Our cut is the same:** no plane at a fixed distance, but the offset of the two straight lines. Row R2 checks that both lines have the slope of the straight pipe.

The losses of the square bends in ADR 1803 are not this loss: they hold all wall friction, an undeveloped inflow, and only 3 widths behind the bend. They cannot be compared with any number here.

## Sources, read

1. K. H. Beij, "Pressure losses for fluid flow in 90 degree pipe bends", J. Res. Nat. Bur. Standards 21 (1938) 1, RP1110. Work of the U.S. Government, in the public domain there; copy of the Internet Archive, item `jresv21n1p1`. Steel pipe of 10.23 cm that had rusted, straight-pipe friction factor about 0.02 to 0.025, Reynolds 2e4 to 4e5. Table 1, and figure 8 with the results of others.
2. R. D. Coffield, P. S. Brooks, R. B. Hammond, "Piping elbow irrecoverable pressure loss coefficients for moderately high Reynolds numbers", WAPD-T-3064 (1994), OSTI 78568, written under a contract of the U.S. Department of Energy. Acrylic elbows between copper tubes, relative roughness 4e-6 and 2e-5, so smooth; Reynolds 1e5 to 2.5e6. Table 1 (fits), figures 2 to 4.
3. DTIC report ADA177836, "Evaluation and analysis of gas turbine internal flow restrictors", Internet Archive item `DTIC_ADA177836`. Gives Ito's formula for short bends and his turning factor (its table II). The text is machine-read and partly garbled. Checked: for `R/D = 1.2` and Reynolds 1e5 it gives 0.258, and the curve "Ito" in figure 4 of source 2 reads 0.26.

**Not read:** H. Ito, "Pressure losses in smooth pipe bends", J. Basic Eng. 82 (1960) 131, doi 10.1115/1.3662501: behind a payment. Whether his coefficient holds the friction of the bend's own length is known from source 3 alone ("the wall friction loss is included in the Ito formulas"). Crawford, Cunningham and Spence (Proc. IMechE E, 90 degree elbows, a summary of many sets) and NIST TN 2206 (a review): their hosts refused the download. All three are asked for.

## What was measured

`K` as defined above. Ito's formula is `0.00431 a 90 Re^-0.17 (R/D)^0.84` with `a = 0.95 + 4.42 (R/D)^-1.96`; "less friction" takes off `f (pi/2) (R/D)` with `f = 0.0156`, the smooth Colebrook value at Reynolds 2e5.

| Set | Wall | R/D = 1 | R/D = 1.5 | R/D = 2 |
|---|---|---|---|---|
| Hofmann, smooth, read from figure 8 of source 1 | smooth | 0.243 | | 0.150 |
| Ito, Reynolds 2e5, less friction | smooth | 0.237 | 0.165 | 0.133 |
| Ito, as printed in source 3 | smooth | 0.262 | 0.202 | 0.182 |
| Coffield, Reynolds 2e5 | smooth | | 0.235 | |
| Vogel, pipes of 6 to 10 inches, read from figure 8 | not stated there | 0.28 | 0.20 to 0.22 | |
| Beij, mean over Reynolds | rusted | 0.360 (0.97) | 0.214 (1.47) | |
| Hofmann, rough, read from figure 8 | rough | | | 0.30 |

Readings from the figure are good to about 0.005. The Reynolds number of Hofmann's and Vogel's points is not in source 1.

**The scatter.** At `R/D = 1` the smooth sets lie within 0.237 to 0.262, and to 0.28 with Vogel. At 1.5 they lie between 0.165 and 0.235: Coffield is 16 percent above Ito as printed and 42 percent above him less friction. Coffield's own report finds the handbooks up to 30 percent away from its data. Roughness alone changes `K` by 50 to 100 percent.

**What that means before any run.** In the square bend the scheme moved the loss by 0.035 at radius 1 and 0.022 at 1.2. If it moves `K` here by as much, that is about 14 percent at `R/D = 1`, against a spread of the smooth sets of 10 to 17 percent. So it may well not be decidable.

## Runs

Round pipe, smooth wall, **Reynolds 2e5**: inside the range of Ito, Coffield and Beij. `k_omega_sst`, `simplec`, `convection = "linear_upwind"`, no wall function in use: first layer at a `y+` of about 1. Bricks only (a square core with rings around it), so that no question of tetrahedra comes in.

- 40 diameters before the bend, 40 behind it. The inflow is uniform or a developed profile, whichever R2 accepts.
- **Full pipe**, not half: in run 53096843117 the full square bend of bricks left its mirror image and its loss rose by 3 percent. Should the tetrahedra of that run say otherwise, an amendment follows.
- `turbulence.convection` = `upwind`, `linear_upwind`, `tvd_van_leer`. A run that runs away is reported as that.
- `R/D` = 1.0 and 2.0 on two meshes, 1.4 times finer in each direction; `R/D` = 1.5 on the finer one, because Coffield measured that radius.

That is 15 runs. A flow that does not become steady counts with the mean of the last 300 iterations, and its range is given.

## Rows

| Id | What | Limit | Basis | Type |
|---|---|---|---|---|
| R1 | friction factor in the last 10 diameters before the bend against smooth Colebrook, finer mesh, each scheme | 5 percent | stated accuracy of the smooth curve, ADR 0064 | validation |
| R2 | slope of the pressure in the last 10 diameters before the bend and in the last 10 before the outlet, against each other | 3 percent | the definition of `K` needs both to be the straight pipe; 3 percent of 10 diameters is 0.005 in `K` | precondition |
| R3 | `K` on the two meshes, `R/D` 1.0 and 2.0, each scheme | 5 percent | less than the 14 percent to be decided | solution verification |
| R4 | `K` of each scheme against the smooth sets: 0.237 to 0.28 at `R/D = 1`, 0.165 to 0.235 at 1.5, 0.133 to 0.182 at 2 | inside | table above, with Ito both ways since his definition is not confirmed | validation |
| R5 | `K` at 2e5 falls from `R/D` 1.0 to 2.0 by a factor between 1.44 and 1.78 | inside | Ito as printed 1.44, Ito less friction 1.78; Hofmann 1.62 | validation |

A row that is missed is recorded as missed.

**When it counts as decided:** one scheme lies inside R4 at all three radii and another lies outside at two or more, by more than its difference in R3. Anything else is "not decidable with these measurements", and that is then the result. R1 or R2 missed: no statement about `K` for that scheme.

**If Ito's paper arrives before the runs,** an amendment settles which of the two lines is his loss and narrows R4 and R5. If it arrives after them, the limits stay and the narrower comparison is reported beside them.

## The end product

A page in the docs: what loss of a bend may be trusted to how many percent, with which settings, and what it does not hold for (rough walls, undeveloped inflow, a second bend close behind).

## Not covered

Other turbulence models, wall functions, tetrahedra, other angles, bends in series, rough walls. No stored value, no test and no default changes; no program test is added, since 15 runs of this size are too long for one.

## Amendment 1, 2027-01-01, before any run: four runs first

On the lead's word, since the hosted machines are crowded: `R/D` 1.0 and 2.0 on the coarser mesh with `upwind` and `tvd_van_leer` come first. The other 11 runs follow only if the scheme moves `K` by more than the spread of one set, at one of the two radii.

"The spread of one set" is fixed here, before the runs, as **5 percent of `K`**: Coffield's fit has a correlation coefficient of 0.96 to 0.99 and no stated scatter, and the points of Beij's first bend scatter by about 10 percent around their mean (his figure 5, read by eye). 5 percent is the smaller side of what a single set can hold, so the question is not closed too early.

If both radii stay below it, the question is closed with "the scheme does not move the loss of a developed round bend by more than a single set of measurements can tell". R1, R2 and R4 are then read for the two schemes on the one mesh; R3 stays open and is named as such, and R5 is read on the one mesh.

## Amendment 2, 2027-01-01: the rows in the form of rule 14

`scripts/process_report.py --check` found the table above without the columns of rule 14, no brief, and a size line without its five values. Limits and plan are unchanged. **This was written after the first of the four runs (`R/D` 1.0, `upwind`) had been read,** so the estimates are no forecasts. The brief is filed as `docs/adr/briefs/f1781-loss-of-a-pipe-bend-against-measurements.md` ([the brief](briefs/f1781-loss-of-a-pipe-bend-against-measurements.md)). Size in the form of rule 17: partial; 0; 1; 1; 19491.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1 | friction factor before the bend against smooth Colebrook | 5 percent | ADR 0064, accuracy of the smooth curve | 5 percent | 1 | validation |
| R2 | slopes before and behind, against each other | 3 percent | the definition of `K` in source 1, equation (6) | 2 percent | 1.5 | solution verification |
| R3 | `K` on the two meshes | 5 percent | the 14 percent to be decided, from run 53085042145 | 3 percent | 1.7 | solution verification |
| R4 | `K` against the smooth sets | inside the bands above | sources 1 to 3 | inside | none | validation |
| R5 | `K` at `R/D` 1.0 over `K` at 2.0 | 1.44 to 1.78 | sources 1 and 3 | 1.6 | none | validation |

## Note, 2027-01-01: the first of the four runs, no conclusion yet

`R/D` 1.0, `upwind`, coarser mesh, run [53114409169](https://github.com/c4ss/rcfd/actions/runs/53114409169): at rest after 1280 iterations, `K` = 0.257. Slopes before and behind the bend differ by 2.3 percent. The friction factor before the bend is 0.01462, which is 6.5 percent below smooth Colebrook (0.01564). R1 is registered for the finer mesh and will be judged there; on this mesh it would be missed. Nothing is concluded before the other three runs.

## Note, 2027-01-01: the second of the four runs

`R/D` 1.0, `tvd_van_leer`, coarser mesh, same run: `K` = 0.243 after 4000 iterations, against 0.257 with `upwind`. The residual targets were not met, but the loss at the inlet no longer changes in its fifth decimal. Slopes before and behind the bend differ by 2.5 percent; friction 0.01463, as with `upwind`. Both values lie inside the smooth sets of R4. The scheme moves `K` by 5.6 percent of the `upwind` value, just above the 5 percent of amendment 1. The two runs at `R/D` 2.0 follow; nothing is concluded before them.

## Note, 2027-01-01: the third of the four runs

`R/D` 2.0, `upwind`, coarser mesh, same run: at rest after 885 iterations, `K` = 0.110. That is below the smooth sets of R4 (0.133 to 0.182): **missed on this mesh.** Slopes before and behind the bend, 0.01462 and 0.01506, differ by 3.0 percent, at the limit of R2, and the slope behind still falls from one piece of 5 diameters to the next (0.01535, 0.01508, 0.01495). The fourth run is open, and so is what it says about the scheme.

## Note, 2027-01-01: the fourth run, and what follows from the four

`R/D` 2.0, `tvd_van_leer`, coarser mesh, same run: at rest after 1187 iterations, `K` = 0.111, against 0.110 with `upwind`. Slopes before and behind the bend, 0.01463 and 0.01506, differ by 2.9 percent.

| `R/D` | `upwind` | `tvd_van_leer` | scheme moves `K` by | smooth sets (R4) |
|---|---|---|---|---|
| 1.0 | 0.257 | 0.243 | 5.6 percent | 0.237 to 0.28: both inside |
| 2.0 | 0.110 | 0.111 | 0.8 percent | 0.133 to 0.182: **both below, missed on this mesh** |

- **The scheme is not what matters at 2.0.** At 1.0 it moves `K` by just more than the 5 percent of amendment 1, so by that rule the other 11 runs follow.
- **The fall from 1.0 to 2.0 is too steep:** a factor of 2.34 with `upwind` and 2.19 with `tvd_van_leer`, where R5 wants 1.44 to 1.78. Missed on this mesh.
- The flow behind the bend has not fully recovered after 40 diameters: its slope still falls. If the slope from before the bend is taken for the 40 diameters behind it too, `K` at 2.0 rises by about 0.017 to 0.127, which is still below the sets. So this explains a part at most. `K` as registered stays the value that is judged.

The finer mesh comes first among the 11, `R/D` 2.0 before 1.0.

## Note, 2027-01-01: order of the remaining runs changed, and the friction of the straight pipe

**Order.** On the lead's word only `R/D` 2.0 with `upwind` on the finer mesh runs now (run [53183224544](https://github.com/c4ss/rcfd/actions/runs/53183224544)). The other ten wait for it. The run of all eleven (53182907000) was cancelled before any pipe started. Rows and limits stay.

**Friction, from the stored runs.** The friction factor before the bend is 0.01462 to 0.01463 in all four, 6.5 percent below smooth Colebrook (0.01564). The coarser mesh has its first cell centre at `y+` 0.9 and layers that grow by 1.2; the finer one has 0.63 and 1.14.

**What the measurements subtract.** Sources 1 and 2 take off the friction of the straight pipe as measured in the same pipe, and we take off our own. So the low friction of the straight lengths cancels in `K`. Only Ito as printed holds the friction of the bend's own length. Compared on his terms at `R/D` 2.0:

| | `K` | with the friction of the bend's own length |
|---|---|---|
| here, `upwind` | 0.110 | 0.157 (own friction, 0.047) |
| Ito, Reynolds 2e5 | 0.133 | 0.182 |
| here against Ito | 17 percent low | 14 percent low |

If the excess loss itself were low by the same 6.5 percent, which is an assumption and not measured, `K` would become 0.118, still 11 percent below Ito and below the band. **So low friction can explain about a third of the gap to the band's lower edge, not all of it.** At `R/D` 1.0 the same correction gives 0.275 and 0.260, still inside.

## Note, 2027-01-01: the same comparison at `R/D` 1.0, and the sign of the error

Ito at Reynolds 2e5 and `R/D` 1.0: 0.237 without, 0.262 with the friction of the bend's own length (0.023 with our own friction).

| `R/D` | scheme | `K` here | against Ito | with own friction | against Ito |
|---|---|---|---|---|---|
| 1.0 | `upwind` | 0.257 | 9 percent high | 0.280 | 7 percent high |
| 1.0 | `tvd_van_leer` | 0.243 | 2 percent high | 0.266 | 2 percent high |
| 2.0 | `upwind` | 0.110 | 17 percent low | 0.157 | 14 percent low |
| 2.0 | `tvd_van_leer` | 0.111 | 16 percent low | 0.158 | 13 percent low |

**Against Ito the error changes sign with the curvature.** So these runs would overstate how much is gained by a gentler bend: `K` falls by 0.147 (`upwind`) or 0.132 (`tvd_van_leer`) from 1.0 to 2.0, where Ito gives 0.104. For comparing shapes that matters more than either value. Two reservations: this is one set of measurements and one mesh, and at 1.0 the excess with `tvd_van_leer` is smaller than the scatter between the sets (0.237 to 0.28). The lack at 2.0 is below every smooth set.

On the lead's word `R/D` 1.0 with `upwind` on the finer mesh follows run 53183224544, so that R5 has both radii on one mesh. The other nine still wait.
