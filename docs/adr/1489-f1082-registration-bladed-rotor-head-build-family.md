# ADR 1489: F-1082 registration: the bladed rotor head as a build family

Status: **REGISTERED 2026-12-24, written before any code of F-1082 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Brief: `docs/adr/briefs/f1082-bladed-rotor-mesh.md`. Rules: `docs/process/agent-rules.md`, version 7. Written by Claude Opus 5.6 (`claude-opus-5-6`). Branch `f1082-bladed-rotor-mesh` from 0e824fa76 (lead-batch20-1223), scratch folder `E:/projects/cfd/w49i-work/f1082-scratch`.

Size (agent): partial; 1; 0; 1; 168315

Acceptance (docs/roadmap.json, F-1082): "Every limit not stated here is registered in the ADR before the run. A build step of ADR 0942's mesh-build tools, called through the MCP server, builds a bladed rotor head from blade count, hub and tip radius, chord and twist tables against radius (default a flat plate of constant chord and zero twist), interface radius, domain extent and sizes, full annulus or one blade passage with its periodic pair, and writes into meshes/ a mesh file with the rotor cell zone, the stationary zone, the interface patches, inflow, outflow, hub and blade patches under stated names, and the sidecar of F-1024 with the unit, the inventory and suggested roles; the case imports it by mesh.file and declares its pairs by mesh.interfaces and mesh.periodic_pairs like any imported mesh. No case key, schema entry or solver path names the tool or its parameters. Checks: the equivalence check, a case on the built mesh (prescribed and solved rotation with connectors) and the same case on the same mesh written out by rcfd's writer and re-imported with its regions give equal results within 1e-12, and the region inventories of F-1023 are equal; the same parameters build the same bytes twice; a blade surface that is not closed (MG005), a tip radius at or beyond the interface radius and a blade count below 1 are refused with the parameter; the mesher and its quality limits are registered; the call writes through the workspace write rule with one journal line. The tools-list golden changes only by added entries or fields; that golden edit is additive and needs the maintainer's approval."

## Earlier work and dependencies

`git log --all --grep F-1082` gives nothing and no branch `f1082*` exists. All dependencies are done but F-1031, whose open points do not touch this item: its missed row was a defective matcher, since corrected; it allows one sliding pair per mesh, and a head has one; an axis other than +z is F-1209's, and a head turns about +z.

**The code of F-1093 (held) is not needed.** Sliding on a named sector pair is F-1092's and is on the base. The frozen join of a declared sector pair is F-1093's; so a *frozen* passage of this family is refused until F-1093 lands, and this item claims none. Both items add a reply field `case_entries` at one place in `build.rs`; the second to land has a small textual conflict there.

## What F-1096 gives, and what is missing

`rcfd_mesh::fan_mesh::build_sector_mesh_with` (ADR 0065) meshes one blade passage with hexahedra: columns `z = const`, seams that follow the camber line, the blade cut out below its tip, layers up to a shroud cylinder. **It is the mesher here**, not the tetrahedral mesher ADR 0941 names: it exists, it is deterministic, and its cells are aligned with blade and hub. Four things are missing:

1. The interface. The join asks that each side is radial within 1e-6 and that a sector's side spans one pitch exactly. On the shroud layer the seams and the grid lines follow the blade's twist, so neither holds for a twisted blade.
2. The stationary block, and the shroud's thin first cell, which at an interface would exceed the 70 degrees of ADR 0112.
3. The full annulus, and heads of one blade.
4. A flat plate: the two section families have curved sides.

## Design

- **D1. Family** `bladed_rotor_head` of `build_mesh`, in a file of its own beside `build/fan.rs`. No case key and no generator: the parameters are read from the call. The geometry is a new module `rcfd_mesh::rotor_head`.
- **D2. Parameters** (lengths in m, angles in degrees): `n_blades` 3; `r_hub` 0.2; `r_tip` 1.0; `r_interface` 1.3; `r_outer` 2.6; `axial_extent` 3.0; `z_blade` 1.2 (the mid-chord line, radial, at theta 0); `station_radius` [] (empty: hub and tip); `chord` 0.3, `twist` 0.0 and `thickness` 0.03, each a number or one value per station, linear between; `passage` false; counts `n_up` 9, `n_chord` 8, `n_down` 10, `n_side` 8, `n_mid` 2, `n_span` 12, `n_gap` 5, `n_outer` 6, `n_theta_outer` 0 (0: as many per pitch as the rotor); `n_bl` 2, `growth` 1.2, `first_cell_height` 0.02. Twist is the angle of the chord from the axis: 0 is a plate along the axis; positive turns the trailing edge toward -theta, so that a stream along +z drives the head about +z.
- **D3. The plate.** A third member `Plate` of `SectionFamily` with constant half thickness, not readable from any file (`serde(skip)`), so no case or design file can name it. The mesher cuts a section at two planes `z = const` a fraction 0.2 of its chord from each end; the head gives it the chord `c / 0.6`, so the meshed plate has the chord `c`. Its ends are therefore planes `z = const`, not normal to the chord. `thickness / chord` is what is linear between stations.
- **D4. The gap.** The layers above the tip are placed again: radii from the tip outward from `first_cell_height` with one ratio, so the cell at the interface is the largest; theta blended linearly in the radius from the fan mesher's nodes at the tip to equal steps over one pitch at the interface. The axial columns stay. All tip and gap nodes move the same on both seams, so the pair stays exact.
- **D5. The stationary block.** A ring from `r_interface` to `r_outer` with the rotor's axial columns at the interface, equal steps in theta, and radial cells that grow from the rotor's last by one ratio.
- **D6. Full annulus.** The passage `n_blades` times, seam nodes identified by index. One blade: a half-turn passage with a blade and one without.
- **D7. The file.** Two disconnected blocks: zones `rotor` and `stator`; patches `inflow` and `outflow` (faces of both blocks), `hub`, `blade`, `rotor_side`, `stator_side`, `outer`, and for a passage `theta_min` and `theta_max` (faces of both blocks, as D2 of ADR 1474). Nothing is paired in the file: the case declares it. The sidecar `meshes/<name>.rcfdmesh.import.json` has the form of ADR 0990 with `length_unit` "m" and `format` "rcfdmesh". The reply gains `sidecar`, `quality` and `case_entries` for this family only.
- **D8. Refusals**, code 1003 at `/params/<key>`, nothing written: the blade surface is triangulated from the tables, coincident points merged, and diagnosed (`surface::diagnose`); if it is not a closed manifold the text begins "MG005" and gives the counts of free and non-manifold edges, at `/params/thickness`. A plate of thickness 0 is such a surface. A passage needs at least 3 blades, since a sector pair needs an angle below 180 degrees.
- **D9. Quality.** The build refuses what `validate_case` refuses: a cell without positive volume, non-orthogonality above 85 degrees. Below that it reports the numbers. The registered limits for the registered heads are the thresholds of the warnings SV101 and SV102.

## Arithmetic beforehand

The fan mesher was run from an existing `rcfd` binary with circular-arc sections of the same size (inputs only, no code of this item): at the counts of D2, non-orthogonality 29.2 for stagger 0, 65.8 for 45, 70.4 for 50 at the hub and 20 at the tip, 73.2 for 60 and 30, 79.0 for 70 and 50; skewness below 0.6 in all. So a first cell height of 0.02 and no more than 45 degrees of twist are taken for the registered heads. Blades of a turbine whose root lies near the rotor plane (above about 60 degrees) will exceed 70 degrees.

## Heads

| Id | Parameters |
| --- | --- |
| D | the defaults (full) |
| T | `station_radius` [0.2, 0.6, 1.0], `chord` [0.3, 0.3, 0.2], `twist` [40, 30, 20], `thickness` [0.03, 0.03, 0.02], otherwise the defaults (full) |
| TP | T with `passage` true |
| O | the defaults with `n_blades` 1 |
| C, CP | T with counts for a run, full and passage: `n_up` 6, `n_chord` 6, `n_down` 7, `n_side` 5, `n_mid` 1, `n_span` 7, `n_gap` 3, `n_outer` 4 |
| CM | CP with the twists negated |

The run: `[mesh.sliding]` on the pair, inflow fixed at 1 m/s along +z, outflow at pressure 0, `outer` symmetry, hub and blade no-slip and rotating, nu 0.05, laminar, `piso`, central, 2 non-orthogonal correctors, dt 0.01, linear solvers to 1e-10 relative, 5 steps. *Prescribed*: 1 rad/s. *Solved*: `[motions.rotor]` with inertia 0.5 from rest, a table connector of a quadratic resistance and a constant one of -0.001 N m.

## Checks

`crates/rcfd-mcp/tests/build_bladed_rotor_head_f1082.rs`, each through the MCP server, and unit tests in `rotor_head.rs`. Each is run once.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A1 T and TP: three files, one journal line; zones, patches of D7 and no other; blocks share no point; nothing paired; recipe with every parameter and its default tag | as stated | acceptance | as stated | exact | code verification |
| A2 the sidecar: unit "m"; its inventory equals `inspect_mesh` of the file; every patch has a suggested role or is listed without one, and `hub`, `blade`, `inflow`, `outflow` have one | equal; 4 of 4 | acceptance | equal | exact | code verification |
| G1 T, from the file's nodes: chord and twist of the blade at every layer against the tables | relative `<= 1e-12`, twist in rad | [tolerances.md](../process/tolerances.md), only rounding | 1e-14 | 100 | code verification |
| G2 volume of D against the exact annulus less the exact plates, `(V_e - V)/V_e` | in `[0, 1 - sin(a)/a]`, `a` the largest theta step | first principles: a chord polygon in a circle | inside | | code verification |
| G3 volume and patch areas of T against 3 times TP | relative `<= 1e-12` | tolerances.md, only rounding | 1e-14 | 100 | code verification |
| Q1 non-orthogonality of D, T, TP, O | `<= 70` | SV101 of `setup_rules.json` | 66 | 1.06 | code verification |
| Q2 skewness of the same | `<= 4` | SV102 | 0.8 | 5 | code verification |
| Q3 the joined full heads D, T, O by `mesh.interfaces` | join accepted (its 70 degrees) | ADR 0112 | accepted | | code verification |
| EQ C and CP, prescribed and solved: file against the copy written by `openfoam::write_dir` and taken in by `import_mesh`: velocity, pressure, face flux, angle and speed | difference `<= 1e-12` | acceptance | 0 | | code verification |
| EI the inventories by `inspect_mesh` of both | equal | acceptance | equal | exact | code verification |
| NC EQ's comparison between CP and CM | `>= 1e-3` | negative control of EQ | 0.1 | 100 | code verification (negative control) |
| TQ solved speed after 5 steps without connectors: CP positive, CM negative, their sum over the first | `<= 1e-6` | tolerances.md, one discrete problem by two routes (a mirror image), 1e-8 there; here two solves to 1e-10 whose sums are in another order | 1e-8 | 100 | code verification |
| B the bytes of two builds, in two projects; `verify`; `verify` after a changed byte | equal; equal; not | acceptance | as stated | exact | code verification |
| R refusals: `thickness` 0 (MG005), `r_tip` = and > `r_interface`, `n_blades` 0, passage of 2 blades, `r_outer` below `r_interface`, a table of another length, an unknown parameter, an existing name (1004) | 9 of 9 at the parameter, nothing written | acceptance; D8 | 9 | exact | code verification |
| M5 the closure check on a plate surface with one triangle taken out | refused with 3 free edges | acceptance (MG005) | 3 | exact | code verification |
| S the word `rotor_head` in `rcfd-api`, `rcfd-fv` and the schemas | absent | acceptance | absent | exact | unchanged default output |
| K `baseline_hashes`, `case_hashes_w48u`, the tools-list goldens, `docs_site` | pass unedited | acceptance | pass | exact | unchanged default output |
| X existing tests, unedited: `rcfd-workspace`; `rcfd-mesh` `--lib` and those naming the fan; `rcfd-mcp` naming `build_mesh`, `inspect_mesh`, `list_meshes` or a tool list | no failure the base does not have | rules 3, 7 | **1**: K0 below | 0 | unchanged default output |
| K1 a copy of `inspect_mesh_families_f1158.rs` with the edit of question 1, not committed | 0 failed | question 1 | 0 | exact | code verification |
| Z rustfmt, clippy with `-D warnings`, every mutation patch with `git apply --check`, proposal check, `process_report.py --check` | clean; the last may name generated files | rules 7, 9 | clean | exact | code verification |

**A miss that is known from reading.** `k0_the_families_built_are_every_build_family` asserts exactly 19 families; a 20th fails it. The file is not edited here.

### Mutations

- MU1 the gap keeps the fan mesher's theta (no blend): Q3 or EQ, the join refuses the interface. Committed as a patch.
- MU2 the twist has the other sign: G1 and TQ.
- MU3 the closure check is skipped: R.
- MU4 the sidecar is not written: A1.

## Decision rule

**done** when every row is met in its one run and every mutation is caught. **partial** otherwise; K0 alone makes it partial until the maintainer answers question 1.

## Not covered

A nose or a finite hub (the hub is a cylinder from inflow to outflow); a blade root near the rotor plane; rounded edges; curved sections; an `mrf` zone (its hub faces must be a surface of revolution); a frozen passage before F-1093; refining by recipe; a grid study or any statement about the accuracy of the flow; a measured case. The solid blade is F-1083, the demonstration F-1086.

## Sources

ADR 0065, 0112, 0941, 0942, 0990, 1111, 1114, 1231, 1241, 1253, read in the repository. The geometry is derived from first principles. No vendor code or documentation was used.

## Open questions for the maintainer

1. May `inspect_mesh_families_f1158.rs` gain one build of this family and its counts rise by one, on top of the edit asked for F-1093? Recommendation: yes, as for F-1090 and F-1096.

## Amendment 1 (2026-12-24, after the first run on the first commit of the code, before the corrected run)

First run: 5 of 9 tests passed. A1, A2, G1, G2, G3, B, S, M5, Q2, Q3 and Q1 for D (63.9), T (65.9) and TP (65.9) were met.

**A miss: Q1 for O, 76.5 degrees against 70.** The cause is D4. Equal steps at the interface move the grid lines sideways between tip and interface, farthest from the blade's fine cells, and with half a turn per passage by more than the gap is wide. This is a fault of the design, not of the limit, since heads of one and two blades fail at the default counts. The limit stays. D4 is changed: **at the interface the lines keep the spacing they have at the tip, taken as the mean over the length, between straight seams at half a pitch.** The interface still has lines of constant theta and spans one pitch, which is all the join needs. The stationary block keeps equal steps.

While the change was made its effect was looked at by exploratory builds, which are not checks: for 1, 2 and 3 blades 31.2, 31.2 and 25.7 degrees at twist 0, 54.7, 54.7 and 52.5 at 40 to 20, and 66.9, 66.9 and 65.8 at 60 to 20. With 5 blades the angles are like these, but the default wall layers crowd the narrow passage at the hub (skewness 2.0 at twist 0, 7.5 at 60 to 20).

**A defective set-up: EQ, EI, NC, TQ and R did not run.** The smaller counts of the head C cannot be meshed: 6 cells along the blade leave 2 cells between the wall layers, too few for its length, and the build said so at `/params/n_chord`. C is now T, CP is TP, and CM is TP with the twists negated. Everything else stays, limits included.

MU1 is now "the gap keeps the fan mesher's theta (no change toward straight lines)".

The corrected run repeats all nine tests and M5, since the geometry changed.

## Amendment 2 (2026-12-24, after the corrected run of amendment 1, before the run of EQ and EI)

In that run every row that ran was met. EQ and EI did not get to a run: the test wrote the copy to `<folder>/constant/polyMesh`, and `import_mesh` takes `<folder>/polyMesh` or the folder itself. The test now writes to `<folder>/polyMesh`. Only the test `eq_ei_...` is run again; no limit and no code under test changes.

## Amendment 3 (2026-12-24, after the first run of row X, before the runs that follow)

**A miss of row X and of Z that was not foreseen:** `crates/rcfd-mesh/tests/fan.rs` did not compile, because it matches the members of `SectionFamily` without a wildcard and D3 added one. That test is not edited. D3 is changed: `SectionFamily` keeps its two members and `rcfd_mesh::fan` is as on the base. The passage mesher has a second entry inside the crate, `build_plate_sector_mesh`, which takes the plate for the section's sides; `build_sector_mesh_with` is the same function without it. So the enum and the two matches changed in `rcfd-post` and `rcfd-api` are taken back, and those crates are now unchanged.

The points of the plate are computed as before, so the numbers of the runs should not change. All nine tests, the four mutations, K1, X and Z are run again on this code.

## Amendment 4 (2026-12-24, before the hosted runs)

From 12:20 on this day tests run on hosted machines only, by the maintainer's decision. On this machine the code of amendment 3 had run: all nine tests and the unit tests, all met and every printed number equal to those of the runs before it, and MU1 and MU2, both caught. **Cut off**: MU3 in its build, and MU4, K1 and X, which had not started. The runs of these rows on the code before amendment 3 are complete and are given in the addendum as such; MU1 to MU4, K1, X and K are run on the hosted Windows runner, on this branch merged with 9f405c31f of `lead-batch20-1223`. The lists of tests and the limits are the same.

## Addendum 1 (2026-12-24): results

Runs. Local, before 12:20: R1 on the first code (O missed; EQ, EI, NC, TQ, R not run, amendment 1), R2 (EQ and EI not run, amendment 2), R3 (EQ and EI), R4 on the code of amendment 3 (all nine tests, numbers equal to R2 and R3). Hosted, Windows, the same code merged with 9f405c31f: run 51583753913 (all nine tests and the mutations) and run 51583867278 (118 test binaries, K1 included). Two hosted runs before them, 51580933201 and 51580931173, ended by faults of the job's own script and of the format of the K1 copy, before a mutation or a test of the selection ran.

| Row | Limit | Result | Met |
| --- | --- | --- | --- |
| A1 | as stated | T 32958 cells, TP 10986; three files, one journal line, the stated zones and patches, 0 shared points, 24 parameters | yes |
| A2 | equal; 4 of 4 | equal to `inspect_mesh`; every patch has a role, `hub`, `blade`, `inflow`, `outflow` the right one | yes |
| G1 | `<= 1e-12` | chord 8.9e-16, twist 1.7e-16 rad, 13 layers | yes |
| G2 | in [0, 3.04e-2] | 5.2e-3 | yes |
| G3 | `<= 1e-12` | volume 8.3e-15, areas at most 4.7e-15 | yes |
| Q1 | `<= 70` | D 25.7, T 52.4, TP 52.4, O 31.2 degrees. **First run: O 76.5** | **missed in the first run**; yes after amendment 1 |
| Q2 | `<= 4` | at most 0.34 | yes |
| Q3 | accepted | D, T and O join | yes |
| EQ | `<= 1e-12` | 0 in every field, angle and speed: C and CP, prescribed and solved with two connectors | yes |
| EI | equal | equal, 9 and 11 regions | yes |
| NC | `>= 1e-3` | 1.24 | yes |
| TQ | signs; `<= 1e-6` | +0.1407 and -0.1407 rad/s, sum 7.0e-9 | yes |
| B | as stated | equal bytes in two projects; `verify` equal, and not after a changed byte | yes |
| R | 9 of 9 | 9 of 9, nothing written; MG005 names 76 edges with more than two faces | yes |
| M5 | 3 free edges | 3 | yes |
| S | absent | absent in 231 source files and the case schema | yes |
| K | unedited | `baseline_hashes`, `case_hashes_w48u`, `golden_every_tool_f1001` and `docs_site` pass; no golden changed | yes |
| X | no failure that the base does not have | hosted, with the tests of row K and of the fan reduced model: 888 passed, **1 failed: K0**. First local run: `rcfd-mesh/tests/fan.rs` did not compile (amendment 3); it passes now | **no**, as estimated for K0 |
| K1 | 0 failed | 9 passed, 1 ignored record; the copy is not committed | yes |
| Z | clean | rustfmt, clippy on all targets of `rcfd-mesh`, `rcfd-workspace` and `rcfd-mcp`, every mutation patch with `git apply --check`, proposal check, `process_report.py --check` | yes |

**Mutations**, all four caught:

| Mutation | Predicted | Fails |
| --- | --- | --- |
| MU1 no change toward straight lines in the gap; committed | Q3 or EQ | Q3, EQ, NC: the interface is not radial |
| MU2 twist with the other sign | G1, TQ | G1, TQ |
| MU3 no closure check | R | R: the mesher refuses the plate, but without MG005 |
| MU4 no sidecar | A1 | A1, B, NC |

**What the check EQ says.** Both runs use the same numbers, since the writer and the reader keep every digit. It shows that nothing about the file is special to the solver; it says nothing about accuracy.

**Corrections.** The size line of this ADR and of the brief gave 168315 bytes; the reading list sums to 151081. The tools-list golden is unchanged: the tool's description names one family as an example and was not extended for the others.

**Verdict by the rule**: partial, by K0.

**Not proven.** The accuracy of the flow or of the torque: no grid study, no measured case, 5 steps from a uniform start. A full turn, or one pitch, of the head. Turbulent runs. A frozen passage (needs F-1093). Blades with a root near the rotor plane: 60 degrees at the root and 20 at the tip gave 66 degrees in an exploratory build, more was not tried on the final code. Five blades at the default counts give a skewness of 2.0 to 7.5 at the hub, above the limit of SV102 at 60 degrees of twist; the user must change the counts. The hub is a cylinder over the whole length, the blade has no rounded edges, and `refine_case_mesh` does not refine this family.

### Open questions for the maintainer

1. May `crates/rcfd-mcp/tests/inspect_mesh_families_f1158.rs` gain one build of this family and its counts rise by one? Added after the last build of `flow_builds()` (`a1`, or `s2` when the edit of F-1093 is in): `// ADR 1489: the bladed rotor head of F-1082, one passage` and `("h1", "bladed_rotor_head", json!({"passage": true, "twist": [40.0, 20.0]})),`.

| Text | On the base | With this edit | On top of F-1093's edit (item 65) |
| --- | --- | --- | --- |
| `built.len() ==` | 19 | 20 | 21 to 22 |
| `flow_builds().len() ==` and `assert_eq!(flow_builds().len(),` | 18 | 19 | 20 to 21 |
| `origins_ok ==`, `want.len() ==` and `of .. origins` | 22 | 23 | 24 to 25 |

Recommendation: yes, as for F-1090 and F-1096.

### For the lead: roadmap entries

Proposed status: partial; done with the answer yes to question 1 and the edit made.

> ADR 1489, 2026-12-24, partial: build_mesh has the family bladed_rotor_head. It writes a rotor with flat plate blades (chord, twist and thickness tables, 1 blade or more) and a stationary ring, unjoined in one file, full annulus or one passage, with zones, patches, the F-1024 sidecar and the case entries of its pairs. The blade passage is meshed by the axial fan mesher of ADR 0065. Prescribed and solved sliding runs on the file and on its re-imported copy are equal bit for bit, full and passage. Four mutations caught.

## Note of the lead (2026-12-25): F-1082 is done

`k0` of `inspect_mesh_families_f1158`, edited on the maintainer's word, passed in pull request 94 (run 51658853685). Nothing else was open.
