# ADR 1280: F-1121 registration: one key of the solid case file makes an element set rigid

Status: **REGISTERED 2026-12-22, written before any code of F-1121 and before any run of its checks.** Before this text no
library or test code of F-1121 was written and nothing of it was compiled or run. Results go in the addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1121-solid-set-rigid.md` ([the brief](briefs/f1121-solid-set-rigid.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1121-solid-set-rigid`, base
879e61daf (the fixed commit of every comparison below), scratch folder
`E:/projects/cfd/w49i-work/f1121-solid-set-rigid-scratch`.

Size (agent): done; 0; 0; 1; 450000

## The item

The acceptance of F-1121 in `docs/roadmap.json`, by clause: (a1) an optional key of the solid case makes an element set
rigid: its nodes become one rigid set of ADR 0866 with the reference at the set's centre of mass or a named point; (a2) the
result equals, bit for bit, the same case with the `[rigid_sets]` table written by hand; (a3) the same region with Young's
modulus raised by 1e3, 1e6 and 1e9 approaches the rigid result monotonically within limits registered before the run; (a4)
modal and rotating analyses keep the region's mass; (a5) the schema's reference gains only the new key; (a6) defaults keep
their bits.

## What was read

`crates/rcfd-api/src/solid_case.rs` (the parse, `mesh_with_sets`, `build`, `model_data`, `dynamic_errors`,
`run_intermediate`) and its modules; `validate_case/participation.rs`; `features.rs` (`schema_problems`);
`rcfd-fem`: `mpc.rs` (the rows of a rigid set), `mass.rs` (`set_mass_properties`), `rotating.rs`, `modal.rs`, `geometric.rs`,
`mesh.rs`; `docs/solid-case-file.md`; ADRs 0296, 0398, 0403, 0866, 1028, 1270, 1271, 1276. What follows from it:

1. The digests of `schema()` and `intermediate_schema()` are pinned in `solid_case_nl_transient_f1142.rs`
   (`s1_schemas_gain_only_the_new_keys`), `solid_case_nonlinear_default_bits_f973.rs`, `solid_node_set_selectors_f1028.rs`
   and `solid_rigid_modes_f1080.rs`. A schema row breaks four existing tests, so the key cannot be one (D2).
2. The registry's `schema_problems` refuses an attachment whose path is not in a schema (`feature_registry_f1108.rs`), and
   the unit test `e2_every_role_feature_is_in_the_registry` of `participation.rs` pins the number of role rules at
   `(2, 1)`. A registry entry for the key breaks the first, a role row breaks the second. By the brief that part is **held** (D6).

## Design

**D1. The key `rigid_sets.<name>.element_set`**, a string, in the place of `set`. The nodes of the elements of that set, each
once and in ascending order, become the node set of the entry's `Constraint::rigid_set`. `reference` is then optional: given
(3 lengths), it is the point; absent, the reference is the centre of mass of the element set by
`rcfd_fem::mass::set_mass_properties` (ADR 1028) with the case's materials. "A named point" of the acceptance is read as this
given point: the file has no points with names.

*Why in `[rigid_sets]` and not a table of its own.* The entries stay in one list in one order of names, so a case that mixes
hand-written and element-set entries adds its constraints in the order of the hand-written case, and a2 holds for it too.
Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

**D2. Read outside the schema**, as `fatigue.fields` (ADR 1271 D2) and `nonlinear.indefinite_retry` (ADR 1270 D1) are: the
key is taken out before the schema check and read from the raw file. The cost: no schema listing or Studio inventory shows it;
`docs/solid-case-file.md` does. Clause a5 then holds with no golden edit: the pinned schemas do not change.

**D3. The node set** is added to the mesh in `build`, before the model is made, under the name `rigid_sets.<name>`. It is in no
output. `mesh_with_sets`, which `validate_case` and `inspect_mesh` read, is not changed.

**D4. Refusals**, each at its key with its line: a value that is not a string or is empty; `set` and `element_set` together;
an element set that does not exist (with the names that do); a `reference` that is not 3 values; no `reference` where the
centre of mass cannot be computed (no positive density, or a kind `set_mass_properties` does not take), which names
`reference` as the way out.

**D5. Nothing else is new.** The solve, the modes and the rotating part are the library's transformation path for rigid sets.
The code is `crates/rcfd-api/src/solid_case/rigid_region.rs`; `solid_case.rs` gets the calls.

**D6. Held: the role `rigid` for the key** (F-1117). Until it is entered, `validate_case` and `inspect_mesh` show a region made
rigid by `element_set` as `deformable`; the page says so. The entry is tried on a scratch copy (H1) so that the report can name
every test and line that breaks.

## Arithmetic

**1. The approach is monotone, and from above.** With `s = 1/f` the discrete compliance `C = F.u` is, by the complementary energy
principle, the minimum over the equilibrated element stresses of an energy that is linear in `s` for the region; a minimum of
functions linear in `s` is concave and here nondecreasing. At `s = 0` it is the rigid result: the only region strains of finite
energy are zero, which is the span of the rigid set's `T`. So `delta(f) = C(f)/C_rigid - 1 >= 0`, it falls as `f` grows, and to
first order `delta = c/f`: formal order 1 in `1/f`. For the modes, the rigid set restricts the trial space at the same mass, so
by Courant and Fischer `lambda_k(f)` grows with `f` and stays at or below `lambda_k(rigid)`.

**2. The rounding floor at 1e9.** Element rows of size `f E h` with relative error `eps` do not annihilate the region's rigid
motions exactly. They act as spurious springs of size about `eps f E h`, 1e-7 of `E h` at `f` = 1e9, against the
stiffness with which the rest of the body holds the region. Where that rest is soft, above all in rotation, the floor exceeds
`c/1e6` and no computation in double precision is monotone up to 1e9.
A separate calculation was made beforehand (pure Python, 2 x 2 x 2 Hex8, dense elimination, `proto.py` and `proto2.py` in the
scratch folder; no code of rcfd). Largest nodal difference over the largest displacement:

| Body (1 x 1 section, region clamped through) | 1e3 | 1e6 | 1e9 |
|---|---|---|---|
| a layer of 1/16, region length 1, oblique end load | 8.264e-3 | 8.264e-6 | 3.5e-7 |
| half a unit of the same material, region 1.5, shear end load | 1.650e-3 | 1.648e-6 | 7.8e-6 |
| axial bar held laterally, 0.5 + 4 + 0.5 | 4.000e-3 | 4.000e-6 | 2.2e-7 |

The second body is not monotone at 1e9, by rounding alone. The registered body is the first, chosen by the argument above: the
region sits on a thin layer, which makes `c` large and holds the region stiffly. The page states the floor.

**3. The bar (closed form, exact for the discrete problem).** Hex8, all nodes held in y and z, `x` = 0, 0.5, 1.5, 2.5, 3.5,
4.5, 5, region 0.5 to 4.5, modulus `M = E (1 - nu)/((1 + nu)(1 - 2 nu))`, end traction `t`: `u(x) = t/M (length of soft material up
to x + length of region up to x, over f)`. Rigid: the second term is zero.

**4. The bar's mode.** Region density `rho`, the rest `1e-8 rho`, so the region is a mass `m = 4 rho` on the spring
`M/0.5`: `lambda_0 = M/(0.5 m)`. Spinning at `W` about z through `x = -1`: the region's centre is at `r = 3.5`; it pulls the
stub with the stress `W^2 m r`; the stub's geometric stiffness for an axial motion is `W^2 m r/0.5`; the spin softening takes
`W^2`. So `lambda(W) = lambda_0 + W^2 (r/0.5 - 1) = lambda_0 + 6 W^2`: the mass in `M`, in the softening and in the load. The
other masses change this by order 1e-8. With `E` = 1e9, `nu` = 0.3, `rho` = 7850 and `W` = 100: `lambda_0` = 8.5742e4, and
6e4 more.

**5. The box on springs.** Box 3 x 2 x 1 about the origin, divisions 3, 2, 1 (24 nodes), `rho` = 7850, all of it rigid
(`element_set = "all"`), a spring at every node, `k` = 1e6, 2e6, 3e6 N/m in x, y, z. `m` = 47100 kg, `I` = 19625, 39250, 51025
kg m^2. Eigenvalues: `N k/m` = 509.55, 1019.11, 1528.66; about z `(kx sum y^2 + ky sum x^2)/Izz` = (16e6 + 60e6)/51025 = 1489.47;
about y (6e6 + 90e6)/39250 = 2445.86; about x 60e6/19625 = 3057.3 (not computed: the solver takes fewer modes than unknowns).

**6. The same box spinning about z, `W` = 10 (`W^2` = 100).** The library's `M_perp` softens x and y by `W^2`, the rotation
about z by `W^2`, about y by `W^2` times the share `(1/12)/(10/12)` = 0.1. Rigid: 409.55, 919.11, 1389.47, 1528.66,
2435.86.
**What the rigid set does not carry.** A body that is only very stiff has a finite internal stress from its centrifugal load,
and `K_sigma` of that stress acts on the body's rotations. By the virial theorem (the weak form with the test function
`u = x`), `integral sigma_xx = W^2 integral rho x^2` and likewise y. That adds `W^2` to the rotation about z (cancelling the
softening, as it must: the centrifugal potential does not change when the body turns about the axis) and `0.9 W^2` to the one
about y. A rigid set has no strain, so no stress and none of this. Stiff elastic body: 409.55, 919.11, 1489.47, 1528.66,
2525.86. So in a **rotating** analysis (and in `[prestressed_modal]` and `[buckling]`) the stiff limit and the rigid set differ in
the region's rotations. This is the library's rigid set as it is today, for a hand-written table too; a2 forbids the key to
differ from it. The mass is kept, as a4 asks. Checks K3 and K4 measure both sides; the page states it; a follow-up item is
proposed.

## The cases of the checks

Test `crates/rcfd-api/tests/solid_case_rigid_region_f1121.rs`; meshes written by the test as native mesh files with their
element sets; every case run from its text by `run_solid_case_any`. "The block": the first body of Arithmetic 2, `x` = 0, 1/16,
9/16, 17/16, 2 x 2 in the section, element set `region` from 1/16 on, `E` = 2e11, `nu` = 0.3, clamped at `xmin`, end
traction (1e6, 5e5, 1e6) Pa; the two halves of the region have densities 7850 and 2700, the layer 7850. "By hand": the same text
with a node set by box over the region and `set` and `reference` in the table, the reference printed to 17 digits from
`set_mass_properties` called by the test.

## Checks

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a1 | the block, no `reference`: the model's rigid set has the nodes of the region (27, ascending) and its reference is `x = (7850 x 5/16 + 2700 x 13/16)/10550`, 1/2, 1/2 | nodes equal; `<= 1e-12` absolute | tolerance table, "same discrete problem by two routes" | 1e-16 | 1e4 | code verification |
| C2 | a1 | the same with `reference = [0.25, 0.5, 0.75]`: that point | equal | acceptance a1 | equal | 1 | code verification |
| B1 | a2 | the block by key and by hand: static, modal, `[prestressed_modal]`, `[rotating]`, `[harmonic]`, `[transient]`; every file written, and the report without `outputs` | equal bytes, 6 of 6 | acceptance a2 | equal | 1 | code verification |
| B2 | a2 | static with `reference` given, by key and by hand | equal bytes | acceptance a2 | equal | 1 | code verification |
| B3 | a2 | static, two entries: `a` by `set` on the end face of a second free part of the bar, `b` by `element_set`, and the names exchanged; against both by hand | equal bytes, 2 of 2 | acceptance a2; D1 | equal | 1 | code verification |
| S1 | a3 | the block, static, region at `f E`: `d(f)`, the largest nodal difference to the rigid result over its largest displacement | `d(1e3) > d(1e6) > d(1e9)` | acceptance a3 | 8.26e-3, 8.26e-6, 3.5e-7 | 24 | solution verification |
| S2 | a3 | `d(f)` at 1e3, 1e6, 1e9 | `<= 2e-2`, `<= 2e-5`, `<= 4e-6` | acceptance a3, which hands the limits to this text; first-order law and rounding floor, Arithmetic 1 and 2 | as S1 | 2.4; 2.4; 11 | solution verification |
| S3 | a3 | order `log10(d(1e3)/d(1e6))/3` | in [0.9, 1.5] | tolerance table, "observed order of accuracy" | 1.000 | 1.1 | solution verification |
| S4 | a3 | `delta(f)` at 1, 1e3, 1e6 | `> 0` | Arithmetic 1 (theorem) | 8.3, 8.6e-3, 8.6e-6 | 1 | solution verification |
| S5 | a3 | the bar of Arithmetic 3 at `f` = 1, 1e3, 1e6, 1e9: largest nodal difference to the closed form over its largest value; the distance to the rigid result falls at each step from 1e3 on | `<= 1e-6` each; falls | tolerance table, "agreement with a closed form"; acceptance a3 | 2.2e-7 at 1e9, less below | 4.5 | code verification |
| S6 | a3 | the rigid bar against its closed form | `<= 1e-9` | tolerance table, "agreement with a closed form" | 1e-15 | 1e6 | code verification |
| M1 | a3, a4 | the block, first eigenvalue (`backward`, 1e-12) at 1e3, 1e6 and rigid: `e(f) = 1 - lambda(f)/lambda(rigid)` positive, order `log10(e(1e3)/e(1e6))/3` | `> 0`; in [0.9, 1.5] | Arithmetic 1; tolerance table, "observed order of accuracy" | about 1e-2, 1e-5; 1.0 | 1.1 | solution verification |
| K1 | a4 | the bar's first eigenvalue, region rigid, against `lambda_0` | `<= 1e-6` relative | tolerance table, "agreement with a closed form" | 1e-8 | 100 | code verification |
| K2 | a4 | the same at `W` = 100 against `lambda_0 + 6 W^2`, from the report's Campbell table | `<= 1e-6` relative | as K1 | 1e-8 | 100 | code verification |
| K3 | a4 | the rigid box: the five eigenvalues of Arithmetic 5 (modal) and the five of Arithmetic 6 at `W` = 10 | `<= 1e-6` relative each | as K1 | 1e-12 | 1e6 | code verification |
| K4 | a4 | diagnosis: the elastic box (`E` = 2e11) at `W` = 10 against the stiff-body list of Arithmetic 6 | `<= 1e-3` relative each | tolerance table, "agreement with a closed form" (exact only for the continuum) | 1e-4 | 10 | code verification |
| R1 | a1 | the refusals of D4: number, empty string, `set` with `element_set`, unknown set, `reference` of 2 values, no density and no `reference`; and `element_sets` (a misspelt key) as unknown setting; each one diagnostic at the path and line expected | 7 of 7 | D4 | 7 | 1 | code verification |
| V1 | a1 | `validate_case` on the block by key: no error; by an unknown element set: an error at `rigid_sets.r.element_set` | as stated | D4 | as stated | 1 | code verification |
| D1 | a6 | the digest tests of cases without the key, unedited: `solid_case_nl_transient_f1142`, `solid_case_part2_default_bits_f435`, `solid_case_advanced_default_bits_f435`, `si_solid_case_default_bits`, `si_solid_case_dynamic_default_bits`, `solid_case_nonlinear_default_bits_f973`, `solid_case_hyperelastic_default_bits_f621`, `solid_case_split_campbell_default_bits_f1016`, `solid_nl_transient_f1144` (`rcfd-mcp`), `baseline_hashes` | pass | acceptance a6; rule 3 | pass | 1 | unchanged default output |
| D2 | a5 | the schema digests: the first of D1, `solid_node_set_selectors_f1028`, `solid_rigid_modes_f1080`, unedited | pass | acceptance a5; rule 3 | pass | 1 | unchanged default output |
| X1 | rule 7 | `si_solid_case`, `si_solid_case_dynamic`, `feature_registry_f1108`, `feature_registry_f1112`, `feature_registry_f1113`, `rcfd-api --lib`, `solid_cli_f405` (`rcfd-cli`), `solid_tools_f405`, `f1191_solid_run_text`, `region_roles_f1117` (`rcfd-mcp`), `docs_site`, unedited | pass | rule 7 | pass | 1 | unchanged default output |
| N1 | a4 | negative control of K1: the region's density halved; the eigenvalue over that of K1 | `>= 1.9` | the row K1 it controls | 2.0 | 1.05 | code verification (negative control) |
| N2 | a2 | negative control of B1: by hand with one node of the region left out, static | bytes differ | the row B1 it controls | differ | 1 | code verification (negative control) |
| H1 | brief | the held part tried on a scratch copy: the attachment `rigid_sets.{name}.element_set` in the registry and its role; the tests that fail, with their lines | recorded | the brief | `feature_registry_f1108`, E2 | 1 | code verification |

B3's second part: the two-entry mesh is the block with a further layer (17/16 to 18/16) and a further cube (18/16 to 2) whose end
face `xmax` is the hand-written set; both entries are far enough apart to share no node.

No row is a validation: the acceptance claims no agreement with a measured case.

**Mutations**, each on a `git archive` copy, made and run once:

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | the reference is the mean of the region's nodes, not the centre of mass | C1 (committed as `solid_case_rigid_region_f1121.mutation.patch`) |
| MU2 | the last node of the region left out | C1, B1 |
| MU3 | the nodes in descending order | C1 |
| MU4 | a given `reference` ignored | C2, B2 |
| MU5 | the refusal of `set` with `element_set` removed | R1 |
| MU6 | an entry by `element_set` adds no constraint | C1, B1, K1 |

### The registered run

`CARGO_TARGET_DIR` under the scratch folder, `CARGO_BUILD_JOBS=2`, release. Clippy on the new test first. Built once with
`--no-run` (`rcfd-cli`, `rcfd-runner` and `rcfd-mcp` first), then each test once: the new test, D1, D2, X1; the mutations; H1;
`rustfmt --check` on the tracked `.rs` files of `rcfd-api`; `cargo clippy -p rcfd-api --release --all-targets -- -D warnings`;
`git apply --check` on every tracked `*.mutation.patch`; `scripts/roadmap_proposals.py check`; `scripts/process_report.py
--check`. Then one hosted gate, whose result the lead reads.

## Decision rule

**Done** if every row holds in the one run with no amendment and each mutation is caught by what it names; the held part (D6,
H1) is no clause of the acceptance and does not lower the decision, but is reported first among the open points. **Partial** if a
row is missed, met only after an amendment, or a mutation survives. **Todo** if the run cannot be made.

## What is not covered

The stress stiffening of a rigid region (Arithmetic 6); large rotations (`[nonlinear]` takes no rigid set, as before); loads on
the reference point; the stress inside the region, which is zero in the output and has no meaning; two regions that share a node
beyond what the library does with overlapping rigid sets; the centre of mass of beams, shells and wedges (give `reference`);
the key in the schema listing, the Studio inventory and the registry (D2, D6).

## Addendum 1: amendment, five defects of the set-ups (2026-12-22, written before the corrected run)

The registered run of commit d69715d93 was made once. C1 and C2 are met (reference off by 5.6e-16), V1 is met, and D1, D2 and X1
passed as far as they had run when this was written. The other rows of the new test gave **no number**: the set-ups were refused
or, in R1, the test looked for the wrong line. No limit was missed by a measured value. The library code is not changed.

| Defect | What happened | Correction |
|---|---|---|
| Q1 | every static row (B1 static, B2, B3, N2, S1 to S6): the plain static run refuses to write its nodal stress where elements of two material tables meet (`nodal average: node 2 joins elements of the material sets 'inner' and 'outer'`), with a rigid set or without | the byte comparisons take one material on `all`; S1 to S6 build the same case text by `SolidCase::build` and solve the built model by `solve_static` with the case's own options, so no stress is averaged; a new row B4 compares the displacements of the block with its three materials bit for bit |
| Q2 | K1, K2, N1: with 1e-8 of the region's density elsewhere the eigenvalues spread over some ten decades and the subspace iteration loses rank | density `0.01 rho` elsewhere and the exact form of the discrete problem below |
| Q3 | K3: the reduced stiffness of the wholly rigid box is refused as not symmetric: the region's own stiffness (`E` = 2e11) annihilates rigid motions only to rounding, about 1e-5 N/m, against springs of 2.4e7 N/m and a symmetry tolerance of 1e-12 | the modulus of the *rigid* box, which has no effect on the result, is 2e6; K4 keeps 2e11 and takes `backward`, 1e-12, since the relative residual's floor is near 1e-10 there |
| Q4 | R1.1 to R1.4: the test took the first line that starts with `element_set`, which is a material's; the diagnostics named the right line | the line is looked for from the header of the rigid table on |
| Q5 | M1 did not run; by Q2's cause a factor of 1e6 is at the edge of the subspace iteration | factors 1e2 and 1e4; order `log10(e(1e2)/e(1e4))/2` in the same band |

The six tests with these defects stay as ignored records; the corrected ones are new functions of the same file whose names end in
`_corrected`. Limits, sources and kinds of every row are those registered. B4: equal bits, source acceptance a2, estimate
equal, margin 1, code verification. The mutations must be caught as registered, B1 and K1 by the corrected tests.

**The bar with masses elsewhere (for K1, K2, N1).** Uniform axial motion of each plane is an invariant subspace of the
discrete problem, and its unknowns are the region's displacement and the tip's. With `k = M/0.5`, `m = 4 rho`,
`a = 0.005 rho` (the mass of the root and of the tip element), Hex8 with consistent masses:
`K = [[2k, -k], [-k, k]]`, `Mm = [[m + 2a/3, a/6], [a/6, a/3]]`. Spinning, with `r = x + 1` and per `W^2`: the tip's end load is
`F2 = a (5.5/6 + 6/3)`; the load on the region `F1 = 3.5 m + a (1/6 + 1.5/3) + a (5.5/3 + 6/6)`; the stresses of tip and root
`F2` and `F1 + F2`; so `K + W^2 (2 [[F1 + 2 F2, -F2], [-F2, F2]] - Mm)`. The lower root of the 2 x 2 problem is the reference of
K1 and K2; N1's expected ratio is 1.997.

By the registered decision rule a row met only after an amendment gives **partial**.

## Addendum 2: amendment, the transient row of B1 (2026-12-22, written before the second corrected run)

The corrected run was made once. Six of its seven tests passed; the seventh stopped at the transient case, before B2, B3, B4 and N2,
which therefore gave no number (the modal, pre-stressed, rotating and harmonic rows of B1 were equal byte for byte). The case was
refused: `transient: key 'initial displacement': length 108, expected 114`. **This is a defect of the solid case file that is
older than this item:** `run_transient` gives the integrator zeros of the length of the mesh's equations (108), and the
integrator expects the six unknowns of each rigid set too (114). `[transient]` is thus refused with any rigid set, written by
hand as well. It is not corrected here: it is outside the acceptance, and the function is shared.

Correction: B1's transient row asks that the key and the table by hand give the **same refusal** (path and message), limit equal,
source acceptance a2. B1 then has 5 cases with equal bytes and 1 with an equal refusal. The test that stopped stays as an ignored
record; the corrected one ends in `_corrected_2`. The other rows are not run again. The page says that `[transient]` takes no
rigid set, and a follow-up is proposed.

## Addendum 3: amendment, the element set `all` of the test's mesh (2026-12-22, written before the third corrected run)

The run of addendum 2 was made once. B1 is met but for its static case (four cases of equal bytes, the transient refusals equal); the test then
stopped at B2, whose one material (addendum 1, Q1) sits on the element set `all`, which the test's own meshes do not hold: a mistake
of the test, no number measured. Correction: the meshes of the cases with one material get the element set `all`. The rows B1
static, B2, B3, B4 and N2 run in a new test of their own, `b1_static_b2_b3_b4_n2_corrected_3`; the test that stopped stays as an ignored
record and its rows with a number, B1's other five, move unchanged into the new test `b1_modes_and_motion_corrected_3`, so that they are
guarded. Limits as registered.

## Addendum 4: results (2026-12-22)

Commits: 2fecd0a0b (this registration alone), d69715d93 (code, page, test, patch), ca235558d, 887afa861 and b66947911 (addenda 1 to 3,
each before its run), a59258401, 365fb6855 and 6cef880bb (the corrected tests; 365fb6855 also names the limits of rigid sets on the page),
then a change of the test's folders (deviation 1) and this addendum with the proposal file. Release profile. The library code is that of
d69715d93 throughout. Each value is from the run in which the row first gave a number.

| # | Measured | Limit | Met |
|---|---|---|---|
| C1 | 27 nodes, ascending; reference off by 5.6e-16 | equal; 1e-12 | yes, first run |
| C2 | the given point | equal | yes, first run |
| B1 | static, modal, pre-stressed, rotating, harmonic: every file byte-equal; transient: equal refusals | equal | yes, addenda 1 to 3 |
| B2 | byte-equal | equal | yes, addendum 3 |
| B3 | byte-equal, 2 of 2 | equal | yes, addendum 3 |
| B4 | 108 of 108 displacements bit-equal, three materials | equal | yes, addendum 3 |
| S1 | 8.264163e-3 > 8.264841e-6 > 7.824e-8 | falls | yes, addendum 1 |
| S2 | the same three | 2e-2, 2e-5, 4e-6 | yes, addendum 1 |
| S3 | 0.999988 | [0.9, 1.5] | yes, addendum 1 |
| S4 | 8.263, 8.597e-3, 8.598e-6 | > 0 | yes, addendum 1 |
| S5 | 1.1e-15, 2.0e-13, 9.1e-11, 2.5e-7; distance to rigid 4.000e-3 > 4.000e-6 > 2.5e-7 | 1e-6 each; falls | yes, addendum 1 |
| S6 | 2.9e-16 | 1e-9 | yes, addendum 1 |
| M1 | 3.624e-2 and 3.743e-4 (factors 1e2, 1e4); order 0.9930 | > 0; [0.9, 1.5] | yes, addendum 1 |
| K1 | 3.3e-16 (8.559958e4) | 1e-6 | yes, addendum 1 |
| K2 | 4.4e-16 (1.456432e5) | 1e-6 | yes, addendum 1 |
| K3 | at rest at most 1.3e-15, spinning at most 7.2e-15 | 1e-6 | yes, addendum 1 |
| K4 | at most 2.5e-5: the elastic box has 1489.45 and 2525.82 where the rigid one has 1389.47 and 2435.86 | 1e-3 | yes; the diagnosis of Arithmetic 6 holds |
| R1 | 7 of 7 | 7 of 7 | yes, addendum 1 |
| V1 | no error; `rigid_sets.r.element_set` at its line | as stated | yes, first run |
| D1 | passed: `solid_case_nl_transient_f1142` 7, `solid_case_part2_default_bits_f435` 1, `solid_case_advanced_default_bits_f435` 1, `si_solid_case_default_bits` 1, `si_solid_case_dynamic_default_bits` 1, `solid_case_nonlinear_default_bits_f973` 2, `solid_case_hyperelastic_default_bits_f621` 1, `solid_case_split_campbell_default_bits_f1016` 1, `solid_nl_transient_f1144` 4, `baseline_hashes` 3 (1 ignored) | pass | yes, first run |
| D2 | passed: `solid_node_set_selectors_f1028` 9 (2 ignored), `solid_rigid_modes_f1080` 12 | pass | yes, first run |
| X1 | passed: `si_solid_case` 5, `si_solid_case_dynamic` 9, `feature_registry_f1108` 6 (1 ignored), `feature_registry_f1112` 6, `feature_registry_f1113` 7, `rcfd-api --lib` 165 (5 ignored), `solid_cli_f405` 5, `solid_tools_f405` 5 (2 ignored), `f1191_solid_run_text` 1, `region_roles_f1117` 7 (1 ignored), `docs_site` 2 | pass | yes |
| N1 | 1.996675 | >= 1.9 | yes, addendum 1 |
| N2 | bytes differ | differ | yes, addendum 3 |
| H1 | 13 assertions fail, below | recorded | yes |

**Mutations** (`git archive` copy of 6cef880bb, each run once, each compiled):

| Id | Caught by | As registered |
|---|---|---|
| MU1 | C1 (0.122), B1, B3, B4 | yes (committed patch) |
| MU2 | C1, B1, and B2 to B4, S, M1, K1 to K3, N2 | yes |
| MU3 | C1 | yes |
| MU4 | C2, B2 | yes |
| MU5 | R1.3 | yes |
| MU6 | C1, B1, K1, and B2 to B4, S, M1, K2, K3 | yes |

**H1, the held part.** With the one attachment `rigid_sets.{name}.element_set` (element set) added to the feature `rigid_sets`, whose
role row exists, these existing tests fail. Because the path is in no schema: `feature_registry_f1108.rs:47` (a1),
`feature_registry_f1109.rs:1046` (g1), `feature_registry_f1110.rs:701` (z1), `feature_registry_f1111.rs:1363` (z1),
`feature_registry_f1112.rs:588` (z1), `feature_registry_f1113.rs:353` (z1), `feature_registry_f1140.rs:590` (y1),
`feature_registry_f1230.rs:331` (k4), and in `rcfd-mcp` `list_features_f1026.rs:549` (l4) and `:617` (n1) and
`list_features_f1114.rs:383` (r2). Because of a pinned count: `feature_registry_f1113.rs:863` (z5, 13 attachments) and
`participation.rs:368` (e2, `(2, 1)`). That is 13 assertions in 11 files. Nothing of it is on the branch.

**Rule 7.** `rustfmt --check` on the tracked `.rs` files of `rcfd-api`: exit 0. `cargo clippy -p rcfd-api --release --all-targets -- -D
warnings`: exit 0. `git apply --check`: 373 of 373 patches. `scripts/roadmap_proposals.py check` passes. `scripts/process_report.py --check`:
one failure, `docs/adr/index.md` is not current (rule 9, the lead's file).

**Deviations.** (1) Two tests that run side by side wrote the same scratch folder for the centre of mass; the logs of MU3 and MU4
show one of them failing for that reason alone, beside the registered catches. Each test now has its own folder; the file was then
run six more times, 8 passed each time. (2) M1 has the factors 1e2 and 1e4 (addendum 1). (3) `docs_site` was run last, on the text with
this addendum.

**Not run**: the ignored records of the existing files. The hosted gate is started after this addendum is committed; its result is the
lead's to read.

**Found on the way, older than this item, for `set` as well as `element_set`:** `[transient]` refuses every rigid set (addendum 2); a plain
static run refuses a mesh where two materials meet (addendum 1, Q1), so a rigid region with its own density cannot be run
statically from the file; a rigid region on supports far softer than its material can be refused as not symmetric in a modal run
(Q3); and a rigid set carries no stress stiffening (Arithmetic 6, K4), a difference of 7 percent in one eigenvalue of the
box at 10 rad/s. The page states all four.

**Decision by the registered rule: partial.** Every row is met and every mutation caught, but B1 to B4, S1 to S6, M1, K1 to K4,
R1, N1 and N2 only after amendments, which the rule names. No limit was changed and none was missed by a measured value.

Size (actual): partial; 0; 0; 1; about 500000

## Open questions for the maintainer

1. **The role of the key (H1).** (a) Admit `rigid_sets.<name>.element_set` to `intermediate_schema()` and the registry in one
   approved edit of the pinned digests and counts, best together with the keys of F-1120 and F-1122 and the earlier keys outside
   the schema. (b) A second, small table in `participation.rs` for keys outside the schema, which breaks no test but gives the roles
   two sources. (c) Leave it: such a region reads `deformable`. Recommendation: (a); until then the page says what is shown.

## For the lead: roadmap entries

> Status: partial.

> ADR 1280, 2026-12-22, partial by its own rule (three amendments of the test set-ups, no limit missed): rigid_sets.<name>.element_set makes an element set of the solid case rigid about its centre of mass or a given reference; static, modal, pre-stressed, rotating and harmonic files equal those of the hand-written table byte for byte; the region at 1e3, 1e6 and 1e9 times its modulus is 8.3e-3, 8.3e-6 and 7.8e-8 from the rigid result (order 1.000); the region's mass and inertia give the closed-form eigenvalues at rest and spinning within 1e-14; the pinned schemas and default digests are unchanged; 6 of 6 mutations caught.

> Gap: Every clause of the acceptance is met by a measured check, but the checks of a2 to a4 only after three amendments of the test set-ups, so the registered rule gives partial. Missing for done: one registered run of the committed checks with no amendment. Held outside the acceptance: the role 'rigid' of the key in validate_case and inspect_mesh, which breaks existing registry tests.

> Follow-up 1 (rigid-set-geometric-stiffness): Stress stiffening of a rigid region: the geometric stiffness of the loads a rigid set carries. Deps: F-1121. Acceptance: Every limit not stated here is registered in the ADR before the run. An opt-in adds to the pre-stressed, buckling and rotating analyses the second-order term of the loads that act on a rigid set (dead, pressure and centrifugal loads and the forces of its neighbours), which a rigid set without stress lacks; on the rigid box on springs of ADR 1280 spinning at 10 rad/s the eigenvalues of the rotations equal the closed form of the stiff body (1489.466 and 2525.860 1/s^2) within 1e-6, and the block of ADR 1280 with its modulus raised by 1e3 and 1e6 approaches the rigid result in [rotating] at first order; without the opt-in every result keeps its bits.

> Follow-up 2 (transient-rigid-set): [transient] of the solid case with rigid sets: the start vector of the right length. Deps: F-1121, F-403. Acceptance: Every limit not stated here is registered in the ADR before the run. A solid case with [transient] and a rigid set, by set or by element_set, runs from rest and from a mode instead of the refusal 'initial displacement: length 108, expected 114'; from a mode with a rigid region the modal coordinate follows the closed form of ADR 0866's check within that check's limit; cases without a rigid set keep their bits.

> Follow-up 3 (static-stress-materials-meet): A plain static solid case whose materials meet: the nodal stress per material. Deps: F-1121. Acceptance: Every limit not stated here is registered in the ADR before the run. A static solid case whose elements of two material tables share nodes writes its report and .vtu instead of the refusal of the nodal average, with the stress averaged per material and the choice at shared nodes documented; on a two-material bar under tension with zero Poisson ratios the stress of each element equals the closed form within 1e-9; cases that run today keep their bytes.

A second registered run of the committed checks, with no amendment, would give done by the same rule, as ADR 1267 and ADR 1272 did
for F-1076; the lead decides whether to issue it.
