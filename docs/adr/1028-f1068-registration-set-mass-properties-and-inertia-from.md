# ADR 1028: F-1068 registration: mass, centre of mass and inertia tensor of a solid case's set, and a motion's inertia taken from it

Status: **REGISTERED 2026-12-05, written before any code of F-1068 and before any run of its checks.** Before this text
nothing of F-1068 was written in the repository and nothing was compiled or run; the branch was at c49701be (equal to
origin/main at that moment) and `df -h /e` gave 435 GB free on E:. Results go in the addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1068-set-inertia.md` ([the brief](briefs/f1068-set-inertia.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1068-set-inertia`, at the
brief's commit c49701becea0d43f504c5ca0c391e8ecc95da956. Scratch folder `E:/projects/cfd/w49i-work/f1068-set-inertia-scratch`,
`CARGO_TARGET_DIR` its `target`, `CARGO_BUILD_JOBS=8`. Roadmap item F-1068 (deps F-386, F-1028), scoped by
[ADR 0941](0941-solved-region-motion-connectors-and-setup-diagnostics-scoping-record.md) (key `inertia-from-solid-region`,
its D4 and the data model's `inertia_from = { solid_case = "...", set = "..." }`).

Size (agent): partial; 1; 0; 1; 250000

## The item

The acceptance of F-1068, read from `docs/roadmap.json` by a script (equal to the brief's text):

> Every limit not stated here is registered in the ADR before the run. rcfd-fem computes the mass, centre of mass and inertia tensor of the elements of a set with their materials' densities, by the element quadrature; a solid case reports them for a named set, and a flow case's motion takes inertia_from = {solid_case, set} as its inertia about its axis through its origin by the parallel-axis rule. Checks: a box, a solid cylinder and a hollow cylinder meshed with Hex8, Tet4 and Tet10 against their closed forms within 1e-12 relative where the quadrature integrates the moments exactly (the registration states where) and within a registered mesh limit elsewhere; the parallel-axis shift to 1e-12; inertia_from gives the number the solid case reports to 1e-12; a set without density is refused naming the material; solid cases without the request keep their bytes.

Clauses: **c1** `rcfd-fem` computes the mass, centre of mass and inertia tensor of the elements of a set with their
materials' densities by the element quadrature; **c2** a solid case reports them for a named set; **c3** a flow case's
motion takes `inertia_from = {solid_case, set}` as its inertia about its axis through its origin by the parallel-axis rule;
**c4** box, solid cylinder and hollow cylinder, each in Hex8, Tet4 and Tet10, against their closed forms, 1e-12 relative
where the quadrature is exact and a registered mesh limit elsewhere; **c5** the parallel-axis shift to 1e-12; **c6**
`inertia_from` gives the number the solid case reports, to 1e-12; **c7** a set without density is refused naming the
material; **c8** solid cases without the request keep their bytes.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work; the roadmap entry of F-1068 and the
status of F-386, F-1028, F-1062, F-1066 and F-1069 (by a script); ADR 0941 lines 1 to 60, 115 to 240 (design decisions
D1 to D10 and the data model) and 410 to 420 (the item's checks); ADR 1012 in full, as the newest registration of the
same form; `crates/rcfd-fem/src/mass.rs` in full (165 lines: `element_mass`, `rigid_motions`, `MassProperties`,
`mass_properties` of ADR 0284); in `crates/rcfd-fem/src/element.rs` the trait `Element` (`point`, `integration_points`)
and the rules of Tet4, Hex8 and Tet10 (lines 150 to 260, 330 to 473); the stated degrees of the rules in
`crates/rcfd-fem/src/quadrature.rs` (`tet_1` 1, `tet_4` 2, `tet_14` 5 total degree; `gauss_2` 3, `gauss_3` 5 per
variable); the rules of Hex20 in `hex20.rs` (both `gauss_3`); `assemble_with` (`assemble.rs` lines 80 to 125);
`SolidModel::materials`, `material_indices` and `Material::density` (`model.rs`); `SolidMesh::new`, `add_block`,
`add_element_set`, `element_set`, `reference_nodes` (`mesh.rs`); `hex_box`, `tet_box` and `upgrade_to_tet10`
(`builders.rs` lines 90 to 230); the `FemError` variants (`error.rs`). In `crates/rcfd-api/src/solid_case.rs`: the module
header (lines 1 to 100), `schema()` (194 to 540), `SolidSetup` (569 to 602), `parse_toml_in` and `load` (769 to 860), the
material loop of `build` (1395 to 1445), `run_solid_case_file`, `write_report_any` and `run_solid_case_any` (2204 to
2355), `split_nonlinear` and the end of `nonlinear_schema` (2930 to 2952), the `[mesh_map]` schema (3296 to 3311) and
`mapped` (3647 to 3672). The flow side: `crates/rcfd-api/src/dynmesh.rs` lines 240 to 330 and 440 to 520 (the only flow
motion with an inertia, `dynamic_mesh.six_dof`: mass, tensor about the centre, `rotation = "hinge"` with `axis` and
`pivot`); `crates/rcfd-fv/src/sixdof.rs` lines 85 to 160 (`Rotation::Hinge`, "the effective inertia is `I_axis + m d^2`");
`crates/rcfd-fv/src/region_dof.rs` lines 1 to 80 (F-1062: `DofSpec::rotation(name, axis, origin, inertia)`, which no case
key reaches yet). A grep of `crates/rcfd-api/src` for `inertia_from` and `motions.` finds nothing: the flow case has no
`[motions]` table; it is F-1069's (todo).

The existing tests that pin either case schema, the case hashes, the solid report or the Studio inventory, read before
this registration: `solid_case_nonlinear_default_bits_f973.rs` (header, B0 and S0: the digests of `schema()` and
`intermediate_schema()`), `f616_superelement_case_default_bits.rs` (S1, the digest of `schema()` less two tables),
`solid_case_reduction_keys_f889.rs` (its schema digest), `solid_case_fan_blade_f593.rs` lines 600 to 712 (G1 digests and
DOC1, which reads `docs/solid-case-file.md` for named keys), the page reads of `solid_case_hyperelastic_f621.rs` (line
605) and `solid_case_nonlinear_f973.rs` (line 803), `si_solid_case_default_bits.rs` (header and table: report and `.vtu`
digests of nine files), `baseline_hashes.rs` (not edited), `case_hashes_w48u.rs` and `w48v_case_hashes.rs` (headers: flow
case files only), `case_schema_page.rs` (header: the flow schema against `docs/case-schema.md`), the solid schemas walked
by `crates/rcfd-api/src/features.rs` line 689 and `feature_catalogue.rs` line 94, and `list_features_f1026.rs` lines 50 to
60 (the same three solid schemas). Every one of these reads `schema()`, `intermediate_schema()` or `nonlinear_schema()` of
the solid case, the flow schema, or the reports of files without the new table; the design below changes none of them, so
no golden or schema digest moves and no existing test is expected to change (rule 3: no golden edit is registered).

No published source is used. The closed forms below are derived here from first principles (integrals of polynomials
over a box, a triangle and a circle); no vendor material.

### Arithmetic beforehand

**A1. Box.** For the box `[o, o + L]`, `L = (a, b, c)`, density `rho`: `m = rho a b c`, centre `o + L/2`, and about the
centre `I_xx = m (b^2 + c^2)/12`, `I_yy = m (a^2 + c^2)/12`, `I_zz = m (a^2 + b^2)/12`, products zero (from
`int_{-a/2}^{a/2} x^2 dx = a^3/12`). For the box of K1, `o = (0.1, -0.2, 0.05)`, `L = (0.3, 0.2, 0.5)`, `rho = 7850`:
`m = 235.5`, `I = diag(5.69125, 6.6725, 2.55125)` kg m^2 (by a Python script in the scratch folder).

**A2. Cylinders and their inscribed regular polygons.** Annulus `R1 <= r <= R2` (solid: `R1 = 0`), height `h`, axis z, centre
on the axis at mid-height: `m = rho pi (R2^2 - R1^2) h`, `I_zz = m (R1^2 + R2^2)/2`, `I_xx = I_yy = m (3 (R1^2 + R2^2) +
h^2)/12` (from `int r^2 dA = pi (R2^4 - R1^4)/2` and `int x^2 dA = int r^2 dA/2`). A regular N-gon of circumradius `R` with
`theta = 2 pi/N` is N triangles `(0, P, Q)` with `|P| = |Q| = R` at angle `theta`; a triangle with a vertex at the origin
has `int x x^T dA = (A/12) (2 P P^T + 2 Q Q^T + P Q^T + Q P^T)` (the degree-2 moments of a triangle, from the barycentric
integrals `int l_i l_j dA = A (1 + delta_ij)/12`), so its polar moment is `A R^2 (2 + cos theta)/6` with `A = R^2 sin
theta/2`. Hence `A_N(R) = (N/2) R^2 sin theta` and `J_N(R) = N R^4 sin theta (2 + cos theta)/12`; for `N >= 3` the N-fold
symmetry makes the in-plane tensor `J_N/2` times the identity. The prism of height `h` between the N-gons of `R1` and `R2`
(the same vertex angles): `m = rho h (A_N(R2) - A_N(R1))`, `I_zz = rho h (J_N(R2) - J_N(R1))`, `I_xx = I_yy = rho [h
(J_N(R2) - J_N(R1))/2 + (A_N(R2) - A_N(R1)) h^3/12]`. Check: at `N = 10^6` the polygon equals the cylinder to 6.6e-12
(mass) and 1.3e-11 (moments), the size of `theta^2/6`. With `R2 = 0.06`, `h = 0.025`, `rho = 7850`, `N = 48` the
relative deficit of the polygon against the cylinder is, solid (`R1 = 0`): mass 2.853e-3, `I_xx` 5.541e-3, `I_zz`
5.697e-3; hollow (`R1 = 0.02`): mass 2.853e-3, `I_xx` 5.556e-3, `I_zz` 5.697e-3.

**A3. Where the quadrature is exact.** The integrands are `rho`, `rho x_i` and `rho x_i x_j` times `det J` on the
reference element. Tet4 and a Tet10 whose mid-edge nodes are at the middles of straight edges: the map is affine, `det J`
constant, `x_i x_j` of total degree 2; the mass rules `tet_4` (degree 2) and `tet_14` (degree 5) integrate all three
exactly. Hex8 (any trilinear hexahedron): `x` is of degree at most 1 in each variable, each column of `J` of degree at
most 1 in the other two, `det J` at most 2 in each variable, `x_i x_j det J` at most 4 in each; `gauss_3` (degree 5 in
each) is exact. Hex20 with straight edges reproduces the trilinear map, likewise exact. A Tet10 with curved edges: `det J`
is of degree 3, `x_i det J` 5, `x_i x_j det J` 7: mass and centre exact, the inertia not; a curved Hex20 is not exact. So
on every mesh of the checks below (all straight-sided) the quadrature integrates the moments of the meshed solid exactly,
and the meshed solid is the box itself (K1, K2) or the prism between the inscribed regular 48-gons of the cylinder (K3,
K4, by the construction of D5). The difference from the cylinder (M1, M2) is the geometry only, A2's deficit.

**A4. Parallel-axis rule.** With `n` the unit axis, `o` a point on it, `c` the centre, `d = c - o`, and `I_c` the tensor
about the centre: `I_axis = n^T I_c n + m (|d|^2 - (d . n)^2)`, from `int rho |y_perp|^2` with `y = (x - c) + d` and
`int rho (x - c) = 0`.

## Design

**D1. The library (c1).** In `crates/rcfd-fem/src/mass.rs`, added after the existing code (no line of it changed):
`pub fn set_mass_properties(model: &SolidModel, set: &str) -> Result<MassProperties>` and
`impl MassProperties { pub fn inertia_about(&self, axis: Vec3, origin: Vec3) -> Result<f64> }`. The set is an element set
of the mesh (unknown: `FemError::UnknownSet`; empty: refused). Every element of the set must be of a solid kind (Tet4,
Tet10, Hex8, Hex20; a Beam2, Shell4 or Shell3 element is refused naming its kind and the element). The density of each
element is its material's (`material_indices`, `Material::density`); a density that is not finite and positive is refused
with `FemError::InvalidValue { key: "density" }` naming the material's element set. Pass 1, in the set's element order and
each element's point order with the element's own mass rule (`element_for(kind).mass_rule()`, `integration_points`):
`m = sum rho w`, `s = sum rho w x`, `c = s/m`. Pass 2, the same points: `I = sum rho w (|y|^2 1 - y y^T)` with `y = x - c`
(two passes so that the tensor about the centre is not the difference of two large numbers). `inertia_about` is A4 with
`n = axis/|axis|`; an axis that is zero or not finite, or an origin not finite, is refused. Serial, deterministic.

**D2. The solid case's request (c2).** An optional top-level table `[mass_properties]` of the solid case file, taken out
of the parsed file before the other tables (as `[nonlinear]` is, ADR 0867 D1) and checked against a schema of its own,
`mass_properties_schema()`: `sets` (element sets, required, at least one), `axis` (3 numbers, not zero; empty: none),
`origin` (3 lengths; empty: the origin), `file` (default `"mass_properties.json"`). `schema()`,
`intermediate_schema()` and `nonlinear_schema()` are not changed, so no schema digest or golden moves; the feature
catalogue and `list_features`, which walk those three, do not list the table (open question 2). The code is a new child
module `crates/rcfd-api/src/solid_case/mass_props.rs`; `solid_case.rs` gets exactly six set-up edits, each a hunk of
`git diff -U0 c49701be <head> -- crates/rcfd-api/src/solid_case.rs`: (e1) `mod mass_props;` and its `pub use` after the
`nl_transient` lines; (e2) the field `mass_properties: Option<Value>` of `SolidCase`; (e3) in `parse_toml_in`, the line
that splits the table off and the two lines `split_nonlinear(...)` and `let base = ...` made to read the file without it
(2 lines removed, the only lines removed); (e4) the check of the table's schema and keys, after the check of
`[nonlinear]`; (e5) the field in the struct literal; (e6) in `run_solid_case_any`, after `let t = ...`, one call that
writes the file when the table is given. A file without the table takes every line it took before.

**D3. The report (c2).** With the table, `run_solid_case_any` (the entry of `rcfd solid` and of the MCP solid tools)
computes, after the build and before the analysis, each named set's properties (`SolidCase::set_mass_properties(&setup,
set)`, the public method on which D4 also rests) and writes `<output dir>/<file>`: `{"format":
"rcfd-solid-mass-properties/1", "title", "sets": [{"set", "elements", "materials": [the case's material tables on the
set], "mass", "centre": [3], "inertia": [[3], [3], [3]] (about the centre), and with `axis` given "axis", "origin",
"inertia_about_axis"}]}`, pretty-printed by `serde_json`. A refusal (an unknown set, a missing density) is a diagnostic at
`mass_properties.sets` and the run stops before the analysis, with nothing written. The analysis then runs and writes its
files as before; the report of the analysis is not changed (its `outputs` member does not list the new file).

**D4. The missing density names the material (c7).** Before D1 is called, each material index used by the set's elements
is mapped to the case's material table by its element set (in the order `materials`, `orthotropic_materials`,
`viscoelastic_materials`, `creep_materials`, names ascending); a density that is not finite and positive is refused with
the message "the mass properties of element set '<set>' need a density: material '<table>.<name>' has none" (a list when
several).

**D5. The motion's inertia from a solid case (c3, c6).** A new module `crates/rcfd-api/src/inertia_from.rs` (one line
`pub mod inertia_from;` in `lib.rs`): `InertiaFrom { solid_case, set }`, `parse(value, key)` of the inline table (exactly
the keys `solid_case` and `set`, both non-empty strings; any other key refused at `<key>.<k>` naming the two), and
`resolve(case_dir, &InertiaFrom, axis, origin, key) -> Result<f64, Vec<Diagnostic>>`: the solid case file
`case_dir/solid_case` is loaded and built (`SolidCase::load`, `build`), the set's properties taken by D3's method and
returned as `inertia_about(axis, origin)`. A file that cannot be read or does not build is located at `<key>.solid_case`
with the file's own diagnostics in the message; a set refused (unknown, no density) at `<key>.set`. `key` is the dotted
path the caller gives (the check uses `motions.rotor.inertia_from`, the path of ADR 0941's data model). **No flow schema
key is added**: the flow case has no motion table with an axis and an origin today (`[motions]` is F-1069, todo), and
adding one, or putting `inertia_from` into `dynamic_mesh.six_dof`, is a question of scope (rule 6; open question 1). So
c3 is met by this item in the library only, and the item is partial by the decision rule (the expected outcome stated in
the size line).

**D6. Test meshes.** Boxes: `hex_box`, `tet_box` and `upgrade_to_tet10(tet_box)` of `rcfd_fem::builders`. Cylinders,
written in the test (element soup: each element its own nodes, which mass properties do not need joined): the solid
cylinder by an O-grid, a square of half-width `s = 0.025` with nodes `(s t_i, s t_j)`, `t_i = tan(-pi/4 + i theta)`, `i =
0..12`, and four blocks between its sides and the circle `R = 0.06`, the node of layer `l = 0..3` on the ray of angle `phi`
at `(1 - l/3) P_square + (l/3) R (cos phi, sin phi)`, the four blocks by exact quarter turns `(x, y) -> (-y, x)`; the
hollow cylinder by rings `r = R1 + k (R2 - R1)/3`, `k = 0..3`, at angles `j theta`, `j = 0..48`; `theta = 2 pi/48`; two
layers along z from 0 to `h = 0.025`; then every node shifted by `(0.01, -0.02, 0)`. Every quadrilateral of the plane is
convex and every hexahedron a prism over it, so its trilinear image is that prism, and the union of the cells is the
prism between the regular 48-gons of A2 (vertex angles `j theta`). Tet4: each prism split into two triangular prisms by
the diagonal from its first corner, each into the three tetrahedra `(a, b, c, a')`, `(b, c, a', b')`, `(c, a', b', c')`,
each turned positive by swapping two nodes when its signed volume is negative (the lateral faces are planar, so the split
tiles the prism). Tet10: `upgrade_to_tet10` of that Tet4 mesh (straight edges). Density 7850 kg/m^3 everywhere except K2.

**D7. Documentation.** `docs/solid-case-file.md` gains a section on `[mass_properties]` and the file it writes. The flow
case's page is not changed (no flow key, D5).

## Checks

Comparisons: mass relative, `|m - m*| <= limit m*`; centre `|c - c*| <= limit L`, `L` the shape's largest edge or
diameter; tensor `max_ij |I_ij - I*_ij| <= limit max_k I*_kk`; a moment about an axis relative. "Exact" rows are those of
A3: straight-sided meshes, compared with the closed form of the meshed solid. Test files: `crates/rcfd-fem/tests/set_mass_properties_f1068.rs`
(K, M, P, R3, R5) and `crates/rcfd-api/tests/set_inertia_f1068.rs` (S, I, R1, R2, R4).

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K1 | c1, c4 | the box of A1 (divisions 3 x 2 x 4) as Hex8, Tet4 and Tet10, set `all`: mass, centre and tensor against A1 (`k1_box_three_kinds`) | 1e-12 each, 3 of 3 kinds | the acceptance (1e-12 where exact, A3); tolerance table row "Same discrete problem by two routes" | 1e-13 | 10 | code verification |
| K2 | c1, c4 | Hex8 box `o = (0, 0, 0)`, `L = (0.4, 0.2, 0.5)`, divisions 4 x 2 x 4, element sets `lo` (centroid x below 0.2, density 7850) and `hi` (2700): set `all` against the two half boxes of A1 combined by A4; set `hi` against its half box alone (`k2_two_materials`) | 1e-12 each | as K1 | 1e-13 | 10 | code verification |
| K3 | c1, c4 | the solid cylinder of D6 as Hex8, Tet4 and Tet10 against the 48-gon prism of A2 (`R1 = 0`) (`k3_to_m2_cylinders`) | 1e-12 each, 3 of 3 kinds | as K1 | 1e-13 | 10 | code verification |
| K4 | c1, c4 | the hollow cylinder of D6 as Hex8, Tet4 and Tet10 against the 48-gon annulus prism of A2 (`R1 = 0.02`) (`k3_to_m2_cylinders`) | 1e-12 each, 3 of 3 kinds | as K1 | 1e-13 | 10 | code verification |
| M1 | c4 | the meshes of K3 against the solid cylinder of A2: mass, `I_xx`, `I_yy`, `I_zz` relative; centre and products as K1 (`k3_to_m2_cylinders`) | 8e-3 each moment and the mass; 1e-12 centre and products | the acceptance (a registered mesh limit); the 48-gon deficit of A2 | 2.9e-3 mass, 5.5e-3 and 5.7e-3 moments | 2.8 mass, 1.4 moments | solution verification |
| M2 | c4 | the meshes of K4 against the hollow cylinder of A2, as M1 (`k3_to_m2_cylinders`) | as M1 | as M1 | 2.9e-3 mass, 5.6e-3 and 5.7e-3 moments | 2.8 mass, 1.4 moments | solution verification |
| P1 | c5 | `inertia_about` (a) of the Hex8 solid cylinder about `z` through `(0.11, -0.02, 0)` against the direct quadrature of `int rho r_perp^2` about that axis, written in the test with `integration_points`, and against A2's `I_zz + m 0.1^2`; (b) of the Tet10 box of K1 about `(1, 2, 2)/3` through `(0.2, 0.1, -0.3)` against the direct quadrature and against A4 on A1's tensor (`p1_parallel_axis`) | 1e-12 relative, 4 of 4 | the acceptance (the parallel-axis shift to 1e-12) | 1e-13 | 10 | code verification |
| S1 | c2 | the solid case file of the hollow cylinder (box generator `hex8`, `origin = [0.02, 0.0, 0.0]`, `lengths = [0.04, 6.283185307179586, 0.025]`, `divisions = [3, 48, 2]`, `[mesh_map] kind = "polar"`, `[materials.steel]` density 7850, constraint `zmin` x y z, modal analysis of 2 modes, `[mass_properties] sets = ["all"]`, `axis = [0.0, 0.0, 1.0]`, `origin = [0.05, 0.0, 0.0]`) run by `run_solid_case_any` into a fresh folder: the written `mass_properties.json` against the 48-gon annulus prism of A2 (centred on the axis, `z` from 0 to 0.025) and its `inertia_about_axis` against `I_zz + m 0.05^2`; and its `mass`, `centre`, `inertia` equal in bits to `set_mass_properties` of the case's built model (`s1_report_of_the_hollow_cylinder_case`) | 1e-12 each; equal bits | the acceptance (c2, c4); as K1 | 1e-13; equal | 10; 1 | code verification |
| S2 | c2 | the box of A1 as solid case files with `element` `hex8`, `tet4` and `tet10` (`origin`, `lengths`, `divisions` of K1) and `[mass_properties] sets = ["all"]`: `SolidCase::set_mass_properties` of the built case against A1 (`s2_box_cases_report`) | 1e-12 each, 3 of 3 | as K1 | 1e-13 | 10 | code verification |
| I1 | c3, c6 | in a fresh folder holding S1's solid case as `rotor.toml`: `inertia_from::resolve(folder, parse({solid_case: "rotor.toml", set: "all"}), [0, 0, 1], [0.05, 0, 0], "motions.rotor.inertia_from")` against S1's `inertia_about_axis` read back from the written JSON (`i1_inertia_from_equals_the_report`) | 1e-12 relative | the acceptance (c6) | 0 (the same code) | 1 | code verification |
| R1 | c7 | S1's file with `[materials.steel]` without `density`: `run_solid_case_any` refused with a diagnostic at `mass_properties.sets` whose message contains `materials.steel` and `density`; no file written in the output folder (`r1_r2_density_refused_naming_the_material`) | as stated | the acceptance (c7) | as stated | 1 | code verification |
| R2 | c7 | `resolve` on that file: refused at `motions.rotor.inertia_from.set`, the message containing `materials.steel` and `density` (`r1_r2_density_refused_naming_the_material`) | as stated | the acceptance (c7) | as stated | 1 | code verification |
| R3 | c7 | library: K2's box with `hi` at density 0: `set_mass_properties` of `all` refused, `InvalidValue` with key `density` and the reason naming `hi`; of `lo` accepted and equal to K2's `lo` half (`r3_r5_library_refusals`) | as stated | the acceptance (c7) | as stated | 1 | code verification |
| R4 | c2, c3 | refusals, each a diagnostic at the stated path: (a) `sets = []` at `mass_properties.sets`; (b) `sets = ["nope"]` at `mass_properties.sets` naming `all`; (c) `axis = [0.0, 0.0, 0.0]` at `mass_properties.axis`; (d) the key `set` in `[mass_properties]` at `mass_properties.set`; (e) `inertia_from` with the key `sett` at `motions.rotor.inertia_from.sett` naming `solid_case` and `set`; (f) `solid_case = "missing.toml"` at `motions.rotor.inertia_from.solid_case`, naming `missing.toml`; (g) `set = "nope"` at `motions.rotor.inertia_from.set` naming `all` (`r4_refusals`) | 7 of 7 | D2, D5 | 7 of 7 | 1 | code verification |
| R5 | c1 | library: a mesh with a Beam2 element in the set refused naming `Beam2`; an unknown set refused (`UnknownSet`) (`r3_r5_library_refusals`) | 2 of 2 | D1 | 2 of 2 | 1 | code verification |
| D1 | c8 | unedited and passing on the head, `--release`, `--no-fail-fast`: `rcfd-fem` `--lib` and `sb_modal`; `rcfd-api` `--lib`, `solid_case_nonlinear_default_bits_f973`, `si_solid_case_default_bits`, `f616_superelement_case_default_bits`, `solid_case_reduction_keys_f889`, `solid_case_fan_blade_f593`, `solid_case_hyperelastic_f621`, `solid_node_set_selectors_f1028`, `solid_case_nl_transient_f1142`, `feature_registry_f1108` | 0 failed (ignored tests as on main) | rule 3; the acceptance (c8) | 0 failed | 1 | unchanged default output |
| D2 | c8 | `git diff --name-only c49701be <head>` lists only `crates/rcfd-fem/src/mass.rs`, `crates/rcfd-api/src/lib.rs`, `crates/rcfd-api/src/solid_case.rs`, `crates/rcfd-api/src/solid_case/mass_props.rs`, `crates/rcfd-api/src/inertia_from.rs`, the two test files, `crates/rcfd-fem/tests/set_mass_properties_f1068.mutation.patch`, `docs/solid-case-file.md`, this ADR and `docs/roadmap/proposals/1028-F-1068.json`; `git diff -U0 c49701be <head> -- crates/rcfd-api/src/solid_case.rs` has exactly 6 hunks (e1 to e6) and 2 removed lines; `mass.rs` and `lib.rs` 0 removed lines, `lib.rs` 1 hunk | as stated | the brief (owned files, small separate edits) | as stated | 1 | unchanged default output |
| B1 | c8 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass, file unedited | rule 3 | pass | 1 | unchanged default output |

Negative controls, asserted in their tests: **NC1** (K1) the comparator of K1 on the Hex8 box with one interior node moved
by 1e-6 m along x reports a difference above 1e-12 in the centre or the tensor; **NC2** (K3) the Hex8 solid cylinder
against A2's prism with `N = 47` differs by more than 1e-12 in mass.

Rule 7 besides: `python scripts/fmt_check.py rcfd-fem rcfd-api` (the form of `cargo fmt -p <crate> -- --check` that runs on
Windows for rcfd-fem's many test files), `cargo clippy --release -p rcfd-fem -p rcfd-api --all-targets -- -D warnings`,
`cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check --start 1145
docs/roadmap/proposals/1028-F-1068.json` and `python scripts/process_report.py --check`. Each registered run is made once.

## Negative controls and mutations (rule 16)

| Id | Mutation | Reached by | Expected to be caught by |
|---|---|---|---|
| MU1 | D1 integrates with the stiffness rule instead of the mass rule (Tet4 `tet_1`, degree 1) | K1 Tet4, K3, K4 Tet4 | K1 (Tet4 tensor) |
| MU2 | `inertia_about` drops the shift `m (d . d - (d . n)^2)` | P1, S1, I1 | P1, S1 |
| MU3 | every element takes the density of the set's first element | K2 (`all`) | K2 |
| MU4 | pass 2 takes `y = x` (the tensor about the origin) | every K row (offset shapes) | K1, K3, K4 |
| MU5 | D4's check removed (the library's refusal of D1 is then the message, naming the element set) | R1, R2 | R1, R2 |
| MU6 | `resolve` reads `solid_case` against the current folder, not the case folder | I1 | I1 |
| MU7 | e6's call removed (no file written) | S1 | S1 |

MU2 is committed as `crates/rcfd-fem/tests/set_mass_properties_f1068.mutation.patch`, made with `git diff`, its first
line `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test set_mass_properties_f1068
p1_parallel_axis`. Each mutation is compiled and run once on a scratch copy (`git archive` of the head) with its own
target folder under the scratch folder; a mutation that does not compile is not a run.

## Decision rule

Done for F-1068 if every clause holds in its registered run with no amendment (K1 to K4, M1, M2, P1, S1, S2, I1, R1 to
R5, D1, D2 and B1 met, and c3 met in a flow case), the defaults are bit-identical (D1, D2, B1) and each mutation MU1 to
MU7 is caught by a registered check; partial otherwise. Clause c3 is met in the library only (D5: no flow case key, open
question 1), so the expected outcome is partial. A mutation that does not compile, or a run not made, makes the item
partial.

## Not covered

A flow case key (open question 1). Curved Tet10 and Hex20 (A3: the inertia is not integrated exactly; no check). Beam2,
Shell4 and Shell3 sets (refused). Node sets (the request takes element sets: mass belongs to elements). The analysis
report's `outputs` member does not list the new file, and `list_features` does not list the table (open question 2). The
MO001 and MO103 diagnostics of ADR 0941 (F-1077).

## Open questions for the maintainer

1. **Where the flow case takes `inertia_from`.** The flow case has no motion with an axis and an origin to give it to:
   ADR 0941's `[motions.<name>]` is F-1069 (todo); the only flow motion with an inertia is `dynamic_mesh.six_dof` (mass,
   tensor about the centre, a hinge axis through a pivot). (a) F-1069 adds `inertia_from` to `[motions.<name>]` with its
   table, calling this item's `inertia_from::parse` and `resolve` with the key `motions.<name>.inertia_from`
   (recommended: one schema edit for the table, the data model of ADR 0941 as written); (b) this item adds a minimal
   `[motions.<name>]` table now (axis, origin, inertia_from), which F-1069 then extends; (c) `dynamic_mesh.six_dof` gains
   `inertia_from`, filling `mass`, `inertia` (six components) and `position` from the set. Not taken: it changes the
   scope of this item and the flow schema (rule 6).
2. **`[mass_properties]` in the feature catalogue.** The table has its own schema so that no schema digest moves; the
   feature catalogue and `list_features` walk the three existing solid schemas and so do not list it. (a) Add the
   table's schema to the walked list in a later commit with the maintainer's word on the inventory change (recommended);
   (b) leave it out of the inventory; (c) move the table into `intermediate_schema()`, an additive golden edit of the
   solid schema digests.

## Amendment 1: NC1 moves a boundary node (2026-12-05)

Written after the registered run of `k1_box_three_kinds` (code commit b20c3d50c), before any run of what it registers.
In that run K1 itself met its limit in all three kinds (largest error 8.1e-15), but the negative control NC1 failed: an
interior node of the Hex8 box moved by 1e-6 m changed the errors only at the level of rounding (mass 5.9e-15, centre
2.8e-15, tensor 1.5e-15), so the test failed on its NC1 assertion. The cause is the set-up, not the code: moving an
interior node only re-parametrises the same box (the trilinear cells still tile it exactly, A3), so the meshed solid and its
moments do not change; NC1 as registered could not see anything. The test `k1_box_three_kinds` stays in the file as an
ignored record, unchanged but for its `#[ignore]` line. **NC1'**: the same comparator on the Hex8 box with the node at the
corner `o + L` (a node of the boundary, shared by one cell) moved by 1e-6 m along +x, which changes the solid; expected:
an error above 1e-12 in the centre or the tensor. It is asserted, with K1 again unchanged (same meshes, same limits), in
the new test `k1_box_three_kinds_nc1_corrected` of the same file, run once. K1's limits, meshes and every other check are
unchanged; no other check is run again. By the decision rule the item is partial whatever follows (an amendment).
