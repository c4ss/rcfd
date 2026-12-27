# ADR 1571: F-1049 registration: the moment coefficient of an enclosed rotating disc on a sliding mesh with SST

Status: **REGISTERED 2026-12-26, written before any code of F-1049 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1049-rotating-disc.md` ([the brief](briefs/f1049-rotating-disc.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 8. Branch `f1049-rotating-disc` from origin/main.

Size (agent): done; 0; 0; 1; 900000

## The acceptance

> Every limit not stated here is registered in the ADR before the run. An enclosed rotating disc in a stationary housing from a published experiment (ADR 0931 Q3), meshed outside rcfd, imported from a Gmsh file with its rotor zone and interface pair declared by the region-setup items of ADR 0932, runs with SST on the sliding path with BDF2: the disc's moment coefficient agrees with the measured value within the scatter the source reports, read and located in the registration (a row of kind validation); three meshes give the GCI of the moment coefficient; y+ on the disc is reported; the same case with the rotor zone at rest and a moving-wall condition is the control, and the two moment coefficients differ by less than a registered multiple of the GCI.

## The measured value

ADR 0931 Q3 names J. W. Daily and R. E. Nece, Journal of Basic Engineering 82 (1960), 217 to 232. **That paper was not read**; it is behind a paywall. Read instead, in the text and in Fig. 48:

- **J. W. Daily, W. D. Ernst and V. V. Asbedian, "Enclosed rotating disks with superposed throughflow: mean steady and periodic unsteady characteristics of the induced flow", MIT Hydrodynamics Laboratory Report No. 64, April 1964**, open at hdl.handle.net/1721.1/142983 (sha256 of the file read: f8114d8c...6aeaff). It is a new measurement by the same group with "essentially the same" equipment (p. 21), in water, without throughflow for the points used here.

What it gives:

- Rig (pp. 21 and 22, Table 3; Figs. 6 and 7, p. 70): disc radius a = 9.0625 in, thickness 1/4 in, tip clearance 1/16 in, cylindrical housing; axial gap s = 0.625 in, s/a = 0.0690; shaft 2 in.
- Moment coefficient (p. 32): Cm = M / (rho omega^2 a^5 / 2) for **both sides**, less a computed friction of the disc's tip.
- Fig. 48 (p. 86): 12 points at s/a = 0.0690, R = omega a^2/nu from 1.75e6 to 8.4e6, and the relation of the 1960 paper, Cm = 0.0793 R^(-1/5).
- Page 51: the points lie 4.5 percent above that relation at s/a = 0.069; those of the 1960 paper lay 4 percent above it.

**The reading of the figure** (`docs/investigations/f1049-rotating-disc/fig48.csv` and `scripts/f1049_rotating_disc.py fig48`): pixels of a scan at 400 dpi, each point against the printed line beside it, so that the skew of the scan drops out. One pixel is 0.13 percent; a point is placed within about 3 pixels, 0.4 percent. The 12 points lie at 3.7, 1.6, 0.3, -3.9, 7.7, 2.2, 7.6, -7.6, 6.9, 8.5, 11.4 and 10.0 percent from the relation: **mean +4.0 percent, standard deviation 5.8 percent, range -7.6 to +11.4 percent.** The text's 4.5 percent is 0.5 percent from this mean, within the reading error of the points and the choice of what was averaged.

**The value:** R = 4.6e6, near the middle of the points on the logarithmic axis, Cm = 0.0793 x 4.6e6^(-1/5) x 1.040 = **0.003836**, scatter 5.8 percent (0.000222).

The report gives no number for the scatter. It gives the points, and their standard deviation is what is taken here. The whole range is wider, about twice that; the result says where it falls in it.

**Why not s/a = 0.1241**, the wider gap with 17 points: the text says that they lie 1 percent above the relation, and the reading of the same figure gives 3.6 percent. For s/a = 0.0690 text and figure agree. (The text also prints 0.2411 for 0.1241 of Table 3.)

**Regime.** The report assigns s/a = 0.0690 to regime IV, separate turbulent boundary layers on disc and housing (p. 51). It takes the disc's transition at R of 2.8e5 to 3.1e5 from other work (p. 9), here at r/a = 0.26. The part inside gives about 0.26^4.6 = 0.2 percent of the moment.

## What the earlier items leave open here

- F-1031 (gap: one sliding pair for a mesh) and F-1030: the interface is one cylinder. Around a disc it must lie in the tip gap, and then **the end walls of the housing lie in the rotor block**. A closed interface around the disc is not possible.
- **`rotor_walls` turns or rests all no-slip walls of the rotor block.** The disc must turn and the end wall rest. This is in no gap; it needs the key below.
- F-1046 (gap: at zero speed the sliding run is not the frozen join) does not touch it: the control has no `[mesh.sliding]`.
- F-1030: the frozen join of a sector pair is not available. The control therefore has a conforming mesh with the same section, as in ADR 1273, T1.

## Design

### The key

`mesh.sliding.resting_walls`: a list of patch names, default empty; it is left out of the hash and of the written case when empty.

- **Velocity.** The solver works in the laboratory frame on a turning mesh. A listed wall is at rest there: its faces get the condition of [ADR 0637](0637-f303-registration-sliding-interface-in-the-case-tree.md), D4, with the wall speed 0: no tangential velocity, and a normal velocity equal to the mesh flux through the face, which is zero on a surface of revolution. This is what `rotor_walls = "rest"` does for all walls. The three-level pressure gradient of BDF2 is taken for it as for a turning wall.
- **Wall distance.** The patch has `velocity = "fixed"` with value 0, so it is a wall of the turbulence model as before. The distance is computed from the wall faces of the current mesh in every step (ADR 1273). Nothing changes.
- **omega and k.** SST's wall treatments take the fluid's speed relative to the face's velocity, read from the boundary condition (`tangential_speed` in `sst.rs`). With the wall at rest that is the laboratory speed. Nothing changes.
- **Load.** A listed wall is no part of the torque that loads a solved motion.
- **Refused by name, at the key:** a name that is no patch; a patch without rotor faces; a patch whose velocity is not `fixed` with value 0; any name with `rotor_walls = "rest"`, which already rests them all; a name that `force_patches` of the motion holds; the planar slider and `[dynamic_mesh.wall_displacement]`, which are not covered.

In the library: `SlidingJoin::with_resting_walls`; the join applies its wall condition twice, to the turning walls with the speed and to the resting ones with 0. With an empty list the calls are those of today.

### The case

Lengths in a, speeds in omega a, density 1: a = 1, omega = 1 rad/s, nu = 1/4.6e6.

- **Section** (half the rig, z = 0 is the middle of the disc): disc face at z = 0.0137931, end wall at z = 0.0827586, hub at r = 0.110345 (the shaft), disc rim at r = 1, housing at r = 1.0068966. Interface at r = 1.0034483, the middle of the tip gap.
- **Sector** of 0.5 degrees with a rotational periodic pair in each block.
- **Boundaries:** disc face, rim and hub turn; end wall (rotor and stator faces) and shroud at rest; symmetry at z = 0 in the tip gap.
- **Moment:** `disc_face` alone, component `total`, times 720 for the circle and 2 for both sides: Cm = 4 x 720 x M. The rim is reported apart, since the source subtracts it.
- **Turbulence:** `k_omega_sst`, `wall_omega = "automatic"`, the model's defaults. `convection = "linear_upwind"`. Sliding: `pimple`, `bdf2`.
- **Start:** swirl 0.43 r in the cavity, the core rotation that the source tables near the rim (Table 6, p. 50: 0.42 at r/a = 0.828).

**The meshes** are MSH 2.2 files of hexahedra, written by `scripts/f1049_rotating_disc.py mesh`, with the physical volumes `rotor` and `stator` and named surfaces. The rotor and stator blocks share no node. All cell counts grow by 1.5:

| | radial, cavity | axial, cavity | rim | half the tip gap | round, rotor / stator | cells, about |
|---|---|---|---|---|---|---|
| L1 | 40 | 28 | 6 | 4 | 8 / 7 | 11 000 |
| L2 | 60 | 42 | 9 | 6 | 12 / 10 | 37 000 |
| L3 | 90 | 62 | 14 | 9 | 18 / 15 | 123 000 |

**The wall cell is the same on all three, 6.5e-4 high on the disc face and the end wall.** With Cm = 0.0038 the friction velocity near the rim is about 0.027 (from M = 2 pi integral of tau r^2 dr with tau growing as r^1.6), and y+ of the cell centre about 0.5 x 6.5e-4 x 0.027 x 4.6e6 = 40. It falls towards the hub, about as r^0.8. The wall treatment would otherwise change with the mesh and the GCI would mix two errors. In the tip gap the cells are equal and shrink with the level.

The angle between an interface face's normal and the line of the cell centres is about 54 degrees on every level (limit 70, ADR 0112). That is why the sector is so narrow: the cells round must be about as small as those across the tip gap.

### What the model leaves out

- **The sector** makes the flow axisymmetric. The source saw large periodic motions in the cavity; spiral waves cannot appear here.
- **Half the cavity:** both sides are taken as equal. In the rig the shaft enters on one side. The hub here is a cylinder of the shaft's radius over the whole gap; the rig has contoured inserts there. The source found no effect of that geometry on the torque (p. 51), which comes from the outer 10 to 15 percent of the radius.
- **The tip gap** is there with its measured width, but its middle plane is a symmetry plane. The rig has 1/8 in slots for the throughflow in the housing near the end walls; they are left out.
- **Laminar flow inside r/a = 0.26:** SST is turbulent everywhere.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| W1 | the key | laminar flow between a turning and a resting plane, both in the rotor block: `annulus_3d_cylindrical_interface`, r from 1 to 2 (interface) to 2.2, height h = 0.1, omega h^2/nu = 1e-3, `zmin` turning, `zmax` listed. At the cells nearest to r = 1.5, ten gap heights or five from every side, u_theta = omega r (1 - z/h), relative to omega r | 1e-3 | [tolerance table](../process/tolerances.md), row "Agreement with a closed form" | 1e-6 | 1e3 | code verification |
| W2 | the key | SST on the annulus and on a named sector, `euler` and `bdf2`: `rotor_walls = "rotating"` with every rotor wall listed against `rotor_walls = "rest"`: velocity, pressure, flux, k, omega, nut, wall distance | equal bits | the design: the same calls | equal | exact | code verification |
| W3 | the key | negative control of W1: without the key, the largest error at the same cells | at least 0.5 | W1 (the fluid turns as a body: error up to 1) | 1 | 2 | code verification |
| R1 | the key | each refusal of the design, at `mesh.sliding.resting_walls`, naming the patch | as said | the brief | as said | exact | code verification |
| M1 | the import | the three files import with their zones, patches and cell counts; the volume of each block against its closed form for the chords | 1e-9 relative | tolerance table, the same row, exact for the discrete problem | 1e-12 | 1e3 | code verification |
| **V1** | agrees with the measured value | Cm of the sliding run on L3 against 0.003836 | **5.8 percent** | the scatter of the source's points, above | 5 percent (an SST guess, no source) | 1.2 | validation |
| V2 | the control | Cm of the control on L3 against the same | 5.8 percent | as V1 | 5 percent | 1.2 | validation |
| G1 | three meshes | the three Cm of the sliding run change monotonically; observed order p from the ratio 1.5, and GCI = 1.25 abs(Cm3 - Cm2) / (1.5^min(p,1) - 1), as in ADR 0762 | GCI of L3 at most 5.8 percent, so that the mesh is no larger a doubt than the measurement | V1 | 1 percent | 6 | solution verification |
| G2 | the same for the control | as G1 | as G1 | V1 | 1 percent | 6 | solution verification |
| C1 | sliding against control | abs(Cm sliding - Cm control) on L3 | 1.5 GCI of the sliding run, as an absolute value | the multiple of ADR 1273, T1 | 0.3 GCI | 5 | solution verification |
| S1 | the runs have settled | the change of Cm over the last turn, each sliding run | 0.58 percent | a tenth of V1 | 0.1 percent | 6 | solution verification |
| S2 | the same | the torques on all walls add up to zero, relative to that of the disc face, at the end of each run | 1 percent | S1, scaled by the ratio of the disc's torque to the difference, rounded up | 0.3 percent | 3 | solution verification |
| Y1 | y+ | area average, least and largest on the disc face and the end wall | reported | the acceptance | 20 to 45 | none (reported) | solution verification |
| B1 | defaults | `baseline_hashes`, the case hashes and the existing sliding tests | pass, unedited | rule 3 | pass | exact | unchanged default output |
| Q1 | rule 7 | the hosted checks of the pull request; `process_report.py --check` | pass | rule 7 | pass | exact | code verification |

If the three values of G1 or G2 do not change monotonically, there is no GCI: the row is missed, the spread of the three is given, and C1 is missed with it.

**What each outcome means.** V2 is run first.

- V2 holds: model and mesh fit the regime, and the sliding runs follow.
- V2 misses and G2 holds: the miss is the model's (SST, wall functions, the sector). The sliding runs follow all the same, since C1 judges the sliding path and not the model. V1 is then expected to miss too.
- G2 misses: the meshes are not good enough. The sliding runs wait for an amendment.
- C1 misses while V2 holds: an error of the sliding path, or of the key.

**Tests.** `crates/rcfd-api/tests/resting_walls_f1049.rs`: W1, W2, W3, R1, and M1 on L1. `crates/rcfd-api/tests/rotating_disc_f1049.rs`: V1, V2, G1, G2, C1, S1, S2 judged from the committed `docs/investigations/f1049-rotating-disc/results.json`, without a solver.

**Mutations.** V-a (committed, `resting_walls_f1049.mutation.patch`): the listed walls get the speed of the rotor; W1 and W2 must fail, on Windows and on Linux. V-b: the refusal of a patch without rotor faces is left out; R1 must fail. V-c: one Cm of the record moved by 6 percent; V1 or V2 must fail.

## Cost

Before the registered runs, **a timing trial**: 50 steps or iterations of the sliding run and of the control on each mesh, no Cm read from it. It fixes the step and the length by this rule:

- Step: the largest of 3, 2, 1 and 0.5 degrees with which 50 steps on L2 stay bounded (largest speed at most 1.5 times the rim's) with two correctors and at most 4 outer iterations; the same on all meshes. The flow is steady in the end, so the step sets the cost and not the answer.
- Length: the core's angular momentum against the disc's torque gives a time of 48/omega, 7.7 turns, for an error in the start to fall by e. Runs go to 20 turns, and on until S1 holds, at most to what one hosted job of 6 hours carries: a sliding run writes no restart file.

Rough estimate, no speed measured: control 2 job hours, sliding 10 to 20. If none of the four steps stays bounded (ADR 1315 saw two correctors fail at large Courant numbers), if the trial says more than 30 in all, or more than 6 for L3, the runs stop and the lead is told. The control runs with `simplec` to residuals of 1e-6, at most 8000 iterations.

## Decision rule

**Done** if W1 to W3, R1, M1, V1, G1, C1, S1, S2, B1 and Q1 hold and the mutations are caught. **Partial** otherwise. V2 and G2 are reported and decide what follows, not the item: the acceptance asks the control only for C1.

## Not covered

Another gap, another Reynolds number, regimes I to III; wall-resolved SST; the full annulus; `resting_walls` with deforming walls and on the planar slider.

## Amendment 1 (2026-12-26, before any run; the library code of the key was written, no test and no script yet)

Reading the code and ADR 1455 for the script showed four things that do not work as registered.

1. **A sliding sector turns by at most one pitch in a step** (`periodic_sliding_step` refuses an image change other than 0 or 1). With a pitch of 0.5 degrees the steps of 3, 2 and 1 degrees are impossible, and small ones need cells round that are not so narrow. ADR 1455 also found, for another flow, that with 3 outer iterations a pair stays bounded up to a Courant number of about 9 against the turning mesh, and that BDF2 can grow earlier through the convection.
2. **The time scale was wrong.** 48/omega is the spin-up from rest. A small error of the core's rotation K decays faster, since the torque of the disc grows and that of the housing falls with it: 0.069 (pi/2) / (M (1.8/(1-K) + 1.8/K)) with M = Cm/4 gives about 15/omega, **2.4 turns**.
3. S1 at 0.58 percent a turn would leave 1.4 percent to come, more than the estimated GCI.
4. The trial has to judge the step on the finest mesh, where the Courant number is largest.

What replaces the registered text:

- **Pitch 0.4 degrees. Cells round, rotor / stator: 4/3, 6/5, 9/8. Cells across half the tip gap: 2, 3, 5.** The angle at the interface is then about 50 degrees on every level. The radial cell of the cavity at the disc's rim is 0.00172, 0.00115 and 0.00077, in the ratio 1.5; the tip gap alone is 1.5 and 1.67. About 5 000, 17 000 and 57 000 cells. Cm = 4 x 900 x M.
- **Step: the largest of 0.36, 0.27, 0.18 and 0.09 degrees with which 50 steps on L3 stay bounded**, with 3 outer iterations and 2 correctors, else with 3 correctors; the same step on all meshes. At 0.36 degrees the Courant number against the turning mesh is 8.1 on L3.
- **Length: at least 10 turns, four time scales,** and on until S1 holds, at most to what a job of 6 hours carries.
- **S1: 0.1 percent** over the last turn in place of 0.58 (about 0.24 percent then remains to come), a tenth of the estimated GCI. This is tighter.
- W1's height, viscosity and speed stay. The test uses 72 cells round, 60 for the stator.

Checks, limits and the decision rule are otherwise unchanged.

## Amendment 2 (2026-12-26, before any run; code, tests and script written)

- **M1 in the test** reads a small committed file, `crates/rcfd-api/tests/data/f1049_disc_l0.msh` (level L0 of the script, 178 cells), instead of L1, which would add 0.8 MB. The files of L1 to L3 are checked in the hosted run with `rcfd check-mesh` and by the volumes that the script prints. W2's sector is this file with its case file, so the sector, SST and the end wall on both sides of the interface are covered.
- **W1** uses 144 and 120 cells round, not 72 and 60: with 72 the angle at the interface would be 62 degrees. It runs with `euler` and with `bdf2`.
- W2 also asks that the disc turning beside its resting end wall gives other bits, so that the equality is not one of two dead keys.

## Amendment 3 (2026-12-26, after the first timing trial, in which no case started)

Every sliding case of the trial was refused before its first step: "max non-orthogonality 87.1 deg exceeds 85.0" on the periodic faces near the hub, on all three meshes (88.1 and 87.7 on L1 and L2). In a cell that is long along r and very thin round, the centroid of the cell and that of its side face lie apart by about dr^2/(12 r), and half the cell's width round is less than that. Between the two partners of the pair the shift cancels; the check looks at one side. The limit of 85 degrees is not touched; the meshes get shorter cells near the hub.

- **Cavity radial: 52, 78 and 117 cells**, not 40, 60 and 90: they grow from the disc's rim by 1.12, 1.08 and 1.0533 up to 0.0245, 0.0161 and 0.0106. The angle there is then 75, 69 and 61 degrees. The cell at the rim is as in amendment 1. About 6 300, 21 300 and 71 700 cells. The file of the tests (L0) gets 28 radial cells and has 498 cells.
- Nothing else changes. No moment was computed.

## Amendment 4 (2026-12-26, after the first run of the tests on Linux; no disc case has run)

**M1 missed** as first written: 1.64e-6 for the rotor and 3.28e-5 for the stator block, limit 1e-9. The test took the volumes from the mesh of the simulation, which is already joined: there the faces of the interface are the overlap of a ring of 2 chords and one of 3, so the narrow strips between the chords change sides. The closed form is that of the imported blocks, which is what M1 is registered for. The test now reads the file itself. The limit stays. The other rows of that run: W1 3.1e-5 with both schemes, W3 0.94, W2 equal bits, R1 all eight refusals.

## Amendment 5 (2026-12-26, after the timing trials, before any registered run; no moment was read)

Hosted Linux machine, 4 threads. The largest speed is over that of the rim; the start is 0.43 to 0.6.

| Sliding case | Steps | Result | Seconds a step |
|---|---|---|---|
| L3, 0.36 degrees, 3 outer iterations, 2 correctors | 50 | diverged (SV301 had warned: factor 3.37) | |
| the same, 0.27 | 50 | diverged | |
| the same, 0.18 | 50 | not bounded, 22.8 | |
| the same, 0.09 | 50 | bounded, 0.55 | 9.4 |
| L3, 0.36, 3 outer, **3 correctors** | 50 | bounded, 0.63 | 11.8 |
| L2, 0.36, 3 outer, 2 correctors | 20 | bounded, 0.57 | 3.0; 2.2 with looser linear solves |
| L2, 0.36, **1 outer, 3 correctors**, looser linear solves, no non-orthogonal corrector | 20 | bounded, 0.58 | 1.7 |
| L1, 0.36, 3 outer, 2 correctors | 20 | bounded, 0.57 | 0.45 |

The control takes 0.1 seconds an iteration on L2 and 0.36 on L3.

The step rule gives 0.36 degrees with 3 correctors. **But 10 turns on L3 are then 33 hours: not possible.** The solver settings hardly change the time: most of a step is the wall distance, which a sliding run computes anew in every step from every wall triangle and its two periodic images for every cell (`distance_to` in `rcfd-turb`), so that it grows with cells times wall faces. That is not this item's to change; it is named as a follow-up.

What replaces the registered meshes and settings:

- **The three meshes of the study are LC, L1 and L2.** LC is new and coarser by 1.5: 35 radial, 18 axial, 4 on the rim, 1 across half the tip gap, 3 / 2 round, cell at the rim 0.00258 with the growth 1.18; 2 000 cells. The wall cells are 6.5e-4 high as before. G1, G2, V1, V2, C1 are judged with L2 as the finest.
- **L3 is run with the control alone**, reported and not judged: it shows whether the three coarser meshes gave a fair GCI.
- **Sliding settings:** 0.36 degrees, `n_outer = 1`, `n_correctors = 3`, `non_orthogonal_correctors = 0`, `pressure_rel_tol = 1e-3`, `momentum_rel_tol = 1e-4`. The end state is steady, where neither the outer iterations nor a tolerance relative to the change of a step moves it; S2 and the continuity monitor show whether that holds. 50 steps on L2 with these settings are run first, with the control.
- Length: 10 turns, 10 000 steps: about 5 hours on L2, 1 on L1, 0.3 on LC. If the clock ends a run before S1 holds, S1 is missed.

Cost so far 1.8 job hours; to come about 8. Limits, multiples and the decision rule are unchanged.

## Amendment 6 (2026-12-26, after the first run of the control, its moments seen; before any sliding run)

The control stopped at the registered 8 000 iterations on every mesh, above the residual limit of 1e-6:

| | LC | L1 | L2 | L3 |
|---|---|---|---|---|
| Cm at 8 000 iterations | 0.003686 | 0.003724 | 0.003746 | 0.003775 |
| change of Cm over the last 890 iterations, percent | -0.09 | -0.11 | -0.16 | -0.23 |
| sum of the torques over that of the disc's face (S2, limit 1 percent) | **1.12** | **1.17** | **1.68** | 2.70 |
| res_u | 2.7e-6 | 2.8e-6 | 3.0e-6 | 5.3e-6 |

**S2 is missed on every mesh: this run is not settled.** Cm still falls, faster on the finer meshes, so the differences between the meshes are partly the unfinished iteration. V2 (-2.3 percent on L2) and G2 (order 1.4, 1.5 percent) hold on these numbers and allow the sliding runs by the rule above, but they are not the result.

- **The control is run again, from the start, with residual limits of 1e-7 and at most 30 000 iterations.** Mesh, model and settings are the same. The new run is judged, whatever it gives; by the trend its Cm will be lower, further from the measured value.
- The sliding trial of 50 steps on L2 was bounded (0.67) at 1.4 seconds a step. **The sliding runs go to 16 turns**, or to the clock (5.5 hours) if that comes first, not fewer than 10: the slow fall of the control says that the core settles slowly.

Cost so far 2.9 job hours, to come about 11.

## Amendment 7 (2026-12-26, after the first sliding run on L2 diverged; no Cm of a sliding run was read)

**The sliding run on L2 with the settings of amendment 5 diverged at step 147** (the guard: Courant number 1.7e6), after 50 bounded steps in the trial. ADR 1455 had the warning: with BDF2 and one outer iteration its case grew from a Courant number of 0.5 on, with 3 outer iterations from 2.2, and further pressure correctors did not help. Here the turning mesh passed fluid at 5.4 cells a step. The control of amendment 6 was stopped with it.

The cells were narrow round because of the angle at the interface, not because of the flow, which does not change round the axis. With 60 degrees at the interface in place of 45 they can be twice as wide:

- **Cells round, rotor / stator: 2/3 on LC and L1, 3/4 on L2, 5/6 on L3.** 1 370, 3 252, 10 899 and 40 450 cells. Everything along r and z stays, and so does the family of three. LC and L1 now have the same cells round; the ratio 1.5 is that of the r-z plane.

A trial of seven settings on this L2, 400 steps each, no moment read. All stayed bounded:

| Step, outer iterations, correctors | Largest speed at 400 steps | Courant number, still rising? | Seconds a step |
|---|---|---|---|
| 0.36, 1, 3 | 0.731 | 2.90, yes | 0.63 |
| **0.36, 3, 2** | 0.732 | 2.49, levels off | 0.75 |
| 0.36, 3, 3 | 0.732 | 2.49, levels off | 0.78 |
| 0.36, 5, 2 | 0.733 | 2.48, levels off | 0.87 |
| 0.18, 3, 2 | 0.703 (half the time) | 1.17 | 0.74 |
| 0.18, 1, 3 | 0.696 (half the time) | 1.14 | 0.63 |
| 0.36, 1, 3, Euler | 0.706 | 2.94, yes | 0.62 |

- **The sliding runs take 0.36 degrees, 3 outer iterations and 2 correctors**; the rest is as in amendment 5, 16 turns as in amendment 6. If a run diverges, it is run again with 0.18 degrees and at least 10 turns; if that diverges too, the row is missed.
- **The control is run again on the new meshes** with the residual limits of amendment 6, L3 for the report. V2, G2, C1 and S2 use these runs.

Cost so far 4.2 job hours, to come about 7.

## Addendum 1 (2026-12-26): results

Hosted runs 51898681312 (the control on four meshes, the sliding run on three) and 51915329009 (the fallback of amendment 7 for LC, the tests of the key). Records: `docs/investigations/f1049-rotating-disc/results.json`; judged by `crates/rcfd-api/tests/rotating_disc_f1049.rs`.

**The sliding run on L2 gives Cm = 0.003748, 2.3 percent below the measured 0.003836, inside the standard deviation of 5.8 percent. LC, the coarsest mesh, diverged in both families, so there is no GCI, and nothing registered to hold the difference between sliding run and control against.**

| | LC | L1 | L2 | L3 (not judged) |
|---|---|---|---|---|
| Cm, sliding | diverged, step 50; with 0.18 degrees at step 79 | 0.0036935 | **0.0037476** | not run |
| Cm, control | diverged, iteration 160 | 0.0037145 | **0.0037270** | 0.0037377 |
| sliding against control, percent | | -0.57 | +0.55 | |
| torque sum over the disc's, sliding / control, percent | | 0.79 / 0.62 | 0.89 / 0.59 | - / 0.58 |
| change of Cm over the last turn, sliding, percent | | 0.024 | 0.023 | |

| Id | Limit | Measured | Met |
|---|---|---|---|
| V1 | 5.8 percent | -2.31 percent (L2) | yes |
| V2 | 5.8 percent | -2.85 percent (L2) | yes |
| G1 | three meshes, GCI at most 5.8 percent | LC diverged: no order, no GCI | **no** |
| G2 | the same for the control | LC diverged | **no** |
| C1 | 1.5 GCI of the sliding run | difference 2.06e-5, 0.55 percent; no GCI | **no** |
| S1 | 0.1 percent (amendment 1), each sliding run | 0.024 (L1), 0.023 (L2); LC diverged | **no**, for LC |
| S2 | 1 percent, each run | at most 0.89 on L1 to L3; LC diverged | **no**, for LC |
| Y1 | reported | below | reported |

y+ of the sliding run on L2: disc face 28.9 in the area average, 7.9 to 38.5; end wall 24.3, 7.2 to 33.1. The control and L1 are within 2 percent in the averages.

**Where the value falls in the whole range.** The 12 points lie between -7.6 and +11.4 percent from the printed relation. The sliding run lies at +1.6 percent from it, with 4 points below and 8 above. The report gives no number for its scatter; the 5.8 percent are the standard deviation of the points as read from the figure, not a figure of the authors.

**The control ended at 30 000 iterations** above its residual limits of 1e-7 on L1, L2 and L3. On L2 Cm moved by 1.2e-5 of itself over the last 5 000 iterations, so its value is not in doubt from that; the solver did warn that the velocity residual had grown again, from 1.8e-7 to 2.5e-6.

**LC.** Its largest angle between face normal and line of centres is above 70 degrees (75.6 in the control's message), which the solver warns of before the run (SV101); L1, L2 and L3 have no such warning. The LC of amendment 5, with narrower cells round, had run in the control. **So amendment 7, which widened the cells round to save the sliding runs, probably cost the study its coarsest mesh.** That is the likely cause and not a proven one: no run was made with only the angle changed. The registration has no fallback for the control and only the one that was used for the sliding run. No mesh or limit is changed.

**What a user should do instead.** Keep the largest non-orthogonality below 70 degrees: if SV101 is shown for a mesh like this one, add cells round until it goes. L1 (3 252 cells) is the coarsest mesh of this family that is shown to run. For a GCI take L1, L2 and L3. On these the control is monotone, with an observed order of 0.39 and a GCI of 2.1 percent on L3. That is information, not a registered check. The order is low, so the GCI says little about the limit value; the wall cell is the same on all meshes by design.

**What the model leaves out** stands above: the thin sector allows no spiral waves; half the cavity; the tip gap has a symmetry plane and no slots; the shaft side is a plain hub; no laminar flow near the hub. **s/a = 0.1241**, also in Fig. 48, is not used, for the reason given in the registration.

**A correction to amendment 5:** it says that most of a step is the wall distance. That was inferred from timings. ADR 1578 measured 46 percent on L2.

### Amendments that changed something after a run was read

| Amendment | What changed | What had been read | Reason |
|---|---|---|---|
| 3 | cells near the hub | a trial in which no case started | faces of 87 degrees at the periodic pair |
| 4 | how the test M1 reads the volumes | M1's miss, 1.6e-6 and 3.3e-5 against 1e-9 | it had read the joined mesh and not the imported blocks |
| 5 | the three meshes (LC, L1, L2 for L1, L2, L3), solver settings, turns | trials of 50 steps, times only | 33 hours for L3 |
| 6 | residual limits and iterations of the control, 16 turns | **the first control's Cm** (-2.3 percent on L2) and its S2 (1.12 to 2.70 percent, a miss) | not settled |
| 7 | cells round on every mesh, outer iterations, correctors; the control again | the divergence of the first sliding run on L2; no Cm of a sliding run | stability |

Amendments 1 (pitch, step, S1 tightened from 0.58 to 0.1 percent) and 2 came before any run. No limit was widened. **V1 and V2 are judged on a mesh, L2, that was fixed after a Cm of the control had been seen**; a reader should weigh them with that.

### The key and the planted faults

W1 3.1e-5 (limit 1e-3), W2 equal bits, W3 0.9375 (at least 0.5), R1 all eight refusals, on Windows and Linux (run 51876031229). V-a was caught by W1 and W2, V-b by R1, on both. W1 has since been shortened from 120 to 80 steps and M1 corrected: in run 51915329009 **M1 is met, 5.6e-16 and 3.4e-14 (limit 1e-9)**, W1 gives 5.4e-5 with `euler` and 4.2e-5 with `bdf2`, and W2, W3 and R1 are as before, on Linux and Windows. V-c is committed (`rotating_disc_f1049.mutation.patch`: Cm of the sliding run on L2 lowered by 6 percent, to 8.2 percent below the measured value; V1 must fail) and is run by the pull request.

Existing tests: none edited. `sliding_sector_named_interface_f1092`, test b1, fails on Linux; it compares with a value recorded on Windows and is in the list of ADR 1418.

Size, actual: partial; 0; 0; 1; about 900000. Hosted time before the pull request: about 9.7 job hours of 30.

**Decision by the registered rule: partial.** V1 holds. G1, C1, S1 and S2 are missed because the coarsest mesh diverged. The misses are kept as ignored `*_known_miss` tests with their limits.

## For the lead: roadmap entries

F-1049: partial. Note:

> ADR 1571, 2026-12-26, partial: the enclosed disc (s/a 0.069, R 4.6e6) on a sliding sector with SST and BDF2 gives Cm 0.003748, 2.3 % below the measured 0.003836 (standard deviation of the source's points 5.8 %); the control with moving walls gives 0.003727. The coarsest of the three meshes diverged in both, so there is no GCI. New opt-in key mesh.sliding.resting_walls. The 1960 paper was not read; the value is from MIT Hydrodynamics Laboratory Report 64.

Gap:

> No GCI of the moment coefficient: the coarsest of the three meshes (non-orthogonality 75.6 degrees) diverged, in the sliding run also with half the step. So the difference between sliding run and control, 0.55 %, has no registered limit to stand against. The meshes were changed by amendments after a first moment of the control had been read.

Follow-up `rotating-disc-gci`, "Three sliding meshes of the enclosed rotating disc for the GCI of its moment coefficient", deps F-1049:

> Every limit not stated here is registered in the ADR before the run. The sliding run of ADR 1571 on its mesh L3, unchanged in settings, joins the runs on L1 and L2: the moment coefficients change monotonically and give a GCI of at most 5.8 percent on L3, and the sliding run differs from the control on L3 (0.0037377) by at most 1.5 times that GCI. The wall-distance search of ADR 1578 is on main first; a timing trial says whether the run fits one hosted job.
