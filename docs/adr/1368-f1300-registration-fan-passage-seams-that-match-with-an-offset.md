# ADR 1368: F-1300 registration: fan passage seams that match with an offset along the seam

Status: **REGISTERED 2026-12-22, before any product code and before the registered run.** The numbers below come from a Python model, its mesh read by an existing release build, and are disclosed. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1300-offset-seams.md` ([the brief](briefs/f1300-offset-seams.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1300-offset-seams` at c270800b9.
Scratch folder `E:/projects/cfd/w49i-work/f1300-offset-seams-scratch`.

Size (agent): done; 0; 0; 0; 200000

## Why

Seams that match node by node cannot bring a 120 mm fan below about its stagger ([ADR 1367](1367-f1267-registration-c-grid-fan-passage-angle-and-its-lower-bound.md)): 77.6 degrees at the tip of `rom_reference()`, and the best measured mesh of `ComputerFan::default()` had 81.4. Acceptance of F-1300: behind an opt-in key both reach at
most 70 degrees and a skewness of 4 on a mesh that a case file builds, the seam pair conserves, uniform flow and solid-body swirl stay as exact as on a matching seam, and default bits stay.

## The lower bound, first

In the unrolled plane of one layer let `P` be the pitch there, `g` the stagger, `n` the direction across the blade-to-blade channel (normal to the chord) and `t` the chord. A line leaves the suction side at the chord length `t_S`; the line that continues it behind the seam reaches the next blade's pressure side at `t_P`. The **offset**
is `D = t_S - t_P`. From blade to blade the walk along the cells between two such lines moves `P cos g` along `n` and `P sin g - D` along `t` (blade thickness left out), so its direction stands at

    beta(D) = atan( |P sin g - D| / (P cos g) )

from `n`. Let every line the walk crosses have its normal within `f` of `n`, and every step its centre-to-centre vector within `a` of that normal. Then every step lies in the cone of half-angle `a + f` about `n`; a cone below 90 degrees is convex, so the sum of the steps lies in it too, and

    a >= beta(D) - f.

- `D = 0` is a matching seam: `beta = g`, the bound of ADR 1367. That ADR left `f` out; it assumed lines that follow the blade, where `f = 0`.
- `beta <= 70` needs `D >= P (sin g - cos g tan 70)`; `D = P sin g` makes the crossing square. An offset that is too long is as bad as one that is too short.
- `D` is one node count for all radii, `P sin g` is not: it grows from 12 to 46 mm from hub to tip of the default fan. So hub and tip share the error, too long at the hub and too short at the tip.

It bounds the C block between two blades. It says nothing about the inlet and outlet blocks or the faces between layers, and a mesh can be worse than it.

## Diagnosis (disclosed probe)

`plane.py`, `grid2.py`, `full.py` in the scratch folder build the design below in Python; `foam.py` writes the mesh as OpenFOAM files, and `rcfd check-mesh` of an existing release build read them.

| Fan, offset | Cells | Angle | Skewness | Aspect | Volume ratio | Smallest volume |
| --- | --- | --- | --- | --- | --- | --- |
| `ComputerFan::default()`, 26 nodes | 102420 | **67.4** | **1.41** | 119 | 14.2 | 7.1e-14 m3 |
| `rom_reference()`, 45 nodes | 121572 | **59.0** | **2.25** | 174 | 12.6 | 7.0e-14 m3 |
| default, `camber_seam_h` (matching), 123588 cells, ADR 1367 | | 81.4 | 1.4 | | | |

The seam is an exact rotation image: 1.4e-17 m. On walks with both ends on the blade (default fan; hub, mid-span, tip) the direction of the walk is within 2 degrees of `beta(D)`, which goes from -21 at the hub to 39 at the tip.

**The margin is thin and depends on the counts.** Energy power 1, 2, 3, 4: 78, 75, 67.4, 65.6 degrees for the default fan, but power 4 costs `rom_reference()` a skewness of 3.5 and power 6 one of 4.6. With `n_side` 12 the default fan has 74.5; with `n_chord` 30 and `n_side` 10, 75 to 78; on the counts of [ADR 0118](0118-wave46a-computer-fan-schema-checker-perturbations.md), 85 to 87, where
thin wall cells are warped over long span cells. An offset chosen by equal error at hub and tip gives 75 to 76. The construction does **not** hold 70 degrees on every mesh.

**Flow** (same build, 16457 and 19103 cells, the test blade of row S: staggers 30, 35, 40, no blade in the passage), on offset 0 (80.1 degrees) and offset 9 (69.0):
uniform flow errs by 2.8e-15 and 3.4e-15. A solid-body swirl of 20 rad/s with `upwind` (1.16 m/s at the tip) errs by 0.110 and 0.061 m/s at most and 0.034 and 0.020 in the mean: the offset does not add an error, the squarer cells take one away. `h_slit` on the default fan diverges on the same swirl.

## Where one-to-one seams are assumed

Found by reading. The new construction keeps one property on which most places rest: **every seam node and face still has exactly one partner, and that is its exact rotation image**. Only the relation of the grid indices changes.

| Place | How it pairs | Verdict |
| --- | --- | --- |
| `fan_cgrid.rs`: `Layout`, `seam_nodes`, `smooth_layer`, `write_layer`, `radial_filter`, `folded_quad`, patch tags | node `i` with `n_i - i` | **not usable; left untouched**, the new construction is a module of its own |
| `mesh_preview.rs` `fan_cells` (`case.facts`, F-989) | count formula of the C-grid | **changed**: the count depends on the offset; the generator gives it |
| `fan_case.rs`, `c_grid_grading` | options of the old wake and span cells | **refused by name** when not at its default |
| `FvGeometry::periodic_map`, `periodic_pairs` | nearest rotated face centre, one to one, error otherwise | safe |
| `gradient.rs` `periodic_partner_points`; `field.rs`; `bc.rs`; `simple.rs`; `pimple.rs`; `pressure.rs`; `sources.rs`; `viscoelastic.rs`; `turb/eddy.rs`; `turb/wall.rs` | the maps of `FvGeometry` | safe |
| `fv/smoothing.rs`, `fv/coupled.rs`, `overset.rs`, `mesh_interfaces.rs`, `sim/adapt.rs`, `inflate.rs`, `mesh/edit.rs`, `particles/tracker.rs` | refuse periodic patches, whatever the seam | refused by name already |
| `sliding_periodic.rs` | joins patches on one plane or cylinder over one pitch; keeps seam patches with partner and rotation | safe: it pairs no seam nodes |
| `sliding` for this passage | needs an interface surface | not applicable: the passage has none |
| `native_mesh.rs` | writes partner name and rotation bits | safe (row F1) |
| `periodic_pairs.rs` for file meshes | names, axis and angle, then `FvGeometry` | safe; used by the probe |
| `mesh/partition.rs`, `api/decomp.rs`, `rcfd-dist` | graph of internal faces; seam faces are boundary faces | safe: no pairing. A pair may be cut, as today |
| `check_mesh`, `rcfd check-mesh`, `inspect_mesh` | internal and boundary faces, no pairs | safe; so they do **not** see the angle across the seam (row Q3) |
| `openfoam.rs` writer | `cyclic` and `neighbourPatch`, no rotation, faces in patch order | as today: the rotation is lost for every fan mesh; not repaired here |
| `vtk.rs`, `gmsh.rs`, `cgns_write.rs`, `view.rs`, `workspace/build/fan.rs` | patch names or kinds | safe |
| `validate_case.rs` (VC230), `mesh_exclude.rs`, `mesh/subset.rs`, `mesh/transform.rs`, `rotor_rules.rs`, `frame_motion.rs` | extent and area of the pair, pairs of `FvGeometry`, or the rotation | safe |
| `comp.rs`, `vd.rs`, `init.rs` (potential flow), `vof.rs`, `acoustic_wave.rs` | refuse any periodic patch | refused by name already |
| `mixing_plane.rs`, `post/turbo.rs` | bands and circles, no seams | safe |
| `rcfd-fem` `cyclic.rs` | solid models | not reached by this mesh |

So the lead's doubt was right in one place: the count estimate would have been wrong.

## Remedies

| Remedy | Verdict |
| --- | --- |
| **offset with exact partners, taken up at the outlet** | **chosen**: the solver sees an ordinary rotational pair |
| seams that do not match, with interpolation | rejected: a new interface in the solver, and conservation to prove |
| give up the match on the wake, as Arnone, Liou and Povinelli do (ADR 1367, amendment 1) | rejected: interpolates across the wake |
| `h_slit` | 78 to 86 degrees on these fans (ADR 1365) |
| offset taken up in the inlet block | not tried |

## Design

**D1. Key.** A new value `offset_seam` of `mesh.fan.c_grid_construction`, the default stays `pursuit`. New module `crates/rcfd-mesh/src/fan_offset.rs`. Counts are those of the C-grid; `front_gap` is not used (the front edge follows from D4), and the documentation says so.

**D2. Blocks**, per layer. The C block wraps the blade with `n_chord` cells a side and carries on behind the trailing edge for `n_wake = n_down / 2` cells, where it **ends in a cap**. The front block runs from the inlet to the nose, between the suction node `u_s` and the pressure node `u_p = n_nose`. The outer line behind these nodes is the seam: suction node
`u_s + x` is the partner of pressure node `u_p + x`. So the offset is `m = u_s - u_p` nodes, and the pressure side has `m` nodes left at its tail. The outlet block, `n_down - n_wake` cells long, takes these `m`, then the cap (`2 n_side`) and runs to the outlet plane with `m + 2 n_side` cells across the pitch. The tip gap has the core block of ADR 0068.

**D3. Offset from pitch and stagger.** `u_s` is the largest node for which `P sin g - D` is nowhere below `-P cos g tan 20` at the master radii of D4: as long as possible without overshooting by more than 20 degrees. If `beta` is then above 70 anywhere, or no `u_s >= u_p` exists, the build is refused at `mesh.fan.c_grid_construction` with the number.

**D4. Nodes.** At five Chebyshev points between neighbouring blade stations the layer's nodes minimise `sum mu^3` over the corners of all cells, `mu = (|a|^2/r + |b|^2 r) / (2 det(a, b))`, `r` the wanted ratio of the sides, `mu = 1` for a right angle of that ratio. Fixed: blade, wall stack edge, wake cut; inlet and outlet nodes slide in `s`. A partner pair is one unknown.
The minimiser is L-BFGS; a regularised determinant first removes folds. Other radii are interpolated in `r`, so neighbouring layers cannot step apart; then the exact wall stacks `h1 g^q` along the in-plane normal are put back on the blade and the rows beyond graded. The tip gap extrudes the tip layer.

**D5.** Refused by name: folded layers, cells without volume, `c_grid_grading` not `capped`, `n_down < 2`, `n_side < n_bl + 2`, and what the C-grid refuses.

**D6.** `mesh_preview::fan_cells` asks the generator's count. `docs/meshing.md`, `docs/case-schema.md`, the inventory's enumeration.

## Checks

`crates/rcfd-api/tests/offset_seam_f1300.rs`. *Both* are `ComputerFan::default()` and `rom_reference()` as `axial_fan(0, 0.03, 0.04)`, written as a case file with `n_up` 14, `n_chord` 40, `n_down` 20, `n_side` 14, `n_nose` 4, `n_core` 2, `n_span` 30, `n_gap` 12, `n_bl` 4, growth 1.2, first cell 5e-5 m.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| Q1 | both: largest non-orthogonality | `<= 70` degrees | acceptance, SV101 | 67.4, 59.0 | 2.6 degrees | code verification |
| Q2 | both: largest skewness | `<= 4` | acceptance, SV102 | 1.41, 2.25 | 1.8 | code verification |
| Q3 | both: the angle across the seam pairs, from the two owner centres | `<= 70` | SV101; `check_mesh` does not see it | 54.7, 48.2 | 15 degrees | code verification |
| Q4 | both: aspect ratio; errors of the quality report | `<= 1000`; none | SV103 | 119, 174; none | 5 | code verification |
| B1 | both, layers 0, 15, 30: every walk with both ends on the blade has its worst in-plane angle `>= beta - f`, both measured on the mesh | all | the bound above, a theorem | holds | exact | solution verification |
| B2 | same walks: direction of the walk against `beta(D)` from pitch, stagger and offset | within 4 degrees | the thickness left out | 2 | 2 | solution verification |
| B3 | offsets of the rule; `beta(0)` and largest `beta(D)` over the span | 26 and 45 nodes; above 61 and 77; below 50 | D3, the diagnosis | 26, 45; 62, 77.6; 47, 47 | 1 to 3 degrees | code verification |
| P1 | both: seam nodes and faces against the rotated partner; `FvGeometry` pairs all | `<= 1e-12` m; all | acceptance; ADR 0068 | 1.4e-17 | large | code verification |
| P2 | offset passage of S, swirl: over every pair the sum of the mass fluxes and the rotated sum of `rho phi u + p S`, against the sum of absolutes over the seam | each `<= 1e-12` | acceptance; `CLEAN` of `seam_flux_w33a.rs` | round-off | not probed | code verification |
| S1 | uniform flow through the empty passage of the test blade, offset 0 and 9, on 400 iterations | `<= 1e-8` of the speed | ADR 0068 S1' | 1e-15 | 1e7 | code verification |
| S2 | solid-body swirl there, `upwind`, 1500 iterations: largest and mean error, offset 9 against offset 0 | each `<=` 1.1 times | acceptance, "as exact as" | 0.55, 0.59 | 1.9 | solution verification |
| W1 | both: wall cells on the blade, `h1 g^q` along the in-plane normal for `q < n_bl`, layers to the tip | `1e-9` of the height | the brief: no lost boundary layer | exact by D4 | large | code verification |
| W2 | both: total volume, blade included by formula, against annulus sector less blade | within 0.2 percent | same passage; W3 of ADR 1367 | 0.014 (default) | 14 | code verification |
| N1 | key absent and the four old values: `baseline_hashes`, `case_hashes_w48u`, `fan`, `fan_cgrid`, `cgrid_case_w34a`, `cgrid_w34a`, `rules_w19c`, `docs_site` unedited; `fan_cgrid.rs` changes visibility only | 0 failed | rules 3 and 7 | 0 failed | exact | unchanged default output |
| N2 | refusals of D3 and D5: a fan of stagger 85; `c_grid_grading`; `n_down` 1 | at the named key | D3, D5 | named | exact | code verification |
| F1 | case, library and native-file route | equal mesh hash | the audit | equal | exact | code verification |
| F2 | `cell_estimate` against the built count, both | equal | D6 | equal | exact | code verification |

Rows without a limit, printed: cell count, smallest volume, shortest edge, wall distance of the first centre on blade, hub and shroud, volume ratio, mean angle, faces above 60 degrees, build time not. And the same on the counts of ADR 0118, where the model has 85 to 87 degrees.

*Checked for degeneracy:* S compares one construction with itself at two offsets, so nothing but the offset differs; offset 0 has 80 degrees in the model and the bound is not trivial there. B1 is a theorem and cannot fail on a sound mesh; it checks the mesh reader and the walk, B2 the formula. Q1 is met by the model, not yet by the Rust code.

### Mutations

- MU1 the rule returns offset 0: Q1 or a refusal. Committed beside the test.
- MU2 the partner of a seam node is one node further along: P1.
- MU3 the wall stack uses growth 1: W1.
- MU4 the preview keeps the old formula: F2.

## Decision rule

Every row with a limit met in its one registered run and each mutation caught: **done**. A missed row is recorded with its limit, becomes an ignored `*_known_miss` test, and the item is **partial**.

## What is not covered

- No accuracy: no solution is compared with a measurement, and no turbulent or bladed flow is run.
- Other counts: see the thin margin. The default passage of `mesh.fan` (five blades, low stagger) comes out at 120 to 140 degrees in the model; for it `smoothed` is the construction (ADR 1367).
- One offset for the whole span. The export to OpenFOAM keeps its old gap.
- The case that ships is not changed.

## Follow-up proposed

> Follow-up: An offset-seam fan passage that keeps 70 degrees on coarser meshes. Deps: F-1300. Acceptance: Every limit not stated here is registered in the ADR before the run. ComputerFan::default() and rom_reference() with c_grid_construction = offset_seam stay at or below 70 degrees and a skewness of 4 on at least three registered sets of counts between 40000 and 200000 cells, or the ADR names the faces that prevent it (thin end-wall cells warped over long span cells are the known candidate) with their measured values; the mesh of the counts of F-1300 keeps its hash.

## Amendment 1 (2026-12-22, before the product code was compiled and before the registered run)

Two sentences of the design did not say what the model does; the numbers above are the model's, so the text follows it. No row, limit or mutation changes.

- **D3**: the overshoot of at most 20 degrees is asked of the seam's upstream end (the pair `u_s`, `u_p`), not of every pair. On the walks of the diagnosis later pairs overshoot by up to 21.4 degrees at the hub. The refusal above 70 degrees looks at every pair.
- **D4**: the wake cut is not fixed. Its nodes move with the energy as one shared line; only the blade and its stack edge are fixed.

Also stated now: the rule can end at an offset of 0, a matching seam, when the stagger is small.
- **B1**: with an offset of 45 nodes no walk of `rom_reference()` has both ends on the blade, so the row would have been empty for it. B1 now also takes the walks whose suction end lies on the wake strip; the theorem holds for them too. B2 keeps to walks with both ends on the blade, so it is read on the default fan alone. "Largest `beta(D)`" of B3 is the rule's value, over all pairs and master radii.

## Amendment 2 (2026-12-23): two faulty set-ups in the registered run, and their correction

Written after the registered run on a9deb906b (release, two test threads) and before the corrected one. In that run Q, B, P1, W and F passed; N2, S1 and S2 with P2 stopped at their set-up, so **no limit of N2, S1, S2 or P2 was measured**. Both faults are mine, and neither is in the product code. Limits, mutations and the decision rule stay.

- **N2, stagger 85.** `mesh.fan` refuses every stagger of 80 degrees and more before the generator is asked, at `mesh.fan.station_stagger`. The case the row is about, a blade no single offset can serve, is a strong twist: staggers 0, 40 and 79. By the formula the hub allows an offset of about 7 mm of its 22 mm chord, and the same nodes leave the tip at about 76 degrees. The other two refusals of N2 were not reached and are asked again unchanged.
- **S and P2, the matching mesh of the test blade.** The generator refused it: cell (33, 5) of the C block is folded near the tip. The model had built and run that mesh, because it has no such check; asked now, it has a corner of sine -0.13 there. So the reference numbers of the flow probe above (offset 0) came from a mesh with cells that are not convex. The refusal is right.

Searched with the model, mesh only, no flow: the smallest sine of a corner with offset 0 and 9 on the same blade is -0.13 and 0.19 with `n_nose` 3, **0.058 and 0.19 with `n_nose` 4**, -0.04 and 0.14 with 5; blades of less stagger are worse. **`n_nose` is 4 now; nothing else of row S changes.** Largest angles in the model 75.0 (offset 0) and 69.0 (offset 9). No flow was run on these two meshes before this amendment.

What this does to S2: the matching mesh is valid but still has one sharp corner, so "at most 1.1 times its error" is not a hard test. The error of the same swirl on the same blade with the older matching construction `smoothed` (`n_nose` 6 for it, as it folds with few) is therefore printed beside it, as an ignored test without a limit.

The corrected run is one run of N2, S1 and S2 with P2. The passed rows are not run again for the decision.

## Addendum 1 (2026-12-23): results

Registered run on a9deb906b: Q, B, P1, W, F. Corrected run of N2, S1, S2 and P2 on 2b4ead11e (amendment 2). The library is the same in both. Release, two test threads, own target folder; clippy came first and changed three forms without a change of behaviour.

| Id | Limit | Measured (default, `rom_reference`) | Met |
| --- | --- | --- | --- |
| Q1 | `<= 70` degrees | 67.39, 58.98 | yes |
| Q2 | `<= 4` | 1.41, 2.29 | yes |
| Q3 | `<= 70` | 55.2, 50.4 | yes |
| Q4 | `<= 1000`; none | 118.6, 174.2; none | yes |
| B1 | worst step `>= beta - f` | above it by 15.7 (60 walks), 59.9 (3 walks) | yes |
| B2 | 4 degrees | 1.2 (default fan alone) | yes |
| B3 | 26, 45; `> 61`, `> 77`; `< 50` | 26, 45; 62.0, 77.6; 47.0, 46.9 | yes |
| P1 | 1e-12 m; all | 1.8e-16 m at most; 1848 and 1050 pairs, all | yes |
| P2 | 1e-12 | worst pair 1.2e-17 (mass), 1.8e-17 (momentum) | yes |
| S1 | 1e-8 | offset 0: 3.2e-15; offset 9: 2.7e-15 | yes |
| S2 | 1.1 times | largest 0.594 (0.0609 against 0.1024 m/s), mean 0.599 | yes |
| W1 | 1e-9 | 1.6e-13 | yes |
| W2 | 0.2 percent | -0.012, -0.004 | yes |
| N1 | 0 failed | 0 failed; beside the registered files also `rcfd-api` library (169), `fan_cgrid_case`, the schema and byte-identity tests of ADR 0730, `case_facts_estimate_files_adr0844`, `c_grid_angle_f1267`, `tutorials` and `inspect_mesh_families_f1158`; `fan_cgrid.rs` changes one visibility | yes |
| N2 | the named key | all three | yes |
| F1, F2 | equal | equal; 102420 and 121572 cells | yes |

**The mesh, without a limit:**

| | `ComputerFan::default()` | `rom_reference()` |
| --- | --- | --- |
| cells | 102420 | 121572 |
| smallest volume | 7.11e-14 m3 | 7.01e-14 m3 |
| shortest edge | 7.70e-6 m | 7.70e-6 m |
| first centre from the blade | 2.04e-5 to 2.50e-5 m | 2.05e-5 to 2.51e-5 m |
| first centre from hub and shroud | 2.50e-5 m | 2.50e-5 m |
| volume ratio | 14.2 | 12.6 |
| mean angle; faces above 60 degrees | 13.0; 219 | 10.6; 0 |

**The coarse counts of ADR 0118**: default fan 14813 cells, 72.5 degrees, skewness 1.65; `rom_reference()` 16853 cells, 65.2, 4.08. So neither fan is inside both limits there, as said before the run. The model's 85 to 87 degrees on these counts are not the same measure: its worst faces are blade faces against the centre of their own cell, which `check_mesh` does not count. On the registered counts the model's largest angle with those faces included is 67.4 and 61.4.

**Beside S2**, the older matching construction `smoothed` on the same blade (18123 cells, 62.8 degrees, no fold): the same swirl errs by 2.34 m/s at most and 0.128 in the mean, more than either mesh of S2. Why was not looked into; one case.

**B1 has little force.** The worst step lies far above the bound, because the crossed lines turn by 29 to 62 degrees. The bound is not violated, but it is not what limits these meshes; B2 and B3 are the checks of the offset itself.

**Mutations**, on a scratch copy of 2b4ead11e: MU1 caught (offset 0 is refused as folded); MU2 caught, but by the generator, which then lists a face that is no free boundary face, before the test compares anything; MU3 caught by W1; MU4 by F2. 4 of 4. Because MU2 did not reach the comparison of P1, a fifth was added: one seam node moved by 1e-9 m. P1 catches it (1.0e-9 against 1e-12).

**Beside it:** clippy of `rcfd-mesh` and `rcfd-api`, all targets, `-D warnings`: clean. Inventory: regenerated with this branch's own binaries, no difference from the committed file (one appended enum value; the maintainer's standing answer of 2026-12-17). Its vitest was not run: no `node_modules` here. `docs_site`: passed.

**Deviations.** Amendment 2. The row of `mesh_preview.rs` in the audit table reads `fan_cells`; that function is unchanged now, and a new `offset_seam_cells` beside it gives the count, so that the mutation patch of `case_facts_estimate_cgrid_adr0846` still applies. `fan_case.rs` was arranged likewise for the patch of `c_grid_angle_f1267`.

**Cost.** S1 and S2 take about 7 minutes together with two threads and are not ignored; the lead may want S2 ignored in the daily run.

**Not claimed**: accuracy of a flow with a blade, turbulence, other fans or counts. The default margin is 2.6 degrees.

Size (actual): done; 2; 0; 0; not measured

**Decision by the rule: done.** Every row with a limit is met and every mutation is caught. Two set-ups were corrected openly after the first run, before any of their limits had been measured; if the lead reads "one registered run" otherwise, N2, S1, S2 and P2 are the rows concerned.

### For the lead: roadmap entries

Proposed status: done.

> ADR 1368, 2026-12-23, done: mesh.fan.c_grid_construction = "offset_seam" builds a fan passage whose periodic seams match with an offset along the blade, taken from pitch and stagger. ComputerFan::default() comes to 67.4 degrees and a skewness of 1.41 (102420 cells), rom_reference() to 59.0 and 2.29 (121572 cells); matching seams stood at 81 and could not go below the stagger. Seam nodes and faces are exact rotation images, the fluxes of every pair cancel to 2e-17, a uniform flow is exact to 3e-15 and a solid-body swirl errs 0.6 times as much as with matching seams. The solver is unchanged. It does not hold on coarse counts (72.5 degrees at 15000 cells), and no flow with a blade was run.

## Addendum 2 (2026-12-23): S1, S2 and P2 in a test file of their own, the two offsets side by side

On the lead's word, to shorten the suite. `crates/rcfd-api/tests/offset_seam_f1300.rs` is not on main yet, so no accepted test is edited.

- S1, S2 with P2 and the ignored A2 moved to `crates/rcfd-api/tests/offset_seam_flow_f1300.rs`. What both files use (vectors, seam pairs, the native mesh file) is in `offset_seam_common/mod.rs`.
- In S1 and in S2 the matching mesh and the one with nine nodes run at the same time, each on a thread of its own. Meshes, cells, iterations, settings and limits are unchanged. The lines are still printed in the order of the offsets.

**The same numbers.** Every S1, S2 and P2 value, printed to three to five digits, equals that of the corrected run: S1 3.22e-15 and 2.66e-15; S2 1.0238e-1 and 6.0856e-2 at most, ratios 0.594 and 0.599; P2 1.96e-17 and 1.81e-17 at worst.

**Time**, with two test threads on the shared machine, one run each and so no measurement: 410 s for S1, S2 and N2 before, 232 s for S1 and S2 now. The other file takes 69 s.

**Mutations.** None of the five in addendum 1 had been run against S1 or S2: they were caught by Q, P1, W1 and F2. That was a gap, and three were run now, on a scratch copy:

| Mutation of `fan_offset.rs` | S1 | S2 with P2 |
| --- | --- | --- |
| MU5: one line of seam nodes moved by 1e-9 m (the fifth of addendum 1) | passes; the error stays 3e-15 | caught by P2: 1.4e-9 against 1e-12 |
| MU7: the same by 1e-6 m | caught, but by the solver, which refuses the mesh as not periodic | not run |
| MU6: every second layer of the offset mesh sheared by up to 0.3 mm along the axis (69 to 81 degrees) | passes; a uniform flow is exact on it | **not caught**: ratios 0.592 and 0.603 |

So P2 is sharp. The ratio of S2 is blunt: a clearly worse mesh errs hardly more, and the limit of 1.1 is far away. What shows that it can miss is A2: the older construction on the same blade errs 2.34 m/s, 23 times the matching mesh of S2. The limit of S1 was not reached by any mutation. No limit is changed; the verdict of F-1300 stays.

Clippy of both files, `-D warnings`: clean. The committed mutation patch is untouched.
