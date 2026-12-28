# ADR 1700: F-1619 registration: a load given as a total force on a surface set

Status: **REGISTERED 2026-12-27, written before any code of F-1619 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1619-surface-force](briefs/f1619-surface-force.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 2601a8afb (origin/main).

Size (agent): done; 0; 0; 0; 250000

Read: the files of the brief's reading list, `solid_case.rs` (the schema, the checks and the build of the loads, the reports), `validate_case.rs` (the solid part).

## Design

- **D1, the key.** `[loads.<name>] kind = "surface_force"` with `set`, a surface set, and `force`, three forces: the total on the set. Both are required; every key of another kind is refused at its place, as for the other kinds.
- **D2, what acts.** The uniform traction `t = force / A`. `A` is the sum of the consistent nodal loads of a unit traction on the set, made by the code that makes the nodal loads of every traction (the same face functions, rule and node positions), so `A t` is the force to rounding on every mesh, whatever the rule misses of a curved face. The build hands the model an ordinary `traction`; no assembly, solver or analysis changes.
- **D3, area.** An area that is zero or not finite is refused at `loads.<name>.set`. A surface set without faces cannot exist: the mesh refuses it, and a missing set is refused at the same key.
- **D4, faces.** Every face a traction takes: 3, 4, 6 and 8 nodes, so Tet4, Tet10, Hex8, Hex20 and both prisms. Shells and beams have no faces in this code and so no surface sets; a name that is only an element set is refused as a missing surface set.
- **D5, analyses.** Each sees the traction of D2 and does what it does with one. Static, buckling, pre-stressed modes, nonlinear static with its load steps, nonlinear transient, time stepping, harmonic (`load = "model"`), direct harmonic, transient, fatigue cases, random patterns, reduction patterns and attached parts take it. `[rotating]`, `harmonic.load = "mode"`, random `excitation = "base"` and a steady spin refuse every load and so this one. There is no temperature-dependent load in the case file. A factor in time scales the total.
- **D6, large displacements.** The area is that of the start and the direction stays fixed in space, as for `traction` in this code: the total is `force` at full load, also when the face stretches or turns.
- **D7, restricted sets.** With `mesh.excluded_sets` the set is what is left of it and the whole `force` acts on that; this differs from a traction, whose total shrinks. A set of which nothing is left is refused as before. With `[load_only]` the area is that of the set on the whole mesh and the load is moved to the shared nodes with its resultant and moment, as a traction is. A later table of several bodies changes nothing here: the area belongs to a named set of the one mesh that the model has.
- **D8, the report.** A case with such a load has `surface_forces` in the report of every analysis: per load `set`, `area`, `centre` (of the area), `traction` and `resultant`, the sum of the nodal forces of that traction. The resultant of a uniform traction acts through the centre of the area, so the moment about it is zero and is not written. A case without such a load has the report it had: for `traction` and `pressure` alone area and resultant would change the default report, so they are left out.
- **D9, outside the schema.** Two existing tests hold digests of the solid schema with a fixed list of load kinds (`schema_without_the_additions` in `solid_case_fan_blade_f593.rs`, `g_schema_and_page` in `solid_case_hyperelastic_f621.rs`). So the kind is read from the raw file, as `mesh.excluded_sets` and `mesh.prisms` are: the schema check sees the load as a `traction` with `force`, whose units it reads. A schema listing does not show the kind, and the message about an unknown kind does not name it. `validate_case` shows the kind of the file. Taking it into the schema later needs the maintainer's yes for those two tests.

## Checks

New files `crates/rcfd-api/tests/solid_case_surface_force_f1619.rs` and `crates/rcfd-fem/tests/surface_area_f1619.rs`, and a unit test beside the code; in the pull request. The curved face is a quarter of a cylinder of radius 2 and height 0.5 from `[mesh_map] kind = "polar"`, with `n` elements along the arc and `a = pi / (4 n)`.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A sum of the nodal forces, less `force`, over its norm: Hex8, Tet4, Tet10, Hex20, flat and curved, n = 4 and 8 | 1e-12 | D2; rounding of some hundred terms | 1e-14 | 100 | code verification |
| B nodal shares of one flat face: Hex8 1/4 each; Hex20 -1/12 at a corner and 1/3 at a mid-edge node | 1e-12 of the force | the consistent load of a uniform traction | 1e-15 | 1000 | code verification |
| C nodal forces against the case with `traction` = force / A by hand, with A in closed form: flat; Hex8 curved `4 n sin(a) h`; Tet10 and Hex20 curved from the test's own sum over the parabola through three points of the arc | 1e-12 of the largest | D2 | 1e-14 | 100 | code verification |
| D the area of the report against `pi h` on the curved face: Hex20 and Tet10, n = 4; n = 8 | 3e-5; 2e-6 | the parabola's length | 2.46e-5; 1.55e-6 | 1.2; 1.3 | code verification |
| E a bar under it, static, Poisson ratio 0: the tip displacement against F L / (E A) | 1e-9 relative | exact for linear elements | 1e-13 | 10^4 | code verification |
| F static, buckling, pre-stressed modes, nonlinear static, nonlinear transient, time stepping, harmonic, direct harmonic, transient, fatigue, random, reduction with a pattern, attached part: the report against that of the case with the traction the build took, written out | the same bytes but for `surface_forces` and the paths of the outputs | D5 | same | exact | code verification |
| G the report entry | set, area, centre, traction and resultant of a flat face within 1e-12 of the closed form | D8 | 1e-15 | 1000 | code verification |
| H `mesh.excluded_sets` and `[load_only]` | area of the rest, and of the whole set; the sum is `force` within 1e-12 | D7 | 1e-14 | 100 | code verification |
| I refusals: `force` missing, of 2 values, not finite; `set` missing, unknown, only a node set, emptied by the exclusion; each key of another kind; area zero; `[rotating]`, `harmonic.load = "mode"` | an error at the key | D1, D3, D5 | met | exact | input refusal |
| J a case without the kind: no `surface_forces`; the existing tests with the schema digests and every other test, unedited, in the pull request; `validate_case` shows `surface_force` as given by the file | 0 failed | D8, D9 | 0 | exact | unchanged default output |
| K area and centre of the faces of one prism of 6 and of 15 nodes | 1e-12 of the closed form | D4 | 1e-15 | 1000 | code verification |

Mutation: the area is divided by the number of faces, so the force acts once per face. A must fail. Committed as a patch.

## Decision rule

**done** when A to K hold in the pull request on every system it runs on and the mutation is caught; **partial** otherwise.

## Not covered

A bearing load that is larger in the middle than at the edge (cosine over the arc): a possible follow-up. A total pressure force along the normals. A load that turns with the face.

For the lead: roadmap entries

- F-1619: the proposal is `docs/roadmap/proposals/1700-F-1619.json`; its status holds only after A to K and the mutation have run in the pull request.

## Amendment 1 (2026-12-27, before any run of a check)

Reading the analyses showed that D5 is not complete: three of them leave a load out without a word today. `[analysis] type = "modal"` and `[cyclic_modal]` use no load, and `[fatigue]` passes over a load that is in neither of its cases. For the other kinds this stays, because a change could refuse a case that runs today. A `surface_force` is refused there, at `loads.<name>`. Check I has these three beside its other rows.

## Amendment 2 (2026-12-27, before any run of a check)

This replaces D9. The kind is in the schema: a schema listing, `list_features` and the message about an unknown kind name it, which the sessions that write these files need. The texts of `set` and `force` name it too. The reading of the kind from the raw file is taken out.

D9 also counted too few tests. Fourteen digest constants in ten test files hold the solid schema with its load kinds. They change to the digests of the new schema, computed from the exported schema by a small program that gives every old constant on the old schema. On the new schema less the kind and with the two old texts it gives every old constant again, so nothing else changed. Check L keeps that in the tests.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| L the schema less the kind, with the old texts of `set` and `force`; an unknown kind | the digest of the schema before, 0xa68f9a42a7a87791; the message names `surface_force` | this amendment | equal | exact | unchanged default output |

## Amendment 3 (2026-12-27, after the first run of the unit tests in pull request 1543)

The unit test of check I for an area of zero failed there on Linux: it drew a face out to a line, and `SolidMesh::add_block` refuses such an element (`det J` is 0 at its nodes) before the load is looked at. The fault is in the test; the code is unchanged. A set whose faces are flat in the geometry does not get past the mesh. What can still reach the refusal of D3 is a face so small that its area underflows to 0 in double precision. The test now uses that: a brick of 1 by 1e-100 by 1e-100 has `det J` = 1.25e-201 and passes the mesh, and the area of its end face comes out as 0, because the squares under the root of the face normal's length underflow. Its long side, of area 1e-100, is taken. The limit of check I stays: an error for the area of zero.
