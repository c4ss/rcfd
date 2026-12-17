# ADR 1192: F-127 registration: sheet-cavity length against the cavitation number in an axisymmetric venturi (part B)

Status: **REGISTERED 2026-12-16, written before any code of F-127 part B and before any run of its checks.** What was
done before this text: reading (below), the download of the paper into the scratch folder, a script that reads the
markers of the paper's Fig. 8 (section "The values read off Fig. 8"), the arithmetic of the geometry, and the listing of
the base gate run's failed tests from its artifacts. No library or test code of this registration is written and no
check was run. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the F-127 controller. It answers the brief
`docs/adr/briefs/f127-venturi-sheet-length.md` ([the brief](briefs/f127-venturi-sheet-length.md)), part B of the scoping
record [ADR 1190](1190-f127-bubble-column-and-sheet-cavity-scoping-record.md), and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f127-venturi-sheet-length`,
at the brief's commit 9bd1e1cde (`9bd1e1cde8fc6802ad7d655dc8863a3ea90d39ed`), the base B of every comparison below.
Scratch folder `E:/projects/cfd/w49i-work/f127-venturi-sheet-length-scratch` (S below).

Size (agent): partial; 1; 4; 3; 150000

## The item and this part

F-127, partial. Acceptance, read from `docs/roadmap.json` by a script, unchanged: "Bubble-column void-fraction profile
and a cavitating hydrofoil/venturi sheet-length trend match literature". This part is the second clause: **c2** a
cavitating venturi sheet-length trend matches literature. The first clause is part A (ADR 1191).

## What was read

`AGENTS.md`, the rules (version 6), ADR 1190 and the brief, each in full, before any other work. Then in full:
[ADR 0056](0056-wave29b-mixture-cavitation.md) (the Schnerr-Sauer model, decision D, the venturi checks N1 to N6 and the
addendum: implicit coupling, advective transport, the Courant set-up defect at dt = 2.5e-4), `crates/rcfd-fv/src/cavitation.rs`,
`crates/rcfd-fv/tests/cavitating_venturi.rs`, [the tolerance table](../process/tolerances.md); in part: the `Symmetry`
condition and the default conditions of a field (`crates/rcfd-fv/src/bc.rs` lines 234 to 255, `field.rs` lines 9 to 21),
`box_mesh` and `warp` (`crates/rcfd-mesh/src/gen.rs` lines 212 to 236 and 965 to 973), the cavitation fields of
`VofSettings` and `VofSolver` in `crates/rcfd-fv/src/vof.rs`, the registration checks of `scripts/process_report.py`
(lines 487 to 592), ADR 1143 as the newest registration's form.

The source, read in full from the green open-access copy of the TU Delft repository (the brief's address), kept only in
S/paper (reuse: strictly personal; nothing of the paper is kept in the repository; numbers are transcribed in our
notation with their place): S. Jahangir, W. Hogendoorn, C. Poelma, "Dynamics of partial cavitation in an axisymmetric
converging-diverging nozzle", Int. J. Multiphase Flow 106 (2018) 34-45, DOI 10.1016/j.ijmultiphaseflow.2018.04.019
(J18 below).

## The experiment (J18)

- **Geometry** (section 2.1, p. 35-36; Fig. 1, p. 36): axisymmetric, milled in PMMA; convergence and divergence angles
  (`2 alpha`) 36 and 16 degrees (Fig. 1 marks the half-angles 18 and 8 degrees); throat-to-exit area ratio 1:9; Fig. 1
  gives the throat diameter **d = 1.66 cm**, the inlet and outlet diameter **D = 5 cm** and the length **17 cm**.
  Arithmetic: `(D/d)^2 = 9.072` (1:9 as stated); converging length `(D - d)/2 / tan 18 deg = 51.397 mm`, diverging length
  `L = (D - d)/2 / tan 8 deg = 118.827 mm`, together 170.224 mm against the 17 cm of Fig. 1. The throat is a sharp corner
  in Fig. 1. Fully developed turbulent pipe flow enters (40 D of development length, p. 36).
- **Cavitation number** (Eq. 3, p. 36-37): `sigma = (p - p_v) / (rho u0^2 / 2)`, `p` the downstream pressure (transducer
  6 of Fig. 2, in the pressure recovery section after a 1.4 m tube), `p_v` the vapour pressure at the measured
  temperature (14 to 22.4 C, footnote 2), `u0` the free-stream velocity at the venturi throat.
- **Flow conditions**: global static pressure 30 to 110 kPa (Fig. 8 legend), set by a vacuum pump (section 2.1); the
  three cases of section 4: `sigma = 1` (`u0 = 13.5 m/s`, `f = 188.6 Hz`, `p = 90 kPa`), `sigma = 0.88` (14.2 m/s,
  101.1 Hz, 90 kPa), `sigma = 0.40` (13.7 m/s, 46.1 Hz, 40 kPa) (captions of Figs. 11, 16, 13). Throat Reynolds number
  `u0 d / nu` = 2.3e5 at `u0 = 14 m/s`, `nu = 1e-6 m^2/s`.
- **Cavity length** (section 3.1, p. 37): the image intensity averaged across a band (`Y/H` 0.4 to 0.68, p. 38) gives an
  axial profile; a threshold of 0.2 marks the cavity; detachment is the moment the value at the throat falls below the
  threshold, and `l` is the length in the frame before it (the attached state); five values of `l` are averaged; the
  error from the finite frame rate is below 4 % of the cavity length; frame rate 9000 Hz. Axial origin at the throat.
- **Result** (section 4.1 and Fig. 8, p. 39): `l/d` against `sigma`, all static pressures on one curve; `l/d` of order
  one at the onset of cloud shedding, growing as `sigma` falls, up to 12 d. No periodic shedding below `sigma = 0.1`.

## The values read off Fig. 8

Method (script `S/paper/markers.py`, output `S/paper/fig8_points.tsv`): PDF page 8 (journal p. 39) rendered at 300 dpi
by `pdftoppm`; the axis lines and tick marks found as dark pixel runs: `l/d` 0 to 14 at rows 1983.5 to 1273 (50.75 px
per unit), `sigma` 0.3 to 1.0 at columns 351.5 to 1142.5 (1130 px per unit); the markers as connected components of
the five marker colours inside the plot box, legend excluded, each placed at the centre of its bounding box.
Resolution: one pixel is 0.020 in `l/d` and 0.0009 in `sigma`; a full marker is 15 px across and is placed to about
2 px, **0.04 in `l/d`** (the reading resolution used below). 99 components; 51 are full markers (both sides at least
13 px), the others parts of overlapping markers, which are not used.

Reference bands, by a rule fixed here: the full markers with `abs(sigma - sigma_run) <= 0.03`; the band is their range;
the limit widens it by the 4 % of section 3.1 and by the reading resolution: `[0.96 min - 0.04, 1.04 max + 0.04]`.

| sigma_run | full markers in the window (sigma, l/d) | band | limit |
|---|---|---|---|
| 0.40 | (0.402, 7.48), (0.429, 6.00) | 6.00 to 7.48 | 5.72 to 7.82 |
| 0.55 | (0.536, 4.44), (0.537, 4.26), (0.540, 4.46) | 4.26 to 4.46 | 4.05 to 4.68 |
| 0.70 | (0.677, 2.67), (0.684, 2.86), (0.703, 2.61), (0.719, 2.22), (0.724, 2.69) | 2.22 to 2.86 | 2.09 to 3.01 |
| 0.90 | (0.870, 1.67), (0.877, 1.42), (0.894, 1.44), (0.907, 1.33), (0.921, 1.39) | 1.33 to 1.67 | 1.24 to 1.78 |

These values go into `docs/reference-data.d/1192-F-127.part` with the method (rule 4). They are values read off a
figure: ADR 1190 question 2, open; recommended (a) there, used here as registered.

## Design

### A. The model: a thin axisymmetric wedge

A 3-D mesh built in the test from `box_mesh([nx, nr, 1], [lx, 1, 1], uniform)` by `warp`: a box point `(s_x, s, s_z)`
goes to `x = x_in + s_x`, `r = R(x) (f + (1 - f) s)`, `phi = (s_z - 1/2) theta`, point `(x, r cos phi, r sin phi)`;
wedge angle **theta = 2 degrees**, one cell in the azimuth. The axis is not collapsed (a collapsed face has zero area):
the inner patch `ymin` is a cone at `r = f R(x)`, **f = 0.01**, with a symmetry condition; it removes `f^2 = 1e-4` of each
section. Every face is planar (the side faces lie in planes through the axis; a face of constant `s` has its four points
in one plane, as two of its edges are parallel to `z`). Patches: `xmin` inlet, `xmax` outlet, `ymax` the wall, `ymin`
the axis strip, `zmin` and `zmax` the wedge's sides. Conditions: velocity fixed on `xmin`, zero on `ymax`, `Symmetry` on
`ymin`, `zmin`, `zmax`, zero gradient on `xmax`; `p_rgh` fixed on `xmax`, zero gradient elsewhere; `alpha` zero gradient
everywhere (as ADR 0056's venturi). Laminar (the multiphase host is laminar, ADR 1190), no gravity.

The wedge is used if the code-verification rows V0, V1 and V2a below are met. If one misses, the wedge is not used, the
work stops and reports, and the 3-D O-grid duct (`circular_duct_ogrid` with `warp`) is registered by an amendment before
any of its code.

### B. The venturi on the wedge

`R(x)` piecewise linear through the points of Fig. 1: `D/2 = 0.025 m` for `x <= -0.051397`, `d/2 = 0.0083 m` at `x = 0`
(the throat, a corner as in Fig. 1), `0.025 m` for `x >= 0.118827`. Domain `-0.075 <= x <= 0.270` (an inlet pipe of
23.6 mm, the outlet pipe 151 mm long: the longest cavity of the runs, 7.8 d = 129 mm by the 0.40 band, ends inside the
diverging part or just after it). Mesh **nx = 345** (dx = 1 mm; the throat is a mesh line), **nr = 20** (radial cell
0.41 mm at the throat, 1.24 mm in the pipes), 6900 cells.

Fluids and model: ADR 0056's venturi values, unchanged, so no new parameter is introduced: `rho_l = 1000`,
`rho_v = 0.02 kg/m^3`, `mu_l = 1e-3`, `mu_v = 1e-5 Pa s`, Schnerr-Sauer with `n0 = 1e11 /m^3`, `R0 = 1e-5 m`,
`f_vap = f_cond = 1`, `p_sat = 2339 Pa`, `n_correctors = 3`. The value of `p_sat` does not matter for the comparison: the
incompressible model depends on `p_out - p_sat` only, and the runs are set by `sigma`. `amg_pressure = true` (the case
tree enables AMG for multiphase meshes above 2000 cells, ADR 0052 addenda); every other setting is the default.

Flow: **u0 = 14.0 m/s** (the throat continuity speed; inside J18's 13.5 to 14.8 m/s), inlet speed
`U_in = u0 (d/D)^2 = 1.543136 m/s` uniform; the discrete wedge keeps `A_in/A_t = (D/d)^2` exactly (chord factor and
`f` are common to both sections). `q = rho u0^2 / 2 = 98000 Pa`. The model's `sigma = (p_out - p_sat)/q` with `p_out` the
fixed outlet pressure: **sigma = 0.40, 0.55, 0.70, 0.90**, `p_out = 41539, 56239, 70939, 90539 Pa`. Initial state: the
uniform inlet velocity in every cell, `p_rgh = p_out`, `alpha = 1` (the vapour floor appears from the first step, as in
ADR 0056).

Step **dt = 1e-5 s** (flow Courant number `u dt/dx` 0.14 at 14 m/s, 0.6 at the 60 m/s that a collapse slug at the throat
speed scaled from ADR 0056's addendum item 4 would reach). Simulated time per sigma **0.15 s** = 15000 steps: 0.03 s
spin-up, then 0.12 s of measurement, 5.6 periods of J18's slowest shedding of the range (`sigma = 0.40`: 46.1 Hz at
13.7 m/s, 47.1 Hz scaled to 14 m/s by `St_d` constant, 21.2 ms).

### C. The cavity length, as close to J18's as the field allows

Every 10 steps (1e-4 s, J18's frame interval is 1.1e-4 s): for each axial column `i` of cells (cell `i + nx j`), the
cavity indicator `c_i = max_j alpha_v` (the largest vapour fraction across the radius: the shadowgraph is dark where any
vapour lies on the line of sight); the column is in the cavity if `c_i >= 0.2` (J18's threshold value, there on the
normalised image intensity, here on a vapour fraction: the difference is stated, not calibrated). The throat column `i_t`
is the first with its cell centre at `x > 0`. Attached: `c_{i_t} >= 0.2`. The length `l` of an attached sample is the
`x` of the downstream face of the last column of the unbroken run of cavity columns from `i_t`. A **detachment** is a
sample that is not attached after one that was, at a time after the spin-up; its length is the attached sample's. The
result is the mean of the detachment lengths over `d`; it needs **at least 5 detachments** (J18 averages five, section
3.1); with fewer the result of that sigma is not defined and its rows miss. Reported with it: the number of detachments,
their spread, the shedding frequency (detachments per second of measurement), the time mean of `l` over attached
samples, the largest flow Courant number. Difference from J18: a cavity that collapses in place counts as a detachment,
as it empties the throat column; J18's cavities are shed by a re-entrant jet or a bubbly shock, which a laminar
incompressible host cannot be expected to reproduce.

### D. The tests (one new file, `crates/rcfd-fv/tests/cavitation_venturi_sheet_f127.rs`)

Fast (run by the gate): `v0_wedge_volume_closed_form`, `v1_uniform_flow_on_the_wedge`, `v2_pipe_poiseuille_on_the_wedge`,
`m1_cavity_length_measure_on_a_known_field`, `f1_venturi_twenty_steps_bounds`. Heavy, `#[ignore]` (rule 7):
`p1_probe_200_steps_at_sigma_0_40` (the probe), `r_sigma_0_40`, `r_sigma_0_55`, `r_sigma_0_70`, `r_sigma_0_90` (one
run each; each prints every measured number and writes its result to a file in `CARGO_TARGET_TMPDIR`), and
`t_trend_and_magnitude` (reads the four files and asserts T1 and G1 to G4; no run of its own). A miss of T1 or G1 to G4
is kept as an ignored `*_known_miss` test with the limit intact (rule 2). No library file is changed: nothing in the
design needs `cavitation.rs` (the opt-in addition the brief allows is not used).

V-rows' set-ups. **V0**: straight wedge, `R = 0.01 m`, `L = 0.1 m`, nx 20, nr 8: the sum of the cell volumes against
the volume of the discrete wedge `(1/2) sin(theta) (1 - f^2) R^2 L`. **V1**: the same mesh, the wall `ymax` with
`Symmetry` (free slip), inlet `U = 1 m/s`, `p_out = 0`, `rho = 1000`, `mu = 1e-3`, single phase (`alpha = 1`, no
cavitation), 20 steps of 1e-3 s from a zero velocity field: `max |u - U e_x| / U` and `max |p - p_out| / (rho U^2 / 2)`.
**V2**: the same pipe with the no-slip wall, `rho = 1000`, `mu = 1` (`nu = 1e-3`), mean speed `U = 0.01 m/s`
(`Re = 2 U R / nu = 0.2`), the inlet profile `u = 2 U (1 - r^2/R^2)` at each inlet face centre, the initial field the
same profile at the cell centres, 200 steps of 0.01 s (20 viscous times `R^2/nu`), at nr = 8 and nr = 16 (nx 20):
`E(nr) = max |u_x - 2 U (1 - r_c^2/R^2)| / (2 U)` over the cells with `0.03 <= x <= 0.07`, `r_c` the distance of the cell
centre from the axis; the observed order `log2(E(8)/E(16))`; the pressure gradient from the section means at
`x = 0.03` and `0.07` against `-8 mu U / R^2`.

**M1**: the registered venturi mesh with a prescribed field: `alpha_v = 0.9` in the cells with `0 < x_c < 0.030` and
`r_c > 0.6 R(x_c)`, and a detached cloud `alpha_v = 0.9` at `0.045 < x_c < 0.060`, the floor elsewhere; the measure
returns `l = 0.030 m` (the downstream face of the last cavity column, the cloud excluded), and on a
synthetic sequence of samples (attached lengths 3, 5, 7 cells then detached, twice, and one detachment inside the
spin-up) it returns exactly the two lengths of 7 cells and nothing for the spin-up.

**F1**: the registered venturi at `sigma = 0.40`, 20 steps: `alpha_v` in `[alpha_floor - 1e-9, 1 + 1e-9]` and every
pressure finite at every step (ADR 0056 N2's limits), the measure evaluated once.

### Table of checks

| row | clause | check | limit | source of the limit | estimate | margin | kind |
|---|---|---|---|---|---|---|---|
| V0 | c2 (model) | sum of the wedge cell volumes against `(1/2) sin(theta) (1 - f^2) R^2 L`, relative | `<= 1e-9` | `docs/process/tolerances.md` row "Agreement with a closed form", exact for the discrete problem | 1e-15 | 1e6 | code verification |
| V1 | c2 (model) | uniform flow on the wedge: `max abs(u - U e_x)/U` and `max abs(p - p_out)/(rho U^2/2)` after 20 steps | each `<= 1e-6` | tolerance table, "Agreement with a closed form", exact for the discrete problem | 1e-10 | 1e4 | code verification |
| V2a | c2 (model) | laminar pipe Poiseuille on the wedge: observed order of `E` between nr 8 and 16 | `>= 1.5` | tolerance table, "Observed order of accuracy" (formal order 2 less 0.5) | 2.0 | 1.3 | solution verification |
| V2b | c2 (model) | `E(16)`; the pressure-gradient error against `-8 mu U/R^2` at nr 8 and 16 | reported | n.a. (measurement) | 3e-3; 5e-3 | n.a. | solution verification |
| M1 | c2 (measure) | the cavity length of the prescribed field and of the synthetic sequence | equal to the prescribed lengths to `1e-12 m`, the spin-up event excluded | tolerance table, "Same discrete problem by two routes" (`<= 1e-12` where only rounding separates two) | 0 | n.a. | code verification |
| F1 | c2 (run path) | 20 steps of the registered venturi at `sigma = 0.40`: bounds and finite pressure | `alpha_v` in `[alpha_floor - 1e-9, 1 + 1e-9]`, finite | ADR 0056 N2 (its registered bounds) | met | n.a. | code verification |
| R0 | c2 (runs) | each of the four runs: N2's bounds at every step, finite pressure, largest flow Courant number | bounds as F1; Courant `<= 1` | ADR 0056 N2; ADR 0056 addendum item 4 (the Courant limit found there) | 0.6 | 1.7 | code verification |
| R1 | c2 (runs) | each run: number of detachments after the spin-up | `>= 5` | J18 section 3.1 (five values of `l` averaged) | 5 to 15 | n.a. | validation |
| T1 | c2 | `l/d` falls as `sigma` rises: `l/d(0.40) > l/d(0.55) > l/d(0.70) > l/d(0.90)` | strict at each of the 3 pairs | F-127 acceptance ("sheet-length trend match literature"); J18 Fig. 8 and section 4.1 | 50 % | n.a. | validation |
| G1 | c2 | `l/d` at `sigma = 0.40` | 5.72 to 7.82 | J18 Fig. 8 (p. 39), band above, widened by section 3.1's 4 % and the reading resolution | outside | n.a. | validation |
| G2 | c2 | `l/d` at `sigma = 0.55` | 4.05 to 4.68 | as G1 | outside | n.a. | validation |
| G3 | c2 | `l/d` at `sigma = 0.70` | 2.09 to 3.01 | as G1 | outside | n.a. | validation |
| G4 | c2 | `l/d` at `sigma = 0.90` | 1.24 to 1.78 | as G1 | outside | n.a. | validation |
| D1 | rule 3 | the defaults' bits: `git diff --stat B..head` lists only new files (the test, its patch, this ADR, the `.part`, the proposal) | as stated | rule 3 | met | n.a. | unchanged default output |
| D2 | rule 7 | `cargo fmt -p rcfd-fv --check`; `cargo clippy -p rcfd-fv --all-targets -- -D warnings` | clean | rule 7 | clean | n.a. | code verification |
| D3 | rules 7, 9 | `python scripts/roadmap_proposals.py check --start 1209` and `python scripts/process_report.py --check` | pass, except a generated file only not current | rules 7 and 9 | pass | n.a. | code verification |
| D4 | brief, task 5 | the one full gate on GitHub, `windows-latest`, shards 4, on the final head | every non-ignored test of the new file is in its `times.tsv` as `ok` and every ignored one as `ignored`; its failed set holds no test that is not failed in the base run | the brief, task 5 | met | n.a. | unchanged default output |

The estimates of G1 to G4 are "outside": a laminar host at `Re_d` = 2.3e5 with no turbulence and no re-entrant jet
model is not expected to reproduce J18's lengths; a periodic grow-collapse cycle as in ADR 0056 is expected. T1 is a
coin toss at the registration (50 %).

### The base gate run (D4)

Run 49802544622 at c7260ba40 (`windows-latest`, shards 4; all four shards failed). Its failed tests, from the `times.tsv`
of the artifacts `gate-windows-latest-c7260ba40857bd60d4c9efaee331f4a3ce207dfe-shard-1` to `-4` (outcome `FAILED`):

| shard | binary | test |
|---|---|---|
| 1 | `write_new_f998` | `n3_negative_control_a_shared_plain_write_is_read_partially` |
| 2 | `sa_beam_opt_ins_default_f672_bits` | `b_m_the_record_of_main` |
| 3 | `feature_registry_f1113` | `z3c_solid_files_accepted_and_no_violation` |
| 3 | `feature_registry_f1112` | `z3c_solid_files_accepted_and_no_violation` |
| 4 | `rcfd_workspace` | `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn` |

In the same run `cavitating_venturi::n2_to_n6_cavitating_venturi_corrected` passed in 326.48 s (1600 cells, 7200 steps),
which puts the cost near 2.8e-5 s per cell and step there.

### The runs and their order

1. The fast rows V0, V1, V2, M1, F1 (local, release, one at a time, `CARGO_BUILD_JOBS=2`, the target in S).
2. The probe P1 (not a check): 200 steps of the `sigma = 0.40` run on 4 threads (`RAYON_NUM_THREADS=4`), the wall time
   per step printed and scaled to 15000 steps per run and four runs. If the four together are expected at or under
   30 min, they are run at once, one at a time; else the work stops with WAITING ON SCHEDULE (the brief, task 3).
3. The four runs `r_sigma_*`, once each, one at a time, on the lead's word, then `t_trend_and_magnitude`.
4. The gate D4, once, on the final head.

### Negative controls and mutations (rule 16)

Run on copies in S, each against the one test that should catch it:

- **X1** the wedge's side planes `zmin`, `zmax` with a no-slip wall instead of `Symmetry`: V1 must fail.
- **X2** the detachment length taken from the detached sample instead of the attached one before it: M1 must fail.
- **X3** the unbroken-run rule dropped (the last cavity column anywhere downstream): M1 must fail (the cloud).
- **X4** the column of a cell taken as `cell % nr` instead of `cell % nx`: M1 must fail.
- **X5** the inner radius fraction `f` set to 0 in the volume formula only: V0 must fail (the difference `f^2 = 1e-4`).

Committed: X2, as `crates/rcfd-fv/tests/cavitation_venturi_sheet_f127.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-fv --release --target-dir target/mutation --test cavitation_venturi_sheet_f127 m1_cavity_length_measure_on_a_known_field`.

Negative control of the trend (reported, no limit): the four measured `l/d` printed with their spread, and for each
pair of T1 whether the two means differ by more than the larger spread of the two. It says how far the trend stands out
of the run-to-run scatter; it does not change T1's verdict.

## Decision rule

Done for this part if every row above holds with no amendment, the defaults are bit-identical (D1), and X1 to X5 are
each caught. Partial otherwise, with the rows that missed or were not run. F-127 itself is done only when both clauses
are met; part A is the other.

## What is not covered

Turbulence (the host is laminar; J18's flow is turbulent at `Re_d` = 2.3e5: a stated limitation, ADR 1190 question 5);
the re-entrant jet and the bubbly shock (an incompressible host has no shock); the shedding frequency of Figs. 9 and 10
(printed, not checked); the hydrofoil; the ADR 0056 misses N3 to N5 (they may recur here; this part does not diagnose
them); any case key (out of scope, ADR 1190); the pressure loss coefficient of Fig. 6; the paper's `sigma` below 0.40
and above 0.90.

## Addendum 1: results (2026-12-16)

Head of the work before this addendum: the test commit after 71c426e32 (the registration). Every run below was made
once, local, release, `CARGO_BUILD_JOBS=2`, `RAYON_NUM_THREADS=4`, the target in S. No limit above is changed.

### Results

| row | measured | limit | result |
|---|---|---|---|
| V0 | relative 1.062e-15 | `<= 1e-9` | met |
| V1 | `max abs(u - U e_x)/U` 1.128e-2; `max abs(p - p_out)/(rho U^2/2)` 5.343e-2 | each `<= 1e-6` | **missed** |
| V2a | no measurement: the host refused the set-up at its first step (`multiphase.alpha_courant`: "the phase-fraction Courant number 1541.435 needs 6166 sub-steps (limit 2000)") at dt = 0.01 s | `>= 1.5` | **not run** (set-up refused) |
| V2b | none (as V2a) | reported | not run |
| M1 | prescribed sheet `l` = 0.030000000000000 m; sequence [0.007, 0.007] | exact to 1e-12 m | met |
| F1 | `alpha_v` in [4.187036e-4, 0.118935501], pressure finite, Courant 0.142; **1223.3 s for 20 steps (61.2 s per step)** | N2 bounds | met |
| R0, R1, T1, G1 to G4 | not run | as registered | **not run** (the rule of design A stopped the work) |
| D1 | `git diff --stat 9bd1e1cde..head`: only new files (this ADR, the test, its patch, the `.part`, the proposal) | as stated | met |
| D2 | `cargo fmt -p rcfd-fv --check` clean (after `rustfmt` of the new file, before its commit); `cargo clippy -p rcfd-fv --all-targets -- -D warnings` exit 0 | clean | met |
| D3 | `python scripts/roadmap_proposals.py check --start 1209 docs/roadmap/proposals/1192-F-127.json` exit 0; `process_report.py --check` in the report | pass | see the report |
| D4 | the gate was not dispatched: the brief runs it on the final head after the validation runs, which the registered rule stopped | as registered | **not run** |

The probe P1 was not run: at 61 s per step its 200 steps would take about 3.4 h, and one registered run of 15000 steps
about 255 h. The rule of design A applies: V1 missed and V2a has no result, so the wedge is not used and the work stops
and reports; the O-grid fallback is not started without an amendment.

### Mutations

| mutation | test | caught |
|---|---|---|
| X1 side planes no-slip | `v1_uniform_flow_on_the_wedge_known_miss` | **not run**: V1 fails without a mutation, so it cannot tell |
| X2 length of the detached sample | `m1_cavity_length_measure_on_a_known_field` | caught (exit 101) |
| X3 unbroken run dropped | `m1_cavity_length_measure_on_a_known_field` | caught |
| X4 column `cell % NR` | `m1_cavity_length_measure_on_a_known_field` | caught |
| X5 `f = 0` in the volume formula | `v0_wedge_volume_closed_form` | caught |

X2 is committed as `crates/rcfd-fv/tests/cavitation_venturi_sheet_f127.mutation.patch`.

### Deviations

- V1 is kept as the ignored `v1_uniform_flow_on_the_wedge_known_miss`, limit intact (rule 2).
- V2 is kept as an ignored record under its name: it measured nothing, as the host refused the set-up. A corrected
  set-up needs an amendment before its run (rule 2).
- F1 met its limits but took 1223 s, so it is `#[ignore]`d as a heavy record (rule 7). The non-ignored tests of the
  file are V0 and M1. The registration planned F1 as the fast test on the run's code path; no such fast test exists now.
- Not diagnosed (not run, as no run beyond the registered ones was made): why uniform flow is not kept, why a creeping
  flow at 0.02 m/s gives a phase-fraction Courant number of 1541, and why a step on 6900 cells costs 61 s (ADR 0056's
  planar venturi costs about 2.8e-5 s per cell and step on the gate, 0.2 s per step here). The three point at the wedge
  itself, not at cavitation: a spurious flux in V2's single-phase run and the error in V1's. Candidates, unchecked: the
  sliver cells at the axis strip (`f = 0.01`, azimuthal width 1e-3 of their radial size there), the explicit
  cross-component coupling of `Symmetry` on planes whose normals are not along an axis, and the pressure solver's
  iteration count on these cells.

### Size

Size (agent), actual: partial; 1; 1; 4; 180000 (one heavy local run, F1's 20 min; the further registration is the
amendment for a diagnosis or the O-grid).

### Decision

**Partial** by the registered rule: V1 missed, V2a, R0, R1, T1, G1 to G4 and D4 were not run, and X1 was not run.
Clause c2 is not met and not measured. F-127 stays partial.

## Open questions for the maintainer

1. How clause c2 goes on. (a) An amendment under F-127 (rule 13) that registers a diagnosis of the wedge: V1 and V2
   on small meshes with the axis strip at `f` = 0.01 and 0.1, the side planes as `Symmetry` and as a slip wall, the
   pressure iterations printed; then V1 and V2 corrected and re-run, and the probe. (b) An amendment for the O-grid duct
   (`circular_duct_ogrid` with `warp`), a full 3-D mesh of tens of thousands of cells, expected to take hours per run
   at least. (c) The planar NACA66 hydrofoil that ADR 1190 names as the alternative source, on the 2-D host, once its
   paper can be read.
   Recommended: (a), because the wedge's faults are cheap to locate on small meshes, and a wedge is what makes four runs
   affordable.
2. ADR 1190 question 2 (values off a figure). Recommended (a), as there: the reading method and resolution are
   registered above.
3. ADR 1190 question 3 (when to schedule the runs). Recommended: not before a registered model passes V1 and V2 and its
   probe puts the four runs at a stated cost.
4. The tolerance table has no value for "agreement with a measured case". The limits G1 to G4 take theirs from the
   paper (the scatter of Fig. 8, widened by its 4 % error and the reading resolution). (a) Accept this as the rule for
   values read off a figure; (b) the maintainer sets a row. Recommended (a).

## For the lead: roadmap entries

> Status of F-127: partial (unchanged).

> Note: "ADR 1192, 2026-12-16, partial: the venturi sheet-length clause was registered against Jahangir et al. 2018 (Fig. 8 read at four cavitation numbers), but the thin axisymmetric wedge missed its uniform-flow check (1.1e-2 against 1e-6) and its Poiseuille set-up was refused, so the registered rule stopped the work before the validation runs."

> Gap: "No cavitating hydrofoil or venturi sheet-length trend matched with literature: ADR 1192's thin wedge failed its code verification (uniform flow 1.1e-2 against 1e-6; the Poiseuille set-up refused) and took 61 s per step, so its four runs against Jahangir et al. 2018 Fig. 8 were not made. Bubble-column profile: part A (ADR 1191). No full multi-fluid Euler-Euler. Known misses: N3, N4, N4', N5, bitwise tree equality."

> Follow-ups: none; the diagnosis is an amendment under F-127 (rule 13).

The same entries are in `docs/roadmap/proposals/1192-F-127.json`.
