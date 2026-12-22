# ADR 1158: F-1193 registration: a mesh of one passage of the NASA Low-Speed Centrifugal Compressor impeller from its tables

Status: **REGISTERED 2026-12-16, written before any code of F-1193 and before any run of its checks.** Before this text no
file of the repository was written, compiled or run for this work. What was done beforehand, in the scratch folder only,
is listed under "What was read" and "Arithmetic done beforehand". Results go in the addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1193-lscc-impeller-passage-mesh.md` ([the brief](briefs/f1193-lscc-impeller-passage-mesh.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1193-lscc-impeller-passage-mesh`, base `4ef80ad17` (the brief's commit). Scratch folder
`E:/projects/cfd/w49i-work/f1193-lscc-impeller-passage-mesh-scratch`, cargo target folder `target` in it, used by this
work alone. Parent: [ADR 1106](1106-f126-registration-public-compressor-case-nasa-lscc.md) (F-126, the case and its
tables; its question 3 proposed this item).

Size (agent): done; 0; 0; 1; 160000

## The item

The acceptance of F-1193, read from `docs/roadmap.json` with a script (the item's record only; it has no note or gap):

> One of the 20 passages of the NASA Low-Speed Centrifugal Compressor is built from validation-data/reference/f126_lscc_blade_table1.csv and f126_lscc_flowpath_table2.csv with the 0.254 cm tip gap and the vaneless diffuser to r = 137.16 cm; the blade nodes lie on the tabulated sections and the cyclic pair matches, to limits registered in the ADR before the run; the mesh passes the mesh checks of the solver that F-126 runs it on.

Clauses: **a1** one of 20 passages, built from the two tables; **a2** with the 0.254 cm tip gap; **a3** with the vaneless
diffuser to `r` = 137.16 cm; **a4** the blade nodes lie on the tabulated sections; **a5** the cyclic pair matches; **a6**
the mesh passes the mesh checks of the solver that F-126 runs it on. This registration is the whole item.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. The records of F-1193 and F-126 in
`docs/roadmap.json` (with a script). ADR 1106 in full. Both CSV files in full. `crates/rcfd-mesh/src/lib.rs`,
`crates/rcfd-mesh/src/mesh.rs` lines 1 to 160 and 290 to 730 (`from_cell_faces`, `validate`, `set_periodic_rotation`),
`crates/rcfd-mesh/src/quality.rs` lines 1 to 380 (`check_mesh`, its thresholds), the head of
`crates/rcfd-mesh/src/fan_mesh.rs` (the axial fan passage: seams on the camber line, solid footprint deleted),
`crates/rcfd-fv/src/geometry.rs` lines 1 to 272 (`FvGeometry::new`, `periodic_pairs`, `periodic_map`: the solver pairs
cyclic faces by nearest face centre within `1e-6 max(|shift|, V^(1/3))`), `crates/rcfd-fv/src/sources.rs` lines 110 to
200 and `crates/rcfd-api/src/sources.rs` lines 440 to 500 (the MRF revolution check), the head of
`crates/rcfd-api/src/periodic_pairs.rs` and lines 520 to 600 of `crates/rcfd-api/src/validate_case.rs` (VC230), the head
of `crates/rcfd-io/tests/f126_lscc_reference.rs` and its mutation patch, the [tolerance table](../process/tolerances.md),
and the head of `.github/workflows/gate.yml`. No generator of rcfd-mesh builds a radial impeller; `fan_mesh.rs` builds
an axial passage from an analytic blade and is not reused.

## Source read (2026-12-16)

**S1**, the report the two tables were read from (ADR 1106): M. D. Hathaway, R. M. Chriss, A. J. Strazisar, J. R. Wood,
"Laser Anemometer Measurements of the Three-Dimensional Rotor Flow Field in the NASA Low-Speed Centrifugal Compressor",
NASA TP-3527 (ARL-TR-333), June 1995, NTRS 19950025564, a public NASA report, not a vendor's. The copy fetched for ADR
1106 was copied to this work's scratch folder; its SHA-256 is the one ADR 1106 pins
(`22a1a982...3e0d1c`). PDF page 7 (printed page 3) was extracted with `pdftotext -layout` and read. Used:

- "Test Rotor", printed page 3: 20 full blades; "The clearance between the impeller blade tip and the shroud is a
  constant 2.54 mm from the impeller inlet to the impeller exit"; "The blade surfaces are composed of straight-line
  elements from hub to tip"; "the fillet radii are 9.525 mm"; "table I for six blade sections (surfaces of revolution)
  from hub to tip (i.e., blade section six is the physical blade tip)"; the 75 points "include definition of the blade
  leading and trailing edges".
- "Flow Path", printed page 3: table II gives the hub and shroud contours; the origin of the blade and flow path `z` is
  at the intersection of the blade leading edge with the hub flow path.

The two tables themselves are the other sources: `validation-data/reference/f126_lscc_blade_table1.csv` (Table I, S1
printed pages 17 to 22) and `validation-data/reference/f126_lscc_flowpath_table2.csv` (Table II, printed pages 23 and
24), as transcribed and checksummed by ADR 1106.

## Arithmetic done beforehand

In the scratch folder (`pre.py`, reading the two CSV files), before this text:

- Normal distance from each of the 75 points of section 6 to the Table II casing as a polyline: 0.25365 to 0.26139 cm
  (point 72 and point 64). Along the line through the section 1 and section 6 points of the same index, to the casing
  polyline: 0.25396 to 0.26270 cm; 0.25396 cm at point 1 and 0.25408 cm at point 75, as ADR 1106 C3. The excess
  inside the blade is the chord of the casing polyline: the largest sag `L^2/(8R)` of its segments over the blade range
  is 0.00816 cm. So the gap of the mesh is 0.254 cm exactly where both tables give points (leading and trailing edge)
  and the polyline's gap elsewhere.
- Distance from the points of section 1 to the Table II hub polyline: at most 0.01137 cm (the hub of Table II has
  coarser points). Table II hub point 20 is section 1 point 1 exactly; Table II point 61 (46.51751, 76.20000) and
  section 1 point 75 (46.51766, 76.20000) differ by 0.00015 cm.
- Largest angle of the mean blade line `(theta_1 + theta_2)/2` to the meridional direction, `atan(r dtheta/dm)`: 54.7
  degrees on section 1, 56.2 degrees on section 6. Blade thickness in angle: hub up to 0.0716 rad (0.0437 at the
  trailing edge), tip up to 0.0154 rad (0.0139); the pitch is `2 pi / 20` = 0.31416 rad.

## Design

New files only, plus one line in `crates/rcfd-mesh/src/lib.rs` (`pub mod radial_impeller;`):

- `crates/rcfd-mesh/src/radial_impeller.rs`: a builder `impeller_passage(&ImpellerTables, &PassageCounts) ->
  Result<Mesh>` for one blade passage of a radial or mixed-flow impeller given as tabulated blade sections and a
  tabulated flow path. Nothing else calls it; no existing generator, case key or output changes.
- `crates/rcfd-fv/tests/f1193_lscc_passage_mesh.rs` (the checks; it reads the two CSV files, converts cm to m, and calls
  the builder and the solver's geometry) and its mutation patch.
- `docs/roadmap/proposals/1158-F-1193.json`.

Coordinates: `z` along the axis, `x = r cos theta`, `y = r sin theta`, in metres; the rotation of the cyclic pair is
right-handed about `+z` through the origin. Input: the sections as `(z, r, theta_1, theta_2)` per point (hub first, tip
last, equal point counts), the hub upstream of the leading edge and downstream of the trailing edge as `(z, r)`
polylines, the casing as one `(z, r)` polyline from the inlet to the outlet, the blade count; counts `n_up`, `n_blade`,
`n_down` (streamwise cells), `n_pitch` (fluid cells across the passage), `span_per_section` (cells between two
sections), `n_gap` (cells in the tip gap).

The topology is that of `fan_mesh.rs` (ADR 0065), with the blade from the tables. One structured index space `(i, j, k)`:

- Pitchwise, `j` = 0 to `n_pitch + 2` nodes: the domain is one pitch `P = 2 pi / 20` from the mean line
  `theta_c = (theta_1 + theta_2)/2` of blade A to `theta_c + P` of blade B. Node 0 at `theta_c`, node 1 at `theta_1`
  (the pressure side of A), nodes 1 to `n_pitch + 1` evenly from `theta_1` to `theta_2 + P` (the suction side of B), the
  last node at `theta_c + P`. Columns 0 and `n_pitch + 1` are the halves of the two blades.
- Streamwise, `i`: `n_up` cells from the inlet to the leading edge, `n_blade` along the blade, `n_down` to the outlet. Along
  the blade the stations are one fractional table index `u` common to the six sections (points of the same index form
  one straight element, assumption A3), chosen so that the mean over the six sections of the normalised meridional arc
  length is `(1 - cos(pi i / n_blade)) / 2`; a node on section `s` at `u` is the linear interpolation of `(z, r,
  theta_1, theta_2)` between the two table points around `u`, so it lies on the tabulated section.
- Spanwise, `k`: the six sections are levels `0, m, 2m, ..., 5m` (`m = span_per_section`); levels between two sections
  interpolate `(z, r, theta_1, theta_2)` linearly at the same `u`; then `n_gap` levels from the tip to the casing along
  the element: the casing node is where the line through the section 1 and section 6 nodes of the station meets the
  casing polyline, gap nodes are spaced evenly on that segment and keep the tip's `theta`.
- Upstream of the leading edge the hub nodes are spaced evenly in arc length on the upstream hub polyline ending at the
  leading edge, the casing nodes likewise on the casing from the inlet to the leading edge's casing node; levels at the
  fractions of the leading-edge station, `theta` of each `(j, k)` that of the leading-edge station (lines of constant
  `theta`). Downstream likewise from the trailing-edge station to the outlet.
- Cells of columns 0 and `n_pitch + 1` along the blade below the tip are the solid blade and are not built; their faces
  towards kept cells form the patch `blade` (pressure side of A, suction side of B, the two halves of the tip, and the
  flat trailing-edge base). At and ahead of the leading edge `theta_1 = theta_2`: nodes 0 and 1 (and the last two)
  coincide, the cells of those columns ahead of the leading edge have no volume and are not built, and the gap cells of
  those columns in the first blade interval are prisms (a face with fewer than three distinct points is dropped).
- Patches: `inlet`, `outlet`, `hub`, `shroud`, `blade`, and the cyclic pair `periodic_low` (the faces at `theta_c` of
  blade A and upstream at the leading-edge `theta`) and `periodic_high` (the same at `+P`), made a rotational pair with
  `Mesh::set_periodic_rotation` (angle `P` about `z`). The upper seam nodes are computed as `theta + P` from the same
  `(z, r)`, so the pair matches to rounding.

The case of this item, from the tables (cm in the files, m in the mesh):

- sections: Table I, sections 1 to 6, all 75 points;
- hub upstream: Table II hub points 16 to 20 (point 20 is section 1 point 1); hub along the blade: section 1; hub
  downstream: section 1 point 75, then Table II hub points 62 to 75;
- casing: the point of the Table II casing at `z` of hub point 16 (`z` = -16.72194 cm, `r` = 43.512 cm), then the Table
  II casing points after it to point 75;
- 20 blades; the outlet is the line between Table II hub and casing points 75, both at `r` = 137.16 cm.

Two meshes are checked: **M1** with `n_up` 12, `n_blade` 40, `n_down` 24, `n_pitch` 16, `span_per_section` 1, `n_gap` 3
(every blade node is a section node), and **M2**, the same with `span_per_section` 2. They are fixed here and not a
resolution claim.

### Assumptions where the tables do not determine a surface

- **A1** The hub between the leading and trailing edges is section 1 of Table I (finer than Table II there; the two
  agree to 0.0114 cm, see above); the step of 0.00015 cm between section 1 point 75 and Table II point 61 is taken by
  starting the downstream hub at section 1 point 75 and continuing at Table II point 62.
- **A2** Between tabulated points every curve is the straight segment in `(z, r, theta)`: the tables give points only.
- **A3** The points of the same index on the six sections lie on one straight element (S1 says the surfaces are made of
  straight elements, not that the table's index follows them). Nodes between two sections (M2) interpolate linearly in
  `(z, r, theta)`, which is not exactly the straight element in space; the check of a4 counts only section nodes.
- **A4** The gap: the casing node above a tip node lies on the extension of the element (A3) to the casing polyline.
  The gap is then 0.254 cm where both tables give points and up to 0.2627 cm inside, by the chord of the casing polyline.
- **A5** The fillets of 9.525 mm radius (S1 page 3) are not modelled: the blade meets the hub at a sharp corner. No
  splitter (S1: 20 full blades).
- **A6** The leading edge is the tabulated point 1 (`theta_1 = theta_2`, sharp); the trailing edge is closed by a flat base
  between the two point-75 surfaces, behind which the two half-blade columns continue to the outlet as fluid.
- **A7** The inlet is the plane `z` = -16.72194 cm through Table II hub point 16 (`r` = 15.28816 cm): ahead of it the
  hub runs into the spinner nose on the axis (`r` = 0 at points 1 to 4), where a sector cell would degenerate.
- **A8** Ahead of the leading edge and behind the trailing edge the pitchwise lines are at constant `theta`.

## Limits and their sources

Coordinates are of order `r_out` = 1.3716 m. A node computed by the builder and the same place computed by the test from
the CSV files by another route (projection on the polyline instead of the table index) differ by rounding only: the
tolerance table row "Same discrete problem by two routes", `<= 1e-12` relative where only rounding separates the two,
gives `1e-12 r_out` = 1.3716e-12 m for lengths and `1e-12` rad for angles. The gap at the leading and trailing edges is
0.254 cm to half a unit of the published last digit, 0.0005 cm, as ADR 1106 C3 (S1 page 3 and the head of Table I). The
solver's mesh check is its own: `rcfd_mesh::quality::check_mesh` reports errors for an invalid mesh (`Mesh::validate`:
closed cells, positive volumes, orientation) and for a non-orthogonality above 85 degrees (`Thresholds::default`), and
`FvGeometry::new` refuses a cyclic pair that its `periodic_map` cannot pair.

## Checks

Test file `crates/rcfd-fv/tests/f1193_lscc_passage_mesh.rs`; the registered run is the gate G.

| Id | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| K1 | a1, a4: on M1, every node of the patch `blade` lies on one of the six sections of Table I: its `(z, r)` within the limit of the section's meridional polyline, and its `theta` equal, at that place, to `theta_1`, `theta_2 + P`, `(theta_1 + theta_2)/2` or that plus `P`, interpolated in the table; each of the six sections carries blade nodes (`k1_blade_nodes_lie_on_the_tabulated_sections`) | 1.3716e-12 m; 1e-12 rad; 6 of 6 sections | tolerance table, "Same discrete problem by two routes" (rounding only) | 2e-16 m; 2e-15 rad | about 1000 | code verification |
| K2 | a2: on M1 and M2, at the leading and the trailing edge the distance from the tip node to the shroud node at the same `theta` is 0.254 cm; every tip node (blade node on section 6) has a shroud node at the same `theta` (to 1e-12 rad) and between the two exactly `n_gap - 1` mesh nodes at that `theta` on the segment (the gap is open and meshed over the whole tip) (`k2_tip_gap_is_the_tabulated_gap_and_is_meshed`) | 0.0005 cm; every tip node; `n_gap - 1` nodes | S1 page 3 and ADR 1106 C3 (half the last digit); acceptance of F-1193 | 0.00004 cm (0.25396 and 0.25408 cm) | 12 | code verification |
| K3 | a1, a3: on M1 and M2, every node of `hub` lies on the hub curve (A1), every node of `shroud` on the casing polyline, every node of `outlet` at `r` = 1.3716 m, every node of `inlet` at `z` = -0.1672194 m, and every node of `blade` at `r` <= 0.762 m (no blade in the diffuser) (`k3_flow_path_and_vaneless_diffuser_to_r_137_16_cm`) | 1.3716e-12 m each | tolerance table, "Same discrete problem by two routes" | 2e-16 m | about 1000 | code verification |
| K4 | a1, a5: on M1 and M2, `periodic_low` and `periodic_high` are cyclic partners with the rotation `2 pi / 20` about `z`; they have equal face counts; every node of `periodic_low` rotated by it lies on a node of `periodic_high`, every face centre on a face centre one to one, and the face areas agree (`k4_cyclic_pair_matches`) | 1.3716e-12 m; areas 1e-12 relative | tolerance table, "Same discrete problem by two routes" | 5e-16 m | about 3000 | code verification |
| K5 | a6: on M1 and M2, `check_mesh` reports no error (the solver's validity and non-orthogonality limit), `FvGeometry::new` succeeds and `periodic_pairs` pairs every face of the cyclic pair, every boundary face is on a named patch (no `defaultFaces`) (`k5_mesh_passes_the_solver_mesh_checks`) | 0 errors; largest non-orthogonality <= 85 deg | the solver's own checks (`quality::Thresholds::default`, `FvGeometry::new`); acceptance of F-1193 | 0 errors; 65 deg | 1.3 | code verification |
| N1 | negative controls (`n1_negative_controls`): (a) the builder refuses a zero count and sections of unequal length, with an error; (b) M1 with its cyclic rotation set to `2 pi / 19` is refused by `FvGeometry::new` and the K4 measure gives at least 1e-3 m; (c) the K1 measure on a copy of M1 with one blade node turned by 1e-9 rad gives at least 1e-10 | as stated | the limits of K1 and K4, the other way round (tolerance table, negative controls) | as stated | exact | code verification |
| D | defaults: `git diff --name-status 4ef80ad17..<head>` names added files only (this ADR, the builder, the test and its patch, the proposal file) and the one changed file `crates/rcfd-mesh/src/lib.rs` with one added line; no existing test, golden or hash table | no other change | rule 3; tolerance table, "Bit-identity of default output" | none | exact | unchanged default output |
| G | the gate: every test of K1 to K5 and N1 is in the test log of the run as ok, and the set of failed tests of the run holds no test that is not failed in the base run 49646095945 at c7260ba40 (failed there, as ADR 1106 Addendum 2 read them: `feature_registry_f1112` and `feature_registry_f1113` `z3c_solid_files_accepted_and_no_violation`, `rcfd_workspace` `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`, `sa_beam_opt_ins_default_f672_bits` `b_m_the_record_of_main`) | as stated | the brief, Task 4 | as stated | exact | unchanged default output |

A failed test outside the base's set is this work's miss until shown otherwise, with the evidence. The brief also names
run 49811001639; that is a run of the branch `gate/gate-red-four-test-fixes`, not of main, and is not the base. The gate G
is made once, on the final head: `git push origin HEAD:refs/heads/gate/f1193-lscc-impeller-passage-mesh`, `gh workflow
run gate.yml --ref gate/f1193-lscc-impeller-passage-mesh -f os=windows-latest -f shards=4`; the branch is deleted from
origin after its run is read. Locally only: `cargo check`, fmt and clippy of `rcfd-mesh` and `rcfd-fv`, the new test
file, each mutation against the test that should catch it, with `CARGO_BUILD_JOBS=2`. No check needs an ignored test or
a timing. The worst frame flux `|(Omega x r).S| / (|Omega| |r| |S|)` of the `hub` and `shroud` faces is printed by K5 as
information for F-126 (question 1); it has no limit here.

## Negative controls and mutations (rule 16)

Negative controls: N1 (a), (b), (c).

Mutations, each on a scratch copy of the head, each against the one named test:

- **M1 (committed as `crates/rcfd-fv/tests/f1193_lscc_passage_mesh.mutation.patch`)**: in the builder the upper seam
  node is put at `theta_1 + P` instead of `theta_c + P`. Expected: `k4_cyclic_pair_matches` fails.
- **M2**: the blade-side `theta_1` of a station is taken from the table point after `u` instead of interpolated.
  Expected: `k1_blade_nodes_lie_on_the_tabulated_sections` fails.
- **M3**: the casing node of the gap is put halfway between the tip and the casing. Expected:
  `k2_tip_gap_is_the_tabulated_gap_and_is_meshed` fails.
- **M4**: the downstream stations stop at `(n_down - 1)/n_down` of the arc length. Expected:
  `k3_flow_path_and_vaneless_diffuser_to_r_137_16_cm` fails.

## Decision rule

Done for the registered part if every clause holds in the registered run with no amendment, the defaults are
bit-identical and each mutation is caught; partial otherwise. The registered part is the whole acceptance, with a6 read
as question 1 says; the expected verdict is **done**. A miss of any of K1 to K5, N1, D or G, or a mutation not caught, is
recorded as such.

## Not covered

No case file and no case-tree generator key (F-126 registers its run, its mesh counts and its keys); no cell zones for
the rotating and the stationary part (the interface between the trailing edge and station 2 is F-126's choice); no
near-wall clustering; no mesh convergence; no fillet (A5). The mesh is built in memory and not written to a file.

## Open questions for the maintainer

1. **Which checks are "the mesh checks of the solver that F-126 runs it on" (a6).** The solver of the F-126 run is not
   yet registered. The MRF zone of the solver (ADR 0008, ADR 0113) refuses every zone whose boundary faces are not
   surfaces of revolution about the axis (limit 1e-6), which refuses any blade wall; MRF on a bladed passage is another
   part of F-126 (f126-mrf-bladed-passage). The hub and shroud faces of a blade-fitted passage are chord faces whose
   frame flux along the blade is not zero either. Options: (a) the checks every solver of rcfd makes of any mesh, as
   registered (`check_mesh` without errors, `FvGeometry::new` and the cyclic pairing); (b) also the MRF revolution check,
   which needs a different discretisation of hub and shroud along the blade and waits for the bladed-MRF part of F-126.
   Recommendation: (a), with the frame flux of hub and shroud reported as information for F-126. Not taken on the
   standing instruction: it reads the scope of the acceptance (rule 6), so it stays open; the registration checks (a).

## Addendum 1 (2026-12-16): results before the gate

Written after the code and the local runs below, and before the gate G; the gate's result and the decision are Addendum
2. Commits so far: the registration alone (f0efd7603), then the builder, the `lib.rs` line and the test (6141e6ff5), then
this addendum with the mutation patch and the proposal file. Nothing of the registration was amended.

Local runs, release profile, `CARGO_BUILD_JOBS=2`, target folder in the scratch folder. The first build failed to
compile (a borrow in the builder); the first run that compiled gave 6 passed, 0 failed, 0 ignored. After it, `rustfmt`
and two clippy fixes (a type alias in the builder and in the test, `map_or` for the MSRV 1.75) changed the layout of
both files and no number or limit; the run after them gave the same 6 passed.

| Id | Check | Limit | Measured | Met |
| --- | --- | --- | --- | --- |
| K1 | M1, blade nodes on the sections | 1.3716e-12 m; 1e-12 rad; 6 of 6 | 1.1e-16 m; 4.4e-16 rad; 6 of 6 sections carry blade nodes | met (local; the registered run is G) |
| K2 | M1 and M2, the gap at the edges; every tip node with a shroud node above and `n_gap - 1` nodes between | 0.0005 cm (5e-6 m); every tip node; 2 nodes | 6 edge tip nodes, largest `abs(gap - 2.54 mm)` 8.0e-7 m (0.25396 and 0.25408 cm); 162 tip nodes each with its shroud node and 2 nodes between, on both meshes | met (local) |
| K3 | M1 and M2, hub, shroud, outlet, inlet, blade radius | 1.3716e-12 m each | hub 2.2e-16, shroud 1.2e-16, outlet 2.2e-16, inlet 0, blade beyond 0.762 m 1.1e-16 m | met (local) |
| K4 | M1 and M2, the cyclic pair | 1.3716e-12 m; areas 1e-12 | 408 (M1) and 588 (M2) face pairs, one to one; nodes 3.3e-16 m, centres 6.5e-16 m, areas 6.5e-14 relative | met (local) |
| K5 | M1 and M2, the solver's mesh checks | 0 errors; non-orthogonality <= 85 deg | 0 errors, `FvGeometry::new` and `periodic_pairs` succeed, no `defaultFaces`; M1 10352 cells, M2 16672; largest non-orthogonality 78.35 deg on both (49 and 59 faces above the warning level 70 deg), skewness 2.46, aspect ratio 184.5, volume ratio 50.8 / 31.6 | met (local); the estimate was 65 deg, the margin is 1.08, not 1.3 |
| N1 | negative controls | as stated | (a) both refused; (b) `FvGeometry::new` refuses, K4 node measure 2.27e-2 m; (c) K1 measure 1.0e-9 rad | met (local) |
| D | defaults | added files and one line of `lib.rs` | given in Addendum 2 on the final head | Addendum 2 |
| G | the gate | as registered | not yet run | Addendum 2 |

Information for F-126 (no limit): the worst frame flux `|(Omega x r).S| / (|Omega| |r| |S|)` is 2.66e-4 on `hub` and
1.35e-3 on `shroud`, against the 1e-6 of the MRF revolution check (question 1). The gap at the tip nodes inside the blade,
measured along the element, runs from 0.2209 to 0.2604 cm: the tip nodes between two table points lie on the chord of
section 6 and the casing nodes on the chord of Table II, and the two chords sag differently (A2, A4); only the edges were
registered against 0.254 cm.

`cargo test -p rcfd-mesh --release --lib`: 77 passed, 2 ignored. `cargo fmt -p rcfd-mesh -p rcfd-fv -- --check`: exit 0.
`cargo clippy -p rcfd-mesh -p rcfd-fv --all-targets --locked -- -D warnings`: exit 0.

Mutations, on a scratch copy of 6141e6ff5 (`git archive` of `Cargo.toml`, `Cargo.lock`, `crates`, `rustfmt.toml` and
`validation-data`), where the six tests passed unmutated; each run with `-- --exact <test>`:

| Mutation | Test that must fail | Result |
| --- | --- | --- |
| M1, upper seam at `theta_1 + P` (the committed patch) | `k4_cyclic_pair_matches` | caught: "face 32951 matched twice" (the K4 one-to-one matching) |
| M2, `theta_1` from the next table point | `k1_blade_nodes_lie_on_the_tabulated_sections` | caught, but by the builder: `Mesh::from_cell_faces` refuses the folded mesh ("a directed edge appears twice"), before the K1 measure |
| M3, the gap's casing node halfway | `k2_tip_gap_is_the_tabulated_gap_and_is_meshed` | caught, but by the builder, as M2 (the top gap node falls below the one under it) |
| M4, downstream stations stop at `(n_down - 1)/n_down` | `k3_flow_path_and_vaneless_diffuser_to_r_137_16_cm` | caught: outlet off by 2.56e-2 m |

Deviations: the largest non-orthogonality (78.35 deg) is above the registered estimate (65 deg) and within the limit;
M2 and M3 are caught by the mesh validation inside the builder, not by the measure their test computes (N1 (c) shows
that the K1 measure itself sees a 1e-9 rad displacement).

Size (agent), actual so far: done; 0; 0; 1; 190000

### For the lead: roadmap entries

Status proposed for F-1193: done (if the gate G is met; Addendum 2 decides). Note entry:

> ADR 1158, 2026-12-16, done: rcfd_mesh::radial_impeller builds one of the 20 passages of the NASA LSCC from Tables I and II with the tip gap and the vaneless diffuser to r = 137.16 cm; blade nodes on the sections to 1.1e-16 m and 4.4e-16 rad, cyclic pair to 6.5e-16 m, gap 0.254 cm at both edges to 8e-7 m, solver mesh checks without errors (non-orthogonality 78.4 deg), 4 of 4 mutations caught.

No follow-up item is proposed: the case-tree key, the cell zones and the MRF on a bladed passage belong to the run of
F-126 (ADR 1106, "What the run waits for").

## Addendum 2 (2026-12-16): the gate, the decision

I made the registered run G once:

1. `git push origin HEAD:refs/heads/gate/f1193-lscc-impeller-passage-mesh` at 530fb0ee6 (the head with Addendum 1).
2. `gh workflow run gate.yml --ref gate/f1193-lscc-impeller-passage-mesh -f os=windows-latest -f shards=4`, which started run **49887824558**.

The run's conclusion is success. I read its jobs and the artifacts `gate-windows-latest-530fb0ee6...-shard-1` to `-shard-4` (`test.log`). I also read the base run's artifacts (49646095945 at c7260ba40). The branch was then deleted from origin. This addendum is the only commit after the head the gate tested, and it changes this file alone.

| Id | Check | Limit | Measured | Met |
| --- | --- | --- | --- | --- |
| K1 | `k1_blade_nodes_lie_on_the_tabulated_sections` | as registered | ok in the gate's log (shard 2); numbers in Addendum 1 | met |
| K2 | `k2_tip_gap_is_the_tabulated_gap_and_is_meshed` | as registered | ok (shard 1) | met |
| K3 | `k3_flow_path_and_vaneless_diffuser_to_r_137_16_cm` | as registered | ok (shard 3) | met |
| K4 | `k4_cyclic_pair_matches` | as registered | ok (shard 4) | met |
| K5 | `k5_mesh_passes_the_solver_mesh_checks` | as registered | ok (shard 2) | met |
| N1 | `n1_negative_controls` | as registered | ok (shard 1) | met |
| D | `git diff --name-status 4ef80ad17..530fb0ee6` | added files and one line of `lib.rs` | five files added: the builder, the test, its patch, this ADR and the proposal file. One file changed: `crates/rcfd-mesh/src/lib.rs`, 1 line added, 0 removed. No existing test, golden or hash table was touched | met |
| G | the gate, run 49887824558 | this work's tests ok; no failed test outside the base's | the six tests ok. Shards 1 to 4: 1730, 1732, 1736 and 1735 passed, 0 failed in each. The base run's four failed tests are not failed here either (the fix of `gate-red-four-test-fixes` is in the base of this branch) | met |

Mutations: 4 of 4 caught (Addendum 1). No amendment was made, no limit changed, and no test was ignored, removed or run again to pass.

**Decision by the registered rule: done** for the registered part. Every check holds in the registered run, the defaults are untouched and each mutation is caught. The registered part reads clause a6 as question 1, option (a). That question is open with the maintainer, so the verdict depends on the answer:

- **(a):** F-1193 is done.
- **(b):** F-1193 is partial. Clause a6 then also needs the MRF revolution check on hub and shroud, which this mesh does not pass: frame flux 2.66e-4 on `hub` and 1.35e-3 on `shroud`, against 1e-6. That check also refuses every blade wall until the bladed-MRF part of F-126 is in. The gap would read: "The mesh is built and checked (ADR 1158); its hub and shroud faces along the blade are chord faces with frame flux 2.7e-4 / 1.3e-3 of Omega r S, above the 1e-6 of the MRF revolution check, which waits on MRF on a bladed passage (F-126)."

Size (agent), actual: done; 0; 0; 1; 200000

## Answer of the maintainer (2026-12-16)

On question 1, which mesh checks clause a6 means, the maintainer answered on 2026-12-16: reading (a). By the decision of Addendum 2,
F-1193 is **done**. No result above changes. Entered here on 2026-12-22 on the lead's request, from the lead's record of the answers of that evening.
