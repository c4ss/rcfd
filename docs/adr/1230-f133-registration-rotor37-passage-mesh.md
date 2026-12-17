# ADR 1230: F-133 registration: a structured passage mesh of NASA Rotor 37 from its published manufacturing sections

Status: **REGISTERED 2026-12-16, written before any code of F-133 and before any run of its checks.** Before this text no
file of the repository was written, compiled or run for this work. What was done beforehand, in the scratch folder only,
is listed under "What was read" and "Arithmetic done beforehand". Results go in the addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the lead's brief given in
the agent's prompt on 2026-12-16 (no file under `docs/adr/briefs/`) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f133-passage-mesh-rotor37`, base `e00d84c90` (the
unmerged head of F-1193, ADR 1158, which adds `rcfd_mesh::radial_impeller`; this branch is stacked on it and is rebased
if it changes before it merges). Scratch folder `E:/projects/cfd/w49i-work/f133-passage-mesh-rotor37-scratch`, cargo
target folder in it, `CARGO_BUILD_JOBS=2`.

Size (agent): partial; 1; 0; 1; 450000

## The item

F-133, "Blade-passage mesher for turbomachinery (template topologies from hub/shroud/profile curves)", status partial,
read from `docs/roadmap.json` with a script (its note and gap in full). Acceptance:

> A public blade geometry (e.g. NASA Rotor 37) yields a structured passage mesh with acceptable angle/expansion ratios

Gap (as of the base): the template-topology mesher is not built; no public blade such as Rotor 37 was meshed; the fan
route of ADR 0065 misses the quality limits (non-orthogonality 73.4 deg against 70, skewness 7.57 against 2.0, aspect
810 against 300; set-up B 89.8 deg, 66, 19123 against 3000). Not done: O-grid or C-grid topology, splitters, partial tip
clearance, curve-file input, y+ check of a converged solution.

Clauses: **a1** a public blade geometry (Rotor 37); **a2** yields a structured passage mesh; **a3** with acceptable angle
and expansion ratios. The limits of a3 are the item's own, stated in its gap and in ADR 0065 M4 set-up A:
non-orthogonality 70 deg, skewness 2.0, aspect ratio 300. They are not restated or relaxed here.

The part registered: Rotor 37 from its public design report, meshed by the F-1193 passage builder (ADR 1158) after a new
step that turns stacked plane sections into sections on surfaces of revolution between hub and casing, and a sharp
trailing edge in that builder. If a3 misses, the rows are known misses and the item stays partial.

## What was read

AGENTS.md and the rules (version 6) in full, before any other work. The F-133 record in `docs/roadmap.json` (note,
gap, acceptance; with a script). ADR 0065 in full; ADR 1158 in full; `crates/rcfd-mesh/src/radial_impeller.rs` in full;
`crates/rcfd-fv/tests/f1193_lscc_passage_mesh.rs` lines 1 to 60 and 280 to 404 and its mutation patch;
`crates/rcfd-mesh/src/quality.rs` lines 1 to 80 and 173 to 310 (`compute_metrics`, `check_mesh`: non-orthogonality is
the angle between the face area vector and the line of cell centres, owner centre to face centre on a boundary;
skewness the distance from the face centre to where that line crosses the face plane over its length; aspect ratio the
longest over the shortest edge of a cell's faces); the [tolerance table](../process/tolerances.md);
`validation-data/manifest.json` (entry `nasa-rotor37`), `validation-data/f126-lscc-manifest.json`, the head of
`crates/rcfd-io/tests/f126_lscc_reference.rs`; ADR 0075 lines 160 to 170 and 370 to 380 (Rotor 37 was read there,
"not runnable"); ADR 1106 lines 100 to 130 (how its tables were transcribed); `docs/test-process.md` lines 600 to 620
(the sharded gate).

## Sources read (2026-12-16)

**S1** L. Reid, R. D. Moore, "Design and overall performance of four highly loaded, high speed inlet stages for an
advanced high-pressure-ratio core compressor", NASA TP-1337, 1978, NTRS 19780025165: the file of the pack's entry
`nasa-rotor37` (SHA-256 `5c2b9b2b...549c5157`, the manifest's, checked on the copy used). NTRS record: distribution
PUBLIC, copyright determination GOV_PUBLIC_USE_PERMITTED, no third-party material. Read, from page images (the scan's
text layer is unreliable):

- text p. 4: blade elements "stacked about their centers of area along a prescribed stacking line"; "for manufacturing
  purposes blade section coordinates are provided on a plane x-y coordinate system normal to a radial line as shown in
  figure 10"; figures 10 and 11 (PDF p. 100): the section plane, the baseline at angle GAMMA to `z`, `L` along it from the
  leading edge, `H` normal to it towards the suction (convex) side, the stacking point at `(L(SP), H(SP))`.
- p. 16: "The rotors with low aspect ratio (35 and 37) have 36 blades".
- Appendix C, printed pp. 44 to 47 (PDF 54 to 57): "Blade manufacturing coordinates for rotor 37", inches: twelve
  sections at RAD = 7.000, 7.200, 7.480, 7.750, 8.000, 8.250, 8.500, 8.750, 9.000, 9.250, 9.610, 9.933 in, each with R1,
  R2 (edge radii), L(SP), H(SP), GAMMA and 23 or 24 rows `(L, HP, HS)`; the first row is `L` = 0 with `HP = HS = R1`, the
  last `HP = HS = R2`.
- Figure 1(a), printed p. 77 (PDF 87): flow path coordinates of stages 35 and 37, axial distance from the rotor-blade hub
  leading edge and radius, cm; inner 13 points, outer 17 points, from `z` = -22.860 to 15.400 cm.

**S2** K. L. Suder, M. L. Celestina, "Experimental and Computational Investigation of the Tip Clearance Flow in a
Transonic Axial Compressor Rotor", NASA TM-106711, 1995, NTRS 19950025317 (fetched 2026-12-16 from
`https://ntrs.nasa.gov/api/citations/19950025317/downloads/19950025317.pdf`, 1711950 bytes, SHA-256
`d7cf7add973a4198d752c584227ef7dc7dc8af6d3ce7e437df8ddb2aa8f9683f`; NTRS: distribution PUBLIC, GOV_PUBLIC_USE_PERMITTED,
no third-party material). Read p. 2: the measured design-speed clearance (touch probe 0.330 mm, rub probes 0.320 mm,
estimate 0.400 mm, "0.5% of blade span"); the computations "for a clearance of 0.356 mm (0.014 in.)", and all its
numerical results use 0.356 mm.

No vendor documentation was read. The AGARD-AR-355 test-case geometry files were not used (no stated terms were found).

## The data

S1's tables are transcribed into three new files under `validation-data/reference/` (the precedent is ADR 1106, whose
NASA tables of the same terms are in the repository): `f133_rotor37_sections_appc.csv` (rows `rad_in, l_in, hp_in,
hs_in`), `f133_rotor37_section_params.csv` (`rad_in, r1_in, r2_in, lsp_in, hsp_in, gamma_deg, gamma_min`) and
`f133_rotor37_flowpath_fig1.csv` (`surface, z_cm, r_cm`). They are listed with SHA-256 and the licence record in a new
manifest `validation-data/f133-rotor37-manifest.json`, which also lists S1 and S2 as fetched files. The terms at the source
(NTRS, public use permitted, no third-party material) allow the redistribution; the reports themselves are not vendored.

The transcription was made in the scratch folder before this text, from images at 150 to 600 dpi. Readings that the scan
leaves uncertain, resolved as stated:

- RAD 7.2 GAMMA reads "3b DEG 30 MIN"; the glyph is an 8 with a broken stroke, and 38 deg 30 min continues the trend of
  its neighbours (36 deg 32 min, 41 deg 25 min). Taken as 38 deg 30 min, on the maintainer's standing instruction of
  2026-11-11 (take the recommendation).
- Low digits read with the help of the column's differences (the value printed is kept where it is legible): RAD 7.75 HP
  at `L` 0.3, 0.5 (0.0191, 0.0319); RAD 8.75 HS at 0.3 (0.0531); RAD 8.0 HS at 2.1 (0.0485, the last digit 5 or 6); RAD
  9.25 HP at 1.0 (-0.0001); RAD 9.933 HS at 1.1 (0.0112).
- RAD 9.61 HP from `L` 1.3 to 1.6 reads -0.0076, -0.0074, 0.0003, 0.0006 (a step of 0.008 in where its neighbours change by
  0.002); kept as printed.

## Arithmetic done beforehand

In the scratch folder (`data/pre.py`, reading the three CSV files, with the construction of the design below in Python):
GAMMA runs 36.53 to 65.38 deg and increases with RAD; the smallest interior thickness `HS - HP` is 0.0064 in. The hub
leading edge (`z` = 0, `r` = 17.780 cm) lies on the leading-edge line extended 0.238 of the first section interval below
RAD 7.0 (the RAD 7.0 plane reaches `r` = 7.047 in at its leading edge, as `r = sqrt(RAD^2 + t^2)`); that fixes the
stacking line at `z` = 20.05 mm. On the hub, mid-span and tip levels the leading edge is at `z` = 0, 3.00 and 7.22 mm and
the trailing edge at 42.70, 38.23 and 33.60 mm, both surfaces monotone in `z`; the section parameter used runs from
-0.238 to 10.79 (sections 0 to 11): only the hub leading edge is extrapolated. Largest angle of a blade surface to the
meridional direction: 61.5 deg on the hub, 63.8 at mid-span, 67.5 at the tip (suction side). Pitch `2 pi / 36`.

## Design

**Placement of S1's sections (first principles, from S1 p. 4 and figures 10 and 11).** Section `s` lies in the plane at
distance RAD from the axis, normal to the radial line `x` through the stacking points. In that plane, with `t` the
tangential and `z` the axial coordinate, a row `(L, H)` is the point `z = z_sp + (L - L_sp) cos g - (H - H_sp) sin g`,
`t = (L - L_sp) sin g + (H - H_sp) cos g`, `x = RAD` (`g` = GAMMA); in cylindrical coordinates `r = sqrt(RAD^2 + t^2)`,
`theta = -atan2(t, RAD)` (the sign puts the pressure side at the larger `theta`, the convention of the F-1193 builder;
the other sense of rotation is the mirror image, which has the same mesh measures). `z_sp` is fixed so that the
leading-edge line meets the hub of Figure 1(a) at its origin `z` = 0 (assumption B2).

**The blade surface between sections (assumption B1).** Each side (`HP`, `HS`) of section `s` is a polyline in its
plane, parametrised by the chord fraction `u = L / L_last`; between neighbouring sections the surface is linear in
`s` at equal `u`, and beyond the first and last section it continues linearly (extrapolation, reported).

**Sections on surfaces of revolution.** `levels` span levels `eta_k = k / (levels - 1)`, each the surface of revolution
`r = (1 - eta) r_hub(z) + eta (r_cas(z) - c)` with `r_hub`, `r_cas` the flow-path polylines (linear in `z`) and `c` the
clearance (radial). For each side and level, at 2001 values of `u` the section parameter `s` where the surface meets the
level is found by bisection (100 halvings of `[-3, n + 2]`); the curve `(z, theta)` that results is resampled at
`points` values of `z` evenly from its leading to its trailing edge (both sides share these two points: rows 1 and last
have `HP = HS`), giving `(z, r, theta_1, theta_2)` per point with `r` on the level: exactly the input of
`impeller_passage` (ADR 1158). The hub inlet polyline is the flow-path hub ahead of the hub level's leading edge, then
that edge; the outlet polyline likewise behind its trailing edge; the casing the flow-path casing.

**Sharp trailing edge in the builder.** `impeller_passage` requires a sharp leading edge and closes a blunt trailing edge
with a flat base. Rotor 37's tabulated trailing edge is sharp (`HP = HS = R2`), and a blunt-edge downstream column of zero
width would have no volume. Added: when every section's last point has `theta_1 = theta_2` (exactly), the blade-half
columns behind the trailing edge are left out and their nodes merged, as ahead of the leading edge. When no section's
last point is sharp, the builder takes the path it takes now, with the same arithmetic (the F-1193 meshes stay
bit-identical, check D). A mixture is refused.

New and changed files: `crates/rcfd-mesh/src/stacked_blade.rs` (new: `PlanarSection`, `StackedBlade`,
`stacked_blade_tables`) and one line in `crates/rcfd-mesh/src/lib.rs`; `crates/rcfd-mesh/src/radial_impeller.rs` (the
sharp trailing edge, a few lines); the three CSV files and the manifest; the tests
`crates/rcfd-fv/tests/f133_rotor37_passage_mesh.rs` with its mutation patch and
`crates/rcfd-io/tests/f133_rotor37_reference.rs`; `docs/roadmap/proposals/1230-F-133.json`.

**The mesh M** (fixed here, not a resolution claim): inlet at `z` = -7.620 cm and outlet at `z` = 8.890 cm (points of both
flow-path polylines), clearance `c` = 0.356 mm (S2; question 1 below), 36 blades; `levels` 17, `points` 241;
`impeller_passage` counts `n_up` 16, `n_blade` 48, `n_down` 24, `n_pitch` 24, `span_per_section` 1, `n_gap` 4. Expected
42624 cells: `n_pitch * (n_up + n_blade + n_down) * (16 + n_gap)` = 42240 in the passage and `2 * n_blade * n_gap` = 384
over the blade halves in the gap, of which `4 * n_gap` = 16 are prisms at the two sharp edges.

### Assumptions

- **B1** The surface between two sections is linear in the section index at equal chord fraction; the hub leading edge
  needs it extended 0.238 of an interval below RAD 7.0.
- **B2** All stacking points lie on one radial line (S1 p. 4: the plane sections are "normal to a radial line"); its axial
  place is set by the hub leading edge at Figure 1(a)'s origin.
- **B3** The edges are the tabulated end points (the edge circles of radii R1, R2 are not drawn); between tabulated rows
  the profile is straight.
- **B4** The tip is the level `r_cas(z) - 0.356 mm` (a radial clearance; S2 gives one number, not its direction); the
  blade is cut there whatever S1 tabulates beyond it. No fillet, no platform; the hub ahead and behind is Figure 1(a)'s.
- **B5** Ahead of the leading edge and behind the trailing edge the pitchwise lines keep the edge's `theta`, as in ADR 1158
  (A8).

## Limits and their sources

- a3: non-orthogonality 70 deg, skewness 2.0, aspect ratio 300: the item's own (its gap; ADR 0065 M4 set-up A).
- a1, agreement with the published geometry: each tabulated point of S1 that lies inside the meshed passage (between the
  hub level and the tip level at its `z`) is within `5e-3 L_last` of the mesh's `blade` patch (0.27 to 0.28 mm), the
  tolerance-table row "Agreement with a published value" (relative `5e-3` against a value published to four digits),
  applied with the section's chord as the scale. The estimate: the span-wise kink of the surface at RAD 9.61 (the rate of
  GAMMA changes by 0.13 rad/in) seen across a level spacing of 3.8 mm at 1.1 in from the stacking point gives about 0.14
  mm; the chord-wise sag of the faces is below 0.01 mm.
- Places the test recomputes by another route (flow path, levels, cyclic pair): the tolerance-table row "Same discrete
  problem by two routes", `1e-12` relative where only rounding separates the two, with the casing inlet radius 0.25654 m
  as the scale: 2.5654e-13 m.
- The solver's own mesh checks: `check_mesh` without errors (validity, non-orthogonality below 85 deg), `FvGeometry::new`
  and its cyclic pairing.

## Checks

Test files `crates/rcfd-fv/tests/f133_rotor37_passage_mesh.rs` (A1 to A7, N1) and
`crates/rcfd-io/tests/f133_rotor37_reference.rs` (R1, R2); the registered run is the gate G.

| Id | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| A1 | a1: on M, every tabulated point of S1 inside the passage (placed by the test's own route) lies within the limit of the nearest triangle of the `blade` patch (quads split in two); at least 100 points tested, from at least 8 sections (`a1_published_sections_lie_on_the_mesh_blade`) | `5e-3 L_last` per section | tolerance table, "Agreement with a published value" | 0.14 mm against 0.27 mm | 1.9 | solution verification |
| A2 | a2: M is structured: 42624 cells, every one a hexahedron (6 quadrilateral faces, 8 points) but exactly 16 prisms (5 faces, 6 points) (`a2_structured_cell_counts`) | exact | the design (one index space) | exact | exact | code verification |
| A3 | a3: largest non-orthogonality of M (`compute_metrics`) (`a3_non_orthogonality_at_most_70`) | 70 deg | the item's gap; ADR 0065 M4 | 80 deg (ADR 1158 gave 78 deg at a blade angle of 56 deg; here 67.5 deg) | 0.88 | code verification |
| A4 | a3: largest skewness of M (`a4_skewness_at_most_2`) | 2.0 | the item's gap; ADR 0065 M4 | 2.5 (ADR 1158: 2.46) | 0.8 | code verification |
| A5 | a3: largest aspect ratio of M (`a5_aspect_ratio_at_most_300`) | 300 | the item's gap; ADR 0065 M4 set-up A | 100 | 3 | code verification |
| A6 | a2: M passes the solver's mesh checks: `check_mesh` reports no error, no `defaultFaces`, `FvGeometry::new` succeeds and `periodic_pairs` pairs every face of `periodic_low`; every `periodic_low` node rotated by `2 pi / 36` about `z` is on a `periodic_high` node (`a6_solver_mesh_checks_and_cyclic_pair`) | 0 errors; 2.5654e-13 m | the solver's own checks; tolerance table, "Same discrete problem by two routes" | 0; 1e-16 m | about 1000 | code verification |
| A7 | a1, a2: every node of `hub` is on the hub polyline, of `shroud` on the casing polyline, of `inlet` at `z` = -0.0762 m and of `outlet` at 0.0889 m; every node of `blade` is on one of the 17 level surfaces, and the tip level (casing less 0.356 mm) carries blade nodes (`a7_flow_path_levels_and_tip_clearance`) | 2.5654e-13 m each | tolerance table, "Same discrete problem by two routes" | 1e-16 m | about 1000 | code verification |
| N1 | negative controls (`n1_negative_controls`): (a) the A1 measure of the S1 points turned by 1 mm at their radius about `z` is above the A1 limit; (b) `stacked_blade_tables` refuses `levels` < 2 and a hub above every section (no level crossing), and `impeller_passage` refuses tables whose trailing edges are sharp on some sections only | (a) above `5e-3 L_last`; (b) an error each | the limits of A1, the other way round | (a) about 1 mm | exact | code verification |
| R1 | the manifest `validation-data/f133-rotor37-manifest.json` loads and `Manifest::validate` names no problem (licence, citation, SHA-256 of the three tables); its two fetched files are on `ntrs.nasa.gov` (`r1_manifest_validates`) | 0 problems | tolerance table, "Bit-identity of default output" (checksums) | 0 | exact | code verification |
| R2 | the transcription keeps S1's structure: 12 sections at the published RAD; in each, `L` runs 0, 0.1, 0.2, ... then a last value larger than the one before; the first row has `HP = HS = R1`, the last `HP = HS = R2`; every interior row has `HS > HP`; GAMMA increases with RAD; the flow path has 13 inner and 17 outer points with `z` increasing (`r2_tables_keep_the_report_structure`) | exact | S1, Appendix C and Figure 1(a) | exact | exact | code verification |
| D | defaults: the F-1193 meshes M1 and M2 of ADR 1158 are byte-identical before and after (a hash of the points and the face lists, built on a scratch copy of the base and of the head, run once); the tests of `f1193_lscc_passage_mesh` pass unchanged; `git diff --name-status e00d84c90..<head>` names added files and the changed `lib.rs` (one line) and `radial_impeller.rs` only; no existing test, golden or hash table | equal bytes; no other change | rule 3; tolerance table, "Bit-identity of default output" | equal | exact | unchanged default output |
| G | the gate: every test above is in the run's test log as ok, or as an ignored `*_known_miss` record of a registered miss; the set of failed tests holds none outside the base run 49811001639 (no failed test) | as stated | the brief | as stated | exact | unchanged default output |

A3 and A4 are expected to miss (the estimates are above the limits): the H-type topology shears the cells by the local
blade angle, 61 to 68 deg here. A missed row becomes an ignored test `*_known_miss` with the limit intact and the
measured number recorded (rule 2). Each test prints its measure; A3 to A5 also print the volume ratio and where the worst
face is, as information.

The gate G is made once, on the final head: `git push origin HEAD:refs/heads/gate/f133-passage-mesh-rotor37`,
`gh workflow run gate.yml --ref gate/f133-passage-mesh-rotor37 -f os=windows-latest -f shards=4`. Locally only: the new
tests, the F-1193 test file, `cargo test -p rcfd-mesh --release --lib`, `rustfmt --check` on the touched files, clippy of
`rcfd-mesh`, `rcfd-fv` and `rcfd-io`, each mutation against its test, `CARGO_BUILD_JOBS=2`.

## Negative controls and mutations (rule 16)

Negative controls: N1 (a), (b).

Mutations, each on a scratch copy of the head, each against the one named test:

- **MU1 (committed as `crates/rcfd-fv/tests/f133_rotor37_passage_mesh.mutation.patch`)**: in `stacked_blade.rs` the `H`
  axis is turned the other way (`t = (L - L_sp) sin g - (H - H_sp) cos g`, and `z` to match). Expected:
  `a1_published_sections_lie_on_the_mesh_blade` fails.
- **MU2**: in `radial_impeller.rs` the sharp trailing edge does not merge the nodes behind it. Expected:
  `a6_solver_mesh_checks_and_cyclic_pair` fails (or the build of M fails in it).
- **MU3**: the clearance is not subtracted from the tip level. Expected: `a7_flow_path_levels_and_tip_clearance` fails.
- **MU4**: one value of `f133_rotor37_sections_appc.csv` changed, the manifest unchanged. Expected: `r1_manifest_validates`
  fails.

## Decision rule

Done if A1 to A7, N1, R1, R2, D and G hold in the registered run with no amendment and each mutation is caught: then
Rotor 37 yields a structured passage mesh within the item's own limits. Partial otherwise; a miss of A3, A4 or A5 leaves
F-133 partial with the measured numbers in its gap. The expected verdict is **partial** (A3 and A4).

## Not covered

O-grid or C-grid topology, splitters, partial tip clearance, curve-file input, y+ of a converged solution (the item's
"not done" list); the edge circles (B3); fillets; any flow solution; a case file or case-tree key; mesh convergence. The
mesh is built in memory and not written to a file.

## Open questions for the maintainer

1. **"Expansion ratio" in a3.** The item's stated limits are non-orthogonality, skewness and aspect ratio; none is an
   expansion (growth) ratio, which the acceptance names. Options: (a) read a3 as the three stated limits, as registered,
   with the largest volume ratio of neighbouring cells reported as information; (b) add a growth limit (for example a
   volume ratio of 1.3 or 2), which needs a source and would add a row to this item. Recommendation: (a) for this
   registration, and (b) as part of the follow-up that changes the topology, since this builder's cosine clustering at
   the edges against an even spacing upstream gives large jumps by design. Not taken: it reads the acceptance (rule 6).

The clearance of 0.356 mm (S2's computational value) rather than its measured estimate of 0.400 mm, and the reading of
GAMMA at RAD 7.2, are taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation); neither
changes a default, a golden or the item's scope.

## Amendment 1 (2026-12-16): a corrected set-up for A7, written before its run

Written after the first local run of A1 to A7 and N1 and before any run of the check below; nothing above is changed. That
run showed that A7 cannot hold as registered: the `hub` nodes along the blade are 1.411e-6 m and the `blade` nodes 2.025e-6
m off the polylines and level surfaces, against 2.5654e-13 m. The cause is in the set-up, not in rounding:
`impeller_passage` places its stations at fractional indices of the level tables, so a node between two table points lies
on the chord between them, and where a vertex of the hub or casing polyline falls between the two the chord leaves the
polyline (and the level surface, which is linear in both). A7 is kept as the ignored record
`a7_flow_path_levels_and_tip_clearance_known_miss`, its limit intact (rule 2).

**A7b** (`a7b_flow_path_levels_and_tip_clearance_within_the_chord_bound`): as A7, with the limit of the `hub` nodes and
of the `blade` nodes' distance to the nearest level replaced by the chord bound derived here; `shroud`, `inlet` and
`outlet` keep 2.5654e-13 m, and the tip level must still carry blade nodes. A chord of axial length `h` across one vertex
of a polyline `r(z)` whose slope changes by `D` there leaves the polyline by at most `D h / 4` (the deviation is
`D a b / h` with `a + b = h`; its largest value is at `a = b`). A level is `(1 - eta) r_hub + eta (r_cas - c)`, so its
slope changes by at most the larger of the hub's and the casing's changes. The limit is `B = h_max D_max / 4`, with
`h_max` the largest spacing in `z` of the level tables (`(z_TE - z_LE) / 240` of the longest level) and `D_max` the
largest slope change at an interior vertex of the hub and casing polylines from `z` = -7.62 to 8.89 cm, both computed by
the test from the CSV files and the tables. Source: first principles (the bound above); kind code verification. Arithmetic
before the run: `D_max` = 0.162 (the hub vertex at `z` = 0), `h_max` = 0.178 mm, `B` = 7.2e-6 m; estimate 2.1e-6 m (the
first run's numbers), margin 3.4.

MU3 (no clearance) is caught by A7b as it was to be by A7: 0.356 mm is 50 times `B`.

## Addendum 1 (2026-12-16): results before the gate

Written after the code and the local runs below, before the gate G; the gate's result is Addendum 2. Commits: the
registration alone (4cf3c0fc8); the code, data and tests (baa3729aa); Amendment 1 (b01603be1); A7b (its own commit, after
the amendment); this addendum with the mutation patch and the proposal file. The brief of this work is the lead's prompt;
its file, which the lead keeps, is `docs/adr/briefs/f133-passage-mesh-rotor37.md` (not on this branch).

Local runs, release profile, `CARGO_BUILD_JOBS=2`, target folder in the scratch folder. The first run (A1 to A7, N1)
compiled first time; it gave the A3 and A7 misses below, after which A3 and A7 became ignored records with their limits
intact, Amendment 1 was committed and A7b run once. The run of the file with `--include-ignored`: 7 passed, 2 failed (the
two records).

| Id | Check | Limit | Measured | Met |
| --- | --- | --- | --- | --- |
| A1 | published points on the mesh blade | `5e-3 L_last` (0.27 to 0.28 mm) | 438 points from sections 1 to 11 (RAD 7.0 to 9.61; RAD 9.933 lies above the tip level); worst 0.1190 mm, 0.429 of its limit | met |
| A2 | structured | 42624 cells, 16 prisms | 42624 cells: 42608 hexahedra, 16 prisms | met |
| A3 | non-orthogonality | 70 deg | **83.02 deg**, 24 faces above 70; the worst a `periodic_high` face at `z` 7.26 mm, `r` 252.18 mm | **missed**: `a3_non_orthogonality_at_most_70_known_miss` (ignored) |
| A4 | skewness | 2.0 | 0.187 (an internal face at `z` 33.91 mm, `r` 242.71 mm) | met (estimate was 2.5) |
| A5 | aspect ratio | 300 | 94.3 | met |
| A6 | solver mesh checks, cyclic pair | 0 errors; 2.5654e-13 m | 0 errors (warnings: 24 faces above 70 deg, volume ratio 337.1 above 100); `FvGeometry::new` and `periodic_pairs` 992 of 992; nodes 8.4e-17 m | met |
| A7 | flow path, levels, gap (as registered) | 2.5654e-13 m | hub 1.411e-6 m, levels 2.025e-6 m; shroud 5.6e-17, inlet 0, outlet 0; 192 blade nodes on the tip level | **missed, set-up defect** (Amendment 1): `a7_flow_path_levels_and_tip_clearance_known_miss` (ignored) |
| A7b | as A7 within the chord bound | 7.222e-6 m (h_max 0.1779 mm, slope change 0.1624); 2.5654e-13 m for shroud, inlet, outlet | hub 1.411e-6, levels 2.025e-6; shroud 5.6e-17, inlet 0, outlet 0; 192 tip-level blade nodes | met |
| N1 | negative controls | (a) above the A1 limit; (b) errors | (a) turned by 1 mm: worst 1.048 mm, 3.77 of the limit; (b) all three refused | met |
| R1 | manifest | 0 problems | 0 | met |
| R2 | transcription structure | exact | as registered | met |
| D | F-1193 meshes unchanged | equal hashes | M1 `d04ec7be5d912088` (10352 cells) and M2 `e72d48bc0b87b87e` (16672) on the base copy and the head copy alike; `f1193_lscc_passage_mesh` 6 passed, its printed numbers as in ADR 1158 Addendum 1; changed files: `lib.rs` (+1), `radial_impeller.rs` (+9 -3, the sharp edge) | met (the diff of names is read again on the final head in Addendum 2) |
| G | the gate | as registered | not yet run | Addendum 2 |

Information (no limit): the section parameter used runs from -0.2376 to 10.79 (the hub leading edge extended below RAD
7.0, as estimated); the largest volume ratio of neighbouring cells is 337 (the cosine clustering at the edges against the
even spacing ahead and behind); the gap of 0.356 mm is radial.

Diagnosis of A3. The worst faces lie in the tip gap just behind the sharp leading edge (the tip-level leading edge is at
`z` = 7.22 mm). There the blade-half columns of the gap (between the blade's mean line and its surface) are as wide as half
the blade thickness, a few micrometres near the edge, while their cells are 0.09 mm high and up to millimetres long; the
line from such a cell's centre to the centre of its `periodic_high` face lies nearly in that face. The cause is the
topology (blade-half columns that close to zero width at a sharp edge), not the blade angle (61 to 68 deg, below 70), and
not the data. The remedy is a different topology near the edges (an O-grid around the blade, or merging the half columns
into their neighbours in the gap), which is the item's "not done" list; it is not tuned here.

Mutations, on a scratch copy of the head (`git archive` of `Cargo.toml`, `Cargo.lock`, `crates`, `rustfmt.toml`,
`validation-data`), where the file passed unmutated (7 passed, 2 ignored); each run with `-- --exact <test>`:

| Mutation | Test that must fail | Result |
| --- | --- | --- |
| MU1, the `H` axis turned (the committed patch) | `a1_published_sections_lie_on_the_mesh_blade` | caught, by the builder: "theta_2 <= theta_1 ..." refuses the mirrored blade before the A1 measure |
| MU2, no merge behind a sharp trailing edge | `a6_solver_mesh_checks_and_cyclic_pair` | caught, by `Mesh::from_cell_faces` ("a directed edge appears twice") |
| MU3, no clearance | `a7b_...` | caught, by the builder ("the blade element of station 1 does not meet the casing") |
| MU4, one value of the sections table, manifest unchanged | `r1_manifest_validates` | caught (checksum) |

Deviations: A3 missed and A7 had a defective set-up (Amendment 1); MU1 to MU3 are caught by the mesh validation inside
the builder rather than by the measures their tests compute (N1 (a) shows that the A1 measure itself sees a displacement
of 1 mm); A4 came out far below its estimate.

Other checks: `cargo test -p rcfd-mesh --release --lib` 77 passed, 2 ignored; `f133_rotor37_reference` 2 passed; `rcfd-cli` `docs_site` 2 passed;
`rustfmt --check` on the five touched Rust files: exit 0; `cargo clippy -p rcfd-mesh -p rcfd-fv -p rcfd-io --all-targets
--locked -- -D warnings`: exit 0 (a first run asked for field docs of the two new structs, added before the commit).
`python scripts/process_report.py --check`: `docs/adr/index.md` not current (left to the lead, rule 7) and "registration
cites no brief file" (the brief is the lead's prompt; this addendum names the path the lead keeps it at).

Size (agent), actual so far: partial; 0; 0; 1; 600000

**Decision by the registered rule (pending G): partial.** A1, A2, A4, A5, A6, A7b, N1, R1, R2 and D are met and four of
four mutations caught; A3 misses (83.0 deg against 70), so a3 is not met and F-133 stays partial.

### For the lead: roadmap entries

Status proposed for F-133: partial. Note entry:

> ADR 1230, 2026-12-16, partial: NASA Rotor 37 from TP-1337 Appendix C (12 plane sections, transcribed with manifest and checksums) is cut by 17 surfaces of revolution and meshed by the F-1193 passage builder with a sharp trailing edge and the 0.356 mm gap: 42624 cells, all hexahedra but 16 prisms, published points within 0.12 mm (limit 0.27), skewness 0.19, aspect 94, solver checks pass, but non-orthogonality 83.0 deg misses 70.

Gap:

> Rotor 37 is meshed (ADR 1230) from NASA TP-1337's manufacturing sections: structured, published points within 0.12 mm, skewness 0.19, aspect 94, but non-orthogonality 83.0 deg against 70 (24 faces, the thin blade-half cells of the tip gap behind the sharp leading edge); largest volume ratio 337, no expansion limit registered. Not done: O-grid or C-grid topology, splitters, partial tip clearance, curve-file input, y+ check of a converged solution.

No new item is proposed: the remedy of the A3 miss (the topology at the edges) is a follow-up under F-133 itself (rule 13).
The same entries are in `docs/roadmap/proposals/1230-F-133.json`.

## Addendum 2 (2026-12-17): the gate, the decision

The registered run G was made once:

1. `git push origin HEAD:refs/heads/gate/f133-passage-mesh-rotor37` at 698b3a3a1 (the head with Addendum 1).
2. `gh workflow run gate.yml --ref gate/f133-passage-mesh-rotor37 -f os=windows-latest -f shards=4`, which started run **49929108667**.

The run's conclusion is success: `decide`, shards 1 to 4 and `complete` succeeded. I read the four artifacts
`gate-windows-latest-698b3a3a1...-shard-1` to `-shard-4` (`test.log`). After that the branch was deleted from origin. This
addendum is the only commit after the head the gate tested, and it changes this file alone.

| Id | Check | Limit | Measured in G | Met |
| --- | --- | --- | --- | --- |
| A1 | `a1_published_sections_lie_on_the_mesh_blade` | as registered | ok (shard 4); numbers in Addendum 1 | met |
| A2 | `a2_structured_cell_counts` | as registered | ok (shard 2) | met |
| A3 | `a3_non_orthogonality_at_most_70_known_miss` | 70 deg | ignored record (shard 1); 83.02 deg (Addendum 1) | **missed** |
| A4 | `a4_skewness_at_most_2` | 2.0 | ok (shard 1) | met |
| A5 | `a5_aspect_ratio_at_most_300` | 300 | ok (shard 3) | met |
| A6 | `a6_solver_mesh_checks_and_cyclic_pair` | as registered | ok (shard 4) | met |
| A7 | `a7_flow_path_levels_and_tip_clearance_known_miss` | 2.5654e-13 m | ignored record (shard 1); a set-up defect (Amendment 1) | record |
| A7b | `a7b_flow_path_levels_and_tip_clearance_within_the_chord_bound` | as amended | ok (shard 2) | met |
| N1 | `n1_negative_controls` | as registered | ok (shard 1) | met |
| R1, R2 | `r1_manifest_validates`, `r2_tables_keep_the_report_structure` | as registered | ok (shards 3 and 4) | met |
| D | `git diff --name-status e00d84c90..698b3a3a1` | added files; `lib.rs` and `radial_impeller.rs` changed | 12 paths: 10 added (the module, two tests, the patch, the manifest, three tables, this ADR, the proposal file), `lib.rs` +1, `radial_impeller.rs` +9 -3. The F-1193 hashes are equal (Addendum 1), and `k1` to `k5` and `n1` of `f1193_lscc_passage_mesh` are ok in G. No existing test, golden or hash table changed, and no case-schema key was added | met |
| G | run 49929108667 | no failed test outside the base run 49811001639 (none) | shards 1 to 4: 1732, 1734, 1738 and 1738 passed, 0 failed in each | met |

Mutations: 4 of 4 caught (Addendum 1). Apart from Amendment 1 (A7), there was no amendment and no changed limit, and no
test was removed or run again to pass.

**Decision by the registered rule: partial.** A3 misses: the non-orthogonality is 83.0 deg against 70, so clause a3 is not
met. Every other row holds in the registered run, the defaults are untouched and each mutation is caught. The roadmap
entries of Addendum 1 and `docs/roadmap/proposals/1230-F-133.json` stand as written.

Size (agent), actual: partial; 0; 0; 1; 620000
