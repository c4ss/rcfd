# ADR 1564: F-1083 registration: the blade of the rotor head as a solid mesh

Status: **REGISTERED 2026-12-25, written before any code of F-1083 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's task of 2026-12-25 (given as text) and under [the rules](../process/agent-rules.md), version 8. Branch `f1083-blade-solid-mesh`. Base: 0e80e54e9 (origin/main). The code of F-1102 is not needed: every solid case here has `[materials]`.

Size (agent): done; 0; 0; 1; 420000

Acceptance (docs/roadmap.json, F-1083): "Every limit not stated here is registered in the ADR before the run. A build step of ADR 0942's mesh-build tools builds the blade of bladed-rotor-mesh-build-tool from the same parameters as a solid mesh file in meshes/ with a root set, a wetted set and an element set per blade, which a solid case imports like any other mesh. Checks: the wetted set and the flow mesh's blade patch built from the same parameters coincide within a registered distance and CP005 raises nothing on the pair; the equivalence check, a solid case (static centrifugal and modal) on the built mesh and on the same mesh written out and re-imported with its sets give equal results within 1e-12; the blade's mass and inertia by inertia-from-solid-region equal the volume integral of the section tables within a registered mesh limit; the call writes through the workspace write rule with one journal line. The tools-list golden changes only by added entries or fields; that golden edit is additive and needs the maintainer's approval."

## What is there

- `build_mesh` with the solid families `box` and `fan_blade` (F-1097, ADR 1012): the write through the workspace rule, the journal line, the recipe, `verify`. All of it is reused.
- `build_mesh` with the flow family `bladed_rotor_head` (F-1082, ADR 1489): the blade is the block of cells that `rcfd_mesh::rotor_head` leaves out of the rotor block. Its grid has nodes inside the blade too.
- A solid case reads a native mesh file, `[mass_properties]` writes mass, centre and inertia of element sets, and `motions.<name>.inertia_from` takes the inertia from such a case (F-1068, F-1069).

**`fan_blade` cannot be the solid of this head.** It makes curved sections of the two families of `SectionFamily`, which the maintainer's tests hold at two members (ADR 1489 amendment 3), with closed edges and its own spacing; its surface does not lie on the plate's patch. What is missing is only the mesh of the plate and its sets.

## Design

- **D1. Family** `bladed_rotor_blade` of `build_mesh`, a solid family with exactly the 24 parameters of `bladed_rotor_head`, their defaults and their refusals of name, type and value. One set of parameters thus gives both files. No new tool, no new argument, no change of a tool's text.
- **D2. Mesh.** The cells left out of the flow mesh, as Hex8 elements on the grid's own nodes, turned for each blade by the same expression as the flow mesh. The two meshes then have the same coordinates to the last bit on the blade's surface. With `passage` there is one blade.
- **D3. Sets.** Element sets `all`, `blade_1` to `blade_n`; node and surface sets `root` (the faces on the hub radius) and `wetted` (every other outer face: two sides, two ends, tip); node sets `all` and `tip`.
- **D4. Refusals.** Those of the head up to the mesher (MG005 for an open surface among them), and an element with a corner Jacobian that is not positive, at `/params/twist`. The limits on the quality of the *flow* mesh are not applied to the solid.
- **D5. Writing.** `build_solid` takes the built mesh instead of the family; the two old families go through the same lines and give the same bytes.

## Read or tried beforehand

A run with existing code only and no code of this item (gate branch, run 51843308209, box meshes 0.8 x 0.03 x 0.3 m of the default blade's size; it stopped at the first modal case) gave three facts used here:

1. A Hex8 mesh written as `.msh` and read back has its nodes and element corners in another order. A static case then differs by rounding: 3e-14 in stretching, **2e-11 in bending**. So 1e-12 cannot be asked of a renumbered bending problem, whoever makes the mesh. The native file keeps the order.
2. The modal analysis with `residual_test = "relative"` at 1e-10 did not converge on so thin a blade; `"backward"` is taken.
3. The radial reaction of the centrifugal load is `m r_c w^2` to rounding (84780 N).

CP005 (ADR 0941) is not in the code; F-1078, which adds it, is todo. Its rule is "the share of the wet area left unmapped by F-362's map above a registered limit". The check here computes that share with the map itself.

## Arithmetic

- A section has the area chord x thickness in the unrolled plane, so `V = integral of c t dr` and `I_z = rho integral of r^2 c t dr`. Chord and thickness / chord are linear between stations. Default blade: 0.0072 m^3. Head T: 0.0036 + 0.00253333 = 0.00613333 m^3.
- The mesh replaces arcs by chords. For an angle `a` between neighbouring nodes the area falls by the factor `sin(a)/a` and the second moment by `sin(a)(2 + cos(a))/(3a)`. `a` is taken as the largest angle about the axis between two nodes of one element.
- First flap frequencies of the default blade, clamped at the root, E 2e11, density 7850, Poisson's ratio 0: `f = (k^2/2 pi) t sqrt(E/(12 rho))/L^2` with k = 1.875104 and 4.694091 and L = 0.8: 38.22 Hz and 239.5 Hz. Shear and rotary inertia lower the first by about 0.1 %, twelve cells over the span raise it by less than 0.5 %; for the second about 1 % each. The first torsion mode lies near 215 to 240 Hz and is printed without a limit.

## Checks

`crates/rcfd-mcp/tests/build_bladed_rotor_blade_f1083.rs`, through the MCP server. Heads: **D** the defaults; **T** of ADR 1489 (`station_radius` [0.2, 0.6, 1.0], `chord` [0.3, 0.3, 0.2], `twist` [40, 30, 20], `thickness` [0.03, 0.03, 0.02]); **DP**, **TP** the same with `passage` true. Each row is run once, on Windows and on Linux.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A1 T: two files and one journal line `mesh_built`, nothing else changed; the sets of D3 and no other; `blade_1..3` disjoint and together `all`; `root` and `wetted` disjoint and together every outer face | as stated | acceptance | as stated | exact | code verification |
| A2 `verify` of the file; the bytes in two projects | equal | ADR 1012 | equal | exact | code verification |
| W1 D, T, TP: every wetted node to the nearest node of the flow file's patch `blade`, and back | `<= 1e-12` m, equal numbers of nodes | tolerances.md, only rounding | 0 | | code verification |
| W2 the same pairs: every wetted face is a face of the patch with the same corners, and back | all | acceptance | all | exact | code verification |
| W3 the same pairs: share of the patch's area whose face centre or corner F-362's bilinear map leaves farther than 1e-9 m from `wetted` | 0 | acceptance (CP005) | 0 | exact | code verification |
| NW W1 between the solid of T and the flow mesh of T with every twist 1 degree larger | `>= 1e-4` m | negative control of W1; 1 degree at half a chord of 0.2 m is 1.7e-3 m | 1.7e-3 | 17 | code verification (negative control) |
| V1 D, T: volume of each blade against the tables | `<= 1 - sin(a)/a` | first principles, above | 0.3 of it | 3 | solution verification |
| V2 D, T: `I_z` of `all`, from `[mass_properties]` and from `inertia_from`, against the tables | `<= 1 - sin(a)(2 + cos(a))/(3a)` | first principles, above | 0.3 of it | 3 | solution verification |
| V3 T with `n_chord` 16, `n_mid` 4, `n_span` 24: error of the volume over that of T | `<= 0.5` | first principles: second order gives 0.25 | 0.25 | 2 | solution verification |
| E1 TP, `solid_run`: static under centrifugal load (50 rad/s) and five modes, on the built file and on a native file written from it by `native_mesh::write_file`: every number of the two reports, and mass and inertia | `<= 1e-12` relative | acceptance | 0 | | code verification |
| E2 the same against the mesh as `.msh` text with named groups `blade_1`, `root`, `wetted`: the three sets as sets of positions; largest displacement, largest stress, reaction along the blade, five frequencies, mass and inertia | sets equal; `<= 1e-8` relative | tolerances.md, same problem by two routes (another elimination order); fact 1 | 2e-11 | 500 | code verification |
| NE E1's comparison between TP and TP with thickness [0.03, 0.03, 0.021] | `>= 1e-3` | negative control of E1 | 1e-2 | 10 | code verification (negative control) |
| F1 DP, incompatible Hex8, Poisson's ratio 0: first frequency against 38.22 Hz | `<= 2 %` | first principles, above | 0.5 % | 4 | solution verification |
| F2 the same: the nearer of the second and third to 239.5 Hz | `<= 4 %` | first principles, above | 2 % | 2 | solution verification |
| R refusals: `thickness` 0 (MG005), `n_blades` 0, `r_tip` above `r_interface`, a table of another length, an unknown parameter; an existing name (1004) | 6 of 6 at the parameter, nothing written | acceptance; D4 | 6 | exact | code verification |
| S no new word in the case schema; the tools list and its golden | unchanged | acceptance | unchanged | exact | unchanged default output |
| X the solid tests of F-1097 and the tests of F-1082 | 0 failed | D5 | 0 | exact | unchanged default output |
| K0 `inspect_mesh_families_f1158` as it is | **expected to fail in `k0`**, see below | | 1 failed | | |
| K1 a copy of it with the edit of question 1, not committed | 0 failed | question 1 | 0 | exact | code verification |

**A miss that is known from reading.** `k0_the_families_built_are_every_build_family` asserts exactly 21 families and `f3` exactly 24 origins. A 22nd family fails it. The file is not edited here.

## Mutations

- MU1 `wetted` without the tip's faces: A1, W1 and W2. Committed as a patch; its test starts no other program, so it runs on Windows and on Linux.
- MU2 the blades turned the other way for copies after the first: W1.
- MU3 the root taken at the tip's layer: A1 or E2's root position. Read in the hosted run only.

## Decision rule

**done** when every row but K0 is met in its one run, MU1 to MU3 are caught, and the maintainer has allowed the edit of question 1. Until that answer K0 keeps the item partial.

## Not covered

A blade with a hub piece, fillet, bolt or shell; curved sections; the diagnostic CP005 itself (F-1078); a coupled run of the pair (F-1086); an element finer than the flow grid (more cells mean another flow mesh too, or a pair that no longer coincides node by node); a statement about stress accuracy; a measured case.

## Sources

ADR 0263, 0414, 0941, 0942, 1012, 1028, 1489, read in the repository; the beam formula is the Euler-Bernoulli cantilever, derived from first principles. No vendor code or documentation was used.

## Open questions for the maintainer

1. May `crates/rcfd-mcp/tests/inspect_mesh_families_f1158.rs` gain one solid build of `bladed_rotor_blade` and its counts rise by one (21 to 22 families, 24 to 25 origins)? Recommendation: yes, as for F-1082, F-1090, F-1093 and F-1096.

## Amendment 1 (2026-12-25, after run 51844738885, before the corrected run)

**A miss: W3 for D.** 1.9 % (Windows 2.0 %) of the patch's area was reported unmapped, with a largest distance of 1e-2 m, although W1 and W2 of the same pair were met with distance 0 and all 768 faces common. T and TP were met.

The cause was looked for in two diagnostic runs that change nothing (51847272038, 51847906002). It is not in the new mesh: the flow mesh's own patch, mapped to itself, gives the same fault once the corners of its faces are listed from another starting corner. No corner of a face is ever affected, only face centres, and only with the *bilinear* map of F-504 (ADR 0414), never with the default projection of F-362. `on_bilinear` in `crates/rcfd-fv/src/cosim/mapping.rs` accepts the foot it has found only when the last Newton step is `<= 1e-14`. On a face of 2 cm at 1 m from the origin rounding keeps the step at 1.11e-14 through all 50 iterations; the foot, right to 1e-14, is then thrown away and the nearest edge taken, half a cell off.

That is a defect of the existing map for wall points inside a small quadrilateral. It is **not mended here**: it changes a solver path of another item. It is reported to the lead and proposed as a follow-up.

W3 was also badly set up: it added face centres, while the wall points of every coupling in the code are the *mesh points* of the patch (`mode_wall`, `cosim_case`). W3 becomes: **share of the patch's area with a corner that F-362's map, by the default projection and by the bilinear one, leaves farther than 1e-9 m from `wetted`; limit 0 as before.** The faces' centres stay in the test with the default projection for D alone, whose faces are plane to 1e-9 m where they are sides or ends, as a printed number without a limit.

Row X did not run in full: the job named the test of F-1097 in the wrong crate, so F-1097's, F-1082's and the golden test did not start. They run now.

The corrected run repeats W1 to W3 and NW, X, S, K1 and MU1 to MU3. The other rows are not run for the record again; no limit changes.

**K0.** The lead pointed to the maintainer's standing approval of 2026-12-24 (item 86 of the lead's record: the row of each future mesh family in `inspect_mesh_families_f1158.rs` and its counts plus one). The edit of question 1 is committed by itself on that approval, so K0 and K1 are now one row: the committed file, 0 failed.

## Addendum 1 (2026-12-25): results

Run 1 is 51844738885 (code 5a1fbf568 with 843d945b2), run 2 is 51848631268 (code 86dc26f95), each on hosted Windows and Linux. The two systems agree but for rounding; the Windows numbers are given.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1 | as stated | two files, one line, the sets of D3; 576 elements, 816 outer faces, all in `root` or `wetted` | yes |
| A2 | equal | equal, equal | yes |
| W1 D, T, TP | `<= 1e-12` m | 0; 801, 801 and 267 nodes on both sides | yes |
| W2 | all | 768, 768 and 256 faces, all common | yes |
| W3 as registered (run 1) | 0 | D 2.0 %, T 0, TP 0 | **no**, amendment 1 |
| W3 of amendment 1 (run 2) | 0 | 0 by both maps, largest distance 0 | yes |
| NW | `>= 1e-4` m | 2.8e-3 | yes |
| V1 D, T | 9.4e-4, 1.26e-2 | 8.9e-5, 1.3e-4 | yes |
| V2 D, T | 1.9e-3, 2.5e-2 | -4.7e-5, -2.3e-4, the same by both ways | yes |
| V3 | `<= 0.5` | 0.43 | yes |
| E1 | `<= 1e-12` | 0 in 46 and 41 numbers | yes |
| E2 | sets equal; `<= 1e-8` | equal; largest 2.1e-11 (displacement), frequencies 4.0e-12 | yes |
| NE | `>= 1e-3` | 0.93 and 0.20 | yes |
| F1 | 2 % | 38.203 Hz against 38.221: -0.05 % | yes |
| F2 | 4 % | 235.95 Hz against 239.53: -1.5 % | yes |
| R | 6 of 6 | 6 of 6, nothing written | yes |
| S | unchanged | unchanged | yes |
| X | 0 failed | F-1097 5, F-1082 9, `rotor_head` 3 passed | yes |
| K0 and K1, the committed file | 0 failed | 9 passed, 1 ignored record | yes |

What the numbers do not say:

- The volume falls by a factor of 0.43 at doubled counts, not by the 0.25 of second order: the wall layers keep their first height, so not every cell is halved. The limits of V1 and V2 were loose, 10 to 100 times the error.
- NE takes the largest relative difference over every number of the reports, sums near zero, residuals and iteration counts included. Its 0.93 and 0.20 show that the comparison sees another blade, not how much the results change; which number gave them was not looked at.
- E1 compares two files with the same order of nodes. The renumbered mesh of E2 agrees to 2e-11 and not to 1e-12. The acceptance's 1e-12 is therefore met by the native copy alone.
- "CP005 raises nothing" is shown by the share CP005 is to compute; the diagnostic itself does not exist yet (F-1078).
- The solid runs were made by `solid_run` on case files in a project.

Mutations, on both systems: MU1 caught by A1, W1, W2 and W3; MU2 by W2 alone, since blades 2 and 3 change places and the full head looks the same but for the last bits, so it is nearly no fault; MU3 by A1 and by E2, whose static run has no solution without a root. The committed patch is MU1; it applies, and every other tracked patch still does.

Decision by the rule: **done**. Every row is met in its run after amendment 1, the mutations are caught, and question 1 is answered by the standing approval.

Existing tests, goldens and mutation patches edited: `crates/rcfd-mcp/tests/inspect_mesh_families_f1158.rs` alone (commit 88c63056b: one build, 21 to 22, 24 to 25), on item 86, the maintainer's standing approval of 2026-12-24. No golden is touched. New F ids: none. A development dependency of `rcfd-mcp` on the workspace crate `rcfd-fem` is new.

Size (actual): done; 0; 0; 1; 480000

## For the lead: roadmap entries

> F-1083: done, ADR 1564. `build_mesh` has the solid family `bladed_rotor_blade` with the parameters of `bladed_rotor_head`; its set `wetted` lies on the flow patch `blade` node for node.
> Follow-up proposed (key `bilinear-map-foot-lost-to-rounding`): the bilinear interface map of F-504 throws away a foot it has found when rounding keeps the last Newton step above 1e-14, and maps the point to an edge half a cell off. Wall points at corners of matching faces are not affected.
