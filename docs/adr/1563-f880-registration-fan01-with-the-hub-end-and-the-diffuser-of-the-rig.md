# ADR 1563: F-880 registration: FAN-01 with the hub end and the diffuser of the rig

Status: **REGISTERED 2026-12-25, written before any code of F-880 and before any flow run.** Meshes of the existing generator were probed without a flow and the published CAD was read; both are disclosed below. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f880-fan01-rig-outlet.md` ([the brief](briefs/f880-fan01-rig-outlet.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 8. Branch `f880-fan01-rig-outlet` from `origin/main` fde8eceac.

Size (agent): done; 5; 8; 0; 172177

## What is known

[ADR 0762](0762-f870-registration-fan01-design-point-state-band-and-ranked-gap.md): the passage of the rotor alone, with a cylindrical hub through the outlet, gives 73.99 Pa against the measured 126.46 Pa. The measurement is taken from the chamber to the room, behind a hub that ends and a diffuser. [ADR 0769](0769-f883-registration-fan01-wall-pressure-behind-the-rotor.md) could not tell whether the larger part of the miss is the rotor's or the installation's. The mesh of ADR 0762 has 83.37 degrees and a skewness of 3.765 against the gates of 70 and 2.0.

## The rig, from the open record

Zenodo doi:10.5281/zenodo.23943494 (version 6, CC BY 4.0), read on 2026-12-25: the description `LA_Case4_AxialFan_measurements.pdf` (MD5 056fc203852d6186a583f3ade8f2603b) and `cad_model.zip` (MD5 74c76ea064f9b26505ad3ee955078be1), both equal to the record's checksums. x counts from the upstream hub face, as in the description. The surfaces of the CAD file were evaluated in assembly coordinates by a reader written for this (`E:/projects/cfd/w49i-work/f880-fan01-rig-outlet-scratch/py`); it finds the hub radius 124, the duct radius 250 and the hub end 104.5 mm of the description again.

| Item | Value [mm] | Source |
|---|---|---|
| Hub radius, duct radius, tip gap | 124, 250, 2.5 | description, Table 1, p. 3 |
| Leading edge at the root | x = 21.6 | description, Table 3, p. 4, and Figure 4, p. 6 |
| **Rear hub face** | **x = 104.5** | description, Table 3, p. 4, and Figure 4 |
| Duct and diffuser joint | x = 145.0 | description, Table 3 |
| **Diffuser**, inner surface | **a cone from r = 250 at x = 146.5 to r = 275 at x = 274.5** (11.05 degrees against the axis) | CAD, conical surface with the trim ends 146.5 and 274.5 |
| Bore of the outlet flange | r = 277, x = 274.5 to 286.3 | CAD |
| **Diffuser outlet** | **x = 286.3** | description, Table 3 |
| Shaft behind the hub | r = 20 to x = 86.5, then r = 19 to x = 203.5 | CAD |
| Rear of the hub | open: a ring from r = 118 to 124, inside it a hollow of 100 mm depth | CAD, face at x = 104.5 with two edges |
| Bearing housing; plate at the outlet | r = 55, x = 222.5 to 267.5, flange r = 79; r = 85, x = 267.5 to 286.5 | CAD |

**Assumptions of the model, each with its estimated effect on the pressure rise**

| Assumption | Effect |
|---|---|
| The rear face is closed, the hollow is left out | None to first order: the air in it turns with the hub. Friction in it is below 0.002 N m or 0.1 % of the torque (rotating disc, moment coefficient 0.005) |
| The shaft goes on with r = 19 to the outlet; housing, plates and struts are left out | Run **H** puts r = 55 in place of 19 along the whole length, which blocks 4 % of the outlet: by the axial dynamic pressure alone -1.7 Pa |
| The step of 2 mm at x = 274.5 is left out, r = 275 to the outlet | 1.5 % of the area, 0.6 Pa |
| The edge of the hub (radius about 1.5) is sharp | not estimated, small: the flow leaves there in either case |
| No inlet nozzle, and the hub reaches forward to the inlet, as in ADR 0762 | The loss of a nozzle is 1 to 3 % of 31 Pa: below 1 Pa. The nose of the hub: not estimated |
| Air at rest in the room stands at the edge of the jet as it leaves (station below) | Run **L** lets the pipe go on for 0.3 m |
| Density 1.2 kg/m^3 | as in ADR 0762; F-877 is open |

## Probed before this registration, without a flow

Hosted run 51843295900, meshes only, `offset_seam_settled` on the 16 sections of ADR 0075, which had never been tried. A passage that **ends at the rear hub face** (`axial_extent` 0.1829 m, leading edge at the root at 0.1) is built with every set of counts: 43764, 83822, 137124 and 273408 cells with 58.9, 60.8, 59.2 and 59.9 degrees, skewness 0.31 to 0.48, aspect ratio 132 to 180. With the length of ADR 0762 (0.4 m) the angles are 51 to 54 degrees; the skewness is 2.009 and the aspect ratio 368 on the first of them. So the gates of ADR 0762 can be met, and the counts below follow from this.

## D1. The rear duct

`crates/rcfd-mesh/src/rear_duct.rs`: a passage mesh goes in, a longer one comes out. The outlet of every passage is a plane z = const.

1. **Behind the annulus**: every face of the outlet is drawn on in the axial direction through `n_rear` layers. Its angle stays; its radius goes from `r` to `r_hub + (r - r_hub) (R(z) - r_hub) / (R(0) - r_hub)` with the casing `R(z)`, a line through the given points.
2. **Behind the hub**: the edges of the outlet on the hub are drawn inwards through `n_shaft` layers of cells down to the shaft, and on through the same axial layers. The rear hub face is the wall in front of them.
3. **Cell heights**: the first cell of the passage at the rear face, at the shaft and on the inner side of the line r = `r_hub`, then growing with `growth` up to an even size. The points of the casing are planes of the grid.
4. **Patches**: the new outlet takes the name `outlet`, the casing goes on as `shroud`, the periodic pair goes on; new are the walls `hub_end` and `shaft`. All cells are in the zone `rotor`.

The nodes and cells of the passage are not touched. Both sides of the periodic pair are exact images, because only angles of nodes that are images already are used.

## D2. The keys

Five additive keys of `mesh.fan`, off by default and then neither written nor part of the settings hash: `rear_z` [m] (list, positions behind the outlet plane), `rear_radius` [m] (list, casing radius there), `shaft_radius` [m], `n_rear`, `n_shaft`. An empty `rear_z` means no rear duct. Refused with the key: lists of different length, positions that do not grow, a casing not above the hub, a shaft not between zero and the hub, a wall steeper than 45 degrees, other rear keys without `rear_z`. The same names are parameters of `build_mesh`, and the cell count before the build includes the rear duct.

## The meshes

`offset_seam_settled`, first cell 0.565 mm (y+ about 30, as in ADR 0762), growth 1.2, two cells in the stack. The wall distance stays the same on all, so that the wall treatment does.

| Mesh | `n_up, n_chord, n_down, n_side, n_nose, n_core, n_span, n_gap, n_bl` | `n_rear`, `n_shaft` |
|---|---|---|
| **M1** | 12, 24, 12, 20, 6, 1, 21, 10, 2 | 30, 18 |
| **M1y**, more cells across | the same with `n_side` 40 | 30, 18 |
| **M2**, every count 1.41 times | 17, 34, 17, 28, 8, 2, 30, 14, 2 | 42, 25 |

Cell cap 700 000. If a mesh is refused or misses a gate, no flow runs on it, and an amendment before the run names another.

## The case and the runs

The operating point, fluid and walls of ADR 0762: 1.4032 m^3/s, 1486 rpm, k-omega SST, rotating frame. The scheme is `tvd_minmod` in place of the limited `linear_upwind`, which ends in a cycle on this fan (ADR 0110); in ADR 1546 it settled on another fan. `upwind` for at most 1000 iterations, then `tvd_minmod`; a run stops at 3000 if settled, else at 6000; means over the last 1000. Settled as in ADR 1546: torque and pressure rise stand still.

| Run | Geometry | Outlet | Meshes |
|---|---|---|---|
| **A** | rotor only, hub through the outlet, `axial_extent` 0.4 as ADR 0762 | fixed pressure, as there | M1, M1y, M2 |
| **B** | the rig: hub ends at 104.5, duct, diffuser to 286.3, shaft r = 19 | `radial_equilibrium_outlet`, frame rate set | M1, M1y, M2 |
| **H** | B with a shaft of r = 55 | as B | M1 |
| **L** | B with 0.3 m of pipe r = 275 behind the diffuser | as B, there | M1 |

Eight runs. **Hours**: 7e-6 s per cell and iteration and 4000 iterations with about 50 000 to 330 000 cells give 11 job hours, 19 if every run needs 6000. The budget is 40, at most two jobs at a time.

## Stations and quantities

- **Pressure rise, as measured**: from the air at rest in the chamber to the room. Chamber: the total pressure in the absolute frame at the inlet, as in ADR 0762. Room: the static pressure at the **edge** of the flow in the plane x = 286.3 mm, the mean over the outlet faces with r above 0.97 of the casing radius there, weighted with the area. The room is imprinted on the edge of a jet and not on its mean, since swirl lowers the pressure inside (ADR 1413). For A the room is the fixed pressure of the outlet, as in ADR 0762. For L the station stays at x = 286.3 mm, and the value at its own outlet is stated as well.
- **Beside it** for B: the same with the area mean of the outlet.
- **Shaft power**: torque on `blade`, `hub`, `hub_end` and `shaft` times the speed. For A `blade` and `hub`.
- **Casing pressure** at x = 90 mm against the chamber, the mean over the circumference; measured 113.90 Pa (ADR 0769).
- **Bands**, unchanged: 29.75 Pa and 32.98 W (ADR 0762), 22.34 Pa (ADR 0831). They come from another mesh family and are not narrowed here; the uncertainty of the measurement is still missing in them (F-877).

## Checks

`crates/rcfd-mesh/tests/rear_duct_f880.rs`, `crates/rcfd-api/tests/fan01_rig_outlet_f880.rs`.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| G1 | every mesh of B: angle, skewness, aspect ratio | `<= 70` degrees, `<= 2.0`, `<= 300` | acceptance; the gates of ADR 0762 | 60; 1; 200 | 10; 1; 100 | code verification |
| G2 | the hub ends at x = 104.5 mm and the casing follows the contour: largest distance of a node of `hub_end` from its plane, of `shroud` from `R(z)`, of `shaft` from its radius | `<= 1e-12` m | the table of the rig | 1e-16 | 1e4 | code verification |
| G3 | volume of the added cells against that of the bodies of revolution, their arcs replaced by the chords of the grid | `<= 1e-12` relative for a cylinder; `<= 1e-3` with the cone | cells between planes; the cone is a line per layer | 1e-15; 1e-4 | 1e3; 10 | code verification |
| G4 | points and cell volumes of the passage inside the longer mesh | equal bit for bit | D1 | equal | exact | unchanged default output |
| G5 | cells of the built mesh against the count before the build | equal | the cell cap | equal | exact | code verification |
| G6 | every refusal of D2 names its key | as said | negative control | met | exact | code verification |
| G7 | a case without the keys: text, hash and mesh | as before | defaults; the existing tests that pin them, not edited | equal | exact | unchanged default output |
| A1 | mass balance of every run | `<= 1e-3` | ADR 1381 | 1e-10 | 1e7 | solution verification |
| S1 | every run settles by 6000 | as said | the criterion of the case above | A yes; B at 60 % | none | solution verification |
| **P1** | **pressure rise of B on M2 against 126.46 Pa** | **`<= 29.75` Pa** | acceptance; ADR 0762 | 105 Pa, distance 21 | 1.4 | validation |
| P2 | shaft power of B on M2 against 333.30 W | `<= 32.98` W | ADR 0762 | 325 | 4 | validation |
| P3 | casing pressure of B on M2 against 113.90 Pa | `<= 22.34` Pa | ADR 0831 | 70 to 90 | 0.5 to 1: a miss is likely | validation |
| P4 | the change of the pressure rise, B less A, on M2; and B less the 73.99 Pa of ADR 0762 | stated | acceptance | +30 Pa | none | validation |
| E1 | that change is no mesh error: three times its difference between M1 and M2, and between M1 and M1y | each below the change | ADR 1397, the factor 3 where no order is known | 3 x 4 Pa | 2.5 | solution verification |
| E2 | pressure rise of H and of L less that of B on M1 | stated | the assumptions above | -2; +5 Pa | none | solution verification |

In the suite: G2 to G6 on small meshes and G1 for M1. The other meshes and the flow runs are ignored tests, run hosted.

**Mutations** (hosted): MU1 the casing behind the passage stays a cylinder, G2 must fail (committed); MU2 the core block starts one layer late, so that the rear face has a gap, G3 must fail; MU3 the count before the build leaves out the core, G5 must fail.

## What I expect

The meshes meet the gates: 85 %. B settles on M1: 60 %, since the air behind a blunt hub can swing. P1 is met: 45 %. P2 is met: 90 %. P3 is missed: 65 %; it lies in front of the hub end and belongs to the rotor for the most part.

## Decision rule

**Done** if the passage is built by D1 and D2, G1 to G7, A1 and E1 are met, S1 is met by A and B on M1 and M2, and P1 to P4 are stated with their numbers; the acceptance says that a miss is recorded as a miss, so a missed P1, P2 or P3 is an answer. **Partial** if a run of B does not settle or E1 is missed: then the numbers are samples with their range. F-870 is not changed here; what this means for it is a proposal to the lead.

## Not covered

Housing, plates and struts as bodies; the hollow of the hub; the nozzle; the room behind the diffuser; the uncertainty and density of the measurement; other operating points; a run in time; the velocity profiles of ADR 0765.

## Open questions

None.

## Amendment 1 (2026-12-25, after the code was written, before any test, mesh or flow run of it)

Found while writing the code; no number of the meshes or the flow is known yet.

1. **G4** asked for equal volumes bit for bit in all cells. A cell with a face on the old outlet and on another patch lists its faces in another order in the longer mesh, so its sum may round differently. For the cells at the old outlet the limit is `1e-14` relative; all others, and all points, stay bit for bit.
2. **Passage A, `n_down`**: 20 on M1 and M1y, 28 on M2, in place of 12 and 17. Its rear is 0.3 m long and not 0.08 m; the probe with 12 gave a skewness of 2.009 and an aspect ratio of 368.
3. **Gates**: G1 is about the meshes of the rig (B, H, L), as the acceptance is. The meshes of A are measured and stated. A miss of A does not stop its run, since the passage that ADR 0762 ran misses the same gates by more.
4. **Run L** has `n_rear` 80 in place of 30, so that its cells are as long as those of B over the 0.4818 m.
5. **Settled**, written out: over the last 1000 iterations, of at least 2000, the range of wall torque, balance torque and total rise stays within 0.5 % of its mean and that of the pressure rise within 0.5 % of 126.46 Pa (0.63 Pa), and the solver's guard of growing residuals has not spoken.
6. **Casing pressure at x = 90 mm**: the mean of the face values over the cut of the plane with the casing, weighted with the length of the cut. The pressure at the station inside run L is the mean of the two cells at each face there.
7. **A gap in the duct** is refused by the generator itself, so MU2 shows as a refusal.
8. **Convection of k and omega** is `upwind`, as in ADR 1546.

## Addendum 1 (2026-12-25): stage 0, tests and meshes

Hosted run 51848144193. G2, G3, G4, G6, G7 and the three mutations are as registered. G2: 1.1e-16 m. G3: 8.8e-15 for the cylinder and 2.4e-15 with the cone. G4: no difference at all, also at the old outlet.

| Mesh | Cells | Angle [degrees] | Skewness | Aspect ratio | Gates |
|---|---|---|---|---|---|
| B-M1 | 128424 | 58.01 | 1.748 | 120.7 | met |
| **B-M1y** | 231864 | 58.13 | **2.497** | 171.3 | **missed** |
| B-M2 | 357446 | 57.30 | 0.778 | 139.6 | met |
| H-M1 | 128424 | 58.01 | 0.306 | 120.7 | met |
| L-M1 | 250924 | 58.01 | 1.748 | 120.7 | met |
| A-M1 | 66084 | 53.98 | 0.502 | 189.1 | met |
| A-M1y | 120644 | 58.11 | 1.357 | 231.9 | met |
| A-M2 | 184770 | 55.91 | 0.462 | 189.3 | met |

- **G1 is missed by B-M1y.** The cause is the block down to the shaft. The centroid of a cell of radial length `d` at the radius `r` lies `d^2 / (12 r)` outside the middle of its side faces, 0.3 mm for 10 mm at 30 mm, and with 40 cells to the seam its neighbours are only about 0.2 mm away. The shaft of r = 55 mm (H) has 0.306.
- **G5 failed on one of its five passages**, the older `c_grid`: 17040 counted, 17033 built. The surplus of 7 is one cell per gap layer: the count that was there before takes two cells over the blade's trailing edge where the generator makes one. It is in the passage, not in the duct, and errs on the safe side of the cell cap. It is not changed here.
- Twenty and ten iterations in two parts were made of A, B and L on M1, to try the runner: 0.24, 0.55 and 1.2 s per iteration. Their numbers mean nothing and decide nothing.

## Amendment 2 (2026-12-25, before any registered flow run)

1. **M1y has `n_shaft` 26** in place of 18. By the formula the skewness falls with the square of the length, to about 1.2. It is measured again; if it misses, no flow runs on it.
2. **G5** compares the cells that the duct adds, counted and built, on the five passages, and the whole count on the meshes of the runs. The limit stays "equal".
3. **Hours**: at the measured speed and 7000 iterations each, all eight runs together take at most 13 job hours.

## Addendum 2 and amendment 3 (2026-12-25, before any registered flow run)

Hosted run 51850376593 ended before its flow runs: G5 stopped because the generator refuses the small default passage with `offset_seam` ("cell (2, 4) of block C is folded"). That is the known refusal of these constructions on a coarse mesh and lies in the set-up of the test, not in the duct. The other three passages are equal, MU3 is caught by its assertion on the count (`g5` line 286), and **B-M1y now meets the gates: 253464 cells, 58.13 degrees, skewness 0.699, aspect ratio 171.3**.

**Amendment 3**: G5 takes for `offset_seam` the small fan of ADR 1412, on whose counts that construction is known to be built. `offset_seam_settled` is covered by the whole count of B-M1, which is in the suite too.

## Amendment 4 (2026-12-26, before the repeated run; A-M1, A-M2 and B-M1 had ended, B-M2 had not)

In hosted run 51851174439 **B-M1y blew up in its start with `upwind`**, at iteration 549. The pressure rise jumped between about 50 and 160 Pa from one iteration to the next, and the residuals stood at 0.05 from the beginning. That is the pressure mode with a period of two iterations which `docs/case-schema.md` describes for SIMPLEC on inclined faces (ADR 0084); its listed remedy is a smaller `solver.alpha_p`, 0.5 up to 70 degrees. This mesh has 58.

- **B-M1y is run once more with `alpha_p` 0.5**, start and run. The factor changes the way to a steady state and not the state. The run that blew up stays recorded, and nothing else changes.
- If it blows up again, E1 has no value from M1y and counts as missed.
- **B-M1 did not settle**: the pressure rise swings by 5.3 Pa over its last 1000 iterations against the 0.63 allowed, the torque by 0.04 %. S1 stays as it is, so the rule already says "partial". The range over the iterations 2001 to 6000 is stated beside the registered window for every run of the rig that does not settle.

## Addendum 3 (2026-12-26): the first eight flow runs

Hosted run 51851174439, 9.6 job hours. Means over the last 1000 iterations.

| Run | Cells | Iterations | Settled | Torque [N m] | Power [W] | Pressure rise [Pa] | With the area mean [Pa] | Casing at x = 90 [Pa] |
|---|---|---|---|---|---|---|---|---|
| A-M1 | 66084 | 3000 | yes | 2.32269 | 361.44 | **94.26** | 94.26 | 111.49 |
| A-M2 | 184770 | 3000 | yes | 2.33026 | 362.62 | **98.13** | 98.13 | 113.27 |
| A-M1y | 120644 | 301 of the start | blew up | | | | | |
| B-M1 | 128424 | 6000 | no, swings by 5.3 Pa (11.7 Pa over 2001 to 6000) | 2.32775 | 362.23 | **99.74** | 89.10 | 108.14 |
| B-M1y | 253464 | 549 of the start | blew up | | | | | |
| B-M2 | 357446 | 6000 | **left its solution** at about iteration 1650 | | | none | | |
| H-M1 | 128424 | 3000 | yes | 2.32789 | 362.25 | 104.26 | 92.81 | 108.44 |
| L-M1 | 250924 | 3000 | yes | 2.31168 | 359.73 | 129.12 | 97.39 | 112.18 |

For B-M2 the solver's own guard says it: "the pressure residual has grown ... the run has left its solution or never reached one, so its reported numbers are not a solution; the mesh has faces of up to 57.3 degrees, where simplec can leave its solution". The answers test printed P1 to P4 from that run; those lines have no meaning and are not used.

## Amendment 5 (2026-12-26, before the repeated runs)

1. All three failures are the same pressure mode. **Five runs are made with `alpha_p` 0.5** in start and run, nothing else changed: B-M2p, B-M1yp (amendment 4), A-M1yp, B-M1p and A-M1p. At most 11 job hours, 22 in all of the 40.
2. **Which run counts**: B-M2p, B-M1yp and A-M1yp in place of the runs that failed. B-M1p in place of B-M1 if it settles and its pressure rise lies within the range of B-M1 over the iterations 2001 to 6000; else B-M1. A-M1 and A-M2 stay.
3. **New check C1**, that the factor does not move the solution: A-M1p against A-M1, pressure rise within 0.63 Pa and torque within 0.5 %, the width of "settled". If it is missed, the runs with and without the factor are not compared with each other.
4. If B-M2p fails again there is no further run, P1 to P3 are stated from M1, and the item is partial.

## Addendum 4 (2026-12-26): the repeated runs, and the answers

Hosted run 51884572097, 9.7 job hours; with the probe and the earlier runs **20.4 of the 40 job hours**.

| Run (`alpha_p` 0.5) | Iterations | Settled | Torque [N m] | Power [W] | Pressure rise [Pa] | With the area mean [Pa] | Casing at x = 90 [Pa] |
|---|---|---|---|---|---|---|---|
| A-M1p | 3000 | yes | 2.32270 | 361.44 | 94.26 | 94.26 | 111.49 |
| A-M1yp | 3000 | yes | 2.32709 | 362.13 | **94.60** | 94.60 | 114.72 |
| B-M1p | 6000 | no, 14.3 Pa (91.3 to 105.6 over 2001 to 6000) | 2.32787 | 362.25 | 99.50 | 88.76 | 108.03 |
| B-M1yp | 5917 | yes | 2.33396 | 363.20 | **104.44** | 93.17 | 111.58 |
| B-M2p | 6000 | **left its solution again**, near iteration 1500 | | | none | | |

By amendment 5: B-M1p did not settle, so **B-M1 counts on M1**; B-M2 has no solution, so **P1 to P3 are stated from M1** and there is no further run.

### Checks

| Id | Result | Verdict |
|---|---|---|
| G1 | 57.3 to 58.1 degrees, skewness 0.31 to 1.75, aspect ratio at most 171 on the five meshes of the rig that were used; the first M1y had 2.497 | met, after amendment 2 |
| G2, G3, G4 | 1.1e-16 m; 8.8e-15 and 2.4e-15; bit for bit | met |
| G5, G6, G7 | equal; 13 refusals at their keys; text, hash and mesh as before | met, G5 after amendments 2 and 3 |
| A1 | at most 1.4e-9 for the runs that count | met |
| **S1** | A settles on all meshes. **B settles neither on M1 nor on M2** | **missed** |
| P1 | from B-M1: 99.74 Pa against 126.46, distance **-26.72** against 29.75. A sample: the run swings between 93.8 and 105.5, and at its low end the distance is 32.6 | inside the band, **not shown**, since M2 has no value and B-M1 is not settled |
| P2 | from B-M1: 362.23 W against 333.30, distance **+28.93** against 32.98 | inside the band; not shown on M2 |
| P3 | from B-M1: 108.14 Pa against 113.90, distance **-5.76** against 22.34 | inside the band; not shown on M2 |
| **P4** | B less A: **+5.5 Pa** on M1, **+9.8 Pa** on M1y; B-M1 less the 73.99 Pa of ADR 0762: **+25.7 Pa** | stated |
| **E1** | no value on M2; between M1 and M1y three times the difference is 13.1 Pa, more than the change of 5.5 | **missed** |
| C1 | A-M1p less A-M1: 0.00 Pa and below 0.001 % | met |
| E2 | H less B-M1: **+4.5 Pa**; L less B-M1: **+29.4 Pa** | stated |

### What the numbers say

- **Most of the 25.7 Pa is not the outlet.** The rotor alone, with the same hub through the outlet and the same fixed pressure as in ADR 0762, gives 94 to 98 Pa here in place of 73.99. The mesh (`offset_seam_settled` within the gates, in place of 83 degrees) and the scheme (`tvd_minmod`) changed together, so their shares are not known. All three runs of A are settled and lie within 3.9 Pa.
- **The hub end and the diffuser add 5 to 10 Pa**, where 30 were expected. The first-principles 20 Pa of the sudden expansion are in this difference only in part, since A is already diffused by its own long annulus.
- **The value of the rig depends on what stands behind the diffuser.** With 0.3 m of pipe the same place at the edge of the outlet reads 129.12 Pa, 29.4 more than with the outlet there, as much as the whole band. The area mean moves by 8.3 Pa. In B, 8 to 9 % of the flow comes back through the outlet, in L 1 %. So neither the 99.7 nor the 129.1 is "the" pressure rise of the rig: the 129 is close to the measured 126.46 by the choice of a pipe that the rig does not have, and it is not claimed as an agreement.
- **Why B-M2 failed is not known.** `alpha_p` cured the start of both M1y runs and did not cure B-M2, which has 20 % of backflow at its outlet at the end of its start already. The outlet lies in the wake of the hub; L, whose outlet lies behind it, settles. That points to the outlet more than to the pressure mode, but no run separates them.
- The casing pressure in front of the hub end is within 6 Pa of the measured one for every settled run. ADR 0769 had a miss there; that comparison is on another mesh and is not repeated here.

### Expectations

| Expected | Came |
|---|---|
| the meshes meet the gates, 85 % | yes, after one more count |
| B settles on M1, 60 % | no |
| P1 met, 45 %, at about 105 Pa | 99.7 as a sample, no value on M2 |
| P2 met, 90 % | inside, on M1 only |
| P3 missed, 65 % | wrong: inside, on M1 only |
| hours 11 to 19 | 20.4 |

Size (agent), actual: partial; 9; 22; 0; 172177

**Decision by the rule: partial.** The generator is done: the passage of the rig is built within the gates (G1 to G7). The design point was run and is stated against the band with the change as a number, but S1 and E1 are missed.

### For the lead: roadmap entries

> **F-880**: ADR 1563, 2026-12-26, partial: `mesh.fan.rear_z` and four companions put the hub end, shaft, duct and diffuser of the rig behind any fan passage; FAN-01 meets the gates for the first time (58 degrees, skewness 1.75, aspect ratio 121). Design point on 128424 cells: 99.74 Pa (not settled, 93.8 to 105.5), 362.2 W, casing 108.1 Pa against 126.46 +- 29.75, 333.3 +- 33.0, 113.9 +- 22.3. Change against the rotor alone on the same mesh +5.5 Pa (+9.8 with 40 cells to the seam), against ADR 0762 +25.7 Pa, of which about 20 come from mesh and scheme. The finer mesh of the rig left its solution twice.

> **F-133**, for its record: the C-grid `offset_seam_settled` builds FAN-01, a public blade, with 57 to 60 degrees, skewness below 2.0 and aspect ratio below 300.

> **New: FAN-01, the room behind the diffuser**. Key: an outlet placed 0.3 m further on changes the pressure rise by 29 Pa, as much as the band. Acceptance: Every limit not stated here is registered in the ADR before the run. The domain of the FAN-01 passage goes on behind the diffuser into a room wide and long enough that a room twice as large changes the pressure rise by no more than a registered share of the band; the design point settles on two meshes, or is averaged in time with the uncertainty of the mean stated; the pressure rise from chamber to room is set against the band of F-870. A miss is recorded as a miss.

> **New: FAN-01 rotor alone on a mesh within the gates**. Key: 94 to 98 Pa against the 73.99 of ADR 0762 with the same boundary conditions. Acceptance: Every limit not stated here is registered in the ADR before the run. The change of 20 to 24 Pa is split into the share of the mesh and the share of the convection scheme by the two missing combinations, each settled or recorded as not settled, and the page of FAN-01 states which of the earlier numbers rest on the old mesh.

### Open questions for the maintainer

None. The band of F-870 was registered from the old mesh family, whose three meshes run from 47 to 74 Pa; the lead may want it registered again on this one before F-870 goes on.

## Addendum 5 (2026-12-26): every flow run had `solver.simplec_boundary_compensation` off

The lead pointed to ADR 1570, which was finished on the same day: steady `simplec` leaves out its flux correction on faces with a fixed pressure unless this key is set, and a room with such openings then diverges. The key was not set in any run of this ADR, and every run has an outlet that sets the pressure. So the pressure rises above, those of A included, are subject to that finding, and it may have a part in the swing of B-M1 and the failures of B-M2. None of this was tested here. The verdicts and the decision "partial" stay.

## Amendment 6 (2026-12-26, before the runs it names): five runs with the flux correction at the openings

**Reason.** ADR 1570 found, on a room around a fan and independently of this comparison, that the program leaves out a term of steady `simplec` at faces with a fixed pressure unless `solver.simplec_boundary_compensation` is set. The lead asked for this repetition. **The measured values and all results above were known when this was written**, among them that P1 lies 27 Pa below the measurement; amendment 5 had ruled out a further run, and this amendment lifts that for these five only. Bands, meshes, stations and the limits of "settled" stay. The runs without the key stay in the record beside the new ones whatever comes out. **F-880 stays partial**, by the decision above.

**Runs**: B-M1c, A-M1c, A-M2c, B-M2c, L-M1c. The `c` stands for the key, in start and run; `alpha_p` is 1 as in the first runs, and nothing else changes. **B-M1c goes first and alone.** If it does not settle, no other of them runs and the lead decides.

**Length and "settled".** The small fan's passage stood near its old state for about 4000 iterations with the key before it moved to another (told by the lead). A run must therefore not stop because it is flat.

| Run | Iterations after the start | Flat over the last | Most minutes |
|---|---|---|---|
| B-M1c | 8000 | 3000 | 88 |
| A-M1c | 6000 | 3000 | 42 |
| A-M2c | 4500 | 2000 | 95 |
| L-M1c | 4500 | 2000 | 130 |
| B-M2c | 4500 | 2000 | 215 |

- No run stops early for being flat; only the tolerance of 1e-9 ends one, which a state on the move does not reach.
- **Settled** = flat with the limits of amendment 1, point 5, over the length in the table, and no word of the guard.
- **Rest** of an M1 run is the iteration after which its pressure rise stays within 0.63 Pa of its end. A run of 4500 counts as settled only if the rest of the M1 run with the same geometry (B for L) is at most 2500; else it is "flat, but too short to tell".
- Values are means over the last 1000 iterations as before. The budget is now 30 job hours by the lead, of which 20.4 are used; the minutes add up to 9.5, and a run cut by the clock is judged at its length.

**What is told**: the checks A1, S1, P1 to P4, E1 and E2 on the runs with the key alone, E1 without its M1y part, and each run beside its run without the key. If B-M2c does not settle, P1 to P3 come from B-M1c. The two sets are never mixed.

**The 29.4 Pa of the pipe.** At the end of every new run, and from the saved states of B-M1 and L-M1, the plane x = 286.3 mm is read: mean static pressure over the area, static pressure at the edge, the flow averages of the axial, the tangential and the radial dynamic pressure in the absolute frame, the integral of `rho c_t^2 / r` over the radius, and a profile in eight rings. The difference of L and B then splits exactly into the change of the area mean and the change of "edge less mean". If the second part follows the change of the swirl integral it is swirl; the first part is set against the change of the dynamic pressures and of the total pressure. This is a reading without a limit.

**Expected**: B-M1c settles, 55 %. Its pressure rise differs from 99.7 Pa by more than 3 Pa, 60 %. B-M2c settles if B-M1c does, 60 %.

## Addendum 6 (2026-12-26): B-M1c, and the plane of the outlet

Hosted run 51925389215, 1.6 job hours, 22.0 in all. **B-M1c was cut by its clock at iteration 6224 of 8000** (0.71 s per iteration against 0.47 for B-M1; the runners differ, so the share of the key is not known).

| Iterations | Pressure rise, mean and range [Pa] | Torque [N m] | Casing [Pa] | Backflow |
|---|---|---|---|---|
| 1001 to 2000 | 100.86, 4.79 | 2.3289 | 108.55 | 0.084 |
| 2001 to 3000 | 98.48, **19.98** | 2.3295 | 108.25 | 0.094 |
| 3001 to 4000 | 98.01, 8.87 | 2.3295 | 108.22 | 0.095 |
| 4001 to 5000 | 93.98, 0.36 | 2.3303 | 107.84 | 0.107 |
| 5001 to 6000 | 93.76, 0.17 | 2.3304 | 107.83 | 0.108 |
| 6001 to 6224 | 93.62, 0.05 | 2.3304 | 107.82 | 0.109 |

- **By the rule of amendment 6 it has not settled**: the last 3000 iterations reach back into the swing, which ended at iteration 3966. It is flat over the last 2250. So **no other of the five runs was started**.
- Its last 1000 iterations give 93.71 Pa, 362.64 W and 107.83 Pa on the casing: distances -32.75, +29.34 and -6.07. **The pressure rise lies outside the band of 29.75**, where the run without the key lay inside.
- The rest of 3966 is more than the 2500 that amendment 6 allows: **B-M2c and L-M1c at 4500 iterations could not count as settled**, whatever they gave.

### Where the 29.4 Pa of the pipe come from

The plane x = 286.3 mm in the saved last states, in Pa against the chamber:

| | B-M1 (outlet there) | L-M1 (0.3 m of pipe behind) | Difference |
|---|---|---|---|
| Edge | 99.37 | 129.11 | **+29.7** |
| Area mean | 88.88 | 97.29 | +8.4 |
| Edge less mean | 10.49 | 31.82 | **+21.3** |
| Integral of `rho c_t^2 / r` | 16.9 | 136.3 | +119 |
| By flow: static | 92.67 | 102.21 | +9.5 |
| By flow: axial head | 63.77 | 43.12 | -20.7 |
| By flow: tangential head | 18.98 | 36.54 | +17.6 |
| By flow: radial head | 4.92 | 0.02 | -4.9 |
| By flow: total | 180.33 | 181.89 | +1.6 |

(These are single states; the means over 1000 iterations differ by 29.4.)

- **It is not less loss**: the total pressure is the same to 1.6 Pa. It is another flow behind the hub.
- **Two of three parts are swirl.** In L a vortex stands behind the hub, with 11 m/s around the shaft at r = 99 mm and a core at 3 Pa, so the pressure rises by 122 Pa from the shaft to the edge. In B the core hardly turns, below 0.7 m/s up to r = 131 mm, and the pressure there is flat at 83 Pa.
- **The place of the outlet is what lets the vortex stand or not.** In B up to 2.5 m/s come back in through the core, and that air brings no swirl. In L the outlet lies behind this region.
- The remaining third is the area mean: L turns 21 Pa of axial head into swirl head and static pressure.
- Which of the two is nearer to the rig is not decided here. On the rig, room air stands behind the diffuser, which neither has.

**For a user**: an outlet through which air comes back sets the flow in front of it. The share of backflow at the outlet, 8 to 11 % in B against 1 % in L, shows it.

## Amendment 7 (2026-12-26, before the two runs it names)

The lead decided on the report of addendum 6. **The values of B-M1c at iteration 6224 were known when this was written**: 93.7 Pa, flat since 3966, outside the band.

1. **B-M1c goes on from its saved state to the registered 8000 iterations.** Its clock of 88 minutes is lifted, for one reason: an iteration took 0.71 s and not the 0.47 the clock was reckoned with. The rows of both parts are judged as one run.
2. **A-M1c** runs as registered in amendment 6, 6000 iterations after its start, on the same mesh counts as A-M1, with a clock of 120 minutes in place of 42.
3. "Settled", for both, is the rule of amendment 6 unchanged: flat over the last 3000 iterations, no word of the guard, or the tolerance of 1e-9. Values are the means over the last 1000. If B-M1c moves again before 8000, it has not settled, and that is the result.
4. **A-M2c, B-M2c and L-M1c are not made.** So with the key there is no second mesh: P1 to P3 come from B-M1c, P4 from B-M1c less A-M1c, and E1 has no value.
5. Hours: about 0.4 and 1.2, 23.6 in all of 30. The binary is that of run 51925389215.

## Addendum 7 (2026-12-26): both runs with the key have settled

Hosted run 51935954068, 0.9 job hours, **22.9 of 30 in all**. B-M1c went on from iteration 6224 to 8000 and stayed: over the last 3000 iterations its pressure rise moves by 0.42 Pa (0.63 allowed). A-M1c has not moved since iteration 59.

| On the first mesh | Rotor alone, without the key | Rotor alone, with it | Rig, without the key | **Rig, with it** | Measured | Band |
|---|---|---|---|---|---|---|
| Settled | yes | yes | **no**, 93.8 to 105.5 | yes, after 4456 | | |
| Pressure rise [Pa] | 94.26 | 93.93 | 99.74 | **93.43** | 126.46 | 29.75 |
| Shaft power [W] | 361.44 | 361.72 | 362.23 | **362.64** | 333.30 | 32.98 |
| Casing at x = 90 mm [Pa] | 111.49 | 111.73 | 108.14 | **107.81** | 113.90 | 22.34 |
| Backflow at the outlet | 0.7 % | 0.6 % | 8.5 % | **11.0 %** | | |

| Id | Result with the key | Verdict |
|---|---|---|
| A1 | 1.4e-11 and 6.2e-13 | met |
| S1 | A and B settle on M1; no runs on M2 | **missed**, for M2 |
| **P1** | 93.43 Pa, distance **-33.03** against 29.75 | **missed** |
| P2 | 362.64 W, distance +29.34 against 32.98 | inside, on one mesh |
| P3 | 107.81 Pa, distance -6.09 against 22.34 | inside, on one mesh |
| **P4** | B less A: **-0.49 Pa**; B less the 73.99 Pa of ADR 0762: **+19.4 Pa** | stated |
| E1 | no second mesh | **missed** |

- **With the key the rear of the rig changes nothing**, -0.5 Pa, in the model with its outlet at the end of the diffuser. The +5.5 Pa without it were the mean of a run that did not settle.
- The key moves the rotor alone by 0.3 Pa. It moves the rig by 6 Pa and brings it to rest.
- **For a user**: at its design point the program is 33 Pa, or 26 %, below the measured pressure rise of this fan and 9 % above its shaft power; the place of the outlet alone moved the pressure rise by 29 Pa (measured without the key), so it can be most of that gap, but whether it is needs the room behind the diffuser in the model.
- Of the expectations of amendment 6: B-M1c settles (55 %) came; a change of more than 3 Pa (60 %) came.

**Decision by the rule: partial**, as before. Built and within the gates; one settled comparison on one mesh, with P1 missed; no second mesh.

### For the lead: roadmap entries, in place of those of addendum 4

> **F-880**: as in `docs/roadmap/proposals/1563-F-880.json`.

> **F-133**, for its record: the C-grid `offset_seam_settled` builds FAN-01, a public blade, with 57 to 60 degrees, skewness below 2.0 and aspect ratio below 300.

> **New, key fan01-rig-room (F-1453, ADR 1592 by the lead)**: the rig with the room behind the diffuser; text in the proposal. It waits for F-1451.

> **Not proposed as an item, a remark**: the rotor alone gives 94 to 98 Pa against the 73.99 of ADR 0762 with the same boundary conditions; mesh and scheme changed together and their shares are not known. The band of F-870 rests on the old mesh family.
