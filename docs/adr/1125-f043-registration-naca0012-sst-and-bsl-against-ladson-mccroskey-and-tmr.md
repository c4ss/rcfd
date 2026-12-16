# ADR 1125: F-043 registration: the NACA 0012 validation of k-omega SST and BSL against Ladson, McCroskey and the TMR

Status: **REGISTERED 2026-12-16, written before any code of F-043 and before any run of its checks.** What was done before
this text: reading (below), three fetches of published files into the scratch folder, the case texts of ADR 0167's SST arm
written by its driver into the scratch folder (pure Python, no solver), and the arithmetic below. No solver ran, no test
was built or run, no file of the repository was changed. Results go in addenda at the end; nothing above them is changed
after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f043-naca0012.md` ([the brief](briefs/f043-naca0012.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f043-naca0012`, at the brief's commit cc9044dcd
(`cc9044dcd8ac4faf1ff63920a2a3f102a735fa01`), the base B of every comparison below. Scratch folder
`E:/projects/cfd/w49i-work/f043-naca0012-scratch` (S below).

**Lead's change of 2026-12-16, before any run** (the maintainer's instruction of that day, "use more shards to speed up
the gates"): the registered gate run is dispatched with `-f shards=8`, not `-f shards=4`. Nothing else of the brief
changes.

Size (agent): partial; 1; 0; 2; 190000

## The item and my part

The acceptance of F-043 (`docs/roadmap.json`, read by a script): "Flat plate / BFS / NACA0012 validation passes; y+~1
meshes stable". F-043 is partial; its gap says "NACA0012 not done". My part (the brief) is the NACA 0012 clause only:
"NACA0012 validation passes", for the model of the item, k-omega SST and its BSL variant. The flat plate, the step and the
y+ stability are the parts of `f043-sst-plate-bfs-misses`; the generalised k-omega, EARSM and the low-Re toggle are
`f043-generalised-komega-lowre`.

## What was read

- `AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work.
- The entries F-043 and F-868 of `docs/roadmap.json` (by a script); [ADR 0760](0760-f868-registration-naca0012-lift-curve-against-ladson.md)
  in full (F-868, with the lead's reading and the maintainer's answers); [ADR 0167](0167-job49d-naca0012-aoa-sweep-with-the-sa-drag-fixes-at-500-chords.md)
  in full; of [ADR 0159](0159-job48y-naca0012-angle-of-attack-sweep-through-stall.md) the lines that name SST; the heads
  of [ADR 0169](0169-job49f-sst-and-k-epsilon-far-field-default-and-the-naca-example-runs.md) and
  [ADR 0171](0171-job49h-the-naca0012-trailing-edge-divergence-at-fine-wall-spacing.md); of
  [ADR 1101](1101-f1163-registration-push-main-runs-the-crate-and-dependents-of-a-named-page.md) the head, for the form.
- `scripts/w48y_aoa_sweep.py` lines 1 to 343 and 371 to 451 (mesh builder, case text); `scripts/w49d_aoa_sweep_fixed.py`
  lines 90 to 130 and 668 to 705; `scripts/make_example_projects.py` `naca_thickness`;
  `docs/investigations/job49d-aoa-sweep-fixed/results.json`, the SST runs (by a script);
  `crates/rcfd-api/tests/naca0012_lift_curve_f868.rs` lines 1 to 30 and 380 to 520;
  `crates/rcfd-api/tests/registry_setups_w39a.rs` lines 1 to 30 and 223 to 283; `crates/rcfd-api/src/sim.rs` lines 1008
  to 1020 and 4635 to 4670; `crates/rcfd-api/src/wall_opts.rs` lines 30 to 100; `.github/workflows/gate.yml` in full;
  [test-process.md](../test-process.md) section 7.4; [tolerances.md](../process/tolerances.md) its table;
  `scripts/gate_limits.tsv`; `docs/validation-data.md` section `naca0012-tmr`; `docs/reference-data.d/0760-F-868.part`.
- Of F-125's branch `f125-validation-pack-open-data` (by `git show`, not edited): its McCroskey CSV, its reference
  fragment, the lines of its ADR 1110 that name AGARD, McCroskey or the NACA 0012, and its manifest's checksums.

**Published sources, opened and read in this conversation** (files in `S/fetched/`):

1. **Ladson's measured lift.** `CLCD_Ladson_expdata.dat`, fetched from the pinned address of `docs/validation-data.md`
   (commit 20a39f54 of TMBWG/turbmodels, folder `NACA0012_validation`): 1343 bytes, sha256
   `78cd2f6aa4968e80f44cbf6c96f699bd9c6e45681d958ec528a10cf72ed23357`, equal to the page's record. Header: "Data from
   Ladson, NASA TM 4074, 1988", "Re=6 million, with transition tripped", "M=0.15"; zones "80 grit", "120 grit", "180 grit".
   The 80-grit zone equals the committed `validation-data/reference/w31c_naca0012_ladson1988_80grit_cl_cd.csv` row for
   row (read). NASA TM 4074 itself was not read.
2. **McCroskey, NASA TM 100019 (1987), the AGARD CP-429 assessment of the NACA 0012 data**, fetched from NTRS
   (`https://ntrs.nasa.gov/api/citations/19880002254/downloads/19880002254.pdf`), 1063446 bytes, sha256
   `9d392eb460a927dff295dda3d11f2a3042eba3b5a85e6b518be6e231fd5f99ef`, equal to F-125's manifest. Read from its text:
   Eq. (1), p. 1-4: `beta Cl_alpha = 0.1025 + 0.00485 log10(Re/10^6)` per degree (fit for 2e6 < Re < 2e7); summary point 1,
   p. 1-7: "In the subsonic range M < 0.5, Cl_alpha is given by Eqn. 1 to within +-2%". Eq. (3), p. 1-4, the tripped
   (fully turbulent) minimum drag `Cd0 = 0.0017 + 0.91/(log10 Re)^2.58`; summary point 2 of the drag, p. 1-9: "with a
   fully-developed turbulent boundary layer over the entire airfoil is given approximately by Eqn. 3. The uncertainty is
   difficult to estimate ... but the value +-0.0005 is proposed." AGARD AR-138 itself was not obtained (F-125's ADR 1110
   records why); McCroskey is its assessment and is used instead, as F-125 does.
3. **The TMR's computed SST results** (a second source, computed, not measured): `n0012clcd_cfl3d_sst.dat`, 417 bytes,
   sha256 `373dc142018816628b7b53ad278327db731162988ba35a166cd9fdc131a7fd7a`, and the page `naca0012_val_sst.html`, sha256
   `a3d77099532bafdc7faea8d7fddf1830ab6dffd0e0d2d587242385edaf12ac29`, both at the same pinned commit. CFL3D SST on the
   897 x 257 grid, point-vortex far field: cl -7.6e-6, 1.0778, 1.5068 and cd 0.0080937, 0.0123621, 0.0221862 at 0, 10, 15
   degrees; the page: "The codes all used the same 897x257 grid, and gave very close results (max less than 1%
   difference in lift, 5% difference in drag)" (CFL3D, FUN3D, NTS).

## What exists against this clause (F-868 and before)

- **F-868 is SA only.** ADR 0760 and ADR 0764 hold steady and unsteady Spalart-Allmaras on the mesh M1w-far500 against
  Ladson's 80 grit; F-868 is done. They show nothing of SST or BSL: ADR 0760 says "No SST". What they give this work: the
  set-up (mesh, far-field roles, effective force, the case text of ADR 0167), the measured data and its scatter, and the
  band. The lead's answer to ADR 0760 question 2: "a later registration against this measured set takes the scatter of
  the three grit zones, 0.018, as the band below stall". F-868's fast tests run SA on the coarse 6144-cell example mesh;
  nothing in the gate runs SST on an aerofoil.
- **ADR 0167's SST arm** (report only, no limit, not a test): steady SST on M1w-far500 with ADR 0164's two fixes at 0, 4,
  8, 12, 14, 16, 18, 20 degrees, built 2026-10-29: cl 0.0000, 0.4368, 0.8596, 1.2457, 1.4063, 1.5089 (not steady), then
  not steady from 18. The record is committed in `docs/investigations/job49d-aoa-sweep-fixed/results.json`; it was run once
  by the CLI and is compared with no limit and by no test.
- **Wall-resolved aerofoil** (y+ about 1, the TMR's kind of grid): ADR 0171 found that fine wall spacing diverges at the
  trailing edge unless `solver.linear_upwind_limiter = "barth_jespersen"`, shown at full length for SA only. No SST
  aerofoil run at y+ about 1 has converged in the repository.

So no part of "NACA0012 validation passes" is met for SST or BSL by a test today.

## Design

**The case.** ADR 0167's SST arm, unchanged: its case texts `SST-a00`, `SST-a04`, `SST-a08`, as
`python scripts/w49d_aoa_sweep_fixed.py cases <dir>` writes them at B (written into S; not a run), committed under
`crates/rcfd-api/tests/naca0012_sst_f043_data/`. Steady k-omega SST (Menter 2003 form, automatic wall treatment, the
default `wall_omega`), SIMPLEC, linear upwind, incompressible, `nu` = 1/6e6 (Re 6e6 on chord 1, U 1), far field
`velocity = "freestream"`, `turbulence = "freestream"` with intensity 0.05 and viscosity ratio 10, forces `cl_eff`,
`cd_eff` with `component = "total_effective"`, angle by `rotate_z_deg = -alpha` about the quarter chord, at most 4000
iterations; the run stops at the residual targets (1e-6; `min_iterations` delays only the monitor conditions, `sim.rs`
line 4653). A fourth file `BSL-a04.toml` is `SST-a04.toml` with the title changed and one line added under
`[turbulence]`: `sst_variant = "bsl"` (Menter 1994 baseline, no shear-stress limiter; accepted for `k_omega_sst` by
`wall_opts.rs`).

**The mesh, built in the test.** M1w-far500 (ADR 0167 D2): the repository's `cylinder_ogrid` generator (256 x 128,
r_in 1, r_out 2, depth 0.1, `Grading::Expansion(g)`) with every point moved onto the aerofoil by a Rust port of
`scripts/w48y_aoa_sweep.py`'s `surface`, `wall_direction`, `smoothstep` and `warp` (blend 0.1, te_fan 0.05, far field
500 chords about mid-chord) and ADR 0092's closed-trailing-edge thickness, the patch `cylinder` renamed `airfoil`;
`g = grading_for_first(geometric_first(1e4, 128) * 50 / 500, 128)` by the same bisection; written as a polyMesh into a
temporary folder by `rcfd_io::openfoam::write_dir`, and the case's `file = "../meshes/M1w-far500"` line replaced by that
folder. The port is not bit-identical to Python (`x**3` against `powi`, Python's own `hypot`), so the mesh equals ADR
0167's to round-off, not its sha256; check G1 verifies its geometry against the record. 32 768 cells, wall y+ about 40.

**Why this case.** It is the coarsest case that compares with the measurement at all: the 6144-cell example mesh is too
coarse (its note: cl 0.347 at 4 degrees with SST, 19 % under Ladson), and a wall-resolved grid is beyond a gate test
(above). On M1w-far500 ADR 0167's SST runs met the residual targets in 233, 334 and 470 iterations, 50, 63 and 98 s on one
thread of the shared machine: each angle fits one gate test under rule 7's two minutes. 12 degrees (143 s) and above do
not, and are not compared.

**What the full case needs (not this work).** A wall-resolved grid (first cell y+ below 1, as the TMR's 897 x 257) with
the low-Re wall condition and ADR 0171's Barth-Jespersen limiter, the point-vortex far field, and angles up to the
maximum lift; each such run is longer than a gate test and would be a heavy record. Open question 1.

**Value rules.** A run's value is `cl_eff` (and `cd_eff`) of its last step. A run that does not meet the residual
targets within its 4000 iterations has no flow value: every row of that run misses. The Ladson value `cl_L(alpha)` is
the 80-grit zone of the committed CSV interpolated linearly in alpha (as F-868). The slope near zero lift is
`S = cl(4) / 4` per degree, with cl(0) = 0 by the symmetry of the aerofoil and the mesh (checked by L4); it is the
counterpart of F-125's C3 (the Ladson rows with abs(alpha) <= 4.04). Eq. (1) at Re 6e6 and M 0 (beta 1; the computation
is incompressible): 0.106274 per degree. Eq. (3) at Re 6e6: 0.0082279.

**Test file** `crates/rcfd-api/tests/naca0012_sst_f043.rs`, header "ADR 1125 (F-043)", none ignored at the start. One
solve per test (the gate runs one process per test). Each solve test prints every row with its number and met or missed
before it asserts, and collects all its rows into one assertion, so a failed test shows every row in the gate log.
Each also prints the difference of cl, cd and the iteration count from ADR 0167's committed SST record (D1, reported).

| Test | Solve | Rows |
| --- | --- | --- |
| `f043_g1_mesh_is_adr0167s_m1w_far500` | none | G1 |
| `f043_t1_case_files_are_adr0167s_sst_arm` | none | T1 |
| `f043_v00_sst_at_0_degrees` | SST 0 | V00, L4, TM0, MC0, NC1-0 |
| `f043_v04_sst_at_4_degrees` | SST 4 | V04, NC1-4, NC2-4 |
| `f043_v08_sst_at_8_degrees` | SST 8 | V08, NC1-8, NC2-8 |
| `f043_s04_sst_lift_slope_against_mccroskey` | SST 4 | MCS |
| `f043_b04_bsl_at_4_degrees` | BSL 4 | B04, NC1-b |

MCS is a test of its own (a second solve of 4 degrees) so that a miss of it, which is expected (below), does not take
V04's rows out of the gate.

## Arithmetic done beforehand (what I knew of the result, disclosed)

From ADR 0167's SST record (build f9a520a, 2026-10-29) against `cl_L`: at 0 degrees cl -4.5e-7 against -0.00724
(difference 0.0072); at 4 degrees 0.43683 against 0.42720 (+0.0096); at 8 degrees 0.85956 against 0.85571 (+0.0039).
`cd_eff` at 0 degrees 0.0083202: +2.80 % against the TMR's CFL3D SST 0.0080937, +0.00009 against Eq. (3). The slope
`S` = 0.109208 per degree: +2.76 % against Eq. (1), **outside its 2 %: MCS is expected to miss**. Negative controls on the
same numbers: the value of alpha judged at alpha - 1 differs from `cl_L` by 0.115, 0.120, 0.109 at 0, 4, 8; cl x 1.1 by
0.053 and 0.090 at 4 and 8. No BSL aerofoil run exists; B04's estimate is SST's at 4 degrees (the limiter acts little in
attached flow), with its uncertainty stated as a margin near 1. The limits below were written knowing these numbers;
none is chosen from them: each is taken whole from its source.

## Table of checks (rule 14)

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| V00 | NACA0012 validation passes (SST) | `f043_v00_...`: the run meets the residual targets, and abs(cl - cl_L(0)) | <= 0.018 | the scatter of Ladson's three grit zones, ADR 0760 (table "Scatter of the measurement") and the lead's answer to its question 2 | 0.0072 | 2.5 | validation |
| V04 | the same, 4 degrees | `f043_v04_...`: abs(cl - 0.42720) | <= 0.018 | as V00 | 0.0096 | 1.9 | validation |
| V08 | the same, 8 degrees | `f043_v08_...`: abs(cl - 0.85571) | <= 0.018 | as V00 | 0.0039 | 4.7 | validation |
| B04 | NACA0012 validation passes (BSL) | `f043_b04_...`: BSL meets the residual targets, abs(cl - 0.42720) | <= 0.018 | as V00 | 0.0096 (SST's; no BSL run exists) | 1.9, uncertain | validation |
| MCS | the same, against the AGARD assessment | `f043_s04_...`: abs(S / 0.106274 - 1), S = cl(4)/4 per degree | <= 0.02 | McCroskey 1987, Eq. (1) p. 1-4 and summary point 1 p. 1-7 | 0.0276: **a miss is expected** | 0.72 | validation |
| MC0 | the same, drag at zero lift | `f043_v00_...`: abs(cd_eff(0) - 0.0082279) | <= 0.0005 | McCroskey 1987, Eq. (3) p. 1-4 and drag summary point 2 p. 1-9 | 0.00009 | 5.4 | validation |
| TM0 | second source, computed | `f043_v00_...`: abs(cd_eff(0) / 0.0080937 - 1) | <= 0.12 | ADR 0167, LT0 (cd within 12 % of the TMR at 0 degrees; ADR 0164 LA3's band) | 0.028 | 4.3 | solution verification |
| L4 | symmetry | `f043_v00_...`: abs(cl(0)) | <= 0.005 | ADR 0167, L4 | 5e-7 | 1e4 | code verification |
| NC1 | negative control: an angle offset of one degree | in `v00`, `v04`, `v08`, `b04`: abs(cl(alpha) - cl_L(alpha - 1)) | >= 0.018 (rejected) at each of the four | the band of V00, the other way round ([tolerances.md](../process/tolerances.md), its paragraph on negative controls); ADR 0760 NC1 | 0.109 to 0.120 | 6 | validation (negative control) |
| NC2 | negative control: reference area wrong by 10 % | in `v04`, `v08`: abs(1.1 cl - cl_L(alpha)) | >= 0.018 (rejected) at both | as NC1; ADR 0760 NC2 | 0.053, 0.090 | 3 | validation (negative control) |
| G1 | the mesh is ADR 0167's M1w-far500 | `f043_g1_...`: 32 768 cells; the grading equal to ADR 0167's 126272.29057048868; the far-field points at 500 chords from (0.5, 0); the first cell at mid-chord (ADR 0167's rule) against 3.4977e-4 | cells equal; grading relative <= 1e-12; radius relative <= 1e-9; first cell relative <= 1e-3 | ADR 0167 D2 and "What I knew" 3 (values printed to 5 digits for the first cell); [tolerances.md](../process/tolerances.md), "Same discrete problem by two routes" (1e-12 where only rounding separates) | equal; 0; 1e-15; below 1e-4 | above 10 | code verification |
| T1 | the case is ADR 0167's SST arm | `f043_t1_...`: each committed SST file names `k_omega_sst`, `rotate_z_deg` = -alpha, the mesh line `../meshes/M1w-far500`, the freestream SST far field; `BSL-a04` differs from `SST-a04` only in the title and the line `sst_variant = "bsl"`; each parses with no semantic error | all hold | ADR 0167 D3 | holds | n/a | code verification |
| D1 | report | cl, cd_eff and iterations of each SST run against ADR 0167's committed record | none (reported) | the brief ("build on it") | equal to round-off, or a difference explained by the solver's history since f9a520a | n/a | code verification (reported) |
| GR | the registered run | one full gate on GitHub on the final head: `git push origin HEAD:refs/heads/gate/f043-naca0012`, `gh workflow run gate.yml --ref gate/f043-naca0012 -f os=windows-latest -f shards=8`; met when every test this work added is in its test logs as ok and its set of failed tests holds no test that is not failed in the base run 49646095945 (c7260ba40); a failed test outside the base's is this work's miss until shown otherwise | as stated | the brief, task 4; the lead's change above | the step tests of the base fail as in the base; the expected MCS miss fails | n/a | code verification |
| E | defaults bit-identical | `git diff --stat cc9044dcd..HEAD` names no file under `crates/*/src/`, no `Cargo.toml` or `Cargo.lock`, no existing test, no golden, no hash table, not `docs/roadmap.json` or the ledger | none | rule 3; the brief's list of owned files | holds | n/a | unchanged default output |
| F | house checks | `cargo fmt -p rcfd-api -- --check`; `cargo clippy -p rcfd-api --all-targets -- -D warnings`; `python scripts/roadmap_proposals.py check --start 1185`; `python scripts/process_report.py --check`; the links of this ADR checked by a script | clean; clean; accepted; no failure but a generated file not current | rules 7 and 9; the brief | clean | n/a | code verification |

**Runs.** Locally, by the brief's task 3, only `cargo check`, fmt, clippy, the new test file (once, release,
`CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` in S) and each mutation against its one test. The gate's logs show the output of
failed tests only, so the measured numbers of passing rows are those of the local run, printed by the tests; the gate run
decides met or missed for the registered run. The two are the same code on Windows; a row whose outcome differs between
them is reported. A row that misses stays in its test, not ignored, for the gate run, so the registered run sees the miss;
after the gate is read, rule 2's record is made in one last commit: the missing test becomes an ignored `*_known_miss`
test with its limit intact. No limit is changed after a run, no test is run again to pass.

## Mutations (rule 16)

Each applied in the worktree by `git apply`, run once against its one test (release), reverted by `git apply -R`, with
`git status --short` clean between them; a scratch copy of the tree would need a second release build of the workspace
on the shared machine (deviation from "a scratch copy", stated now).

| Id | Mutation | Must be caught by |
| --- | --- | --- |
| M1 (committed, `crates/rcfd-api/tests/naca0012_sst_f043.mutation.patch`, `# expect-fail: cargo test -p rcfd-api --release --test naca0012_sst_f043 -- f043_v04_sst_at_4_degrees`) | `rotate_z_deg = -4` becomes `-5` in `SST-a04.toml` | V04 (cl about 0.54 against 0.427) |
| M2 | `a_ref` of `cl_eff` 0.1 becomes 0.11 in `SST-a08.toml` | V08 (cl about 0.78 against 0.856) |
| M3 | the far-field radius of the mesh builder 500 becomes 50 | G1 |
| M4 | the band 0.018 multiplied by ten in the test | NC1 and NC2 in V04 |
| M5 | the line `sst_variant = "bsl"` removed from `BSL-a04.toml` | T1 |

## Decision rule

- **done** for this part if V00, V04, V08, B04, MCS, MC0, TM0, L4, NC1, NC2, G1 and T1 hold in the registered gate run
  (GR met) with no amendment, E and F hold, and M1 to M5 are each caught;
- **partial** otherwise; each miss is listed with its number and kept as an ignored `*_known_miss` record. MCS is expected
  to miss, so **partial is the expected outcome**;
- **stopped and reported** if the push or the dispatch is denied (the brief), if a line in a file another agent owns is
  needed, or if a solver defect appears; no solver source is changed by this work.

F-043 itself stays partial whatever this part gives: the flat plate, the step, y+ stability, the generalised k-omega and
the low-Re toggle are other parts, and the wall-resolved aerofoil (question 1) is not covered.

## Not covered

12 degrees and above, the maximum lift and the stall; a wall-resolved (y+ about 1) aerofoil grid and the low-Re wall
condition on it; a grid study; the point-vortex far field; compressibility (M 0.15); drag above 0 degrees, pressure and
skin-friction distributions; Linux; the 120- and 180-grit zones as references (they enter only the band). Nothing of the
model is changed.

## Questions foreseen (rule 6: not taken)

1. Whether "NACA0012 validation passes" for an item titled "with low-Re wall treatment" needs a wall-resolved grid
   (scope: such runs are heavy records, not gate tests).
2. If MCS misses as expected: whether a slope 2.8 % above McCroskey's correlation, with the lift inside Ladson's scatter,
   fails the clause.

Both are written out with options and a recommendation in the addendum.

## Amendment 1: the gate run with four shards (2026-12-16, before the gate run)

The lead's message of 2026-12-16, on the maintainer's later word of that day ("keep four shards for the pending runs"),
withdraws the change written at the head of this ADR: the registered gate run (GR) is dispatched with
`gh workflow run gate.yml --ref gate/f043-naca0012 -f os=windows-latest -f shards=4`, as the brief says. Nothing else
changes: no limit, no test, no rule of GR. Written after the local run of the new test file had started and before any
push or dispatch.

## Addendum 1: results (2026-12-16)

Commits: c8f6d596f (this registration, alone); 70db95721 (the test file, the four case files and the reference fragment
`docs/reference-data.d/1125-F-043.part`, before any run); b9af77c94 (amendment 1, before any push or dispatch); 043cc7f30
(the committed mutation); the commit of this addendum with the proposal file. No file under `crates/*/src/` is changed.

**The local run** (once, release, `--test-threads 3`, own target folder, the maintainer's Windows machine shared with
other agents): 6 passed, 1 failed (MCS), 174 s for the file; every solve met the residual targets. Log `S/run1.log`.
The registered run is the gate run of Addendum 2, which decides met or missed; the numbers are the local run's.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| V00 | abs(cl - cl_L(0)) <= 0.018 | 0.00724 (cl -4.5e-7, 233 steps, residual targets met) | yes |
| V04 | <= 0.018 | 0.00963 (cl 0.43683, 334 steps) | yes |
| V08 | <= 0.018 | 0.00385 (cl 0.85956, 470 steps) | yes |
| B04 | <= 0.018 | 0.01153 (BSL cl 0.43873, 330 steps) | yes |
| MCS | abs(S / 0.106274 - 1) <= 0.02 | 0.0276 (S 0.109208 per degree) | **no** (expected) |
| MC0 | abs(cd_eff - 0.0082279) <= 0.0005 | 0.000092 (cd_eff 0.0083202) | yes |
| TM0 | abs(cd_eff / 0.0080937 - 1) <= 0.12 | 0.0280 | yes |
| L4 | abs(cl(0)) <= 0.005 | 4.5e-7 | yes |
| NC1 | >= 0.018 at 0, 4, 8 (SST) and 4 (BSL) | 0.1153, 0.1197, 0.1091, 0.1216 | yes (rejected) |
| NC2 | >= 0.018 at 4 and 8 | 0.0533, 0.0898 | yes (rejected) |
| G1 | cells, grading, radius, first cell | 32768; grading 126272.29057048868 (rel 0); radius 500.0000000000001; first cell 3.497708e-4 (rel 2.3e-6) | yes |
| T1 | the case files are ADR 0167's SST arm; BSL-a04 differs by title and variant | holds | yes |
| D1 | reported | against ADR 0167's record: cl -7.5e-11, -4.9e-11, +1.7e-11 and cd -1.4e-13, +2.2e-12, -4.1e-13 at 0, 4, 8; the same iteration counts (233, 334, 470) | reported |
| E | no source, Cargo file, existing test, golden, hash table, roadmap or ledger | `git diff --stat cc9044dcd..HEAD`: this ADR, the test file, its data folder and patch, the reference fragment, the proposal file | yes |
| F | fmt, clippy, proposals, process report, links | see below | see below |

**D1.** Today's build reproduces ADR 0167's SST runs of 2026-10-29 to round-off: the in-test mesh differs from the
Python one only in the last bits (the port, registered), and the force differences of 1e-11 are of that size.

**MCS, the miss.** Lift within the measured scatter at 4 degrees, slope 2.76 % above McCroskey's correlation. The two
are consistent: cl(4) is 0.0096 above Ladson's interpolated 0.4272, which is 2.3 % of it, and Ladson's own slope from
the same rows is 0.5 % above Eq. (1) (F-125's C3). The cause is not diagnosed; candidates are the y+ 40 wall law, the
O-grid at 256 x 128 and the far field without the point-vortex correction; none was examined. By rule 2 and the
registration, the test stays un-ignored for the gate run and becomes `*_known_miss` after it.

**Mutations** (each applied in the worktree, run once against its one test, reverted; `git status` clean between them;
logs `S/mut/`):

| Id | Caught by | How |
| --- | --- | --- |
| M1 (committed) | `f043_v04_sst_at_4_degrees` | cl 0.5445 at the mutated -5 degrees, 0.1173 from cl_L(4) |
| M2 | `f043_v08_sst_at_8_degrees` | V08: cl 0.7814, 0.0743 from cl_L(8) (and NC2) |
| M3 | `f043_g1_mesh_is_adr0167s_m1w_far500` | grading 9999.99 (rel 0.92), far radius 50 |
| M4 | `f043_v04_sst_at_4_degrees` | NC1 and NC2 no longer rejected (band 0.18) |
| M5 | `f043_t1_case_files_are_adr0167s_sst_arm` | "BSL-a04 has no bsl line" |

**Deviations.** (1) `cargo fmt -p rcfd-api -- --check` stops on Windows with os error 206 (the command line of all of the
crate's targets is too long, as ADR 0653 found for `--all`); the new file was checked with
`rustfmt --check --edition 2021` and the workspace's `rustfmt.toml`, and formatted once before its commit. The gate's
fmt step checks it per package on its runner. (2) Mutations in the worktree, not a scratch copy (stated in the
registration). (3) The head of this ADR names eight shards; amendment 1 restored four before any dispatch.

**Not run locally** (the brief's task 3): `baseline_hashes` (no shared solver file changed), `docs_site`, the unit tests of
`rcfd-api`; the gate runs them.

**Size.** Actual: partial (registered: partial); 0 further registrations, 1 amendment (the shard count, from the lead);
0 heavy runs (the local test file, 174 s, and five single-test mutation runs); 2 questions; about 200 000 bytes read.

### Open questions for the maintainer

1. **Does "NACA0012 validation passes" for an item "with low-Re wall treatment" need a wall-resolved aerofoil?** Options:
   (a) yes: a registration under F-043 (rule 13) of SST and BSL on a y+ below 1 O-grid with `wall_omega = "low_re"` and
   ADR 0171's Barth-Jespersen limiter, as heavy records with a fast test on the same path; (b) no: the clause is met on the
   wall-function grid of this ADR (subject to question 2); (c) leave it open. **Recommendation (a)**: the TMR's validation
   grids are wall-resolved, and the item's own title names the low-Re treatment.
2. **The slope miss (MCS).** Options: (a) it fails the clause; F-043's NACA part stays partial and a diagnosis under F-043
   looks for the 2.8 % (grid, wall law, far-field correction); (b) the lift within Ladson's scatter at every compared
   angle is the clause, and the slope against a correlation is a report. **Recommendation (a)**: the band was registered
   from the source before the run, and a miss is not read away.

### For the lead: roadmap entries

Status proposed: partial (F-043 stays partial).

> ADR 1125, 2026-12-16, partial (NACA 0012 part): steady k-omega SST on ADR 0167's mesh M1w-far500 (built in the test, wall y+ about 40) with ADR 0167's SST case texts gives the lift within Ladson's scatter 0.018 at 0, 4 and 8 degrees (differences 0.0072, 0.0096, 0.0039) and BSL at 4 degrees (0.0115), cd at 0 degrees within McCroskey's Eq. (3) band and 2.8 % of the TMR's CFL3D SST; the lift slope cl(4)/4 is 2.76 % above McCroskey's Eq. (1) against its 2 % (miss); the gate runs every solve (crates/rcfd-api/tests/naca0012_sst_f043.rs), five mutations caught; no wall-resolved aerofoil, no angle above 8 degrees.

> Flat plate misses White's 5% band, the TMR theory curves and Karman-Schoenherr; y+ stability spread 3.03-3.45% vs 3%; wall-resolved BFS misses 6.16-6.36. NACA0012 (ADR 1125): SST/BSL lift within Ladson's 0.018 at 0-8 deg on a y+ 40 grid, but the slope is 2.8% over McCroskey's 2% band and no wall-resolved (y+~1) aerofoil or angle above 8 deg is compared. Generalised k-omega/EARSM and the low-Re toggle not done.

No follow-up item: question 1 (a) and 2 (a) add no acceptance clause and would be registered under F-043 (rule 13). The
same entries are in `docs/roadmap/proposals/1125-F-043.json`. `docs/adr/index.md` and `docs/reference-data.md` are not
current and are left to the lead.

**House checks (F).** `rustfmt --check --edition 2021 crates/rcfd-api/tests/naca0012_sst_f043.rs`: clean (deviation 1).
`cargo clippy -p rcfd-api --all-targets -- -D warnings`: exit 0, no warning. `python scripts/roadmap_proposals.py check
--start 1185 docs/roadmap/proposals/1125-F-043.json`: "F-043: partial -> partial; gap set; note + 614 characters".
`python scripts/process_report.py --check`: only `docs/adr/index.md` and `docs/reference-data.md` not current (generated,
left to the lead). The links of this ADR were checked by a script against the files they name: all resolve.

## Addendum 2: the registered gate run and the verdict (2026-12-16)

**GR.** Gate run 49817777002 on 00178c000 (`-f os=windows-latest -f shards=4`, amendment 1), dispatched once; read by the
lead from its failed-jobs log (saved as `E:/projects/cfd/w49i-work/naca-failed.log`; not downloaded again). The branch
`gate/f043-naca0012` was then deleted from origin (`git ls-remote` showed it before, nothing after).

The tests of this work in the run's logs:

| Test | Shard | Outcome | Seconds |
| --- | --- | --- | --- |
| `f043_g1_mesh_is_adr0167s_m1w_far500` | 1 | ok | 0.4 |
| `f043_v04_sst_at_4_degrees` | 1 | ok | 55.2 |
| `f043_v08_sst_at_8_degrees` | 2 | ok | 80.4 |
| `f043_s04_sst_lift_slope_against_mccroskey` | 2 | **FAILED** | 57.6 |
| `f043_v00_sst_at_0_degrees` | 3 | ok | 65.9 |
| `f043_b04_bsl_at_4_degrees` | 3 | ok | 91.2 |
| `f043_t1_case_files_are_adr0167s_sst_arm` | 4 | ok | 0.1 |

Failed tests of the run, six: the base run's four (`rcfd_workspace::view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`,
`feature_registry_f1112::z3c_solid_files_accepted_and_no_violation`, `feature_registry_f1113::z3c_solid_files_accepted_and_no_violation`,
`sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`); `write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially`,
outside the base's set and shown not this work's by the lead (a race-based control, repaired on main by ADR 1113 at
bb5f0fecc; this work changes no file of `rcfd-project`); and MCS, this work's registered miss (2.76 % against 2 %, as
measured locally). Every other test of this work is ok, so the run agrees with the local run row for row. **GR: met**
for every row but MCS, which **missed**.

**Rule 2.** After the run, one commit turns the test into the ignored record
`f043_s04_sst_lift_slope_against_mccroskey_known_miss`, with its reason, its limit (2 %) and its assertion unchanged (the
maintainer's word of 2026-12-16: a missed check may be kept as an ignored known-miss record). It was compiled, not run.

**Decision by the registered rule: partial.** Every row holds in the registered run (V00, V04, V08, B04, MC0, TM0, L4,
NC1, NC2, G1, T1), the defaults are unchanged (E), and M1 to M5 are each caught; MCS misses (lift slope 0.109208 per
degree, 2.76 % above McCroskey's Eq. (1), limit 2 %). The rule's "partial otherwise" applies. F-043 stays partial.

The proposal file is unchanged in substance; it was checked again with
`python scripts/roadmap_proposals.py check --start 1192 docs/roadmap/proposals/1125-F-043.json`.
