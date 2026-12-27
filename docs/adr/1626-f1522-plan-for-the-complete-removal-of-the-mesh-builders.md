# ADR 1626: F-1522 plan for the complete removal of the mesh builders

Status: **PROPOSED 2026-12-27, a plan.** No code, test, golden or recorded value changes here. Each item below registers its own checks
before its code. Read at 22f532716 under [the rules](../process/agent-rules.md), version 10. Numbers come from
[inventory.py](../investigations/f1522-mesh-builder-inventory/inventory.py), whose output lies beside it. It reads text and builds nothing.

It goes further than [ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md), which kept every
generator behind `build_mesh` and said that no generator code is deleted. The maintainer on 2026-12-27: "it should be working off flexible
meshes rather than using mesh builders which we should be removing completely". On 2026-11-30: "completely kill the enum system".

**How this plan reads the words.** A *mesh builder* turns numbers into the mesh of a fixed shape: boxes, annuli, pipes, fans, impellers, valves.
A *flexible mesh* is one whose shape comes from outside: a mesh file, or a surface that rcfd fills with cells. The code that fills any
surface or changes any mesh (`surface`, `surface_remesh`, `tetmesh`, `octree`, `inflate`, `remesh`, `adapt`, `layering`, `edit`, `overset`,
`polydual`: 8 815 lines) and the readers stay.

## 1. What there is

| Class | Where | Code lines | Way in |
|---|---|---|---|
| Blocks | `gen.rs`, `sweep.rs`, `rcfd-fem/builders.rs` | 1 788 | case key, `build_mesh`, tests |
| Parametric meshes | `fan_mesh`, `fan_cgrid`, `fan_offset`, `fan_gap`, `rear_duct`, `rotor_head`, `radial_impeller`, `stacked_blade`, `valve_axisym` | 5 890 | the last three: tests only |
| `build_mesh` and `migrate_case` | `rcfd-workspace/src/build*` | 2 607 | MCP, CLI, studies |
| Case hooks | `fan_case.rs`, `refine.rs`, `built.rs` | 777 | case key |
| Fan shape without a mesh | `fan.rs`, `fan_design.rs` | 1 532 | fan performance model, design objective, solid blade |

Families. "Tests" reach the name through a case text, a case file or a tool; one test can count in several rows. "Values" are the tests among
them with a 16-digit number in reach, an upper bound of the tests that pin bits. Full table, with ADRs and pages: `families.tsv`.

| Family | Case files | Test files | Tests | Values | Milestones |
|---|---|---|---|---|---|
| `cavity_2d` | 10 | 238 | 918 | 63 | shock tube and wedge |
| `box_2d` | 21 | 228 | 1 116 | 114 | fan, packed bed, shock tube and wedge |
| `channel_2d` | 23 | 77 | 339 | 20 | fan, packed bed, shock tube and wedge |
| `channel_2d_interface`, `nozzle_2d`, `pipe_sweep` | 0, 0, 0 | 10, 13, 16 | 61, 76, 103 | 10, 20, 3 | none |
| `wedge_2d` | 1 | 35 | 127 | 23 | fan, shock tube and wedge |
| `cylinder_ogrid` | 8 | 51 | 282 | 17 | vortex shedding |
| `annulus_3d`, `_interface`, `_stage` | 0, 0, 0 | 53, 14, 24 | 309, 98, 157 | 25, 1, 5 | none |
| `annulus_3d_sector` | 3 | 37 | 211 | 28 | none |
| `annulus_3d_cylindrical_interface`, sector form | 4, 1 | 81, 75 | 476, 452 | 43, 24 | none |
| `box_3d` | 3 | 56 | 323 | 18 | none |
| `axial_fan_sector` | 10 | 104 | 553 | 40 | fan |
| solid `box`, `fan_blade` | 26, 0 | 24, 9 | 98, 56 | 19, 16 | none by these keys |
| `registry_*` (4) | 5 | 3 to 4 each | 17 to 18 each | 0 | cavity, heated cavity, plate, step |
| `bladed_rotor_head`, `bladed_rotor_blade` | 0, 0 | 2, 1 | 19, 10 | 0, 0 | none |

Library functions called without a case (`functions.tsv`): `hex_box` 1 608 tests, `box_mesh` 1 097, `box_2d` 913, `annulus_3d` 365,
`cylinder_ogrid` 363, `annulus_3d_sector` 266. The impeller is used by 15 tests, the valve by 6.

**The size of it.** 7 911 of 11 624 test functions (1 457 of 2 025 files) use a builder; 1 895 of them are ignored records. Entries of 9 of the 10
milestones in `docs/milestones.json` stand on one. The tenth, the aerofoil, runs on a file that `scripts/make_example_projects.py` made from
`cylinder_ogrid`. Beside the Rust code: 115 case files, 90 of the Studio's 145 inventory rows of `[mesh]`, 15 Studio files, 2 Python and client
files, 27 pages of docs. 359 ADRs name a builder; they are append-only and stay.

**Recorded values.** `baseline_hashes.rs` holds 14 values on 7 meshes, all from builders; one is in an ignored test, two are one run on two systems. `case_hashes_6867e40.txt` has 41 rows: 30 valid cases,
28 of them on a builder, 21 distinct meshes. Up to 554 tests in 235 files have a value of their own in reach.

**Limits of the count.** It follows names within a test file and its modules. A name put together at run time is missed; a helper called for
another reason is counted. Files can appear in two groups of section 4. Each item counts its own files again before it edits them.

## 2. What "completely" can mean

| | Stage A: no way in | Stage B: no shape families | Stage C: no builder code |
|---|---|---|---|
| Goes | the generator form in every program (CLI, MCP, Studio, Python) for writing and running; `build_mesh`, `refine_case_mesh`, `migrate_case`, `recipe:` parameters; the cavity template; generator texts as examples | the 9 parametric mesh files, `fan_case.rs`, `mesh.fan`, the solid `fan_blade`: about 6 500 lines | `gen.rs`, `sweep.rs`, the boxes of `builders.rs`, the generator branch of the case reader, `mesh.generator` and its keys, `rcfd-workspace/src/build*` |
| The user gains | one rule: a case names a mesh file. Claude cannot fall back on a canned shape | a fan, valve or impeller is whatever its surface is | nothing new to see; one code path to keep, about 11 000 lines less in all |
| The user loses | quick blocks by number; refining and studies by a build parameter; old texts until they are migrated | blade meshes by number with wall layers and matched seams, today the best fan meshes here | old texts and run records are read only by the last version that had builders |
| Validation records | unchanged, tests still build in the library | kept fan checks read a stored mesh. The others stay as ADRs, repeatable from a tag | flow and structure checks read stored meshes or test boxes; limits and references unchanged |
| `baseline_hashes.rs` | untouched, passes | untouched, passes | 14 values untouched; its **inputs** change (below) |
| Main cost | up to 799 tests that start a program or call these tools | 734 tests in 136 files | 6 409 tests in up to 1 372 files, most by one line |

**Stage A is not removal.** The library still reads the old form, so that `baseline_hashes.rs` and the tests run. Only C meets "completely".

**The way out for recorded values.** The same mesh, bit for bit, is read from a file. This holds today: the native file round-trips every generator
(F-1087), and the family items compared runs on built files with the generator path (F-1090 to F-1098), the inline cases of `baseline_hashes.rs` among
them. The hash there is over `ux`, `uy`, `p`, `T` and the face flux, not over text, so its 14 values can stay. Two things in the file must change all the same:

- the two inline texts that say `generator = ...` (a cavity of 20 x 20, a heated box of 24 x 24);
- `run_file`, which parses the text without its folder, so a relative `mesh.file` would not be found. The five case files it reads then name a mesh too.

Rule 3 forbids any edit of that file, so this needs the maintainer's word by name (question 3).

**Where hashes change for certain at stage C**

| Hash | Why | What happens |
|---|---|---|
| settings, TOML and JSON columns of `case_hashes_6867e40.txt`, all 30 valid rows | the hash covers every key of `[mesh]`, also at its default; none of the 34 generator keys outside `mesh.fan` is left out of it | the old table stays as a closed record; a new one starts |
| its mesh column, 21 meshes | the mesh is the same | carried over and compared with the old table |
| `case_hash` in run records, sessions and studies, **also for cases on imported meshes** | the same reason | changes once; old records keep the old number and say which version wrote it |
| settings inside old native case files (`container.rs`, `load_case`) | unknown keys and another settings hash are refused | read by the last version with builders |

**Stored files.** The native format takes 200 bytes per 3-D cell and 259 per cell one layer deep. A synthetic mesh shrinks to 31 to 82 bytes with zlib,
which git applies by itself. LFS stores files as they are, and only the wiki uses it now.

| Set | Cells | In a checkout | In git, about |
|---|---|---|---|
| `baseline_hashes.rs`, 7 meshes | 2 812 | 0.7 MB | 0.1 to 0.2 MB |
| the hash table, 21 meshes (holds some of the above) | 63 816 | 13 to 17 MB | 2 to 5 MB |
| written-out test meshes that are not boxes, 37 blocks | 100 736 | 20 to 26 MB | 3 to 8 MB |
| 66 templates and the library's annuli, O-grids and steps | not known without running | tens of MB | some MB to tens of MB |
| ten fan meshes above 100 000 cells that the pages name | 3 968 011 | 790 MB | 120 to 215 MB |

The repository is 329 MB in a checkout now. Blocks fit plain git. The large fan meshes do not belong there: keep few of them, or attach them to a
release with their hash. A mesh file is stored, never a recipe to make it again: sines differ between Windows and Linux in the last digit.

## 3. What must work first on flexible meshes

What works today: Gmsh, Fluent, OpenFOAM, CGNS, Exodus and CalculiX files with named regions; periodic pairs and interface pairs by key; sliding on a named
pair, sectors included; regions cut by `define_region`; `inspect_mesh` and `validate_case`; rotating frames on a named zone; a study over a list of mesh files. Layers, sharp
edges and periodic pairs can therefore come from an outside mesher now. What rcfd itself lacks:

| Need | State and evidence | Item |
|---|---|---|
| Surface to volume mesh in a project | Library only. `tetrahedralize` has one caller in a program, the box of `[dynamic_mesh.remeshing]`; `octree::fill` has none. [meshing.md](../meshing.md): "no CLI or case-file hook" | N1 |
| CAD (STEP, IGES) | Written on 2026-11-24 on branch `cad-import` through Gmsh as a separate program; box and cylinder passed with the Gmsh of the Python package. Never merged, and its ADR number 0791 is taken on main | N2 |
| Boundary layers on any surface | Missing. F-132: none "tested or built"; `inflate_patch` grows a shell outside the fluid (F-108); the octree's layers miss 70 degrees on a sphere with 77.4 (F-234) | N3 |
| Sharp trailing edges | The surface remesher keeps edges. No layer is made at one, no blade surface was ever filled, and `split_boundary` is experimental at small angles | N4 |
| Thin gaps (blade tip) | A thickness size field exists on the surface; in the volume only one uniform size. Layers that meet in a gap are not handled | N4 |
| Rotational periodic pairs | Read and checked (F-1025, F-1029). No mesher here makes two matching faces | N5 |
| Quality gates | `check_mesh` refuses above 85 degrees. It does not measure the angle across a periodic pair, and nothing reports y+ of the first cell before a run | N3, N5 |
| Geometry changes for studies | `[mesh.transform]` only turns. RBF morphing is not delivered (F-137). A user's own script can write meshes and a study can run the list; today this is the only way without a builder | N8 |
| Evidence in a real flow | The only validation found on a mesh from outside is the rotating disc (F-1049, partial). No fan has been computed on one | N9 |

Features that need a builder's mesh today:

| Feature | Bound to | Replacement |
|---|---|---|
| `[dynamic_mesh.remeshing]` | `box_3d`; a mesh file is refused | any closed tetrahedral mesh with a named moving patch (N6) |
| `[mesh.overset]` | `box_2d` with a cylinder O-grid made inside | background and component from files (N6) |
| `sliding.planar`; `sliding.radial_inlet`; `sliding.pressure` | `box_2d`; the full annulus (both others) | a named pair (N6; F-1093 gives the files) |
| `[mesh.adapt]`, layering | a lattice or layer stack that only `build_mesh` records | recognised from the points and cells of any file (N7) |
| refine by 2, coarse pre-solve | the recipe's counts | split or merge the cells of any hexahedral or tetrahedral mesh (N7) |
| `recipe:` study parameters, designs | `build_mesh` | a list of files or a morph (N8) |
| solid `[mesh_map]`, quadratic boxes | the solid box | mid-edge nodes are read from Gmsh; the map goes (B, C) |

The fan performance model and the design objective use `fan.rs` and `fan_design.rs` as numbers, not as a mesh. They stay without the ability to make a surface or a
mesh; F-702 builds on them.

## 4. Existing tests, goldens and rows that change

One yes can cover one row. The files are listed in `group_files.tsv`, `files.tsv` and `cases.tsv`. In every row but Y5 and part of Y2 and Y6, a test keeps its
limits, references and expected values; only where its mesh comes from changes. A value that would change stops the edit and becomes a question of its own.

| Yes | Stage | What | Count | Change |
|---|---|---|---|---|
| Y1 | A | `tools_list_project_f270.json`, the tests that pin tool names and counts (`tool_list_f275.rs`, `project_list_f270.rs`, `tool_list_size_f1463.rs`), CLI help, feature registry, Studio inventory | 1 golden, 3 tests, 3 lists | three tools and 90 key rows leave |
| Y2 | A | tests of the tools that go | up to 168 tests, 28 files | deleted; those that only pass through move to files |
| Y3 | A | tests that start a program (cli, mcp, workspace, runner) with a generator case; 12 Studio test files, 1 Python | up to 631 tests, 178 files, and 13 files | the case names a file |
| Y4 | A | examples, template, example projects: the list shows the versions on files | 11 cases, 8 project cases of generators and 1 fan case | additive hash rows; old texts stay as test inputs until C |
| Y5 | B | tests whose subject is a parametric builder, and 13 of the 28 mutation patches that touch builder files | about 240 tests, 37 files | deleted with the code |
| Y6 | B | other tests on fans, rotors and fan blades (FAN-01: 195 tests, 19 files) | about 494 tests, 99 files | kept on a stored mesh, or closed as records (question 4) |
| Y7 | C | `baseline_hashes.rs` | 2 texts, 1 function | inputs only, 14 values untouched |
| Y8 | C | `case_hashes_w48u.rs` and its table | 41 rows | closed; new table, 21 mesh hashes carried over |
| Y9 | C | library tests with a block family in a case text | about 2 109 tests, 368 files | the case names a stored file or a test box |
| Y10 | C | tests with a library box only | 3 707 tests, 736 files | the import line |
| Y11 | C | tests with an annulus, O-grid, step or pipe from the library | 613 tests, 137 files | a stored file; tests of the function itself go |
| Y12 | C | benches, 10 Linux example cases, generator blocks in docs | 9, 10, 27 pages | files, or text removed |

## 5. The sequence

Size: S is one registration, M two or three, L four or more. Every acceptance starts with "every limit not stated here is registered before the run".

| Key | Item | Needs | Acceptance in short | Size |
|---|---|---|---|---|
| N0 | A ratchet: the number of tests and case files on a builder may fall, not rise | none | the script's counts are compared with main in a pull request; a new use fails and is named | S |
| N1 | A mesh from a project's surface: tool and command | F-131, F-132, F-232, F-1024 | a closed STL, OBJ or glTF with a unit gives `meshes/<name>.rcfdmesh` with a patch per named surface; volume equal within 1e-9; an open surface is refused with the place; a case runs on it | M |
| N2 | Land `cad-import` under a new ADR number | F-119, F-131, F-272 | the checks K1 to K6 of its registration pass on current main | S |
| N3 | Wall layers joined to the tetrahedra | N1, F-108 | sphere at most 70 degrees; flat plate y+ within 10 % and Cf within 3 % of Blasius (limits of F-108, F-234) | L |
| N4 | Layers at sharp edges and in thin gaps | N3 | a blade with a closed trailing edge and a tip gap of one hundredth of the span: no inverted cell, 70 degrees, layers end or shrink without holes | L |
| N5 | Matching rotational faces from the mesher | N1, F-1029 | a blade passage pairs within the solver's tolerance; the angle across the pair is reported | M |
| N6 | Remeshing, overset and the three sliding tables on mesh files | F-305, F-312, F-1030, F-1093 | each existing builder case gives its bits from a file | L |
| N7 | Lattice, layer stack, refinement and coarsening from any file | F-1094, F-1095, F-1099 | the builder's structures are found again from bare meshes, bit for bit; a Gmsh mesh is refined with its volume kept to 1e-12 | M |
| N8 | Shape changes: morph a named surface, study over shapes | F-137, F-1101 | a sphere stretched to an ellipsoid has the closed-form volume; a study over three morphs runs without a builder | M |
| N9 | FAN-01 from its published surface | N2, N4, N5 | one passage on a flexible mesh at the design point beside the measured value and beside F-870's run; the difference is reported, whatever it is | L |
| F-1093 | *changed*: no family of `build_mesh`; the two rotor-stator pairs exported once to files | F-1092 | E1 to E3 of ADR 0942 | S |
| F-1103 | *changed*: the warning covers `build_mesh` too and names `import_mesh` and N1 | F-1102 | as written | S |
| F-1104, F-1105 | *kept*; the old texts are test inputs until C | F-1102 | as written | M |
| F-1106 | *changed*: only imported meshes and N1's, in every project | N1 | a mesh by `build_mesh` starts if it exists already, none can be made | S |
| F-1107 | *changed*: **stage A**, for all programs and for reading too | F-1103 to F-1106, N1 | the shipped programs refuse the form with one sentence on what to do | L |
| B1 | Delete impeller, stacked blade and valve | Y5 | no program changes; ADRs 1158, 1223 and 1230 say from which commit they repeat | S |
| B2 | Delete the fans, the rotor head and the fan blade: **stage B** | F-1107, N9, Y5, Y6 | kept fan tests give their values from files | L |
| C1 | A test-only crate with boxes, and the stored meshes with a hash list | question 2 | the crate gives the bits of `gen.rs`; a check fails if a program depends on it | M |
| C2 | Move the library tests, crate by crate | C1, Y9 to Y11 | every test keeps its limit and value | L |
| C3 | Delete the blocks, the case key and `build*`: **stage C** | B2, C2, N6, N7, Y7, Y8 | N0's count is zero; the 14 values pass | L |

Falls away: the rest of F-1099 (one sentence in the schema about built meshes). Loses its purpose after A: the tool half of F-1101. F-1126 stays, but its
cavity task starts from a surface or an imported file in place of `build_mesh`. Step E5 of the engine plan in [ADR 1220](1220-engine-milestone-scoping-record.md)
wants a case key `valve_axisym`; it needs a mesh file instead. F-133 (the blade passage mesher) closes with B; F-1083 also.

One technical point for C1, reasoned and not tried: a test-only crate cannot serve the unit tests inside `rcfd-mesh` (54 use a block), because cargo
would compile that crate twice with different types. They include the box file under `cfg(test)`.

**Can start today, without any approval:** N0, N1, N2, N3, N5, N6, N7 and N8 as libraries and new files, F-1093 as changed, and the choice of which fan meshes to
store. New tools are additive entries of the tools list; the lead re-records those by the class of rule 3. F-1103 adds one field to replies.

## 6. Recommendation

Go to stage C, in this order: N0 and N1 at once; N2, N3 and F-1093 beside them; B1 as soon as its yes is there; stage A when N1 works and the shipped cases lie on files; stage B
after N9 has run; C1 and C2 in small batches in between; C3 last. Reasons:

- A gives what the maintainer asked for first, and it does not wait for layers: until N3 a mesh with layers comes from an outside mesher.
- B waits for one fan on a flexible mesh. Without it the fan milestone would lose its mesh before anybody knows what the new one gives. A worse number would not
  stop B; an unknown one should.
- C costs the most and shows the user nothing. N0 keeps it from growing meanwhile, and batches per crate keep each pull request readable.
- Stopping after A would be cheaper by far, but about 11 000 lines and the old form would live on. That is ADR 0942 again, not "completely".

The risk to name: the seam-matched fan meshes reach 58 degrees with resolved wall layers. The tetrahedral mesher has never made a blade. N3 and N4 may take several tries or
miss, and then resolved fan flows depend on an outside mesher for good.

## 7. Open questions for the maintainer

1. **When does stage A start?** (a) When N1 works and the shipped cases lie on files; wall layers come from an outside mesher until N3. (b) After N1 to N8. (c) At once, with
   imported files as the only way. Recommended: (a).
2. **What may the tests keep?** (a) A test-only helper for boxes (about 325 lines, not in any program), every other shape as a stored file. (b) All blocks in test-only code:
   Y9 and Y11 shrink to import lines, but the builders live on out of sight. (c) Stored files only, also for boxes: 3 707 more tests to rework. Recommended: (a).
3. **May the inputs of `baseline_hashes.rs` change at stage C, its 14 values not?** (a) Yes, exactly the two texts and `run_file`, each mesh first proved equal bit for bit, in a pull request of its own.
   (b) No: then the case reader keeps `cavity_2d`, `box_2d`, `channel_2d` and `wedge_2d` for good, and removal is not complete. Recommended: (a).
4. **Which fan checks live on at stage B?** (a) The FAN-01 validation on its grids and the two shipped fan cases, on stored meshes; large ones as release files with a hash. The rest are closed as records with a tag to
   repeat them. (b) All 99 files, with several hundred MB of meshes. (c) None until N9 replaces them. Recommended: (a).
5. **Old cases and runs after stage C?** (a) The last version with builders is kept as a tagged release that migrates them, and `case_hash` changes once. (b) A reader for old texts stays, which keeps the
   builders. (c) No help. Recommended: (a).

Y1 to Y12 are asked when their stage comes, each with its list of files. Only the yes to Y5 for the three unshipped families (21 tests, 3 files) is useful now.

## For the lead: roadmap entries

> ADR 1626, 2026-12-27, done: a plan for the complete removal of the mesh builders in three stages (no way in, no shape families, no code), with a scripted inventory (7 911 of 11 624 tests use a builder), the gaps of flexible meshes, twelve groups of test edits for one yes each, and five questions.

The follow-ups N0 to N9, B1, B2 and C1 to C3 are in `docs/roadmap/proposals/1626-F-1522.json`. The changes of F-1093, F-1099, F-1103, F-1106, F-1107 and F-1126 wait for the answers.
