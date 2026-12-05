# ADR 1023: F-970 registration: the laminar flat plate against Blasius, ADR 0060's checks B1 to B4 as registered successors in a test the gate runs

Status: **REGISTERED 2026-12-05, written before any code of F-970 and before any run of its checks.** Before this text
no test or library code of F-970 was written and no plate was solved: the files under "What was read" were read, and the
three planned mutations were applied one at a time to a `git archive` copy of the base in the scratch folder and
compiled there (`cargo build -p rcfd-fv --release --target-dir target/mutation`), not run. Results go in the addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f970-flat-plate-blasius.md` ([the brief](briefs/f970-flat-plate-blasius.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f970-flat-plate-blasius`, at
the brief's commit a7b623fa (main plus the brief; the fixed base of every comparison below, never origin/main). Scratch
folder `E:/projects/cfd/w49i-work/f970-flat-plate-blasius-scratch`.

Size (agent): done; 0; 2; 1; 150000

## The item and the lead's decision

The acceptance of F-970 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The laminar plate reproduces the Blasius values of arXiv:2204.02215 recorded in docs/reference-data.md (section "Wave 30B: incompressible validation data actually read"), by the checks B1 to B4 of ADR 0060 or their registered successors, on current main, in tests the gate runs. Milestone flat-plate, headline.

The item was entered on the maintainer's answer of 2026-11-25 to [ADR 0775](0775-f871-registration-six-further-simulation-milestones.md)
question 2 (option (b)). The lead's decision of 2026-12-04 (in the brief): F-970 is a headline item of the milestone
`flat-plate`; ADR 0775 asked that the plate hold on current main in tests the gate runs, on the maintainer's standing
instruction of 2026-11-26 (go with the recommended option always).

Clauses, as read here: **a1** every limit not stated in the acceptance is registered here before the run; **a2** the
laminar plate reproduces the Blasius values recorded in `docs/reference-data.md`, section "Wave 30B: incompressible
validation data actually read" (`f''(0)` through `Cf sqrt(Re_x) = 2 f''(0)`, `f'(eta)` at `eta = 1..5`, the displacement
thickness coefficient); **a3** by ADR 0060's checks B1 to B4 or their registered successors; **a4** on current main;
**a5** in tests the gate runs. "Milestone flat-plate, headline" is the lead's placement of the item in
`docs/milestones.json` and is not a check of this work.

## What was read

AGENTS.md, the rules (version 6) and the brief, each in full and first. [ADR 0775](0775-f871-registration-six-further-simulation-milestones.md)
in full; [ADR 0060](0060-wave30b-incompressible-validation.md) in full (R3, the set-up V3, the mesh sequence, checks B1
to B4, the addendum's V3 results, the set-up defect and the B3 deviation); the roadmap entry of F-970 (by a script);
`docs/reference-data.md` ([the page](../reference-data.md)), the section "Wave 30B: incompressible validation data
actually read" and the section "Flat plate"; `validation-data/reference/blasius_lal_martin_2022.csv` (seven numbers) and
its manifest entry `blasius-lal-martin-2022`; the test file on main `crates/rcfd-api/tests/validation_blasius_plate.rs`
(469 lines, in full) and its helper `crates/rcfd-api/tests/validation_common/mod.rs` (in full); of
`crates/rcfd-fv/src/simple.rs` lines 820 to 1015 (the momentum assembly) and the `uniform_gamma` line 835; of
`crates/rcfd-fv/src/convection.rs` lines 100 to 160 and the calls of `face_value` in `convection_masked`; of
`crates/rcfd-fv/src/diffusion.rs` lines 120 to 283 (`laplacian_impl`); [the test process](../test-process.md),
sections 2 (run times) and 7.3 to 7.5 (what the gate and the push script run); [the tolerance table](../process/tolerances.md)
(its rows); `scripts/process_report.py` (`checks_table`, `sec_r`); the form of
[ADR 1013](1013-f771-registration-adr-0691-checks-run-again-unamended.md) and of a committed mutation patch
(`crates/rcfd-api/tests/f869_cylinder_re100_mean_drag.mutation.patch`, its first lines); `docs/roadmap/proposals/1013-F-771.json`;
the lead's gate records: the `gate` lines of `docs/process/ledger.tsv` and the `times.tsv` of ten gate folders under
`E:/projects/cfd/w49i-work/gate-*` (the row of the Blasius test).

No published source was read in this conversation. Every reference value is the repository's: the seven numbers of
`blasius_lal_martin_2022.csv`, which `docs/reference-data.md` records as read from arXiv:2204.02215 (Lal and Martin
2022) Table 1 and its benchmark tables on 2026-10-17, and the derived `Cf sqrt(Re_x) = 2 f''(0) = 0.664115` (ADR 0060
R3). No new reference value is entered, so no `docs/reference-data.d` file is written.

## What stands on main (recorded before the run)

- ADR 0060's corrected test `b1_b4_blasius_skin_friction_profile_and_displacement_thickness_with_grid_sequence` is not
  ignored and runs in the gate: every one of the ten gate folders read lists it as `ok`, in 405.5 to 763.8 s on the
  CI runner (`docs/test-process.md`: 296 s in the local gate 47E, the slowest single test of its binary). Its limits are
  ADR 0060's, but two parts of it were decided after a miss was seen (ADR 0060 addendum): the set-up (a shear-free
  moving-wall section of 0.5 upstream of the plate, the "belt", after the plate at the inlet missed everything) and the
  measurement of B3 (the displacement integral to `eta = 10` with the local edge velocity, after the integral over the
  whole column missed at 9.5 %). The belt is a corrected set-up in the sense of rule 2; the B3 measurement was never
  registered before a run.
- By rule 7 (version 6) a new test of more than about two minutes in release is ignored as a heavy record. ADR 0060's
  sequence 60, 120, 240 takes about 296 s locally, so it cannot be the sequence of a new test the gate runs.
- Disclosure: ADR 0060's results on 60, 120, 240 with the belt are known to the author (B1 0.27, 0.22, 0.46, 0.72 % at
  `x = 0.25, 0.5, 0.75, 0.9`; B2 0.00228; B3 +0.013 %; B4 order 1.11, GCI_fine 0.155 %; the belt diagnosis at
  `n = 60`: -0.7 % at `x = 0.5`). The limits below are ADR 0060's, unchanged; the estimates are derived from those
  numbers; the runs registered here are not blind.

## Design

No library change. One new test file, `crates/rcfd-api/tests/validation_blasius_plate_f970.rs` (it names ADR 1023 and
F-970 in its leading comment, rule 12), with ADR 0060's corrected set-up copied from the test on main (that file is not
changed) and the shared helper `validation_common` used as it is:

- Set-up (ADR 0060 V3 with its belt): `U = 1`, plate length 1, `nu = 1e-5` (`Re_L = 1e5`); `box_2d_graded` of length
  1.5 and height `H = 0.3`, `nx = 1.5 n`, `ny = n`, x uniform, y `Grading::Expansion(60)`; inlet `xmin` fixed
  `(1, 0, 0)`; the wall `ymin` fixed per face: `(1, 0, 0)` on the belt `x < 0.5`, zero on the plate; outlet `xmax`
  zero-gradient `u` and fixed `p = 0`; top `ymax` `Freestream` for `u` and `p` as in the test on main; SIMPLEC,
  `ConvScheme::LinearUpwind`, `h_from_solution = true`, at most 6000 iterations to a largest change `1e-7`. Plate
  coordinate `x = x_mesh - 0.5`.
- Measurements, as in the test on main: `Cf` from the wall-cell value, `2 nu u_P / dn`, linear between wall-face cell
  centres; the column at `x = 0.5` as the mean of the two cell columns bracketing it, `u(y)` linear between cell
  centres and zero at the wall; `delta*` by the edge integral (to `eta = 10` with the local edge velocity `u_e`).
- **The successor sequence: `n = 40, 80, 160`** (ratio 2, as ADR 0060), the finest mesh with 38400 cells against
  86400. Derivation of the cost: cells scale with `n^2` and the SIMPLE iteration count and the linear-solver work at
  least with `n`, so the cost scales at least with `n^3`; `(2/3)^3 = 0.30` of 296 s is about 88 s locally. Derivation
  of the resolution: with `Expansion(60)` over `n` cells the first height is `H (r - 1)/(r^n - 1)`, `r = 60^(1/(n-1))`;
  at `n = 160` that is `1.29e-4`, and the Blasius thickness `5 sqrt(nu x/U)` holds 37 cells at `x = 0.25` and 44 at
  `x = 0.5` (52 and 61 at ADR 0060's `n = 240`).

### Successor checks (B1' to B4', B0') and their tests

`b1_b4_blasius_plate_f970_gate_sequence` (not ignored): runs the three meshes once, prints every row with its number
and `pass` or `MISS` through `validation_common::Checks`, and asserts once at the end. It prints its own elapsed time.

- **B0'** every run converges (largest change below `1e-7` within 6000 iterations), `n = 40, 80, 160`.
- **B1'** `abs(Cf sqrt(Re_x) / 0.664115 - 1) <= 0.03` at `x = 0.25, 0.5, 0.75, 0.9`, `n = 160`, with
  `Re_x = x U / nu` and `0.664115 = 2 f''(0)` from the CSV.
- **B2'** `max abs(u/U - f'(eta)) <= 0.02` at `eta = 1, 2, 3, 4, 5` at `x = 0.5`, `n = 160`, `eta = y sqrt(U/(nu x))`.
- **B3'** `abs(delta* sqrt(U/(nu x)) / 1.720788 - 1) <= 0.03` at `x = 0.5`, `n = 160`, by the edge integral. This is
  ADR 0060's second B3 measurement, registered here before a run of it.
- **B4'** on `Cf sqrt(Re_x)` at `x = 0.5` over `n = 40, 80, 160`: observed order `p >= 1.0` and Roache's `GCI_fine <=
  1 %` (`validation_common::observed_order`, `gci_fine`, `r = 2`, safety factor 1.25, `p` clamped to `[1, 2]` in the
  GCI).

`nc1_plate_at_inlet_misses_b1_f970` (ignored, a negative control, run once in the registered run): the same mesh
`n = 160` with no belt (the plate starting at the fixed-velocity inlet, ADR 0060's first set-up); it asserts that B1's
deviation at `x = 0.5` is above 0.03.

### Estimates (from ADR 0060's numbers, before the run)

ADR 0060's sequence at `x = 0.5` gives successive differences of about 0.31 % (60 to 120) and 0.144 % (120 to 240),
order 1.11, with `n = 60` at about -0.67 %. A power law `e(n) = e_inf + C n^-1.11` through these gives `e_inf` about
-0.09 % and `e(40, 80, 160)` about -1.0, -0.51, -0.29 %, so B4' order about 1.1 and `GCI_fine = 1.25 x 0.224 / 1.16` about
0.24 %. The other positions and B2', B3' are scaled from `n = 240` by `1.5^1.1 = 1.56`.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR=E:\projects\cfd\w49i-work\f970-flat-plate-blasius-scratch\target`:

1. `cargo fmt -p rcfd-api --check` and `cargo clippy -p rcfd-api --all-targets -- -D warnings` (S6);
2. `cargo test -p rcfd-api --release --test validation_blasius_plate_f970 -- --include-ignored --nocapture --test-threads=1`
   (B0' to B4', NC1, T);
3. `cargo test -p rcfd-api --release --test validation_blasius_plate_f970 -- --list` and the same with `--list --ignored`
   (GR);
4. `cargo test -p rcfd-api --release --test validation_blasius_plate -- --nocapture` (E, ADR 0060's test on main,
   unchanged; its ignored records stay ignored);
5. `cargo test -p rcfd-api --release --lib` (S7) and `cargo test -p rcfd-api --release --test baseline_hashes` (G1);
6. `git diff --stat a7b623fa <head> -- crates/*/src` (B) and `git diff --stat a7b623fa <head> -- crates/rcfd-api/tests`
   (only the new test file and its patch);
7. `cargo test -p rcfd-cli --release --test docs_site` (S8), `python scripts/roadmap_proposals.py check --start 1145
   docs/roadmap/proposals/1023-F-970.json` and `python scripts/process_report.py --check`.

Each command is made once; an output already shown is not made again. Margins are limit over estimate, or estimate over
limit for a lower bound. `abs` is the absolute value.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R | a1 | this registration is the first commit of the work, alone, before any test code or run | first and alone | rule 1; acceptance of F-970 (first sentence) | as stated | 1 | code verification |
| B1'a | a2, a3 | `abs(Cf sqrt(Re_x) / 0.664115 - 1)` at `x = 0.25`, `n = 160` | `<= 0.03` | ADR 0060 check B1 (3 %), unchanged | 0.004 | 7.5 | solution verification |
| B1'b | a2, a3 | as B1'a at `x = 0.5` | `<= 0.03` | ADR 0060 check B1 | 0.003 | 10 | solution verification |
| B1'c | a2, a3 | as B1'a at `x = 0.75` | `<= 0.03` | ADR 0060 check B1 | 0.007 | 4.3 | solution verification |
| B1'd | a2, a3 | as B1'a at `x = 0.9` | `<= 0.03` | ADR 0060 check B1 | 0.011 | 2.7 | solution verification |
| B2' | a2, a3 | `max abs(u/U - f'(eta))`, `eta = 1..5`, `x = 0.5`, `n = 160` | `<= 0.02` | ADR 0060 check B2 | 0.0036 | 5.6 | solution verification |
| B3' | a2, a3 | `abs(delta* sqrt(U/(nu x)) / 1.720788 - 1)`, edge integral to `eta = 10`, `x = 0.5`, `n = 160` | `<= 0.03` | ADR 0060 check B3 (3 %) | 0.002 | 15 | solution verification |
| B4'p | a3 | observed order of `Cf sqrt(Re_x)(0.5)` over `n = 40, 80, 160` | `>= 1.0` | ADR 0060 check B4 | 1.1 | 1.1 | solution verification |
| B4'g | a3 | `GCI_fine` of the same | `<= 0.01` | ADR 0060 check B4 | 0.0024 | 4.2 | solution verification |
| B0' | a3 | each of `n = 40, 80, 160` converges, largest change `< 1e-7` within 6000 iterations | converged, all three | ADR 0060 check C6 and V3 (6000 iterations, `1e-7`) | converged | 1 | solution verification |
| NC1 | a3 (control) | no belt, `n = 160`: B1 deviation at `x = 0.5` | `> 0.03` | ADR 0060 check B1; ADR 0060 addendum (the plate at the inlet missed B1) | 0.10 | 3.3 | solution verification |
| T | a5 | elapsed time of `b1_b4_blasius_plate_f970_gate_sequence` as it prints it, in the registered run | `<= 120 s` | rule 7 ("about two minutes in release"); tolerance table, "Run time or memory, as a budget" | 90 s | 1.3 | unchanged default output |
| GR | a5 | `--list` names `b1_b4_blasius_plate_f970_gate_sequence`; `--list --ignored` does not | as stated | acceptance of F-970 ("in tests the gate runs"); the gate runs every test not ignored (test process 7.4, 7.5) | as stated | 1 | code verification |
| E | a3, a4 | ADR 0060's test on main, `b1_b4_blasius_skin_friction_profile_and_displacement_thickness_with_grid_sequence`, unchanged | passes | ADR 0060 checks B1 to B4 | passes (ten gates `ok`) | 1 | solution verification |
| B | a4 | `git diff --stat a7b623fa <head> -- crates/*/src` | empty | rule 3; the brief (no solver change) | empty | 1 | unchanged default output |
| G1 | a4 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| S7 | | `cargo test -p rcfd-api --release --lib` | pass | rule 7 | pass | 1 | code verification |
| S6 | | `cargo fmt -p rcfd-api --check`; `cargo clippy -p rcfd-api --all-targets -- -D warnings` | clean | rule 7 | clean | 1 | code verification |
| S8 | | `cargo test -p rcfd-cli --release --test docs_site` | pass | rule 7 | pass | 1 | code verification |

No row is of kind validation. The Blasius values are a solution of the boundary-layer equations published to 32 digits,
not a measured case, so the comparison is solution verification by the terms of the rules (rule 14 asks for a passing
validation row only of an item that claims agreement with a measured case). The margins above 3 are ADR 0060's limits
against a finer resolution than ADR 0060 estimated for them; they are not tightened, because the item asks for ADR 0060's
checks or their successors and the limits are not mine to change.

Printed, no limit: `Cf sqrt(Re_x)` deviation at the four positions on every mesh; the profile at `eta = 1..5`; the
edge velocity at `eta = 10`; the three values of the B4' functional; iterations and seconds of every run.

## Negative controls and planned mutations (rule 16)

Negative control **NC1** (above): without the belt, the leading edge at the fixed-velocity inlet; ADR 0060 measured
+9.6 to 14.4 % at `n = 240`, so B1 must miss on `n = 160` too, else B1' does not see a set-up error of that size.

The mutations are applied by exact text replacement (`mutate.py` in the scratch folder, one replacement each, the
string occurring once, checked) to a single `git archive` copy of the branch head in the scratch folder, one at a time,
the file restored from an unmutated copy before the next and compared byte for byte at the end, built in the copy's
`target/mutation`. Each was compiled before this registration. Each is run once with `cargo test --release -p rcfd-api
--target-dir target/mutation --test validation_blasius_plate_f970 b1_b4_ -- --nocapture`; the rows that print `MISS`
are recorded. A mutation is caught when at least one of its catchers prints `MISS`.

| Id | Mutation (line at a7b623fa) | Must be caught by (at least one) | Why its data reaches the line, and the predicted size |
| --- | --- | --- | --- |
| MV (committed) | the momentum viscosity times 1.1: `None => uniform_gamma(&g, 1.1 * s.nu),` (`crates/rcfd-fv/src/simple.rs` line 835) | B1'a to B1'd; B2'; B3' | the plate run sets no face viscosity, so `gamma_nu` is built at line 835 on every iteration for the momentum Laplacian; the flow is then the Blasius layer at `1.1 nu` read with `nu`: `Cf sqrt(Re_x)` scales with `sqrt(nu / 1.1 nu)`, -4.7 %; `delta*` and `eta` with `sqrt(1.1)`, +4.9 %; `u` at `eta = 2` lower by about `0.047 x 2 x f''(2)`, 0.025 |
| MW | the boundary-face diffusion times 1.2: `diag += -1.2 * gamma[f] * a * co.c;` and `rhs += 1.2 * gamma[f] * a * co.d;` (`crates/rcfd-fv/src/diffusion.rs` lines 247 and 248) | B1'a to B1'd | the momentum Laplacian of every iteration (`laplacian_opt`, `simple.rs` line 998) adds the wall faces' viscous flux at these lines; the wall shear the flow feels is `1.2 nu u_P / dn` while the test reads `nu u_P / dn`, so with the layer's momentum balance kept the measured `Cf` falls by about `1 - 1/1.2`, of order 15 % |
| MS | linear upwind reduced to upwind: `pu + 0.0 * vec3::dot(g, ...)` (`crates/rcfd-fv/src/convection.rs` line 135) | none required: a probe, outside the decision rule | `s.convection` is `LinearUpwind`, so `face_value` takes this branch for every internal face of the momentum convection (`convection_masked`, lines 215 and 216 of the file); the change is first order, but its effect on the layer is not derived with confidence here (streamwise numerical diffusion about 0.6 % of the viscous term, cross-stream larger near the edge), so it is recorded, caught or not |

**The committed mutation.** MV is committed after this registration as
`crates/rcfd-api/tests/validation_blasius_plate_f970.mutation.patch` (made with `git diff` from the one-line change of
line 835), whose first line is

`# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test validation_blasius_plate_f970 b1_b4_`

`b1_b4_blasius_plate_f970_gate_sequence` exists and runs (not ignored); under MV it fails on B1' (predicted -4.7 %
against 3 %). The patch is applied in the same scratch copy after the restore and its first line's command run there
once; the copy is deleted afterwards.

## Decision rule

- **done** for F-970: every clause holds in its registered run with no amendment of this registration: R, B1'a to
  B1'd, B2', B3', B4'p, B4'g, B0', T and GR met, NC1 met (the control misses B1 as predicted), E passes, the defaults
  are bit-identical (B, G1), S6, S7 and S8 met, and MV and MW are each caught by at least one registered check they must
  be caught by (MS is recorded and does not enter the rule).
- **partial**: otherwise: a row missed (recorded as a miss with its number and its cause; by rule 2 it would be held as
  a `*_known_miss` record with its limit intact, which needs an amendment), a row not run, or MV or MW not caught.
- **todo**: B or G1 fails, or the tests cannot be built or run.

## What is not covered

- The plate at other Reynolds numbers, other schemes, a 3-D plate, a heated plate, transition; the turbulent plate
  (F-041, F-043, F-203).
- The plate through `Case` and a case file: the test builds `SimpleSolver` from `rcfd_fv` directly, as every run of
  record of ADR 0775's milestones but the packed bed does. `cases/flat_plate/case.json` is the turbulent case.
- ADR 0060's ignored records and diagnosis tests of `validation_blasius_plate.rs` are not run (rule 2), and that file is
  not changed; its gate test stays as it is (question 1).
- The flat plate sections of the generated `docs/reference-data.md` are not edited (rule 4: generated); no new reference
  value is entered.
- `docs/milestones.json` and `docs/roadmap.json` are the lead's (rule 9).

## Open questions for the maintainer

1. **Two gate tests of the same plate.** After this work the gate runs both ADR 0060's test (60, 120, 240; about 296 s
   locally, 405 to 764 s on the CI runner) and this one (40, 80, 160; about 90 s estimated). Options: (a) keep both; the
   finer sequence keeps ADR 0060's record and costs gate time; (b) a registration that turns ADR 0060's test into an
   ignored heavy record (rule 7) with this test as its fast test on the same path, which edits an existing test and needs
   the maintainer's word (rule 2). Recommendation (a) until the gate's time is short; not taken (rule 6: it changes an
   existing test); open.

## Addendum 1: results (2026-12-05)

Commits: the registration 58f14c73 (alone, first); the test file c8cc1fc9
(`crates/rcfd-api/tests/validation_blasius_plate_f970.rs`); the committed mutation d69e8784
(`crates/rcfd-api/tests/validation_blasius_plate_f970.mutation.patch`, MV); this addendum with the proposal file. No
library file and no existing test changed, and nothing was amended. `docs_site` (2 passed) was run on the registration
before its commit, as the brief asks. The registered runs, each made once at d69e8784, in the order registered (logs in
the scratch folder): `s6_fmt.log`, `s6_clippy.log`, `run1-f970.log`, `gr.log`, `b.log`, `s7.log`, `g1.log`, `e.log`.
Every number below is the one those runs printed.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| R | first and alone | 58f14c73 adds this file alone, the parent is the base a7b623fa; the test and the patch follow it | yes |
| B1'a | `<= 0.03` | 0.00129 (+0.129 %) | yes |
| B1'b | `<= 0.03` | 0.00290 (-0.290 %) | yes |
| B1'c | `<= 0.03` | 0.00516 (-0.516 %) | yes |
| B1'd | `<= 0.03` | 0.00784 (-0.784 %) | yes |
| B2' | `<= 0.02` | 0.00216 (at `eta = 5`; -0.00026, +0.00052, +0.00159, +0.00205, +0.00216 at `eta = 1..5`) | yes |
| B3' | `<= 0.03` | 0.00056 (1.72176 against 1.72079; edge velocity 1.00211 at `eta = 10`) | yes |
| B4'p | `>= 1.0` | 1.309 (`Cf sqrt(Re_x)(0.5)` 0.657135, 0.660737, 0.662191) | yes |
| B4'g | `<= 0.01` | 0.001856 | yes |
| B0' | converged, all three | 92, 168, 481 iterations, largest change below `1e-7` | yes |
| NC1 | `> 0.03` | 0.11109 (no upstream section, `n = 160`, 453 iterations, 23.1 s) | yes |
| T | `<= 120 s` | **150.4 s** (`n = 160`: 146.5 s for 481 iterations) | **no** |
| GR | listed, not ignored | `--list`: both tests; `--list --ignored`: `nc1_plate_at_inlet_misses_b1_f970` alone | yes |
| E | passes | ADR 0060's test passed, 451.6 s (60, 120, 240: 1, 13, 436 s); B1 0.27, 0.22, 0.46, 0.72 %, B2 0.00228, B3 +0.013 %, B4 order 1.105, GCI 0.155 %, as ADR 0060 recorded | yes |
| B | empty | `git diff --stat a7b623fa d69e8784 -- crates/*/src` empty; under `crates/rcfd-api/tests` the two new files only (298 lines added) | yes |
| G1 | pass | `baseline_hashes` 3 passed, 1 ignored (its own) | yes |
| S7 | pass | `rcfd-api --lib` 160 passed, 4 ignored | yes |
| S6 | clean | clippy exit 0, clean; **`cargo fmt -p rcfd-api --check` did not run**: it stopped with "The filename or extension is too long. (os error 206)", exit 1 (the Windows command-line limit with all files of the crate under this worktree's path): not deciding | not decided |
| S8 | pass | run after this addendum; in the report to the lead | see report |

**The miss of T, and its cause.** The registered estimate of 90 s is about right for the solver's work, but the run
took 150.4 s: the mesh `n = 160` took 146.5 s for 481 iterations, while the negative control on the same mesh size
took 23.1 s for 453 iterations in the same binary a minute later, and the mutation runs on `n = 160` took 63.6, 219.0
(6000 iterations) and 96.4 s. Other agents were running solves on the machine (the CPU load read 62 % after the run). The
cost of one iteration of the same mesh varied by a factor of about 6 between runs, so the time is load, not the
solver's work; it is recorded as a miss with the limit intact and was not run again. The test is not ignored (T is not
an assertion of the test; rule 2's `*_known_miss` form applies to a test's limit). Question 2 asks how to decide it.

**The fmt check.** The registered `cargo fmt -p rcfd-api --check` did not decide (os error 206). Not registered, once:
`rustfmt --check --edition 2021 crates/rcfd-api/tests/validation_blasius_plate_f970.rs` (the one Rust file of
`rcfd-api` this work adds, with the repository's `rustfmt.toml`) exit 0. The lead's push script runs `cargo fmt -p
rcfd-api -- --check` from the main checkout, whose path is shorter.

**Mutations** (one `git archive` copy of d69e8784, `mutate.py` with the strings registered, `--target-dir
target/mutation` in the copy; each log shows `git diff --no-index --stat` with the lines changed, one `Compiling
rcfd-fv` line and the printed rows; each run once; the three files restored and compared byte for byte at the end,
equal):

| Id | Must be caught by | Caught by (rows that printed `MISS`) | As registered |
| --- | --- | --- | --- |
| MV (committed) | B1'a to B1'd; B2'; B3' | B1'a 0.04505, B1'b 0.04934, B1'c 0.05165, B1'd 0.05431, B2' 0.02471, B3' 0.04939 (predicted -4.7 %, 0.025, +4.9 %) | yes |
| MW | B1'a to B1'd | B1'a 0.16594, B1'b 0.16926, B1'c 0.17110, B1'd 0.17335; also B0' on all three meshes (the solver's `converged` flag false after 6000 iterations, with a last largest velocity change of `3.5e-10` to `2.1e-9`; the flag's other criteria were not read for this record) | yes |
| MS (probe) | none required | not caught: B1' 0.00567, 0.00020, 0.00246, 0.00470; B2' 0.00500; B3' 0.01207; B4' order 1.648, GCI 0.227 % | recorded |

The committed patch, applied with `git apply` to the restored copy (after `git init` in the copy, which has no `.git`)
and its first line's command run once there: `Compiling rcfd-fv`, B1'a to B3' `MISS` with the numbers of MV, 1 failed,
exit 101, as the patch expects (`patch.log`). The copy was deleted after the runs.

MS shows what B1' to B4' do not see: the first-order face value moves `delta*` by 1.2 % and the profile by 0.005 at
`n = 160`, inside ADR 0060's limits. It is a probe outside the decision rule, as registered.

**Deviations.** (1) T missed (above). (2) S6's fmt command did not decide; an unregistered `rustfmt --check` of the
one file was run in its place and passed. (3) The order of the run was as registered; S8 runs after this addendum, as
ADR 1013 did.

What was not run: ADR 0060's ignored records and diagnosis tests (rule 2); the whole `rcfd-api` integration suite (the
lead's full run).

Size (actual): partial; 1; 2; 2; 160000

**Decision by the registered rule: partial.** Every clause of the acceptance on the plate holds in its single
registered run with no amendment: B1'a to B1'd, B2', B3', B4'p, B4'g and B0' met on `n = 40, 80, 160`, NC1 met, GR met,
ADR 0060's own test E passes on main, the defaults are bit-identical (B, G1), S7 met, clippy clean, MV and MW caught.
Two rows did not meet the rule: T missed (150.4 s against 120 s, machine load) and S6's fmt command did not decide.

### Open questions for the maintainer

1. **Two gate tests of the same plate** (registered above): (a) keep both; (b) a registration that turns ADR 0060's
   test into an ignored heavy record, which edits an existing test. Recommendation (a). Open (rule 6: it edits an
   existing test).
2. **T, the time of the gate test.** The same mesh took 23 s and 146 s on this machine under different load, so a
   single local run does not decide rule 7's "about two minutes". Options: (a) a further registration under F-970
   (rule 13) whose T is the time the gate records for this test (`times.tsv` of the next full gate, the same 120 s
   limit, with the CI runner's slowdown stated before the reading: ADR 0060's test runs 405 to 764 s there against 296 s
   locally), together with `cargo fmt -p rcfd-api -- --check` from a short path; (b) take the test as it is, since every
   check of the plate is met; (c) ignore it as a heavy record, which would leave the acceptance's "in tests the gate
   runs" to ADR 0060's test alone. Recommendation (a). Not taken (rule 6: it decides the item's status); open.

### For the lead: roadmap entries

> Proposed status: partial.

> ADR 1023, 2026-12-05, partial: a new test the gate runs, validation_blasius_plate_f970.rs, checks the laminar plate against the Blasius values of arXiv:2204.02215 by ADR 0060's B1 to B4 as registered successors on n = 40, 80, 160 with ADR 0060's corrected set-up, every limit unchanged and every row met (Cf sqrt(Re_x) within 0.13, 0.29, 0.52, 0.78 % at x = 0.25 to 0.9, profile 0.0022, delta* 0.056 %, order 1.31, GCI 0.19 %); the plate at the inlet misses as the control; ADR 0060's own test passes on main; defaults bit-identical; 2 of 2 required mutations caught; the time row missed (150 s against 120 s under machine load) and the fmt command did not run (os error 206).

> Gap: Every check of the plate holds in the new gate test of ADR 1023 and in ADR 0060's test on main, but the registered time of the new test (120 s, rule 7) missed at 150 s on a loaded machine (the same mesh took 23 s in a later run), and cargo fmt -p rcfd-api --check did not run (os error 206, path length), so the item waits for a timing taken from the gate's record and a fmt check from a short path.

The same entries are in `docs/roadmap/proposals/1023-F-970.json` (form 1 of ADR 0755, base a7b623fa).
