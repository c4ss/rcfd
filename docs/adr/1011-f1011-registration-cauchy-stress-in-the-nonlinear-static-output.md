# ADR 1011: F-1011 registration: the Cauchy stress and its von Mises value at the nodes and the elements in the report and the .vtu of the solid case file's nonlinear static analysis

Status: **REGISTERED 2026-12-05, written before any code of F-1011 and before any run of its checks.** Before this text
no library or test code of F-1011 was written and nothing of it was compiled or run: the files under "What was read" were
read and the arithmetic below was done by hand. Results go in the addenda at the end; nothing above them is changed after
a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1011-finite-strain-stress-output.md` ([the brief](briefs/f1011-finite-strain-stress-output.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1011-finite-strain-stress-output`, at the brief's commit 6e33d7e8 (a commit on top of main, not yet pushed; the fixed
base of every comparison below). Scratch folder `E:/projects/cfd/w49i-work/f1011-finite-strain-stress-output-scratch`.
Roadmap item F-1011 (deps F-973), the follow-up of
[ADR 0867](0867-f973-registration-solid-case-nonlinear-static-analysis.md) question 2, option (a).

**This registration stops before any code (finding 1).** The acceptance changes the report and the `.vtu` of every case
with `[nonlinear]`, and an existing test, D1 of
[ADR 0869](0869-f435-registration-solid-case-orthotropic-direct-harmonic-sound.md)
(`crates/rcfd-api/tests/solid_case_advanced_default_bits_f435.rs`), pins the report and `.vtu` digests of one such case,
`nonlinear_block8.toml`. Its edit is not of the additive class and needs the maintainer's word (rule 2, rule 3, and the
brief's launch note: stop after the registration and report with options and a recommendation). Everything else is
registered below so that the run can follow an answer with no further registration.

## The item

The acceptance of F-1011 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The report and the .vtu of the nonlinear static analysis carry the Cauchy stress and its von Mises value at the nodes and the elements, from the second Piola-Kirchhoff stress of the driver; on the uniaxial neo-Hookean box of ADR 0867 C1 the Cauchy stress is within 1e-8 of the closed form tau_11/J; a case without [nonlinear] gives every result bit-identical.

Clauses: **(a0)** every limit registered here; **(a1)** the report carries the Cauchy stress and its von Mises value at the
nodes and at the elements; **(a2)** the `.vtu` carries the same; **(a3)** they come from the second Piola-Kirchhoff stress of
the driver; **(a4)** on the uniaxial neo-Hookean box of ADR 0867 C1 the Cauchy stress is within `1e-8` of the closed form
`tau_11 / J`; **(a5)** a case without `[nonlinear]` gives every result bit-identical.

Reading of (a4), taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation): "within 1e-8" is
relative to `tau_11 / J`, as ADR 0867 read the same words for C1 ("`<= 1e-8` relative"); `tau_11 / J` is of order `5e5 Pa`,
so an absolute `1e-8 Pa` would be a relative `2e-14`, below the Newton tolerance of the run. The remaining components of the
closed form are zero; their check is a row of its own with the same relative limit.

The brief adds: one registration, first commit alone; the defaults' bits (`baseline_hashes` and any golden the work could
touch, unchanged unless an additive edit is named); negative controls and mutations, one committed as a patch run with
`--target-dir target/mutation`; no schema change; checks of the changed files against fixed commits; a stop where an
existing test or golden would need a change.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0973 (in full, for the form); ADR 0867 in full (D1 to D4,
arithmetic 2, C1, R1, the mutations, Addendum 1, open question 2 and the answers); the F-1011 and F-973 entries of
`docs/roadmap.json` (by a script); `crates/rcfd-api/src/solid_case.rs` lines 2040 to 2200 (`max_by_index`, `report_json`,
`modal_vtu_string`, `point_arrays_vtu`) and 2861 to 3236 (the section of ADR 0867: `nonlinear_schema`, `split_nonlinear`,
`NonlinearSetup`, `NonlinearRun`, `run_nonlinear`, `nonlinear_report`, `nonlinear_vtu_string`, `write_nonlinear`);
`crates/rcfd-fem/src/nonlinear.rs` lines 82 to 100 (`Evaluation`, `displacement_gradient`), 380 to 500 (`fbar_kinematics`,
`jacobian_minus_one`), 600 to 830 (`hex8_evaluate`, `hex8_second_piola_kirchhoff`, `hex8_strains`,
`element_second_piola_kirchhoff` and the other element entry points), 830 to 940 (`check_model`, `check_driver_model`,
`initial_states`), 1020 to 1060 (the dispatch of the driver per formulation) and 1470 to 1490 (`NonlinearResult`: `result`,
`steps`, `states`); `crates/rcfd-fem/src/nl_incompatible.rs` lines 1120 to 1160 (`given_warm`, `modes_and_strains`,
`modes_and_strains_with`) and 1505 to 1530 (`point_gradients`); `crates/rcfd-fem/src/nonlinear_md.rs` (the mean-dilatation
block is the F-bar Hex8 of ADR 0506); `crates/rcfd-fem/src/model.rs` lines 1048 to 1061 (the stabilisation getters);
`crates/rcfd-fem/src/recover.rs` lines 1 to 60 and 340 to 500 (`extrapolation_matrix`, `element_nodal_values`,
`nodal_average`, `von_mises`); `crates/rcfd-post/src/solid_output.rs` lines 1 to 200 and 500 to 620 (the arrays of the
linear static `.vtu`); `crates/rcfd-io/src/vtk.rs` lines 478 to 600 (`fe_vtu_string`: ASCII, numbers written with `{:?}`, the
shortest round-trip text); ADR 0506 lines 25 to 70 and 118 to 130 (the F-bar kinematics: `J_bar = sum_q w_q J_q / V`,
`F_bar = (J_bar / J)^(1/3) F`); ADR 0655 lines 40 to 55 and 150 to 156 (`F = I + H_c + F_m` of the incompatible Hex8 and
`point_gradients`); the tests that touch the nonlinear static output: `solid_case_nonlinear_f973.rs` (lines 120 to 200,
520 to 600, 740 to 800: `c1_text`, `p11`, `c_closed_form`, `g_schema_and_report`), the head and list of
`solid_case_nonlinear_default_bits_f973.rs` (lines 1 to 130), `solid_case_advanced_default_bits_f435.rs` (in full, 250
lines), the grep of `solid_case_newton_tolerances_f973.rs`, `feature_registry_f1112.rs`, `feature_registry_f1113.rs`,
`crates/rcfd-cli/tests/solid_cli_f405.rs`, `crates/rcfd-mcp/tests/solid_tools_f405.rs`, `crates/rcfd-cli/src/cmd_solid.rs`
and `crates/rcfd-mcp/src/solid.rs` for their use of the nonlinear report; `docs/process/tolerances.md` (the table);
`docs/solid-case-file.md` (the section "The nonlinear static analysis", lines 345 to 390); the registration lint of
`scripts/process_report.py` (`sec_r`, `checks_table`); `docs/roadmap/proposals/0780-F-842.json` and `1005-F-1028.json` (the
form).

No source outside the repository is used. The push-forward and the closed form are derived below from ADR 0867 arithmetic 2,
which states `tau = 2 F (dW/dC) F^T`, and from the definitions of the second Piola-Kirchhoff and Kirchhoff stresses.

### Finding 1: an existing test pins the bytes of one case with `[nonlinear]`

`solid_case_advanced_default_bits_f435.rs` (ADR 0869, check D1) runs 25 case files and asserts that every one gives the
digests recorded at aeacc003. One of them is `tests/solid_cases_si/nonlinear_block8.toml` (lines 110 to 116 of that file:
report `0x00bbbf9a70c80ac8`, `.vtu` `0x4cf53b8168cd7762`), a case with `[nonlinear]` whose `.vtu` is written by default
(`output.vtu` defaults to `result.vtu`). Any key added to the nonlinear report and any array added to its `.vtu` changes
both FNV-1a 64 digests (unless two different byte strings collide), so D1 fails on that row while the other 24 rows stay
equal. The acceptance asks for exactly that change of a case with `[nonlinear]`; D1 was written before F-1011 existed.

No design meets the acceptance without it: the brief excludes a schema change, so the fields cannot be put behind an
opt-in key, and the acceptance asks the report and the `.vtu` themselves to carry them. The edit D1 would need (two
constants of one row replaced) removes and changes values, so it is not the additive class of rule 3. By rule 2 and the
brief's launch note, the work stops here: question 1 below.

The other tests that read the nonlinear output do not pin it: R1 of ADR 0867 (`g_schema_and_report`) asserts the report has
its keys and no key `stress` (the design below writes `cauchy_stress`, so R1 holds) and that the `.vtu` has the array
`displacement` (kept, first); B0 of ADR 0867 (`solid_case_nonlinear_default_bits_f973.rs`) runs only the 15 files without
`[nonlinear]` and panics on a nonlinear run, which it never meets; ADR 0870's test compares the report's `increments` and
`solver`, which do not change; the CLI and MCP tests of F-405 compare a CLI or tool run with a library run of the same
version, which change together; the feature-registry tests read refusals only. `nonlinear_block16.toml` is pinned by no
test (D1 leaves it out as heavy).

### Finding 2: the deformation gradient each formulation's stress belongs to

The driver evaluates a solid element by its formulation (`nonlinear.rs` lines 1037 to 1060): Full by `evaluate_with` with
the element of its kind, BBar by `evaluate_fbar`, Incompatible by `nl_incompatible::evaluate` with the model's stabilisation
rule. The stress `S` each returns at a point of the stiffness rule is the material's at the Green-Lagrange strain of a
deformation gradient, and the push-forward must use that gradient:

- Full: `F = I + H`, `H = sum_a u_a (x) g_a` with the reference gradients `g_a` of the point (`displacement_gradient`).
- BBar (also the mean-dilatation block of a hyperelastic material with `formulation = "bbar"`, `nonlinear_md`): `S` is the
  material's at `E_bar = (F_bar^T F_bar - I)/2`, `F_bar = (J_bar / J)^(1/3) F`, `J_bar = sum_q w_q J_q / V` (ADR 0506 D1,
  `fbar_kinematics` lines 427 to 487), so the push-forward uses `F_bar`, whose determinant is `J_bar`.
- Incompatible: `F = I + H_c + F_m` with the converged modes (ADR 0655 c2, `nl_incompatible::point_gradients`); the modes
  are given by `nl_incompatible::modes_and_strains_with` from the committed state with the model's stabilisation rule, which
  also gives the strains at which the material's stress is taken. `hex8_second_piola_kirchhoff(Incompatible, ..)` runs the
  condensation with the stabilisation `Off` (`hex8_evaluate`, line 622), which is not the driver's rule for a case with
  `stabilisation` set, so it is not used for this formulation.

Each of these is reachable from `rcfd-api` through public functions of `rcfd-fem` (`element::element_for`,
`Element::integration_points`, `nonlinear::element_second_piola_kirchhoff`, `nonlinear::hex8_second_piola_kirchhoff`,
`nl_incompatible::modes_and_strains_with`, `nl_incompatible::point_gradients`, `Material::stress`); no `rcfd-fem` file needs
to change.

## Arithmetic before this registration (by hand)

1. **The push-forward.** With `S = 2 dW/dC` (the second Piola-Kirchhoff stress) ADR 0867 arithmetic 2's
   `tau = 2 F (dW/dC) F^T` is `tau = F S F^T` (the Kirchhoff stress), and the Cauchy stress is `sigma = tau / J`,
   `J = det F`. So `sigma = J^(-1) F S F^T`, symmetric when `S` is, written in Voigt order xx, yy, zz, xy, yz, zx with tensor
   shear (the convention of `S` in `nonlinear.rs` and of the linear stress in `recover.rs`).
2. **The closed form of C1.** For the homogeneous stretch `diag(l1, l2, l2)` of ADR 0867 arithmetic 2 (`mu = 1e6`,
   `kappa = 3e6`, `l1 = 1.2`, `l2` the root of `g(l2) = kappa J (J - 1) - (mu/3) J^(-2/3) (l1^2 - l2^2)` in `(0.5, l1)`,
   `J = l1 l2^2`): `tau_11 = mu J^(-2/3) (l1^2 - l2^2)`, `tau_22 = tau_33 = 0` (the free faces), no shear; so
   `sigma_11 = tau_11 / J = mu J^(-5/3) (l1^2 - l2^2)`, every other component zero, and the von Mises value `|sigma_11|`. With
   `l2` near `0.93` (ADR 0867's estimate), `J` is near `1.04` and `sigma_11` near `5.4e5 Pa`; the second Piola-Kirchhoff
   component is `S_11 = tau_11 / l1^2`, so `sigma_11 / S_11 = l1^2 / J = l1 / l2^2`, near `1.39`.
3. **What a missing factor does on C1.** Dropping `1/J`: off by `J - 1`, about 4 per cent. Writing `S` instead of `sigma`:
   off by about 28 per cent. `F^T S F` instead of `F S F^T`: equal on C1 (`F` diagonal), so C1 cannot see it; a model with
   rotation (the cantilever P1 below) can. `F` in place of `F_bar` or `F` without `F_m`: equal on a homogeneous field
   (`J_bar = J`, the modes zero), so the BBar and Incompatible variants of C1 cannot see it; the cantilevers P2 and P3 can.
4. **The expected error of C1.** ADR 0867 measured C1's reaction against `P_11 A` at `5.56e-13` relative after Newton with the
   default tolerances. The Cauchy stress of each point is a function of the same converged displacement; the estimate is
   `1e-12` relative, margin `1e4` against `1e-8`.
5. **The run time.** C1 is 27 nodes, the cantilevers at most 567 displacement components (ADR 0867 FB1): each file run takes
   well under a second in release; the stress output adds one evaluation per element. No heavy run.

## Design

### D1. The values

For a case with `[nonlinear]`, after the driver returns, per element `e` of a solid kind (Tet4, Hex8, Tet10, Hex20), with its
reference coordinates, its displacement `u_e` from `NonlinearResult::result`, its material and its committed state
`NonlinearResult::states[e]`:

- the second Piola-Kirchhoff stress `S_q` at each point `q` of the element's stiffness rule, in the rule's order: Full
  `nonlinear::hex8_second_piola_kirchhoff(Full, ..)` for a Hex8, `nonlinear::element_second_piola_kirchhoff` with
  `element_for(kind)` for the other kinds; BBar `nonlinear::hex8_second_piola_kirchhoff(BBar, ..)`; Incompatible
  `Material::stress` at the strains of `nl_incompatible::modes_and_strains_with(coords, material, u_e, state,
  &PointContext::default(), model.incompatible_stabilisation_rule())`, with the material state of point `q` (its
  `state_size()` values); finding 2;
- the deformation gradient `F_q` of finding 2 and `sigma_q = J_q^(-1) F_q S_q F_q^T` (arithmetic 1), `J_q = det F_q`;
- the element value: the mean of `sigma_q` weighted by `w_q det J_q` of the reference configuration (the weights of
  `Element::integration_points`), as `IntegrationPointField::element_means` weights the linear stress (ADR 0277 D2); its von
  Mises value is `recover::von_mises` of that mean (as the linear report's `element_von_mises_max`);
- the nodal value: per element the values at its nodes by `recover::extrapolation_matrix(kind)` (ADR 0277 D3), then at
  each node the mean over the elements that hold it, weighted by each element's reference volume `sum_q w_q det J_q`; its von
  Mises value is `von_mises` of the nodal value. A node of no solid element, and a node that joins elements of different
  materials (where `recover::nodal_average` refuses for the linear stress), get NaN (written `null` in the report, `NaN` in
  the `.vtu`): the run is not refused, because a nonlinear case with two materials runs today.

Elements of other kinds (Shell4, Shell3, Beam2, which the driver also takes) get NaN element values and add nothing to the
nodes. Every loop runs in element order and point order, sequentially, so the values do not depend on threads.

### D2. The report

`nonlinear_report` gains one key, **`cauchy_stress`**, after `reactions`, an object:
`{"von_mises_max", "von_mises_max_node", "element_von_mises_max", "element_von_mises_max_element"}` (by `max_by_index`, as
the linear report's `stress`), `"nodes"`: one array of six numbers per node, `"nodes_von_mises"`: one number per node,
`"elements"`: one array of six numbers per element, `"elements_von_mises"`: one number per element. The key is not `stress`:
R1 of ADR 0867 asserts the absence of `stress` and is kept unedited, and the name says which stress it is. No other key of
the report changes.

### D3. The `.vtu`

`nonlinear_vtu_string` writes the mesh with the point array `displacement` (3, first, as now), then the point arrays
`cauchy_stress` (6) and `cauchy_von_mises` (1), and the cell arrays `cauchy_stress` (6) and `cauchy_von_mises` (1), by
`rcfd_io::vtk::fe_vtu_string` with the cell blocks of `point_arrays_vtu` (a new helper beside it in the section of ADR
0867; `point_arrays_vtu`, used by other analyses, is not changed).

### D4. Files

`crates/rcfd-api/src/solid_case.rs`: in the section of ADR 0867 only (lines 2861 to 3236 at 6e33d7e8): a new function for
the values of D1, `nonlinear_report` (one inserted key), `nonlinear_vtu_string` (its body). Nothing outside that section of
the file, no schema, no other analysis. `docs/solid-case-file.md`: the sentence of the section "The nonlinear static
analysis" that says the report has no stress, and the list of the `.vtu`'s arrays. New: the test file
`crates/rcfd-api/tests/solid_case_cauchy_stress_f1011.rs` (header `ADR 1011`, `F-1011`) and its patch
`solid_case_cauchy_stress_f1011.mutation.patch`; this ADR; `docs/roadmap/proposals/1011-F-1011.json`. No `rcfd-fem`,
`rcfd-post`, `rcfd-io`, CLI, MCP or Studio file; no golden; no case file. **Excepted, pending question 1:** the row
`nonlinear_block8.toml` of `solid_case_advanced_default_bits_f435.rs`.

## Checks

The registered run, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, after the commit of the code, the test and the mutation patch:

1. `cargo test -p rcfd-api --release --test solid_case_cauchy_stress_f1011 -- --test-threads=1 --nocapture`
2. `cargo test -p rcfd-api --release --lib -- --test-threads=1`
3. `cargo test -p rcfd-api --release --test solid_case_nonlinear_f973 --test solid_case_newton_tolerances_f973 --test
   solid_case_nonlinear_default_bits_f973 --test solid_case_advanced_default_bits_f435 --test si_solid_case_default_bits
   --test solid_case_hyperelastic_default_bits_f621 --test baseline_hashes -- --test-threads=1`
4. `cargo test -p rcfd-cli --release --test solid_cli_f405` and `cargo test -p rcfd-mcp --release --test solid_tools_f405`
5. `git diff 6e33d7e8 <head> --stat` and `git diff 6e33d7e8 <head> -- crates/rcfd-api/src/solid_case.rs` (S3)

Each test of the new file collects its rows, prints every row with its number and fails at its end if one missed. The model
of C1 is ADR 0867 C1 as amendment 1 there fixes it (box `[1, 1, 1]`, `2 x 2 x 2` Hex8, `mu = 1e6`, `kappa = 3e6`,
`density = 1100`, `a_xmin`, `b_ymin`, `c_zmin` symmetry supports, `d_xmax` with `value = 0.2`, `[nonlinear] steps = 4`),
run from its text by `run_solid_case_any` with `[output]` naming a `.vtu` and a report. C1-B is the same with the material's
`formulation = "bbar"`, C1-I the same with `[nonlinear] formulation = "incompatible"`. The cantilevers are ADR 0867's FB1
(Full, NH, `[20, 2, 2]`, traction `[0, 0, -100]` on `xmax`, `steps = 4`), FB2 (Mooney-Rivlin, `bbar`, `4 x 4 x 4`, `u_z =
-0.2` on `zmax`, `steps = 5`) and FB3 (NH, incompatible, rule L, `[10, 1, 1]`, the supports of ADR 0867 amendment 1,
`steps = 3`), from the same texts. Relative errors are `max |x - x_ref| / max |x_ref|` over the values compared.

| # | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K1 | a4, a1 | C1: the report's `cauchy_stress.elements`, component xx of every element, against `sigma_11` of arithmetic 2 (`c1_cauchy_closed_form`) | `<= 1e-8` relative | the acceptance of F-1011 (within 1e-8 of tau_11/J) | 1e-12 | 1e4 | code verification |
| K2 | a4, a1 | C1: the same for `cauchy_stress.nodes`, every node | `<= 1e-8` relative | the acceptance of F-1011 | 1e-12 | 1e4 | code verification |
| K3 | a4 | C1: every other component of every element and node, `max abs / sigma_11` | `<= 1e-8` | the acceptance of F-1011 (the closed form is zero there) | 1e-12 | 1e4 | code verification |
| K4 | a1 | C1: `elements_von_mises` and `nodes_von_mises` against `abs(sigma_11)` | `<= 1e-8` relative | the acceptance of F-1011 (its von Mises value) | 1e-12 | 1e4 | code verification |
| K5 | a2 | C1: the `.vtu` has point arrays `displacement`, `cauchy_stress` (6), `cauchy_von_mises` (1) and cell arrays `cauchy_stress` (6), `cauchy_von_mises` (1); their numbers read back equal the report's bit for bit | all; equal bits | D3; tolerance table, bit-identity (both are written from the same `f64`) | as stated | 1 | code verification |
| K6 | a3, a4 | C1-B and C1-I: K1 to K4 with the B-bar and the incompatible-mode block | `<= 1e-8` relative each | the acceptance of F-1011 (the same closed form; homogeneous field, arithmetic 3) | 1e-12 | 1e4 | code verification |
| P1 | a1, a3 | FB1 (Full, finite rotation): the report's element and nodal values against the test's own computation from `element_second_piola_kirchhoff` with the committed states, `F = I + H` from the element's integration points, `J^(-1) F S F^T`, the reference-volume mean and the extrapolation of ADR 0277 (`p_push_forward_by_hand`) | `<= 1e-12` relative | tolerance table, "same discrete problem by two routes" (`<= 1e-12` where only rounding separates them) | 1e-15 | 1e3 | code verification |
| P2 | a3 | FB2 (BBar): as P1 with `F_bar = (J_bar / J)^(1/3) F` computed in the test from ADR 0506 D1 | `<= 1e-12` relative | as P1 | 1e-15 | 1e3 | code verification |
| P3 | a3 | FB3 (Incompatible, rule L): as P1 with the modes of `modes_and_strains_with` and `F = I + H_c + F_m` from `point_gradients` | `<= 1e-12` relative | as P1 | 1e-15 | 1e3 | code verification |
| P4 | a1 | FB1: the four maxima of `cauchy_stress` equal the largest of the test's values and their indices | equal | D2 | equal | 1 | code verification |
| NK1 | a3 | negative control of K1: the second Piola-Kirchhoff `S_11` (not pushed forward) against `sigma_11` | `> 1e-2` relative | arithmetic 2 (`l1 / l2^2` near 1.39) | 0.28 | 28 | code verification (negative control) |
| NK2 | a3 | negative control of P1: the test's computation with `F^T S F` in place of `F S F^T` against the report | `> 1e-6` relative | arithmetic 3 (FB1 rotates) | 1e-2 | 1e4 | code verification (negative control) |
| R1k | a1 | the report of FB1 keeps every key of ADR 0867 D2 with no key `stress`; `g_schema_and_report` of `solid_case_nonlinear_f973` passes unedited | pass | rule 2; ADR 0867 R1 | pass | 1 | unchanged default output |
| B0 | a5 | `solid_case_nonlinear_default_bits_f973` (the 15 files without `[nonlinear]`, report and other files) passes unedited | 30 of 30 equal | the acceptance of F-1011 (bit-identical); rule 3 | pass | 1 | unchanged default output |
| B1 | a5 | `solid_case_advanced_default_bits_f435` D1: the 24 rows without `[nonlinear]` equal; the row `nonlinear_block8.toml` differs in both digests (the change the acceptance asks for, finding 1) | 24 of 24 equal; that row different | the acceptance of F-1011; rule 3; finding 1 | as stated | 1 | unchanged default output |
| B2 | a5 | `baseline_hashes`, `si_solid_case_default_bits`, `solid_case_hyperelastic_default_bits_f621`, `rcfd-api --lib`, `solid_case_nonlinear_f973`, `solid_case_newton_tolerances_f973`, `solid_cli_f405`, `solid_tools_f405`, unedited | pass | rule 3; rule 7 | pass | 1 | unchanged default output |
| S3 | a5 | `git diff 6e33d7e8 <head>`: `solid_case.rs` changed only inside the section of ADR 0867 (D4); no schema function, no golden, no `rcfd-fem` file | as stated | the brief (files owned); rule 3 | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

B1 as registered cannot pass while D1 asserts all 25 rows equal: the test fails on one row. Its run therefore waits for
question 1. If the answer is option (a), the lead re-records that row's two constants, and B1 is then "D1 passes with the
re-recorded row, and the other 24 rows unchanged in the diff of the test file".

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-api` (or `cargo fmt -p rcfd-api --check`) and `cargo clippy -p
rcfd-api --release --all-targets -- -D warnings`; `cargo test -p rcfd-cli --release --test docs_site`; `python
scripts/roadmap_proposals.py check --start 1145 docs/roadmap/proposals/1011-F-1011.json`; `python scripts/process_report.py
--check`. Each is made once on a given tree.

## Negative controls and planned mutations

Controls: NK1 (the closed form sees a missing push-forward), NK2 (P1 sees the transposed push-forward), B1's
`nonlinear_block8.toml` row (the digests see the new fields). Mutations, each in `solid_case.rs` on a `git archive` copy of
the head after the patch commit in the scratch folder, made a git repository, with `--target-dir target/mutation`, one at a
time; for each, `cargo test -p rcfd-api --release --target-dir target/mutation --test solid_case_cauchy_stress_f1011
--test solid_case_nonlinear_default_bits_f973 --no-fail-fast -- --test-threads=1` once:

| Id | Mutation | Reach | Must be caught by (at least one) |
|---|---|---|---|
| MU1 (committed, rule 16) | `1/J` left out: `sigma = F S F^T` | every point of every element of every case with `[nonlinear]` | K1, K2 (C1: about 4 per cent) |
| MU2 | the push-forward transposed: `F^T S F` | every point | P1 (FB1 rotates; C1 cannot see it, arithmetic 3) |
| MU3 | `S` written in place of `sigma` | every point | K1, K2, NK1's value equals K1's |
| MU4 | BBar pushed forward with `F` in place of `F_bar` | every point of a BBar block | P2 |
| MU5 | Incompatible without the mode part: `F = I + H_c` | every point of an Incompatible block | P3 |
| MU6 | the nodal value without extrapolation: the element mean put at every node of the element | every node | P1 (nodes) |
| MU7 | the element von Mises of the first point in place of the element mean | every element | P1, P4 |
| MU8 | the linear static report given a key `cauchy_stress` (copied from `stress`) | every linear static case | B0 |

MU1 is committed as `crates/rcfd-api/tests/solid_case_cauchy_stress_f1011.mutation.patch` (made with `git diff`), first
line `# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test solid_case_cauchy_stress_f1011
c1_cauchy_closed_form`. Before the run its reach is checked by reading (the line it changes runs for every point of C1) and
it is shown to compile in the copy; every committed `*.mutation.patch` is checked to apply to the head (`git apply
--check`).

## Size

Size (agent): done; 0; 0; 1; 200000

(Expected done once question 1 lets the run proceed; this conversation stops at the registration, so its own outcome is
the registration and the question. No further registration; no heavy run; one question; bytes read about 200000.)

## Decision rule

- **done** for F-1011: K1 to K6, P1 to P4, R1k, B0, B1 (in the form question 1's answer gives it), B2 and S3 hold in the
  one registered run with no amendment; NK1 and NK2 come out as registered; the defaults are bit-identical (B0, B2, the 24
  rows of B1); and each of MU1 to MU8 is caught by a check it must be caught by.
- **partial**: otherwise: a row missed (recorded with its number and cause, held by rule 2 as a `*_known_miss` record), a
  row met only after an amendment, a row not run, or a mutation not caught.
- **todo**: the code could not be built or run, or the run cannot be made because question 1 is unanswered.

## What is not covered

- The Cauchy stress of shell and beam elements under the driver (NaN, D1), and of the nonlinear transient path (F-1142).
- Whether the incompatible modes from `modes_and_strains_with` equal the driver's converged modes bit for bit is checked
  only through C1-I (zero modes) and P3's own recomputation by the same function; a model with a mode update or warm start
  other than the default is not in the case file.
- Strain measures at finite strain, the principal values of the Cauchy stress and the logarithmic strain in the output.
- No CLI summary or MCP field beyond what the report carries; no Studio control.

## Open questions for the maintainer

1. **The row `nonlinear_block8.toml` of ADR 0869's D1 (finding 1).** The acceptance changes the report and `.vtu` of every
   case with `[nonlinear]`; D1 pins those of `nonlinear_block8.toml` and would fail on that row. Options: (a) the lead
   re-records the two constants of that row at the merge (the diff in the ledger), and the run of this registration goes
   ahead with B1 in that form; (b) the Cauchy fields behind an opt-in key of `[nonlinear]` (an added key of
   `nonlinear_schema()`, a schema change the brief excludes, and the acceptance would hold only for cases that ask); (c) the
   Cauchy fields written into a separate file beside the report, leaving the report and `.vtu` unchanged (does not meet the
   acceptance as written). Recommendation (a): the acceptance protects cases without `[nonlinear]` and asks the change of
   those with it; D1 predates F-1011; the other 24 rows stay pinned. Not taken: it changes an existing test's constants
   (rule 6).

## For the lead: roadmap entries

> Proposed status: todo.

> ADR 1011, 2026-12-05, todo: registered and stopped before code; the Cauchy stress J^-1 F S F^T (with F_bar for the B-bar block and the mode part for the incompatible Hex8) at the elements and the nodes, with its von Mises value, under a report key cauchy_stress and .vtu arrays cauchy_stress and cauchy_von_mises, is registered with the closed form of ADR 0867 C1 at 1e-8 and eight mutations, but adding them changes the pinned report and .vtu digests of nonlinear_block8.toml in ADR 0869's D1, an existing test whose edit needs the maintainer's word (question 1, recommended: re-record that row).
