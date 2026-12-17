# ADR 1223: Candidate E3 of ADR 1220 registration: an axisymmetric valve-port mesh generator (revolved sector with a rotationally cyclic pair)

Status: REGISTERED 2026-12-16, written before any code of candidate E3 of ADR 1220 and before any run of its checks.

Brief: `docs/adr/briefs/engine-e3-axisymmetric-valve-mesh.md`. Rules: `docs/process/agent-rules.md`, version 6. Model:
Claude Opus 5.5 (`claude-opus-5-5`). Branch `engine-e3-axisymmetric-valve-mesh`, base B = fb0aead18 (the brief's
commit; it contains origin/main 5e699d995). Scratch folder: `E:/projects/cfd/w49i-work/engine-e3-axisymmetric-valve-mesh-scratch`
(S). The item has no F-number yet; it is cited as "candidate E3 of ADR 1220" until the lead gives one.

The maintainer said on 2026-12-16 "yes, start the three stage-1 engine items" (E1, E2, E3 of ADR 1220). That starts the
work. It answers none of ADR 1220's open questions, and this registration takes none of them.

The acceptance (ADR 1220, the brief's section "What the scoping record decided"), in clauses:

- (a1) a library generator of an axisymmetric poppet valve in a pipe and cylinder (inlet pipe, seat, valve head and stem,
  cylinder) at a given lift, built by revolving a quadrilateral base (the stem keeps the base off the axis) through a
  sector with a rotationally cyclic pair;
- (a2) its volume equals the analytic volume of the revolved region to 1e-10 relative at three lifts;
- (a3) its largest non-orthogonality is at most 70 deg (the ADR 0112 limit);
- (a4) its patches are named (inlet, outlet, valve, seat, stem, walls, the cyclic pair);
- (a5) a lift outside the valid range is refused with a located error.

## What was read

- `AGENTS.md`, `docs/process/agent-rules.md` (version 6) and the brief, in full, before any other work.
- `docs/adr/1220-engine-milestone-scoping-record.md` in full: E3 in stage 1, "Long pole A" option (d) (E16 replaces
  meshes built by this generator), and point 7 of "Where done blocks do not compose" (a swept mesh works only for
  axisymmetric shapes).
- `crates/rcfd-mesh/src/sweep.rs` in full (B): `BaseMesh`, `EdgeGroup`, `BaseMesh::check` (every boundary edge in exactly
  one group, lines 47 to 91), `sweep` with `Path::Revolve` (lines 383 to 500): stations at `angle * t[k]` by the
  Rodrigues rotation `rotate` (lines 370 to 379), a base point within `1e-9 * size` of the axis is refused (lines 412 to
  422), the bottom and top patches are walls named by `SweepSpec`, a revolution of `|angle| >= 2 pi - 1e-12` is closed
  with no bottom or top patch (line 390).
- `crates/rcfd-mesh/src/gen.rs`, `annulus_3d_sector` (lines 685 to 755, B): the precedent of ADR 0116 for a sector, with
  `theta_min` / `theta_max` made a rotationally cyclic pair by `Mesh::set_periodic_rotation(.., [0,0,0], [0,0,1], angle)`.
- `crates/rcfd-mesh/src/mesh.rs`: `PatchKind` (lines 10 to 25), `set_periodic`, `set_periodic_rotation` (lines 692 to 727),
  `total_volume` (line 658).
- `crates/rcfd-mesh/src/quality.rs`, `compute_metrics` (lines 173 to 245): the non-orthogonality of an internal face is the
  angle between the face normal and the centre-to-centre vector; of a boundary face (cyclic faces included), between
  the normal and the vector from the owner centre to the face centre.
- `docs/adr/0112-wave44b-cylindrical-interface-preflight-sizing-case-tree.md`, sections on the limit: "70 deg: the
  smallest angle at which a run diverged in ADR 0109 (72.7 deg) rounded down to the next multiple of 10 below it" (line
  82), and P1, which measures the angle with `quality::compute_metrics` (line 103).
- `docs/adr/0116-wave45b-revolution-walled-sector-generator.md`, lines 1 to 180 (the sector's patches, its cyclic seams).
- `docs/process/tolerances.md` in full (rows cited in the table of checks).
- `crates/rcfd-fv/src/pressure.rs` lines 40 to 62 (B), read only, for the side-plane question below.
- The base gate run 49802544622 (below), its artifacts downloaded to S/base and its `times.tsv` and `times_hooks.tsv`
  read for every outcome other than `ok` and `ignored`.

No published source beyond first principles is used: the volume and angle closed forms are derived below. No reference
value is added to `docs/reference-data.d/`. No data file is fetched.

## Design

### The region (meridional half-plane, r >= 0, z along the axis)

Inputs (SI, all finite): radii `r_axis < r_stem < r_port < r_valve < r_cyl` (all > 0), lengths `l_in` (inlet pipe),
`t_head` (valve head thickness), `l_cyl` (cylinder, below the head plane), the `lift`, the sector `angle` in (0, 2 pi],
the layer count `n_theta >= 1`, cell counts `nr[4]` (radial, per band between successive radii) and `nz[4]` (axial: below
the head, head thickness, gap, pipe), each >= 1. The geometry is that of ADR 1220's question 1 option (a) in shape only:
a poppet valve in a sudden expansion. Its dimensions are inputs, since E1 (ADR 1221) is not merged.

Levels: r = `r_axis, r_stem, r_port, r_valve, r_cyl`; z = `-l_cyl, -(lift + t_head), -lift, 0, l_in`. They cut the
half-plane into 4 x 4 blocks; block (band bz, column br) is fluid by this table (rows bz = 0 below the head, 1 the head,
2 the gap, 3 the pipe; columns br = 0 axis core to stem radius, 1 stem to port, 2 port to valve, 3 valve to cylinder):

| bz \ br | 0 | 1 | 2 | 3 |
| --- | --- | --- | --- | --- |
| 3 pipe, z in [0, l_in] | stem | fluid | wall | wall |
| 2 gap, z in [-lift, 0] | stem | fluid | fluid | fluid |
| 1 head, z in [-lift - t_head, -lift] | head | head | head | fluid |
| 0 below, z in [-l_cyl, -lift - t_head] | fluid | fluid | fluid | fluid |

Each fluid block is meshed by a uniform tensor grid of `nr[br] x nz[bz]` quadrilaterals, conforming across blocks, in
the plane y = 0 (point (r, 0, z)). Points not used by a fluid quad are dropped. The base is revolved by `sweep` with
`Path::Revolve { origin: [0,0,0], axis: [0,0,1], angle }`, `n_theta` uniform layers.

Patches, by the side of a fluid block that borders a non-fluid block or the edge of the half-plane region:

| Patch | Kind | Where |
| --- | --- | --- |
| `inlet` | Inlet | z = l_in, r in [r_stem, r_port] |
| `outlet` | Outlet | z = -l_cyl, r in [r_axis, r_cyl] |
| `seat` | Wall | z = 0, r in [r_port, r_valve] (the annulus the head closes against) |
| `valve` | Wall | head top z = -lift, r in [r_stem, r_valve]; head side r = r_valve; head bottom z = -lift - t_head, r in [r_axis, r_valve] |
| `stem` | Wall | r = r_stem, z in [-lift, l_in] |
| `walls` | Wall | head plane z = 0, r in [r_valve, r_cyl]; pipe wall r = r_port; cylinder wall r = r_cyl |
| `axis` | Symmetry | r = r_axis, z in [-l_cyl, -lift - t_head] |
| `theta_min`, `theta_max` | Cyclic | the sweep's start and end planes, a rotationally cyclic pair by `set_periodic_rotation("theta_min", "theta_max", [0,0,0], [0,0,1], angle)` as `annulus_3d_sector` does; for `angle = 2 pi` the revolution closes and the pair does not exist |

The `axis` patch is a design consequence, not in the acceptance's list: below the head nothing keeps the base off the
axis (the stem ends at the head), and `sweep` refuses a base on the axis. The region r < r_axis below the head is left
out and its boundary is a patch of its own. Taken on the maintainer's standing instruction of 2026-11-11 (take the
recommendation); listed again as open question 1. With a small `r_axis` the excluded volume is a fraction
`r_axis^2 / r_cyl^2` of the cylinder (8e-4 on the test geometry).

Valid lift: `0 < lift < l_cyl - t_head` (a zero lift is a closed valve with no gap block; at the upper end the head would
reach the outlet). A lift outside it, or not finite, is refused with `Error::Mesh` whose message names the function
`valve_axisym`, the parameter `lift`, its value and the valid range. Other inputs out of range are refused in the same
way, naming the parameter.

Public signature (new, opt-in, nothing existing calls it): `rcfd_mesh::valve_axisym::{ValveAxisym, valve_axisym}`, a plain
struct of the inputs above and `pub fn valve_axisym(v: &ValveAxisym) -> Result<Mesh>`. One line `pub mod valve_axisym;`
is added to `crates/rcfd-mesh/src/lib.rs`.

### The analytic volume (first principles)

Every base quad is a rectangle [a, b] x [z0, z1] in the plane y = 0. One layer of the sweep turns it by x = angle /
n_theta. With c = cos x, s = sin x, the hexahedron has the base quad, its image turned by x, and four lateral faces. A
lateral face joins (r, 0, z) to (r c, r s, z) along both of its base edge's ends; both joining vectors are multiples of
(c - 1, s, 0), so the face is a planar trapezoid, and the cell is a polyhedron with planar faces. It is the image of the
quad x [0, 1] under Phi(r, z, t) = (r (1 + t (c - 1)), r t s, z), whose Jacobian determinant is r s (expand along the z
row: (1 + t (c - 1)) r s - t s r (c - 1) = r s). So the cell volume is s times the integral of r over the quad, and the
mesh volume is

    V_chord = n_theta * sin(angle / n_theta) * Q,   Q = sum over fluid blocks of (b^2 - a^2) / 2 * (z1 - z0),

which the test writes out as the closed form of the region (not from the mesh's quads):

    Q = (r_port^2 - r_stem^2)/2 * l_in + (r_cyl^2 - r_stem^2)/2 * lift + (r_cyl^2 - r_valve^2)/2 * t_head
        + (r_cyl^2 - r_axis^2)/2 * (l_cyl - lift - t_head).

The volume of the curved revolved region is Pappus's `angle * Q`. The mesh's faces are chords, so V_chord / (angle Q) =
sin x / x exactly: the "analytic volume of the revolved region" of clause (a2) is read as the volume of the region
revolved with chord faces, which is what a hexahedral sweep can represent. Its difference from the curved volume is a
negative control (N1), as in ADR 0116's `annulus_3d_sector_n2_curved_reference_misses`.

### Patch areas (first principles)

A boundary edge at constant z from r = a to b sweeps a trapezoid of area n_theta * s * (b^2 - a^2) / 2 (Phi at fixed z,
density r s). An edge at constant r = R of height h sweeps n_theta rectangles of width 2 R sin(x / 2) and height h, area
n_theta * 2 R sin(x / 2) * h. Each of `theta_min`, `theta_max` has the area A of the fluid region in the half-plane
(sum over fluid blocks of (b - a)(z1 - z0)).

### The non-orthogonality (first principles)

By the symmetry of each cell about its mid-plane theta = x/2 (within the layer), and by the tensor grid, the angle is
zero (to round-off) on every face at constant r or constant z, internal or boundary, and on every internal face between
layers (both centres at the same radius on either side of the face plane). The only non-zero angles are on the faces of
`theta_min` and `theta_max`. Of Phi, the cell centre is at (rho (1 + c)/2, rho s/2, z_m) in the layer's own frame, with
rho = (2/3)(b^3 - a^3)/(b^2 - a^2); the face centre of the start face is ((a + b)/2, 0, z_m). So

    angle = atan( |(a + b)/2 - rho (1 + c)/2| / (rho s / 2) ),

largest at the innermost radial cell, and independent of z and of the lift. On the test geometry with angle = 5 deg,
n_theta = 1, the innermost cell [1, 2.5] mm gives 52.006 deg (S/prereg.py, run before this registration; the next cell
gives 19.6 deg). The angle rises with b / a: on a 5 deg layer it reaches 70 deg where `r_axis / h` (h the width of the
first radial cell) falls to about 0.27 (prereg.py: 0.3 gives 68.96 deg, 0.2 gives 73.10 deg). The generator does not
refuse such a mesh; E4 sizes `r_axis` and `nr[0]` with this formula. A full revolution has no `theta_*` faces, so its
largest angle is round-off.

### The side planes and E4 (asked by the lead)

The sector's sides are a rotationally cyclic pair, not symmetry planes. The side condition E4's solver run needs is
the rotationally periodic coupling (`Patch::rotation`, as ADR 0116's sector uses through MRF `cyclic_seams`); the
`pressure_bc` limit of `crates/rcfd-fv/src/pressure.rs` (a Symmetry face is held only when its normal is along a
coordinate axis; ADR 1193 on its branch) does not touch cyclic faces. The mesh also works as a full revolution
(`angle = 2 pi`, closed, no side planes; check V2). If E4 instead turns the sides into symmetry planes, they are oblique
and need ADR 1194's opt-in fix (unmerged). The `axis` patch is a cylinder of radial normals, oblique on every face, so a
Symmetry condition there has the same need; a slip or no-slip wall condition there does not. This work does not edit
`pressure.rs`.

## Table of checks

Test file `crates/rcfd-mesh/tests/valve_axisym_e3.rs` (T). Test geometry G (mm): r_axis 1, r_stem 4, r_port 17, r_valve
20, r_cyl 35, l_in 100, t_head 5, l_cyl 150; nr = [2, 6, 3, 10], nz = [30, 3, 6, 20]. Sector S5: angle 5 deg, n_theta 1.
Lifts L = 2, 6 and 10 mm. Full revolution F24: angle 2 pi, n_theta 24, lift 6 mm. Relative error |m - e| / |e|.

| Id | Check (test in T) | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| V1 | (a1, a2) `v1_volume_equals_the_chord_revolved_volume_at_three_lifts`: on G, S5 at L = 2, 6, 10 mm, `total_volume` against n_theta sin(angle/n_theta) Q; every cell a hexahedron (8 points, 6 faces), cell count = base quads x n_theta, `min cell volume > 0` | relative error <= 1e-10 at each lift | acceptance of the parent item (ADR 1220, E3: "1e-10 relative at three lifts") | about 1e-14 (round-off of about 900 cell sums) | about 1e4 | code verification |
| V2 | `v2_full_revolution_volume_and_no_cyclic_pair`: F24 on G, volume against 24 sin(15 deg) Q; no `theta_min` / `theta_max` patch | relative error <= 1e-10 | as V1 (the same clause on the closed revolution) | about 1e-14 | about 1e4 | code verification |
| A1 | (a3) `n1_largest_non_orthogonality_is_at_most_70_deg_and_equals_its_closed_form`: max of `quality::compute_metrics(m).non_orthogonality` on G, S5 at the three lifts | <= 70 deg | acceptance of the parent item (ADR 1220, E3), the limit of ADR 0112 (line 82) | 52.006 deg | 1.35 | code verification |
| A2 | the same test: that maximum against the closed form atan(...) of the innermost cell | relative error <= 1e-9 | tolerances.md, row "Agreement with a closed form" (exact for the discrete problem: 1e-9) | about 1e-13 | about 1e4 | code verification |
| A3 | the same test on F24: max non-orthogonality | <= 1e-6 deg | tolerances.md, row "Agreement with a closed form" (the closed form is 0; 1e-6 deg is 1.7e-8 rad, within the row's 1e-6 to 1e-9 range in radians) | about 1e-12 deg | about 1e6 | code verification |
| P1 | (a4) `p1_patches_are_named_placed_and_the_sides_are_a_rotational_cyclic_pair`: on G, S5 at L = 6 mm, the set of patch names is exactly {inlet, outlet, valve, seat, stem, walls, axis, theta_min, theta_max}; kinds as the patch table; `theta_min` and `theta_max` Cyclic, partners of each other, `theta_min.rotation` = (origin 0, axis +z, angle 5 deg) | exact (names, kinds, partners); rotation angle and axis to 1e-12 absolute | tolerances.md, row "Same discrete problem by two routes" (1e-12 where only rounding separates) | exact; 0 | exact | code verification |
| P2 | the same test: the area of each of the nine patches against its closed form (section "Patch areas") | relative error <= 1e-10 | as V1 (the acceptance's 1e-10 for the geometry of the same sweep) | about 1e-14 | about 1e4 | code verification |
| R1 | (a5) `r1_a_lift_outside_the_valid_range_is_refused_with_a_located_error`: on G, S5, lift = 0, -1 mm, l_cyl - t_head (145 mm), 200 mm, NaN and +inf each give `Err`, and the message contains `valve_axisym`, `lift` and the bounds `0` and `0.145`; lift = 1e-6 and 144.999 mm build | every one as stated | acceptance of the parent item (ADR 1220, E3: "refused with a located error") | as stated | exact | code verification |
| R2 | the same test: r_stem = r_port, nr[2] = 0, angle = 0, angle = 7 (> 2 pi), n_theta = 0 each give `Err` naming the parameter | every one as stated | as R1 (the same refusal rule for the other inputs) | as stated | exact | code verification |
| N1 | negative control `c1_negative_control_the_curved_pappus_volume_misses_the_limit`: on G, S5 at L = 6 mm, `total_volume` against Pappus's angle Q | relative difference > 1e-10 (V1's limit, the other way round); predicted 1 - sin x / x = 1.2688e-3 within 1e-9 relative | tolerances.md, sentence under the table ("A negative control states its limit the other way round"); the prediction by the row "Agreement with a closed form" | 1.2688e-3 | 1.3e7 | code verification |
| D1 | defaults bit-identical: `git diff --stat B..head` touches only the files the brief gives this work, and `crates/rcfd-mesh/src/lib.rs` gains one line `pub mod valve_axisym;` and changes no other; nothing existing calls the module (`git grep valve_axisym` outside the new files and this ADR is that one line) | exact | rule 3 | exact | exact | unchanged default output |
| G1 | the registered run: one full gate on GitHub on the final head (below) | every test of T is in its test log as `ok`, and its set of failed tests holds no test that is not failed in the base run 49802544622 | the brief, section Task, step 4 | met | exact | unchanged default output |

The base run of G1: the latest completed Windows gate of main at or before B is run 49802544622 (scheduled,
2026-12-16 13:00 UTC, at c7260ba40, an ancestor of B; no gate of a later main commit exists in `gh run list --workflow
gate.yml`). Its failed tests (every row of its `times.tsv` and `times_hooks.tsv` whose outcome is not `ok` or `ignored`):
`feature_registry_f1112::z3c_solid_files_accepted_and_no_violation`,
`feature_registry_f1113::z3c_solid_files_accepted_and_no_violation`,
`rcfd_workspace::view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`,
`sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`,
`write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially`.
The gate is dispatched as `git push origin HEAD:refs/heads/gate/engine-e3-axisymmetric-valve-mesh`, then `gh workflow
run gate.yml --ref gate/engine-e3-axisymmetric-valve-mesh -f os=windows-latest -f shards=4`; the branch is deleted from
origin after its run is read.

## Mutations (rule 16)

Each is made on a scratch copy of the final head under S and run against the one test named; "caught" means that test
fails.

- M1 (committed as `crates/rcfd-mesh/tests/valve_axisym_e3.mutation.patch`): the head-bottom level `-(lift + t_head)`
  becomes `-(lift + 0.5 * t_head)`. Expected to be caught by `v1_volume_equals_the_chord_revolved_volume_at_three_lifts`.
  The patch's first line is `# expect-fail: cargo test -p rcfd-mesh --release --test valve_axisym_e3 v1_volume_equals_the_chord_revolved_volume_at_three_lifts`.
- M2: the seat side is named `walls`. Expected caught by P1/P2's test.
- M3: the lower bound of the lift check is dropped (`lift > 0` not tested). Expected caught by R1's test.
- M4: the `set_periodic_rotation` call is left out. Expected caught by P1's test.

## Local runs (rule 7, the brief's step 3)

Release profile, one at a time, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR=S/target`, after checking the free commit memory
is at least 12 GB: `cargo check -p rcfd-mesh`, `cargo test -p rcfd-mesh --release --test valve_axisym_e3`, `cargo test
-p rcfd-mesh --release --lib valve_axisym` (the module has no unit tests of its own; this shows the lib still builds),
`cargo fmt -p rcfd-mesh --check`, `cargo clippy -p rcfd-mesh --all-targets -- -D warnings`, the four mutations, and
`python scripts/process_report.py --check`. No shared solver file is touched, so `baseline_hashes` is left to the gate.

Size (agent): done; 0; 0; 1; 140000

## Decision rule

Done if every clause (a1 to a5) holds in the registered run (V1, V2, A1 to A3, P1, P2, R1, R2 and N1 pass, G1 met)
with no amendment, the defaults are bit-identical (D1) and each mutation is caught; partial otherwise. Todo if the
generator cannot be built at all.

## What is not covered

- A conical seat (a seat angle): the seat is the flat annulus z = 0, r in [r_port, r_valve], and the head is a flat disc.
  Every base quad is a rectangle. A seat angle and a rounded head need non-rectangular blocks; proposed as a follow-up.
- Grading: cells are uniform in each block; no wall clustering. E4's boundary-layer resolution may need it.
- The dimensions of the Thobois/Graftieaux valve (E1, ADR 1221, not merged); the test geometry G is illustrative.
- The case tree (E5), a moving valve (E16), any flow solution (E4).
- The curved (Pappus) volume: the mesh is chord-faced by construction (N1 shows the difference).
- The region r < r_axis below the head (question 1).

## Open questions for the maintainer

1. The axis below the valve head. The sweep refuses a base on the axis, and the stem ends at the head. Options: (a) a
   core r < r_axis below the head left out, its boundary a patch `axis` (kind Symmetry; E4 picks its condition); (b) the
   stem continued as a rod through the cylinder to the outlet (the patch `stem`, no new name, but a solid in the flow);
   (c) degenerate prism cells on the axis (a change to `sweep`, which another item owns). Recommended and taken on the
   maintainer's standing instruction of 2026-11-11 (take the recommendation): (a), with `r_axis` an input.

## Addendum 1: local results (2026-12-16)

Commits: 8d5229a80 (this registration, alone), 0f2ac8128 (generator and tests), 9ab1df417 (the committed mutation M1).
No amendment. Local runs at 9ab1df417, release, `CARGO_BUILD_JOBS=2`, own target folder under S, free commit memory
33.8 GB before the first build. `cargo test -p rcfd-mesh --release --test valve_axisym_e3`: 6 passed, 0 failed.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| V1 | <= 1e-10 relative at lifts 2, 6, 10 mm | 3.91e-15, 1.86e-15, 2.79e-15; every cell a hexahedron; cell count as predicted; volumes positive | met |
| V2 | <= 1e-10 relative; no `theta_*` patch | 5.90e-14; none | met |
| A1 | <= 70 deg | 52.006241013723 deg at each lift | met |
| A2 | <= 1e-9 relative to the closed form | 5.33e-15, 2.73e-15, 3.28e-15 | met |
| A3 | <= 1e-6 deg | 9.93e-12 deg | met |
| P1 | names, kinds, partners exact; rotation to 1e-12 | as registered | met |
| P2 | <= 1e-10 relative, nine patches | largest 4.55e-15 (`theta_min`) | met |
| R1 | six lifts refused with `valve_axisym`, `lift`, `0 < lift`, `0.145`; two accepted | all as stated | met |
| R2 | five refusals naming the parameter | all as stated | met |
| N1 | relative difference > 1e-10; equals 1 - sin x / x to 1e-9 | 1.268756e-3, predicted 1.268756e-3 | met |
| D1 | only the brief's files; `lib.rs` one line; no caller | `git diff --stat fb0aead18..9ab1df417`: 5 files, 736 insertions, 0 deletions, all owned; `lib.rs` `+pub mod valve_axisym;` only; `git grep valve_axisym` outside the new files and the ADRs: that line only | met |
| G1 | the registered gate run | pending; recorded in addendum 2 | pending |

Mutations, each on a `git archive` copy of 9ab1df417 under S, against its one test: M1 (head bottom at half
thickness) caught by `v1_volume_equals_the_chord_revolved_volume_at_three_lifts`; M2 (seat named `walls`) caught by
`p1_patches_are_named_placed_and_the_sides_are_a_rotational_cyclic_pair` (patch names); M3 (lower lift bound dropped)
caught by `r1_a_lift_outside_the_valid_range_is_refused_with_a_located_error` (message); M4 (no cyclic pair) caught by
`p1_patches_are_named_placed_and_the_sides_are_a_rotational_cyclic_pair` (kind). The unmutated copy passed 6 of 6.

`cargo fmt -p rcfd-mesh --check`: clean. `cargo clippy -p rcfd-mesh --all-targets -- -D warnings`: clean. `cargo test -p
rcfd-mesh --release --lib valve_axisym`: builds, 0 tests selected (the module has no unit tests). `baseline_hashes` was
not run locally (no shared solver file touched); the gate runs it.

Size (actual): done if G1 is met; 0; 0; 1; about 150000.

## For the lead: roadmap entries

> Status proposed for candidate E3 of ADR 1220: done if G1 of ADR 1223 is met (addendum 2), partial otherwise.

> Note: ADR 1223, 2026-12-16, done by the registered rule if the gate is met: `rcfd_mesh::valve_axisym` revolves a poppet valve in a pipe and cylinder into a sector with a rotationally cyclic pair or a full revolution; volume to 4e-15 of the chord-revolved closed form at three lifts, largest non-orthogonality 52.0 deg (closed form), nine named patches, lifts outside (0, l_cyl - t_head) refused.

> Follow-up: "Conical seat, rounded head and wall grading in the axisymmetric valve generator", deps candidate E3 of ADR 1220; acceptance: volume against the chord-revolved closed form of the new region to 1e-10 relative at three lifts and seat angles 30 and 45 deg, largest non-orthogonality at most 70 deg (ADR 0112).

The proposal file `docs/roadmap/proposals/1223-F-<n>.json` waits for the item's F-number (the brief).

## Addendum 2: the registered run and the decision (2026-12-17)

G1: full gate run 49915707876, Windows, 4 shards, on 2499905e7 (the head of addendum 1, which holds the code of
9ab1df417 unchanged), conclusion success; artifacts read under S/gate. Its `times.tsv` and `times_hooks.tsv` hold no
row whose outcome is other than `ok` or `ignored`, so its failed set is empty, a subset of the base run 49802544622's
five. The six tests of `valve_axisym_e3` are each `ok` (0.02 to 0.24 s). `baseline_hashes` rows ran `ok` or stayed
ignored as before. The branch `gate/engine-e3-axisymmetric-valve-mesh` was deleted from origin after the run was read.
G1: met.

Decision by the registered rule: **done**. Every clause (a1 to a5) holds in the registered run with no amendment, the
defaults are bit-identical (D1), and the four mutations were caught.

### The Thobois dimensions of ADR 1221 against the generator's inputs

ADR 1221 (branch `engine-e1-valve-flow-reference-reading`, head 546576b08, its table "Symbol (AX)") gives the drawing of
arXiv 2503.14977 Fig. 6. No code is changed for it. Against `ValveAxisym`:

| Input | Filled by | State |
| --- | --- | --- |
| `r_valve` | D_v / 2 = 20 mm (stated) | filled |
| `r_cyl` | D_p / 2 = 60 mm (stated) | filled |
| `l_cyl` | L_p = 500 mm (stated), if L_p is measured from the cylinder head plane | filled, with that reading |
| `l_in` | L_e = 104 mm (stated) | filled |
| `r_port` | 17 mm only from reading D_e = 9 mm as the gap beside the 16 mm guide (drawing, not stated); it is also the inner-seat radius, which ADR 1221 did not locate | open for E4 |
| `r_stem` | the generator has one stem radius from the head to the inlet; the drawing has a guide of D_g 16 mm over L_g 92 mm and then a stem of about 9 mm (a reading of R_ge) | open for E4, and not representable as two radii |
| `lift` | not located; L_vh = 10 mm places the head against the pipe's end, which equals `lift` only for a flat head on a flat seat | open for E4 (its brief: a stated assumption, two or more lifts) |
| `t_head` | not in ADR 1221's table | open for E4 |
| seat and head shape | the drawing has a conical seat face (beta_vh 44.75 deg) and a stem fillet (R_vs 14.5 mm); the generator builds a flat seat and a flat disc head | not representable; the follow-up of addendum 1 (conical seat, rounded head) |
| `r_axis`, `angle`, `n_theta`, `nr`, `nz` | modelling choices; `r_axis` and `nr[0]` sized by the non-orthogonality formula of the Design section | E4's registration |

So four inputs are filled from stated dimensions. The others stay open, and the seat cone, the fillet and the
guide-then-stem step need the follow-up before the mesh is the Thobois shape rather than a flat-seat stand-in for it.
