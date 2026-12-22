# ADR 1293: F-1041 registration: ply stresses, failure indices and the torque-free centrifugal key of a layup in the solid case file

Status: **REGISTERED 2026-12-22, written before any code of F-1041 and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1041-ply-stresses-in-solid-case.md` ([the brief](briefs/f1041-ply-stresses-in-solid-case.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1041-ply-stresses-in-solid-case`,
base 98f992842 (the fixed commit of every comparison below), scratch folder
`E:/projects/cfd/w49i-work/f1041-ply-stresses-in-solid-case-scratch`.

Size (agent): done; 0; 0; 0; 300000

## The acceptance (F-1041, `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run. A layup section writes, per element and ply, the stresses in the ply's material axes at the bottom and top of the ply, and, where the ply material gives strengths, the maximum-stress, Tsai-Hill and Tsai-Wu indices with their reserve factors, in the JSON report (the extremes with element, ply and set) and as cell data of the .vtu; the torque-free centrifugal term of F-709 is an opt-in key of the centrifugal load. Checks: the off-axis coupon of F-428 at 15, 30, 45 and 60 degrees written as a case file reports the ply stresses and the Tsai-Hill failure stress of F-428 within 1e-10; the rotating [0/90]s strip reports the radial membrane force of F-591 within 1e-8; with the F-709 key the load's torque about the axis is within F-709's limit; strengths that the named criterion cannot use are refused with the key; a case without these keys gives the bytes it gave before.

Clauses: (a1) ply stresses at the bottom and top of every ply; (a2) the three indices with reserve factors; (a3) the report, with
the extremes; (a4) the `.vtu`; (a5) the key of the centrifugal load; (a6) the coupon; (a7) the strip; (a8) the torque; (a9) the
refused strengths; (a10) unchanged bytes.

## What was read

`crates/rcfd-api/src/solid_case.rs` and `solid_case/shell_sections.rs`; `crates/rcfd-fem/src/`: `laminate.rs`
(`layup_response`, `failure_index`, `PlyStrengths`), `model.rs` (`set_layup_first_moment_force`), `loads.rs`;
`crates/rcfd-post/src/solid_output.rs`; `crates/rcfd-io/src/vtk.rs` (`fe_vtu_string`); the tests `sa_laminate.rs` (CP1, CP2),
`sa_laminate_body.rs` (MF1), `sa_layup_centrifugal_first_moment_f709.rs` (TQ);
[ADR 0496](0496-f428-registration-laminated-shell-layup-ply-stresses-failure.md) (D6),
[ADR 0502](0502-f591-registration-laminated-shell-body-loads-and-prestress.md),
[ADR 0635](0635-f709-registration-the-torque-free-centrifugal-load-of-a-layup-with-a-first-mass-moment.md) and
[ADR 1288](1288-f1040-registration-shell-sections-in-the-solid-case-file.md). No external source was read: the criteria are those
the library has, and ADR 0496 D6 says where each comes from.

## Design

**D1. The keys**, all read beside the schema as `[shell_sections]` is (ADR 1288 D1, D9), by `shell_sections_schema`:

    [orthotropic_materials.ud.strengths]       # or [materials.<name>.strengths]; all five keys, compression as a magnitude
    xt = "150 MPa"                             # tension along the fibre (axis 1)
    xc = "110 MPa"                             # compression along the fibre
    yt = "60 MPa"                              # tension across it (axis 2)
    yc = "90 MPa"
    s = "50 MPa"                               # in-plane shear

    [shell_sections.spar]
    ply_stresses = true                        # the opt-in; a layup only
    criteria = ["max_stress", "tsai_hill", "tsai_wu"]   # optional
    vtu_plies = [1, 4]                         # optional: the plies with arrays of their own in the .vtu

    [loads.spin]
    kind = "centrifugal"
    torque_free = true                         # the term of F-709

`ply_stresses` is an opt-in because a layup without it must keep its bytes (a10). Without `criteria`, every ply whose material has
strengths gets the three criteria and a ply without gets none. With `criteria` only the named ones are computed, and each ply of
the section must have strengths. The `strengths` stay out of the material's own schema row, and `torque_free` out of the load's: a
row in `schema()` or `intermediate_schema()` changes digests that existing tests pin (ADR 1288 H1). The schema row and the
registry entry stay held with those of the other tables.

**D2. The stresses.** `laminate::layup_response` at the centre of each Shell4: `(sigma_1, sigma_2, tau_12)` in the axes of the ply,
1 along its fibre (its angle, and the section's `orientation`), at its bottom and its top. Nothing is computed anew.

**D3. The criteria and the reserve factor.** `laminate::failure_index`, whose definitions are those of ADR 0496 D6. The reserve
factor `R` is the positive factor on the stress at which the criterion is at failure, `f(R sigma) = 1`:

| Criterion | Index `f` | `R` |
|---|---|---|
| `max_stress` | the largest of `sigma_1/X`, `sigma_2/Y`, `abs(tau_12)/S`, `X` and `Y` by the sign | `1/f` (`f` is of degree 1) |
| `tsai_hill` | `(sigma_1/X)^2 - sigma_1 sigma_2/X^2 + (sigma_2/Y)^2 + (tau_12/S)^2` | `1/sqrt(f)` (degree 2) |
| `tsai_wu` | `f = a + b`, `a` the quadratic and `b` the linear terms, `F12 = -1/2 sqrt(F11 F22)` | the positive root of `a R^2 + b R = 1` |

A static case of this file is linear with zero prescribed initial stress and has no temperature load, so with all loads multiplied
by `R` (and prescribed displacements zero or multiplied too) that ply is at failure: `R` is the load factor to first ply
failure. For Tsai-Wu `1/f` is not a load factor; the documentation says so. The Tsai-Hill failure stress of the coupon is
`R sigma`. A zero stress has no `R`: `null` in the report, NaN in the `.vtu`.

**D4. The report.** A static report gains `ply_results`: `stress`, for each component its `min` and `max`; `failure`, for each
criterion `reserve_factor_min` and `index_max`; each of these has `value`, `element`, `ply` (from 1, bottom first, as the refusals
count), `face` (`bottom`, `top`), `section` and `element_set`. `sections.<name>.plies` has the same extremes ply by ply, with
the material. With `tsai_wu` the block states `tsai_wu_f12_star`. Its size is by plies and not by elements.

**D5. The `.vtu`**, cell arrays after those of the shells, NaN on a cell without the ply:

| Array | Components | When |
|---|---|---|
| `<criterion>_reserve_min` | 1 | over all plies of the element, always |
| `<criterion>_critical_ply` | 1 | the ply of that smallest reserve factor, always |
| `ply_<k>_stress_bottom`, `ply_<k>_stress_top` | 3 each | for a ply `k` that is written |
| `ply_<k>_<criterion>_index`, `ply_<k>_<criterion>_reserve` | 2 each: bottom, top | the same, with strengths |

The plies written are `vtu_plies` where given (an empty list: none), else the first 16 from the bottom; for a section with more a
warning names the number left out and the key. So the default is at most 18 x 16 numbers per cell, whatever the layup. The first two
rows, and the report, are always over all plies. With solid elements beside the shells the arrays are written too.

**D6. The key `torque_free`** calls `SolidModel::set_layup_first_moment_force(true)`. The library's opt-in is one for the model, so
centrifugal loads that differ in it are refused. The static, buckling and pre-stressed modal analyses take it from their loads.
`[rotating]` refuses `[loads]` and so has no place for it. The report says `layup_torque_free: true`. What the term leaves out is
F-709's: the `m2` moment term, for all shells.

**D7. Refusals**, at the key with its line: a strength that is missing (naming it), not positive, not finite, or so large or small
that its square is not a finite positive number (Tsai-Hill and Tsai-Wu square it); strengths of a material that no ply names;
`ply_stresses` on a homogeneous section; `criteria` or `vtu_plies` without `ply_stresses = true`; an unknown, repeated or missing
name in `criteria`; `criteria` with a ply without strengths; a number in `vtu_plies` that is no ply or repeated; `torque_free` on
another kind of load, without a layup in the file, or not the same on every centrifugal load.

**D8. Warnings** in `warnings` (ADR 1288 addendum 2): `ply_stresses` in an analysis that is not static; plies left out of the
`.vtu`; `torque_free` where no layup has a first mass moment (`abs(m1) <= 1e-12 m0 t`: symmetric plies).

The code is `crates/rcfd-api/src/solid_case/shell_sections/ply_results.rs` with the schema in `shell_sections.rs`, small hunks in
`solid_case.rs`, and in `rcfd-post` a function that writes the shell file with further cell arrays. No solver file changes. These
choices are taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

## The models

**Coupon** (P): that of `sa_laminate.rs` CP1: 0.1 x 0.02 m, 10 x 2 Shell4, one ply of 2 mm of the orthotropic material of ADR 0496
at 15, 30, 45, 60 degrees; `w`, `theta_x`, `theta_y` zero at every node, `u` on `x = 0`, `v` at the first node; edge forces of
`sigma = 1 MPa` (half shares at the corners); strengths 150, 110, 60, 90, 50 MPa.
**Strip** (M): that of ADR 1288 row F, static under a centrifugal load of 535.0652 rad/s about z.
**Facet** (Q): FM of ADR 0635, one Shell4 in a meridian plane, plies 0 degrees of density 1400 and 90 degrees of 2800, 25 mm each,
50 rad/s about the axis (1, 2, 2)/3 through (0.3, -0.2, 0.5); two nodes held.
**Panel P** (L, V, W): that of ADR 1288 with its layup `[0/30/-45/90]`, the third ply aluminium, `orientation = [1, 1, 0]`, a second
section of one material, under gravity, centrifugal and nodal loads; strengths on the orthotropic material only.
**Plate with a box** (V2): that of ADR 1288, a layup on the plate.

## Checks

The test is `crates/rcfd-api/tests/solid_case_ply_results_f1041.rs`. Every number is taken from the report or the `.vtu` written by the
case, not from the library's result, unless the row says so.

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1 | a1, a3, a4, a6 | Coupon, four angles: `ply_1_stress_bottom` and `_top` of all 20 cells, and the `min` and `max` of the report, against `sigma (c^2, s^2, -s c)`, over `sigma` | `<= 1e-10` | acceptance (F-428) | 6e-14 | 1e3 | code verification |
| P2 | a2, a6 | Coupon, four angles: Tsai-Hill failure stress, `sigma` times `ply_1_tsai_hill_reserve` (all cells, both faces) and times `reserve_factor_min` of the report, against `(c^4/X^2 + (1/S^2 - 1/X^2) s^2 c^2 + s^4/Y^2)^(-1/2)`, relative | `<= 1e-10` | acceptance (F-428) | 8e-14 | 1e3 | code verification |
| P3 | a2 | Coupon, four angles: index and reserve factor of `max_stress` and `tsai_wu` in the report against D3 evaluated in the test on the closed-form stresses, relative | `<= 1e-10` | acceptance (F-428), the same coupon | 1e-13 | 1e3 | code verification |
| P4 | D3 | Coupon at 30 degrees, pulled and pushed: the load multiplied by the reported `R` of each criterion, a new run: `abs(index_max - 1)` | `<= 1e-10`, 6 of 6 | acceptance (F-428), the same coupon | 1e-13 | 1e3 | code verification |
| M1 | a7 | Strip: column mean of `N_xx` against `m0 Omega^2 (L^2 - r_c^2 - h^2/12)/2` over the root value, 40 columns: from `membrane_force` of the `.vtu`, and from its ply stresses (`t_k` times the mean of the faces, `sigma_1` of a 0 and `sigma_2` of a 90 degree ply) | `<= 1e-8` each | acceptance (F-591) | 2e-14 | 5e5 | code verification |
| Q1 | a5, a8 | Facet with `torque_free`: the torque about the axis of `nodal_load_vector` of the model of the run, forces and moments, over `m1 A rho_c Omega^2` | `<= 1e-12` | acceptance (F-709's limit) | 2.1e-14 | 48 | code verification |
| Q2 | a5, D6 | Panel P with `torque_free`: static displacement, 2 buckling factors and 4 pre-stressed eigenvalues against the library twin with the opt-in, largest relative difference | `<= 1e-12` each | tolerances: only rounding separates the two | 0 (same calls) | exact | code verification |
| L1 | a1 to a4, D5 | Panel P: every `ply_<k>_...` array and the envelopes against `layup_response` and `failure_index` of the library twin, largest relative difference by array, NaN in the same places | `<= 1e-12`; same places | as Q2 | 0 | exact | code verification |
| L2 | a3, D4 | Panel P: every extreme of `ply_results` (section and ply by ply) is the extreme of a direct search in the test over the library twin, and the stress or reserve factor at the named element, ply and face is that value | all | D4 | all | exact | code verification |
| V1 | a4, D5 | the names of the added arrays, exactly: Panel P by default; with `criteria = ["tsai_hill"]` and `vtu_plies = [1, 3]` and strengths on both materials; with `vtu_plies = []`; a coupon of 20 plies: arrays of the plies 1 to 16, its warning, and `critical_ply` and the report over all 20 | 4 of 4 | D5 | 4 | exact | code verification |
| V2 | D5 | Plate with a box: the arrays of the plies are there, NaN on the four cells of the box and finite on the plate | holds | D5 | holds | exact | code verification |
| R1 | a9, D7 | strengths refused at the key and the line: `xt = 0`; `yc` negative; `s` missing; `s = inf`; `xt = 1e200`; `xt = 0` in an inline table; an isotropic ply's `yt = -1`; an unknown key `xz`; strengths of a material no ply names | 9 of 9 | acceptance; D7 | 9 | exact | code verification |
| R2 | D7 | refused at the key and the line: `ply_stresses` on a homogeneous section; `criteria` alone; `vtu_plies` alone; an unknown criterion; one twice; an empty list; a ply without strengths; `vtu_plies` with 0, with 5 of 4, with one twice; `torque_free` on gravity, without a layup, on one of two centrifugal loads | 13 of 13 | D7 | 13 | exact | code verification |
| W1 | D8 | the warnings: `ply_stresses` in a modal, a buckling and a pre-stressed modal case; `torque_free` on the symmetric strip; none of them in the static case of Panel P with both keys | 4 of 4; 0 | D8 | 4; 0 | exact | code verification |
| B1 | a10 | digests of report and `.vtu` of four cases without the keys (Panel T, Panel P, strip, plate with a box; static), recorded from a build of the base commit before this row runs; and the same bytes with `ply_stresses = false` | 8 of 8; equal | acceptance; rule 3 | equal | exact | unchanged default output |
| B2 | a10 | unedited: `solid_case_shell_sections_f1040`, `solid_shell_warnings_f1040`, `solid_run_shells_f1040`, `solid_case_nl_transient_f1142`, `si_solid_case_default_bits`, `solid_case_part2_default_bits_f435`, `solid_case_advanced_default_bits_f435`, `solid_case_nonlinear_default_bits_f973`, `solid_node_set_selectors_f1028`, `solid_rigid_modes_f1080`, `si_solid_case`, `solid_cli_f405`, `docs_site`, `baseline_hashes`; in `rcfd-post` the tests whose name has `shell`; `--lib` of `rcfd-api` and `rcfd-post` | pass | rule 3; rule 7 | pass | exact | unchanged default output |
| N1 | a8 | negative control of Q1: the facet without the key, the same ratio | `>= 0.1` | Q1, which it controls; ADR 0635 NT: 1 | 1 | 10 | code verification (negative control) |
| N2 | a5 | negative control of Q2: the static displacement of Panel P with the key against that without, largest relative difference | `>= 1e-9` | Q2 times 1e3 | 1e-3 | 1e6 | code verification (negative control) |

No row is a validation: the acceptance claims no agreement with a measured case.

**Mutations** (rule 16), each on a `git archive` copy with a `CARGO_TARGET_DIR` of its own, made and run once:

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | the bottom and top stresses are swapped in the `.vtu` | L1 (committed as `solid_case_ply_results_f1041.mutation.patch`) |
| MU2 | `torque_free` is not passed to the model | Q1 |
| MU3 | the report takes the largest reserve factor | L2 |
| MU4 | a missing strength is not refused | R1 |
| MU5 | `criteria` is ignored | V1 |
| MU6 | the limit of 16 plies is removed | V1 |
| MU7 | no warning for an analysis that is not static | W1 |
| MU8 | the reserve factor in the report is `1/f` | P2 |

### The registered run

`CARGO_TARGET_DIR` under the scratch folder, `CARGO_BUILD_JOBS=2`, release. The digests of B1 come first, from the base commit in the
copy that later holds the mutations. Then `rcfd-cli`, `rcfd-runner` and `rcfd-mcp` are built, each test runs once, then the mutations;
`rustfmt --check` on the tracked `.rs` files of the crates touched; clippy of them with `--all-targets -- -D warnings`; `git apply
--check` on every tracked `*.mutation.patch`; `scripts/roadmap_proposals.py check`; `scripts/process_report.py --check`. Then one
hosted gate, whose result the lead reads.

## Decision rule

**Done** if every row with a limit holds in the one run and each mutation is caught by what it names. An amendment that only
corrects a defective set-up is reported beside the result and leaves the decision to the lead. **Partial** if a row is missed or a
mutation survives; a miss is kept as an ignored `*_known_miss` test. **Todo** if the run cannot be made. The held schema row and
registry entry (D1) are no miss: the acceptance does not ask for them.

## What is not covered

Interlaminar shear and normal stresses, and delamination. Progressive failure after the first ply. The maximum-strain criterion and
another `F12` of Tsai-Wu, which the library has and the file has no key for. Ply stresses away from the element centre. Ply
results of modal, buckling, pre-stressed and rotating analyses. `torque_free` in `[rotating]`. Layups on Shell3. Thermal ply
stresses: the file has no temperature load. The keys in the schema listing, the registry and the Studio inventory (D1).

## Amendment 1 (2026-12-22, before any run)

Written after the code and the tests compile, before the first run of any check. No limit changes.

- **The plate with a box** of ADR 1288's table shares its nodes with the box and is refused with a layup beside a solid. Rows V2 and
  B1 take the mesh of addendum 2 of ADR 1288 (`solid_shell_warnings_f1040.rs`): a plate of 2 x 2 Shell4 and a box of 4 Hex8, apart.
  The counts of V2 are those registered for the box (4 cells) and 4 cells of the plate.
- **A second test file** for the digests of B1, `solid_case_ply_results_default_bits_f1041.rs`: it must compile on the base commit,
  where the digests are recorded, and the main test does not.
- **The coupon of 20 plies** of V1 has its uppermost ply of a material with a tenth of the strengths, so that `critical_ply` is 20 in
  every cell by construction.

## Amendment 2 (2026-12-22, after run 1 on fba406e90 and before the corrected run)

Run 1 missed two rows, B1 and V2, each by a fault of its test. No limit and no line of the library changes. The first forms stay
as ignored records.

- **B1, the digests of the report.** All four `.vtu` digests equal those of the base commit. The four report digests do not: a
  report states the paths of its two output files, and the test's folder has the process id and the target folder in its name, so
  no two runs can agree. The lines of the two paths are left out of the digest, the digests of the reports are recorded again from
  the base commit, and those of the `.vtu` stay.
- **V2, the order of the cells.** The test took the first four cells for the plate. The importer puts the hexahedra first
  (cell types 12 12 12 12 9 9 9 9), and the arrays of run 1 are NaN on the 12s and finite on the 9s. The corrected test takes the
  plate from the cell types of the file.

The corrected run is made on this branch with `lead-batch5-1222` merged (two documentation files, asked for by the lead): both test
files of F-1041 whole, `solid_case_shell_sections_f1040`, and the tests that read the examples of `docs/`: `build_mesh_solid_f1097`,
`case_hashes_w48u`, `docs_site`. The mutations are not repeated: each was caught by the row it names, and none of those rows changes.

## Addendum 1: results (2026-12-22)

Run 1 on fba406e90: every row met but B1 (report digests) and V2, both set-up faults of the tests (amendment 2). Corrected run on
603f14d92, with `lead-batch5-1222` (f644bfda9) merged: every row of the two test files met. The library is the same in both runs.

| # | Limit | Measured | Met |
|---|---|---|---|
| P1 | 1e-10 | 2.7e-14, 4.2e-14, 3.7e-14, 5.7e-14 at 15, 30, 45, 60 degrees | yes |
| P2 | 1e-10 | 2.8e-14, 5.3e-14, 4.6e-14, 7.5e-14 | yes |
| P3 | 1e-10 | 3.0e-14, 2.3e-13, 5.6e-14, 8.2e-14 | yes |
| P4 | 1e-10, 6 of 6 | 6 of 6, the largest 9e-16 | yes |
| M1 | 1e-8 | 1.6e-14 from `membrane_force`, 1.6e-14 from the ply stresses | yes |
| Q1 | 1e-12 | 2.1e-14 | yes |
| Q2 | 1e-12 | 0 for the displacement, the buckling factors and the pre-stressed eigenvalues | yes |
| L1 | 1e-12; same places | 0 in each of 32 arrays; the same places | yes |
| L2 | all | 54 of 54 | yes |
| V1 | 4 of 4 | 4 of 4 | yes |
| V2 | holds | run 1 missed by its set-up; corrected: holds | yes, after amendment 2 |
| R1, R2 | 9 of 9; 13 of 13 | 9 of 9; 13 of 13 | yes |
| W1 | 4 of 4; 0 | 4 of 4; 0 | yes |
| B1 | 8 of 8; equal | run 1: 4 of 4 `.vtu`, 0 of 4 reports (paths in the digest); corrected: 8 of 8; equal with the keys off | yes, after amendment 2 |
| B2 | pass | all pass, unedited; `--lib` 167 (`rcfd-api`) and 32 (`rcfd-post`) | yes |
| N1 | at least 0.1 | 1.000 | yes |
| N2 | at least 1e-9 | 2.7e-5 | yes |

After the merge also `build_mesh_solid_f1097`, `case_hashes_w48u`, `docs_site` and `solid_case_shell_sections_f1040`: pass.

**Mutations: 8 of 8 caught**, each by the row it names (made in run 1): MU1 by L1 (0.44 to 0.80), MU2 by Q1 (1.0), MU3 by L2 (42 of
54), MU4 by R1 (8 of 9), MU5 and MU6 by V1 (3 of 4 each), MU7 by W1 (1 of 4), MU8 by P2. The test that holds V1 also held the
faulty V2 then, so for MU5 and MU6 the evidence is the row V1 and not the failure of the test.

`rustfmt --check` and clippy (`--all-targets -- -D warnings`) of `rcfd-api` and `rcfd-post`: exit 0. `git apply --check`: 391 of 391
patches. No existing test, golden or hash was edited, and no solver file changed.

**Decision by the rule.** Every row with a limit holds and every mutation is caught, with one amendment after run 1 that corrects
the set-up of two tests and no limit. The rule leaves that case to the lead; the proposal is **done**.

Size (actual): done; 0 further registrations; 0 heavy runs; 0 questions; about 330000 bytes.

## Open questions for the maintainer

None new. The schema row and the registry entry stay held with those of `shell_sections` (ADR 1288).

## For the lead: roadmap entries

> F-1041: done.

> ADR 1293, 2026-12-22, done: a layup of [shell_sections.<name>] with ply_stresses = true reports the stresses of every ply in its material axes at its bottom and top and, with [<material table>.<name>.strengths], the maximum-stress, Tsai-Hill and Tsai-Wu indices with reserve factors, as extremes with element, ply and set in the report and as cell arrays of the .vtu (the first 16 plies or vtu_plies, the smallest reserve factor over all); F-428's coupon at 15 to 60 degrees within 5.8e-14 for the stresses and 7.5e-14 for the Tsai-Hill failure stress (limit 1e-10), F-591's strip within 1.7e-14 (limit 1e-8), loads.<name>.torque_free gives F-709's load a torque of 2.2e-14 (limit 1e-12; 1 without it); 22 of 22 refusals at key and line, 8 of 8 mutations caught, the bytes of cases without the keys unchanged; amendment 2 corrected the set-up of two tests after run 1 and no limit. Held with ADR 1288: the schema row and the registry entry.

## Note of the lead (2026-12-22): F-1041 done

F-1041 is **done** by `docs/process/lead-process.md`, "Status by the registered rule": amendment 2 corrected the set-up of the tests
of B1 and V2, moved no limit and was committed before the corrected run, the first forms stay as ignored records, no library
line changed between the runs, and every clause of the acceptance is met. Held for the maintainer: the schema row and the registry
entry, with those of the other tables read beside the schema.
