# ADR 1191: F-127 registration: the lateral gas-fraction profile of an airlift riser against Mandalahalli et al.'s data set (part A)

Status: **REGISTERED 2026-12-16, written before any code of F-127 part A and before any run of its checks.** What was
done before this text: reading (below), downloading the data set's ReadMe and two spreadsheets, reading them with a
stdlib script, and the arithmetic of the section "Arithmetic done beforehand". No library code, test or run of this
registration exists. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), a background subagent of the F-127 controller. It answers the brief
`docs/adr/briefs/f127-bubble-column-profile.md` ([the brief](briefs/f127-bubble-column-profile.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Scoping record:
[ADR 1190](1190-f127-bubble-column-and-sheet-cavity-scoping-record.md), part A. Branch `f127-bubble-column-profile` at
the brief's commit 9bd1e1cde (`9bd1e1cde8fc6802ad7d655dc8863a3ea90d39ed`), the base B of every comparison below. Scratch
folder `E:/projects/cfd/w49i-work/f127-bubble-column-profile-scratch` (S below).

Size (agent): partial; 1; 1; 2; 220000

## The item and this part

F-127, partial. Acceptance (read from `docs/roadmap.json` by a script): "Bubble-column void-fraction profile and a
cavitating hydrofoil/venturi sheet-length trend match literature". Clause 1, the bubble-column void-fraction profile,
is this part's; clause 2 is part B's (ADR 1192). Whether the airlift data set counts as a bubble column is ADR 1190
question 1, open for the maintainer; this registration works on it as ADR 1190 says and carries the question.

## What was read

`AGENTS.md`, the rules (version 6), ADR 1190 and the brief, each in full, before any other work. ADR 0056 in full.
`crates/rcfd-fv/src/mixture.rs` in full; `crates/rcfd-fv/tests/mixture_drift.rs` in full; of
`crates/rcfd-fv/src/vof.rs` (2002 lines) lines 194 to 372 (`advance`, `substep`: the Zalesak bounds include the
low-order solution), 470 to 585 (`VofSettings` and its defaults: `c_alpha` 1, `n_correctors` 3, `amg_pressure` false),
1010 to 1177 (`validate_extensions`), 1340 to 1428 (`apply_mass_transfer`: `vol_src` is the integrated cell source in
m^3/s) and 1630 to 1946 (`step`: the slot `vol_src` of `solve_pressure_parts_src`). A grep shows no struct literal of
`VofSettings` outside `vof.rs`. Of `crates/rcfd-mesh`: `edit.rs` lines 195 to 330 and 565 to 655 (`merge_meshes`,
`separate_patch`), `mesh.rs` lines 8 to 24, 118 to 130 and 280 to 320 (`PatchKind`, `BoundarySpec`,
`from_cell_faces`), `gen.rs` lines 318 to 392 (`box_2d_coords`, `rectilinear_2d`; `build_masked` is private).
`docs/process/tolerances.md` in full. ADR 1125 lines 155 to 234 and ADR 1143 lines 1 to 60 (form). Two proposal files
and a reference-data fragment (form). `.github/workflows/gate.yml` by grep. The F-127 entry of `docs/roadmap.json` by a
script.

**The source (rule 4), read 2026-12-16.** M. M. Mandalahalli, E. C. Wagner, L. M. Portela, R. F. Mudde, "Experimental
data: electrolyte effects on hydrodynamics in an airlift bubble column", 4TU.ResearchData, version 1, DOI
10.4121/15087255.v1, licence CC0, fetched by the 4TU API into `S/dl`:

| File | sha256 |
| --- | --- |
| `ReadMe-Experimental data - Electrolyte effect on recirculating dense bubbly flow.pdf` (8 pages) | `c3aa4b0f8d08af4d7e2051c49921d8eb40fe75dd8fe759b6954a224e029c9c0c` |
| `Gas fraction profiles.xlsx` | `a1607b9a740828d51f0d93e48e3a7acce79e32b183a035c71549f68ab1c9c996` |
| `bubble size distribution-data.xlsx` | `a2468b83f7c6e00b5db4026602c0d5391f4f8e0990844e3f9e44bfbcc6feae38` |

What the ReadMe gives (page): the column W x D x H = 300 x 100 x 1000 mm, riser W_R x D_R x H_R = 100 x 100 x 400 mm
(p. 1); two ceramic spargers 25 x 75 x 25 mm at the bottom of the riser, 200 mm above the column bottom (p. 2); the
superficial gas velocity "defined as the ratio of the inlet gas flow rate and the c/s area of the riser", 0.8, 1.6,
3.2, 4.8 cm/s (p. 2); Figure 1a: liquid height H_L = 750 mm (p. 2); Figure 3: sparger 25 mm wide, 10 mm between the
two, 20 mm from each to the riser wall (p. 3); Figure 2a, the water-case schematic, read at 300 dpi: position 1 (riser
bottom) 50 mm above the riser bottom, position 2 90 mm above position 1, position 3 at the riser top, position 4 70 mm
above the riser top, positions 5 and 6 in the downcomer 90 and 220 mm below the riser top (p. 3); the gas fraction is
averaged along the X-ray path (the depth), over windows of 15 mm x 4 mm and 15 s at 20 Hz; "Lateral gas fraction
profiles above the sparger plate, in the riser section, show a M-shaped profile, with the peak corresponding to the
positions above the two spargers" (p. 4); in water "little to no recirculation of bubbles" into the downcomer (p. 2).
The ReadMe states no uncertainty of the local gas fraction (it refers to the paper, AIChE J., DOI 10.1002/aic.16696,
which was not read: not open to this agent); it states 4e-3 for the overall gas fraction only (p. 4).

The spreadsheet: six sheets, each with a lateral coordinate and one column per (velocity, liquid). The three riser
sheets ("Riser bottom", "Mid-riser (0.25Hr)", "Top-riser") have 24 points at x/W_R = k/23, k = 0..23. The bubble-size
file: sheet "riser_above sparger plate", water, 1.6 cm/s, "Average bubble size (mm)" 2.1038.

## Design

**Case (one).** Water, v_sg = 1.6 cm/s. Reason: the lowest velocity whose peaks (0.093) stand well above the wall
values (0.007); the dilute end, where an algebraic slip with hindrance (ADR 0056 B) is the closest to its premise; the
case of the ReadMe's Figures 3 and 5b. 0.8 cm/s enters only as a negative control.

**Model.** The mixture model of ADR 0056 (A to C) on the VOF host, unchanged: phase 1 water (`rho` 1000, `mu` 1e-3),
phase 2 air (`rho` 1.2, `mu` 1.8e-5), the values of ADR 0056's D6 (the data set states no temperature); dispersed phase
2, diameter 2.1038 mm (the data set, above), Schiller-Naumann drag (single-bubble Re about 480, inside ADR 0056 B's
Re < 1000; the closure's sources are those of ADR 0056, recorded there as unverified). Gravity 9.81 in -y. Laminar (the
host refuses turbulence with multiphase). Interface compression off (`c_alpha` 0): ADR 0056 A's transport
`alpha_t + div(alpha j + alpha(1-alpha) v_12) = 0` has no compression term; compression sharpens an interface between
two continuous phases and would put one at the edge of a dispersed plume. The free surface is then smeared by the
scheme (stated). `amg_pressure` true (the tree's choice for multiphase meshes above 2000 cells, ADR 0056 audit). Other
settings the defaults of `VofSettings::new`.

**Geometry, planar 2-D (an approximation).** The X-ray value is a depth average over the 100 mm depth; the model is
planar, one cell of 100 mm in z, so every volume is per the real depth. Domain 300 x 1000 mm (x, y), walls left, right
and bottom; two riser walls of zero thickness at x = 100 and 200 mm from y = 200 to 600 mm (the ReadMe gives no wall
thickness); the top (y = 1000 mm) a fixed `p_rgh` = 0 with zero-gradient velocity and phase fraction (gas leaves there).
Water up to y = 750 mm (H_L), air above, at rest, with the discrete hydrostatic `p_rgh` of `mixture_drift.rs`'s
corrected set-up shifted so that the air is at 0. The spargers' solids and the sparger plate are not modelled (stated).

**Sparger, a volume source of gas (new library code, opt-in).** `VofSettings::volume_source: Option<Vec<f64>>`, a fixed
volume source per cell in m^3/s, passed to the pressure equation in the slot `vol_src` that the mass transfer uses
(ADR 0052 B), so `div phi = S`. Derivation: the alpha transport is conservative in phase 1, so phase 1 is neither made
nor lost and the volume `S` added in a cell is phase 2 (gas): `d(sum (1 - alpha) V)/dt = sum S - (phase-2 outflow)`.
No change to the transport is needed; its Zalesak bounds include the low-order solution, so a source cell may dilute.
The source is refused with `cavitation` or `mass_transfer` (they use the same slot), with a length other than the cell
count, with a value that is not finite, and without a fixed-pressure patch (as the mass transfer, ADR 0052 B3). `None`
leaves every line of the step as it is. Source cells: the sparger footprints x in [120, 145] and [155, 180] mm, y in
[200, 225] mm (5 x 5 cells each); total `Q = v_sg W_R D_R = 0.016 x 0.1 x 0.1 = 1.6e-4 m^3/s`, 3.2e-6 m^3/s per cell.

**Mesh, step, run.** Uniform 5 mm cells, 60 x 200 = 12 000 cells (ADR 1190's estimate); the baffles and source cells
lie on cell faces. Built in the test by `Mesh::from_cell_faces`, the points on the riser walls doubled between y = 200
and 600 mm. Step 2.5e-3 s: flow Courant number 0.25 at 0.5 m/s (the alpha transport sub-steps for slip itself). Run 35
s: 20 s of spin-up (about two liquid circulations of the 1.2 m loop at an estimated 0.1 to 0.2 m/s, an estimate) and the
experiment's 15 s of averaging, `t` in (20, 35]; 14 000 steps. Expected wall time not known before the probe.

**Probe (not a check).** The fast test runs 200 steps of the registered case with `RAYON_NUM_THREADS=4` and prints the
wall time `T_200`; the full run is expected to take `70 T_200`. If that is above 30 min the work stops there with WAITING
ON SCHEDULE (the brief, task 2).

**The comparison.** The time-averaged gas fraction `1 - alpha` of every cell over `t` in (20, 35], averaged in y over
the 15 mm window centred at the position's height (rows weighted by their overlap), interpolated linearly in x at the
24 points `x = 100 + 100 k/23` mm (cell-centre values; the nearest cell beyond the outermost centres). Heights: position
1, 250 mm (200 + 50); position 2, 340 mm (+ 90, Figure 2a; the sheet's name "0.25Hr" would give 300 mm, reported); position 3, 600 mm.

**Band.** The column is symmetric by design (Figures 1 and 3), so a profile and its mirror image differ by the
measurement's scatter. The riser-bottom profile (water, 1.6) differs from its mirror image by at most `b = 0.007144`
(at k = 6). The two other riser profiles differ from their mirror images by at most 0.0010 and are symmetric to the
digit near the centre: they look symmetrised and their own mirror difference is not a scatter. `b` is the band of every
magnitude row. A root-mean-square difference from the measured profile at most `b` is within the data's own scatter.

## Arithmetic done beforehand (disclosed)

From the spreadsheet (script `S/scripts/extract.py`), water, 1.6 cm/s: position 1 mean 0.03677, peaks 0.09258 (k = 8)
and 0.09423 (k = 15), centre values 0.03957, 0.03512; position 2 mean 0.03226; position 3 mean 0.03581. The negative
controls' values: RMS of the measured profile against its own mean (a flat profile) 0.03054 (position 1); RMS of the
0.8 cm/s profile against the 1.6 cm/s one 0.02315, 0.01748, 0.01642 (positions 1, 2, 3). Single-bubble Schiller-Naumann
speed at 2.1 mm, by hand: about 0.22 m/s. The limits were written knowing these numbers; none is chosen from them.

## Table of checks (rule 14)

`T` the test file `crates/rcfd-fv/tests/mixture_bubble_column_f127.rs`. Heavy: `#[ignore]`d, run once locally.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| V1 | clause 1 (profile matches literature) | heavy `v_bubble_column_profiles_heavy`: at position 1, the maximum of the simulated profile over each half of the riser lies above its sparger (x/W_R in [0.20, 0.45], resp. [0.55, 0.80]) and the mean of the two centre points (k = 11, 12) is below both maxima | holds | the ReadMe p. 4 (M-shape, peaks above the spargers) and p. 3 (Figure 3, sparger positions) | holds (two plumes 25 mm above their sources) | n/a | validation |
| V2a | clause 1 | the same run, position 1: RMS over the 24 points of (simulated - measured) | <= b = 0.007144 | the data set (mirror difference of the riser-bottom profile, above) | 0.02 to 0.04: **a miss is expected** (laminar planar plume, gravity-only slip) | about 0.25 | validation |
| V2b | clause 1 | the same, position 2 (340 mm) | <= b | as V2a | 0.01 to 0.03, miss expected | about 0.4 | validation |
| V2c | clause 1 | the same, position 3 (600 mm) | <= b | as V2a | 0.01 to 0.03, miss expected | about 0.4 | validation |
| R | report | the same run: the profiles at 300 mm (the sheet name's height), the disengagement zone (670 mm, full width) and the left downcomer at 510 and 380 mm, the riser-mean gas fraction at each position against the measured mean, the first and second half of the window | none (reported) | the brief (the sheets' heights); the lateral extents of the non-riser sheets are not stated in the ReadMe | n/a | n/a | validation (reported) |
| NC1 | negative control | `nc_band_rejects_flat_and_half_flow`: the measured position-1 profile against a flat profile of its mean | RMS >= b (rejected) | the band of V2a, the other way round ([tolerances.md](../process/tolerances.md), negative controls) | 0.0305 | 4.3 | validation (negative control) |
| NC2 | negative control | the same test: the measured 0.8 cm/s profile against the 1.6 cm/s one at positions 1, 2, 3 | RMS >= b (rejected) at each | as NC1 | 0.0232, 0.0175, 0.0164 | 2.3 | validation (negative control) |
| G1 | the registered case | `g1_geometry_and_source`: 12 000 cells; patch `baffles` of 320 faces (2 walls x 2 sides x 80); 50 source cells whose x-ranges are [0.120, 0.145] and [0.155, 0.180] m and y-range [0.200, 0.225] m; sum of the source against 1.6e-4 m^3/s | counts equal; ranges and sum relative <= 1e-12 | [tolerances.md](../process/tolerances.md), "Same discrete problem by two routes" (rounding) | equal; 1e-16 | above 1e3 | code verification |
| S1 | new code: the source enters continuity | `s1_short_run_balances` (200 steps of the registered case, the probe): every step, abs(net boundary volume outflow - sum S) / sum S | <= 1e-8 | tolerances.md, "Same discrete problem by two routes" | 1e-12 (pressure solver tolerance 1e-12) | 1e4 | code verification |
| S2 | new code: the source makes no phase 1 | the same test: every step, abs(V_1(n) - V_1(0) + sum dt (phase-1 boundary outflow)) / V_1(0) | <= 1e-12 | tolerances.md, rounding | 1e-15 | 1e3 | code verification |
| S3 | the same | the same test: alpha in [-1e-9, 1 + 1e-9] at every step; the gas fraction of the source cells after 200 steps > 0 | holds | ADR 0056 D1's bound | holds | n/a | code verification |
| S4 | new code: refusals | `s4_volume_source_refusals`: wrong length, a NaN entry, with `cavitation`, with `mass_transfer`, without a fixed-pressure patch: each an `InvalidValue` at `multiphase.volume_source` | all five | rule 3 (located errors, ADR 0056 E) | holds | n/a | code verification |
| S5 | new code: closed form | `s5_one_d_source_flux`: a 1 x 20 column, walls but a fixed-pressure top, no gravity, water everywhere, S = 1e-6 m^3/s in the bottom cell, one step of 1e-3 s: every horizontal face flux equals S, every vertical face flux 0 | abs difference <= 1e-9 S | tolerances.md, "Agreement with a closed form" (exact for the discrete problem: continuity) | 1e-15 | 1e6 | code verification |
| E | defaults bit-identical | `git diff --stat B..HEAD` names under `crates/` only `crates/rcfd-fv/src/vof.rs`, `T` and its mutation patch; in `vof.rs` the source is read only where `volume_source` is `Some`; locally unchanged and passing: `cargo test -p rcfd-api --release --test baseline_hashes`, `-p rcfd-fv --test mixture_drift`, `--test cavitation`, `--test cavitating_venturi`, `cargo test -p rcfd-fv --release --lib` | none fails | rule 3; the brief, task 3 | holds | n/a | unchanged default output |
| GR | the registered run | one full gate on GitHub on the final head: `git push origin HEAD:refs/heads/gate/f127-bubble-column-profile`, `gh workflow run gate.yml --ref gate/f127-bubble-column-profile -f os=windows-latest -f shards=4`; met when every non-ignored test of `T` is in its test log as ok, the heavy test as ignored, and its set of failed tests holds no test that is not failed in the base run 49802544622 (c7260ba40) | as stated | the brief, task 5 | the base's failures recur | n/a | code verification |
| F | house checks | `cargo fmt -p rcfd-fv -- --check`; `cargo clippy -p rcfd-fv --all-targets -- -D warnings`; `python scripts/roadmap_proposals.py check --start 1209`; `python scripts/process_report.py --check`; the links of this ADR checked by a script | clean; clean; accepted; no failure but a generated file not current | rules 7 and 9; the brief | clean | n/a | code verification |

The base run's failed tests (its `gate-*` artifacts, `test.log` of each shard): shard 1
`write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially` (rcfd-project); shard 2
`sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main` (rcfd-fem); shard 3
`feature_registry_f1112::z3c_solid_files_accepted_and_no_violation` and
`feature_registry_f1113::z3c_solid_files_accepted_and_no_violation` (rcfd-api); shard 4
`view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn` (rcfd-workspace, lib).

**Runs.** Locally, by the brief's task 4, release, one at a time, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` in S: `cargo
check`, fmt, clippy, `T` (once), the heavy test (once, `RAYON_NUM_THREADS=4`, output to `S/heavy.log`), the files of E,
and each mutation against its one test. The heavy test computes every row and asserts them all at its end. A V row that
misses stays as measured; in the addendum's commit the heavy test is renamed `..._known_miss` with its limits intact.
No limit is changed after a run, no test is run again to pass.

## Mutations (rule 16)

Each applied in the worktree by `git apply`, run once against its one test (release), reverted by `git apply -R`, with
`git status --short` clean between them (a scratch copy would need a second workspace build on the shared machine:
deviation from "a scratch copy", stated now).

| Id | Mutation | Must be caught by |
| --- | --- | --- |
| M1 (committed, `crates/rcfd-fv/tests/mixture_bubble_column_f127.mutation.patch`, `# expect-fail: cargo test -p rcfd-fv --release --test mixture_bubble_column_f127 -- s5_one_d_source_flux`) | in `vof.rs`, the volume source not passed to the pressure equation | S5 |
| M2 | the source per cell doubled in the test's builder | G1 |
| M3 | the source cells shifted 5 mm in +x | G1 |
| M4 | the length check of `volume_source` removed from `validate_extensions` | S4 |
| M5 | the band `b` multiplied by 10 in the test | NC1 |

## Decision rule

- **done** for this part if V1, V2a, V2b, V2c, G1, S1 to S5, NC1 and NC2 hold, GR is met, E and F hold, with no
  amendment, and M1 to M5 are each caught;
- **partial** otherwise, each miss listed with its number. V2a to V2c are expected to miss, so **partial is the expected
  outcome**;
- **stopped and reported** at the probe if the full run is expected above 30 min on 4 threads (WAITING ON SCHEDULE), if
  the push or the dispatch is denied, or if a line in a file another agent owns is needed.

F-127 is done only when both clauses are met; part B is the other.

## Not covered

The 3-D column; the spargers' solids and the sparger plate; turbulence (the host refuses it with multiphase); lift,
wall lubrication, virtual mass, turbulent dispersion and the full two-fluid model (ADR 1190, out of scope); bubble
size distribution and coalescence; the salt cases and the other three velocities (0.8 only as a control); the
disengagement-zone and downcomer sheets as checks (their lateral extents are not stated: reported only); a grid study;
the case tree (no case key is added, ADR 1190).

## Questions foreseen (rule 6: not taken)

1. ADR 1190 question 1: whether the airlift riser profile counts as the bubble-column clause.
2. The validation band: the tolerance table's row for a measured case has no value ("to be set by the maintainer per
   measured case"); this registration takes `b` from the data set. Whether the maintainer accepts that band.

Both are written out with options and a recommendation in the addendum.

## Probe record (2026-12-16, before the registered run)

The registered probe, `s1_short_run_balances` (200 steps of the registered case, release, `RAYON_NUM_THREADS=4`, the
first run of the test file, log `S/fast.log`): **77.42 s** for 200 steps, so the 14 000-step run is expected to take
**90.3 min** on 4 threads, above the brief's 30 min. By the brief (task 2) the work stops here: the heavy run
`v_bubble_column_profiles_heavy` is not started; it waits for the lead's schedule. Command of the run, from the worktree:
`CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=E:/projects/cfd/w49i-work/f127-bubble-column-profile-scratch/target RAYON_NUM_THREADS=4
cargo test -p rcfd-fv --release --test mixture_bubble_column_f127 -- --ignored --nocapture v_bubble_column_profiles_heavy`,
output to `S/heavy.log`.

The same first run of the test file printed (these are the results of their rows, as they came out; the full table
follows in Addendum 1): G1 met (12 000 cells, 320 baffle faces, 50 source cells, worst relative 5.1e-16 against 1e-12);
S1 met (9.11e-12 against 1e-8); S2 met (2.95e-14 against 1e-12); S3 met (alpha in [0, 1], gas fraction of the source
cells 0.0494); S4 met (5 of 5 refused at `multiphase.volume_source`); S5 met (2.5e-11 S against 1e-9 S); NC1 met (0.03054
>= 0.007144); NC2 met (0.02315, 0.01748, 0.01642 >= 0.007144). Not yet run: the heavy run (V1, V2a to V2c, R), E, the
mutations, clippy, the gate run (GR), F. `cargo fmt -p rcfd-fv -- --check` is clean after `cargo fmt` of the two files of
this work.

## Amendment 1 (2026-12-16, before the registered heavy run)

Written after the probe record and before the heavy run `v_bubble_column_profiles_heavy` was started. No limit, check,
parameter or test changes.

1. **Schedule.** The lead's word, passed on by the F-127 controller on 2026-12-16: the heavy run (expected 90 min on 4
   threads) is run now, once, with the command of the probe record, on 4 threads in the background. It is not a timing
   check: a busy machine only stretches its wall time. No other build of this work starts while it runs.
2. **The band is this part's choice.** The tolerance table ([tolerances.md](../process/tolerances.md), row "Agreement with
   a measured case") has no value for a measured case ("to be set by the maintainer per measured case"), and neither the
   ReadMe nor the read part of the data set states an uncertainty of the local gas fraction. The band b = 0.007144 of
   V2a to V2c (and, the other way round, of NC1 and NC2) is therefore **this part's choice**, derived from the data set
   as the section "Band" says (the largest mirror difference of the riser-bottom profile); it is not a row of the
   tolerance table and this work adds none. Whether the maintainer accepts it, or sets the table's row for a measured
   case, is an open question for the maintainer (question 2 of "Questions foreseen"), written out in Addendum 1.

## Addendum 1: results (2026-12-17)

Written after the registered heavy run and the local checks, before the gate run (GR), whose result is Addendum 2. No
limit, check or parameter was changed after a run. Logs in S: `fast.log` (the test file's first run, the probe record
above), `heavy.log` (the heavy run), `e.log` (E, a second run of the fast tests after the rename below, clippy, fmt),
`mut.log` (M1 to M5).

**The heavy run.** `v_bubble_column_profiles_heavy`, run once with the command of the probe record, from 2026-12-16
about 20:22 to 2026-12-17 about 00:32: 14 000 steps, **250.1 min** of wall time on 4 threads (expected 90.3 min from
the probe; the machine was shared, see Amendment 1). Max |u| 0.42 to 1.22 m/s, flow Courant number at most 0.70, gas
volume 7.5000e-3 to 7.5001e-3 m^3 over the run. It ended with the registered assertion failing on V2a, V2b and V2c.
In this addendum's commit it is renamed `v_bubble_column_profiles_heavy_known_miss` (rule 2), its limits and body
unchanged; only the name and the `#[ignore]` reason change.

### Table of results

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| V1 | M-shape at position 1: maxima above the spargers, centre below both | maxima at x/W_R 0.3913 (0.0545) and 0.7391 (0.0414), centre mean 0.0255 | **met** |
| V2a | RMS <= 0.007144, position 1 (250 mm) | 0.02280 | **missed** |
| V2b | RMS <= 0.007144, position 2 (340 mm) | 0.01329 | **missed** |
| V2c | RMS <= 0.007144, position 3 (600 mm) | 0.01828 | **missed** |
| R | reported | riser mean simulated 0.0259, 0.0250, 0.0223 against measured 0.0368, 0.0323, 0.0358 (positions 1, 2, 3); first and second half of the window 0.0200 and 0.0319, 0.0188 and 0.0312, 0.0185 and 0.0261; the 300 mm, 670 mm and downcomer profiles are in `heavy.log` (downcomer gas fraction 0.001 to 0.009) | reported |
| NC1 | RMS >= b | 0.03054 | met |
| NC2 | RMS >= b at each | 0.02315, 0.01748, 0.01642 | met |
| G1 | counts equal; relative <= 1e-12 | 12 000 cells, 320 baffle faces, 50 source cells; worst relative 5.08e-16 | met |
| S1 | <= 1e-8 | 9.11e-12 | met |
| S2 | <= 1e-12 | 2.95e-14 | met |
| S3 | alpha in [-1e-9, 1 + 1e-9]; source-cell gas > 0 | alpha in [0, 1]; 0.0494 | met |
| S4 | 5 refusals | 5 of 5 | met |
| S5 | <= 1e-9 S | 2.50e-11 S | met |
| E | none fails | `baseline_hashes` 3 passed (1 ignored); `mixture_drift` 10 passed (4 ignored); `cavitation` 4 passed; `cavitating_venturi` 2 passed (2 ignored, 845.6 s); `-p rcfd-fv --lib` 117 passed (6 ignored); `git diff --stat` 9bd1e1cde..HEAD names under `crates/` only `vof.rs` (25 lines), the test file and its patch | met |
| F (local part) | clean | `cargo fmt -p rcfd-fv -- --check` clean; `cargo clippy -p rcfd-fv --all-targets -- -D warnings` clean; the ADR's links checked by a script (`S/scripts/links.py`, 0 broken); `roadmap_proposals.py check` and `process_report.py --check` in the report | met so far |
| GR | as registered | Addendum 2 | open |

The shape (V1) is right at the riser bottom, but the magnitudes miss. **Diagnosis (observed, not root-caused):**

1. Too little gas in the riser. The simulated riser mean is 70%, 77% and 62% of the measured one, so the bubbles leave
   the riser too fast. Candidate causes: gravity-only slip at a single diameter, and a laminar planar loop that drives
   the liquid harder than the real 3-D column does.
2. No lateral spreading. The measured profiles at 340 and 600 mm are broad and single-peaked. The simulated ones keep
   the two plumes at 340 mm. At 600 mm the gas is pushed to the left wall, and the right third of the riser holds
   almost no gas (below 0.001 beyond x/W_R about 0.8). There is no turbulent dispersion or lift, and the laminar host
   has no other mechanism to spread the plumes.
3. Low-frequency meandering. The two halves of the averaging window differ by up to 60% (0.0200 against 0.0319 at
   position 1), and the right half of the riser is nearly empty at every height. So the 15 s window of the experiment
   does not give a converged average of this laminar 2-D flow. A longer window would not change the limits.

Causes 1 and 2 point at the stated limitations of the model (ADR 1190's out-of-scope list and its question 5), not at
the new volume source: G1 and S1 to S5 hold.

### Mutations

| Id | Mutation | Caught by | Measured |
| --- | --- | --- | --- |
| M1 (committed patch) | source not passed to the pressure equation | S5 | worst abs(phi - exact) 1.00 S |
| M2 | source per cell doubled | G1 | sum 3.2e-4, relative 1.0 |
| M3 | source cells shifted 5 mm in +x | G1 | relative 4.17e-2 (x range [0.125, 0.150]) |
| M4 | length check removed | S4 | 4 of 5 refused ("wrong length: accepted") |
| M5 | band times 10 | NC1 | 0.03054 < 0.07144 |

All five were caught. Each was applied in the worktree by `git apply`, run once against its one test (`--exact`), and
reverted by `git apply -R`. After each revert, `git diff --stat` showed only the uncommitted rename of the heavy test.

### Deviations

- The mutations ran in the worktree, not a scratch copy (registered beforehand, section "Mutations"). The tree was not
  clean between them: it held the rename of the heavy test, which no mutation touches.
- The fast test file ran a second time, after the rename, in the E sequence. It was not run to pass: the first run had
  met every row, and the second gave 5 passed, 1 ignored. The first run is the one recorded.
- While the mutation patches were being made, the rename was lost once to a `git checkout` and made again. The M2
  patch was rebuilt against `HEAD` so that it holds only its own line.
- The heavy run took 250.1 min, not the probe's 90.3 min (shared machine).
- R's window halves are reported as riser means only, not as full profiles.

### What was not run

The gate run (GR), in Addendum 2. A grid study, the 3-D column and the other velocities (not covered, as registered).

### Size (rule 17)

Size (actual): partial; 1; 1; 2; 260000. Expected outcome partial (as registered). One further registration
proposed: the follow-up below. One heavy run. Two questions: question 1 was answered, question 2 is open. About
260 000 bytes were read.

### Decision

**Partial**, by the registered rule. V2a, V2b and V2c missed (diagnosed above, not root-caused). Every other row
holds, and M1 to M5 were caught. GR is in Addendum 2. F-127 stays partial: clause 2 is part B's (ADR 1192).

### Open questions for the maintainer

1. ADR 1190 question 1, **answered**. ADR 1190's "Answers of the maintainer (2026-12-16)" (579299f62, on the control
   branch) records: "The maintainer's answer (2026-12-16, relayed by the lead): "yes to all your recommendations on the
   open questions". So option (a) holds: the riser profiles of the Mandalahalli et al. 2023 data set (DOI
   10.4121/15087255.v1) count for clause 1, and part A (ADR 1191) decides the clause against that data set."
2. The band of a measured case. The tolerance table's row "Agreement with a measured case" has no value, and the data
   set states no uncertainty of the local gas fraction, so this part chose b = 0.007144, the largest mirror difference
   of the riser-bottom profile (Amendment 1). The options:
   - (a) Accept b as this case's band.
   - (b) The maintainer sets the table's row for a measured case, for example a fraction of the peak gas fraction, and
     the follow-up registers against it.
   - (c) Wait for the paper's stated uncertainty (AIChE J., DOI 10.1002/aic.16696, not open to this agent).

   Recommended: (a) for this case. A band derived from the data's own scatter is the strictest defensible band; the
   misses here are 2 to 3 times it, and they would miss a band twice as wide too.

### For the lead: roadmap entries

> status: partial

> note: ADR 1191, 2026-12-16, partial: the airlift riser of Mandalahalli et al. 2023 (water, 1.6 cm/s) run as a planar 2-D laminar mixture model with a new opt-in VOF volume source for the sparger; the M-shape at the riser bottom is met, but the profile RMS misses the data's band 0.007144 at 250, 340 and 600 mm (0.0228, 0.0133, 0.0183; riser gas about 30% low, no lateral spreading).

> gap: Clause 2 (venturi sheet-length trend, ADR 1192) not compared. Clause 1 compared (ADR 1191) and missed: the planar laminar mixture model with gravity-only slip gets the riser-bottom M-shape but RMS 0.0228, 0.0133, 0.0183 against the band 0.007144 (gas about 30% low, no lateral spreading); the band of a measured case is open (ADR 1191 Q2). Full multi-fluid Euler-Euler and turbulence in the multiphase host are not built. Known misses: N5, N3, N4, N4-prime, bitwise tree equality.

> follow-up: title "Turbulence and turbulent dispersion in the mixture host, the ADR 1191 airlift riser run again"; deps F-127; acceptance "Every limit not stated here is registered in the ADR before the run. The case tree and the library accept a turbulence model with the mixture model, with a turbulent-dispersion slip term from a published source read and located; the ADR 1191 water case at 1.6 cm/s (Mandalahalli et al. 2023, DOI 10.4121/15087255.v1) gives a riser profile RMS at 250, 340 and 600 mm within the band of a measured case that the maintainer sets (ADR 1191 Q2), with the defaults bit-identical."

## Addendum 2: the gate run (2026-12-17)

**GR, met.** Run 49947722927 of `gate.yml` on a569398ecd314af716ae76d9ad5feece3f5bb3bf (windows-latest, 4 shards), from
the branch `gate/f127-bubble-column-profile`. That branch was deleted from origin after the run was read. Conclusion:
success, every shard success. Its `gate-*` artifacts (`test.log` of each shard, in `S/gate`) hold 6964 passed,
0 failed and 1937 ignored. **No test failed**, so none fails outside the base run 49802544622. The base's five failures
all pass here: `n3_negative_control_a_shared_plain_write_is_read_partially`, `b_m_the_record_of_main`, both
`z3c_solid_files_accepted_and_no_violation` and `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`. This work's
lines in the shard-1 log: `g1_geometry_and_source ... ok`, `s1_short_run_balances ... ok`,
`s4_volume_source_refusals ... ok`, `s5_one_d_source_flux ... ok`, `nc_band_rejects_flat_and_half_flow ... ok`,
`v_bubble_column_profiles_heavy_known_miss ... ignored`.

**Decision: partial**, by the registered rule. V2a, V2b and V2c missed (Addendum 1). Every other row holds, GR is met,
and M1 to M5 were caught.

**For the follow-up: the averaging window (an estimate, not a check).** The run did not record a time series of the
profile, so no meander period was measured. The only measure of the sampling error is one pair, the two halves of the
15 s window. Their riser means differ by 0.0119, 0.0124 and 0.0076 at positions 1, 2 and 3.

If the halves behave as independent samples whose difference falls as 1/sqrt(T):
- For the difference to fall below b = 0.007144 at every position, the window must be about (0.0124/0.007144)^2 =
  3.0 times longer, so **about 45 s**.
- For the sampling error to be small against the band (a difference of b/4), the window must be about 47 times
  longer, so **about 12 min of simulated time**.

That assumes a correlation time well under a half window (7.5 s). The right half of the riser stays nearly empty in
both halves, so the meander may be slower than that, and the estimate is then a lower bound. At this run's cost (about
7 min of wall time per simulated second on 4 threads), 45 s costs about 5 h and 12 min costs about 3.5 days.

Recommended for the follow-up: first record the riser-mean gas fraction at the three heights every 0.1 s over a
spin-up and 60 s, measure its autocorrelation time tau, and register the window as a multiple of tau from that.
