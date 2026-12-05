# ADR 1012: F-1097 registration: build_mesh families box and fan_blade, the solid case's meshes as .rcfdmesh files

Status: **REGISTERED 2026-12-05, written before any code of F-1097 and before any run of its checks.** Before this text
nothing of F-1097 was written in the repository and nothing was compiled or run; the branch was at ad089b43 and `df -h /e`
gave 463 GB free on E:. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1097-build-recipes-solid.md` ([the brief](briefs/f1097-build-recipes-solid.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1097-build-recipes-solid`, at
the brief's commit ad089b43. Scratch folder `E:/projects/cfd/w49i-work/f1097-build-recipes-solid-scratch`,
`CARGO_TARGET_DIR` its `target`, `CARGO_BUILD_JOBS=8`. Roadmap item F-1097 (deps F-1088, F-593, F-403), scoped by
[ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md) (key
`build-recipes-solid-box-and-fan-blade`, its A2 to A4 and the equivalence checks E1 to E3). It adds two families to the
tool of [ADR 0988](0988-f1088-registration-build-mesh-tool-and-the-cavity-2d-family.md) (F-1088, with ADRs
[0994](0994-f1088-registration-adr-0988-checks-run-again-unamended.md) and
[0996](0996-f1088-registration-n1-against-fixed-commits.md)) and writes the `solid` section of the native file of
[ADR 0944](0944-f1087-registration-native-mesh-file-in-the-f015-container.md) (F-1087), which the solid case already reads.

Size (agent): done; 0; 1; 1; 300000

## The item

The acceptance of F-1097, read from `docs/roadmap.json` by a script (equal to the brief's text):

> Every limit not stated here is registered in the ADR before the run. build_mesh takes the solid families box (element, origin, lengths, divisions, and the [mesh_map] of ADR 0866 as a build option) and fan_blade (the ComputerFan design, blade, divisions), writing a .rcfdmesh with the solid mesh and its sets (xmin to zmax, all, the blade's sets) with the mid-edge nodes as built; a solid case with mesh.source = file naming the built file gives, for every solid case file of the repository that uses the generator and for each analysis the registration lists, the displacement, stress, frequency and report bits of the generator path (expected identical; a difference is a known miss with a diagnosis); the solid generator path keeps its messages. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Clauses: **b1** `build_mesh` takes the family `box` with `element`, `origin`, `lengths`, `divisions` and the `[mesh_map]`
of ADR 0866 as a build option; **b2** it takes the family `fan_blade` with the `ComputerFan` design (`fan`), `blade` and
`divisions`; **b3** it writes a `.rcfdmesh` with the solid mesh and its sets (the box's node and surface sets `xmin` to
`zmax`, `all`, the blade's sets) with the mid-edge nodes as built; **b4** a solid case with `mesh.source = "file"` naming
the built file gives, for every solid case file of the repository that uses the generator and for each analysis listed
here, the displacement, stress, frequency and report bits of the generator path (E3); **b5** the solid generator path keeps
its messages; **b6** defaults keep their bits: `baseline_hashes.rs` and the case and mesh hash tables pass unedited.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work; the roadmap entry of F-1097 (by a script);
ADR 0942 in full; ADR 0988's item, clauses, checks table, mutations, decision rule and open questions (its lines 1 to 300
and its addenda 2 and 3); `crates/rcfd-workspace/src/build.rs` in full (449 lines); `crates/rcfd-mcp/tests/build_mesh_f1088.rs`
in full; `crates/rcfd-mcp/tests/build_mesh_same_transform_f1088.rs` (its header, helpers and the C7c test);
`crates/rcfd-mcp/tests/build_mesh_f1088.mutation.patch`; `crates/rcfd-api/tests/solid_case_fan_blade_f593.rs` in full; the
head and the function list of `crates/rcfd-api/tests/native_mesh_f1087.rs`; the build_mesh entry of the golden
`crates/rcfd-mcp/tests/golden/tools_list_project_f270.json` and the lines that name build_mesh in `project_list_f270.rs`,
`tool_list_f275.rs` and `list_features_f1026.rs`; the build_mesh row of `docs/mcp-tools.md` and the reads of that page by
`doc_counts_f1021.rs` and `errors_catalogue_adr0730.rs`; in `crates/rcfd-api/src/solid_case.rs` (read only; F-1011 edits it)
the mesh schema (lines 186 to 240), the struct `SolidCase` (536 to 548), `parse_toml_in` and `load` (758 to 845), `fan`
and `given` (851 to 868), the mesh checks of `semantic_errors` (870 to 960), `mesh` (1239 to 1335), the start of `build`
(1339 to 1420), the run entries `run_solid_case_file` and `run_solid_case_any` (2190 to 2332), the `[mesh_map]` schema
(3245 to 3285), `remapped` (3571 to 3586), `mapped` (3620 to 3646) and the `[mesh_map]` checks (3820 to 3860); in
`crates/rcfd-fem/src/builders.rs` the box builders, `upgrade_to_tet10`, `fan_blade_tet4`, `fan_blade_tet10` and
`computer_fan_blade_tet10` (lines 1 to 90 and 200 to 401); in `crates/rcfd-io/src/native_mesh.rs` the section list, the
`NativeMesh` struct, the stored element kinds (lines 296 to 304), `to_bytes`, `from_bytes`, `read_file` and
`solid_differences`; the solid case files of the repository (below) and the four with `[mesh_map]` in full or to their
`[mesh_map]` table; `docs/process/tolerances.md` row "Bit-identity of default output".

No published source is used: the work is plumbing that calls existing code unchanged, and every check is an equality of
bits against the existing generator path (rule 4: first principles; no vendor material).

### Arithmetic beforehand

The solid case files of the repository on the generator. `git grep` of `[materials` over the tracked `.toml` files gives
36 files whose `[mesh]` is the generator (by `source` absent or `"generator"`): `bench/speed/s1_static_hex8.toml`,
`s2_static_tet10_amg.toml`, `s3_modal_hex8.toml` (3); `crates/rcfd-api/tests/solid_cases/` less the two Gmsh files (7);
`crates/rcfd-api/tests/solid_cases_si/` (26). No tracked file uses `generator = "fan_blade"`; the fan blade cases of the
repository are the texts of `solid_case_fan_blade_f593.rs`, of which four are blade cases run by FB1 to FB4 (static
centrifugal on the default blade, static pressure, modal with 4 modes, blade 1 of the deviated fan with a centrifugal
load). Four files use `[mesh_map]`: `cyclic_ring.toml` (polar, Hex20), `skew_roller.toml` (rotate_z 30 degrees, Hex8),
`fatigue_cantilever.toml` and `creep_rotating_bar.toml` (rotate_z 0, Hex20). The analyses these files and texts run, each
the analysis of its own file: static (direct and iterative), modal, buckling, pre-stressed modal, rotating, cyclic modal,
harmonic (modal and direct), transient, nonlinear static, time stepping with creep and viscoelasticity, fatigue, random
vibration. That list, the analysis of each case of the inventory as the file states it, is the list of clause b4.

The solid case writes `result.vtu` and `report.json` by default (`output` schema, `solid_case.rs` lines 461 to 467); the
report's top-level member `outputs` holds the paths of the run's folder (`run_solid_case_file` lines 2211 to 2222,
`write_report_any` 2247 to 2268) and is the only member that names a path; no report member names the mesh source.

## Design

**D1. Two families in a module of their own.** A new file `crates/rcfd-workspace/src/build/solid.rs`, the child module
`solid` of `build`, holds the families `box` (parameters `divisions`, `element`, `lengths`, `mesh_map`, `origin`) and
`fan_blade` (parameters `blade`, `divisions`, `fan`). `build.rs` keeps its shared code and its `FAMILIES` (F-1091 adds to
them on its branch); its set-up edits are exactly four, each a hunk of `git diff -U0 ad089b43`: (e1) the line `mod solid;`;
(e2) `family_names` lists the two solid names after `FAMILIES`' names (the unknown-family refusal then lists every family);
(e3) in `Workspace::build_mesh`, before `build_family`, a family that `solid` knows is handed to `solid` (which writes the
files, the journal line and the reply); (e4) in `verify_built`, after `recorded`, a recorded solid family is handed to
`solid`'s verify. Nothing else of `build.rs` changes.

**D2. The build is today's generator, reached through the solid case reader unchanged.** As F-1088 reaches the flow
generator through a case (ADR 0988 D2), `solid` writes a minimal solid case text, `[mesh]` with `source = "generator"`,
`generator` = the family and the given parameters, the given `mesh_map` as the top-level table `[mesh_map]`, and one
material `[materials.m]` (`youngs_modulus = 1.0`, `poisson_ratio = 0.3`, on the element set `all` by default), serialised
by `toml::to_string` from the JSON of the call (a `null` is left out; `f64` round-trips exactly in both TOML and JSON).
`SolidCase::parse_toml_in` and `SolidCase::build` of that text run the case reader's checks, the builders
(`hex_box`, `tet_box`, `upgrade_to_tet10`, `computer_fan_blade_tet10`) and `mapped` exactly as the generator path does;
the mesh is `build().model.mesh()`. With no `[node_sets]`, no formulation and no `[properties]` table, `build` changes the
mesh in no step after `mapped` (lines 1342 to 1384 read). No line of `rcfd-api`, `rcfd-fem`, `rcfd-io` or `rcfd-mesh`
changes, so the generator path keeps its messages and its bits (b5, b6).

**D3. Refusals.** A parameter not of the family is refused at `/params/<key>` with the valid names and the message the
case reader gives today to the legacy case with that key (at `mesh.<key>`, or at `mesh_map` for `mesh_map`), as ADR 0988
D5 does. A diagnostic of the reader or the builder at `mesh.<p>[.<rest>]` with `p` a parameter of the family is located at
`/params/<p>[/<rest>]` (dots to slashes), at `mesh_map[.<rest>]` at `/params/mesh_map[/<rest>]`, any other at `/params`;
the message is the reader's own. Error 1003, nothing written.

**D4. The recipe.** `{form: 1, steps: [{kind: "build", family, params: {p: {value, default}}, rcfd_version}]}`, every
parameter of the family materialised: box `element` (default `"hex8"`), `origin` (default `[0.0, 0.0, 0.0]`, the value the
generator uses for an empty origin, line 1320), `lengths` and `divisions` (as given; required), `mesh_map` (default `null`;
given, `{kind, hex20}` with `hex20` default `false`, and `angle` for `rotate_z` only, since the reader refuses `angle` with
`polar`); fan_blade `fan` (default: `ComputerFan::default()` as its serde form), `blade` (default 0), `divisions` (default
`[12, 2, 8]`, the generator's, line 1310). A value given is recorded as the reader reads it. The native file holds the
recipe; `provided` is empty (no structure of the flow features applies to a solid mesh).

**D5. The file and the reply.** `meshes/<name>.rcfdmesh` is `NativeMesh {mesh: None, solid: Some(the mesh), recipe}` by
`native_mesh::to_bytes`, and `meshes/<name>.recipe.json` the recipe pretty-printed with a final newline; both written new
(`atomic::write_new`) after the same existence checks as F-1088 (an existing name, or one differing only in letter case,
is refused with 1004), with one journal line of kind `mesh_built` (`path`, `recipe`, `family`, `files` with bytes and
hashes, `nodes`, `elements`). The reply: `path`, `recipe`, `family`, `params`, `files`, `solid: true`, `nodes`,
`elements`, `blocks` [{`kind`, `elements`}], `sets_total` and `sets` [{`name`, `kind` `node`, `element` or `surface`,
`size`}] in the mesh's order of names, `bounds`, `provided` (as F-1088's, all empty or `null`), `mesh_file`.

**D6. verify.** As ADR 0988 D8: the recipe's family and values rebuild the bytes, compared with the file's; nothing is
written.

**D7. Documentation.** The build_mesh row of `docs/mcp-tools.md` names the two families and their parameters. The tool's
description and input schema in `crates/rcfd-mcp/src/project.rs`, and so the golden, are not changed (open question 1).

## Checks

The inventory (fixed here): walk `cases/`, `example-projects/`, `bench/` and `crates/` recursively in sorted order,
skipping folders named `target`, `runs`, `node_modules` and `reference`, every `.toml` file; and the fenced `toml` blocks
of `docs/**/*.md`, each read against its page's folder. Keep each that `SolidCase` reads (`load`, or `parse_toml_in` for a
block) with `mesh.source` = `"generator"` in its settings tree; a kept case whose generator build is refused is printed and
left out of E1 and E3. Add the four fan blade texts of `solid_case_fan_blade_f593.rs` (`blade_text` with the centrifugal
load, with the pressure load, with the modal analysis, and blade 1 of `deviated_fan()` given as `[mesh.fan]` with
`divisions = [12, 2, 8]`), written again in the test from that file (which is not edited). The named cases are the 36
files and the four texts of "Arithmetic beforehand".

For a case K: the family is `mesh.generator` (absent: `box`); the call B is `build_mesh {family, params, name: "k<i>"}`
with `params` the family's keys present in K's `[mesh]` and, for `box`, K's top-level `[mesh_map]` as `mesh_map`, each as
the TOML value converted to JSON. K_file is K's TOML table with `[mesh]` replaced by `{source = "file", file = <the built
file's absolute path>}` and the top-level `[mesh_map]` removed, written by `toml::to_string`. L, the library's mesh of K, is
made in the test by `rcfd_fem` directly: `hex_box`, `tet_box` or `upgrade_to_tet10(tet_box)` by `element`, with the origin
or zeros; with `[mesh_map]`, the map of `solid_case.rs` lines 3620 to 3646 written again (`rotate_z` by `angle` in degrees
with `to_radians`, `cos`, `sin`; `polar` (r, phi, z) to (r cos phi, r sin phi, z)), through
`rcfd_fem::hex20::upgrade_to_hex20_mapped` when `hex20`, else through `remapped` (lines 3571 to 3586) written again;
`computer_fan_blade_tet10(fan, blade, divisions or [12, 2, 8])` for the blade.

The E3 comparison of a case: K's text verbatim is written to `A/k.toml` and K_file's to `B/k.toml` in a fresh temporary
folder; `run_solid_case_any(A/k.toml, Some(A/out))` and `run_solid_case_any(B/k.toml, Some(B/out))`. Equal means: both
runs return a result, the names of the files written are the same, and each file's bytes are equal, except that a written
file that parses as a JSON object with a top-level `outputs` member is compared as `serde_json::to_string` of the object
without that member (the run folder's paths, different by construction). The VTU carries the displacement and the stress,
the report the frequencies, reactions and the rest; together they are the bits of b4.

| Id | Clause | Check (test in `crates/rcfd-workspace/tests/build_mesh_solid_f1097.rs`) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | b1, b2, b3 | in a fresh project: (a) box P1 `{element "hex8", lengths [2.0, 0.1, 0.1], divisions [8, 2, 2]}` named `p1`: a result; the project's bytes differ in exactly `meshes/p1.rcfdmesh`, `meshes/p1.recipe.json` (new) and `.rcfd/edits.jsonl` (one line, kind `mesh_built`, the two paths); the recipe's params have exactly the keys `divisions`, `element`, `lengths`, `mesh_map`, `origin` with `element` {"hex8", false}, `origin` {[0.0, 0.0, 0.0], true}, `mesh_map` {null, true}, `lengths` and `divisions` as given and false; `read_file` gives `mesh` none, `solid` some and `recipe` equal to the recipe file's JSON; the reply's `sets` hold node sets `all`, `xmin` to `zmax`, element set `all` and surface sets `xmin` to `zmax`; (b) fan_blade P2 `{}` named `p2`: `blade` {0, true}, `divisions` {[12, 2, 8], true}, `fan` {the serde form of `ComputerFan::default()`, true}; node sets `all`, `hub`, `tip`, element set `all`, surface sets `hub`, `pressure`, `suction`, `tip`; the solid's node count above its corner-node count (mid-edge nodes, Tet10); (c) P1 again: 1004 and no byte changed (`s1_one_call_writes_the_solid_file_and_its_recipe`) | every item as stated | the acceptance (b1 to b3); ADR 0988 C1 to C3 for the tool's write rule | as stated | 1 | code verification |
| S2 | b3, b4 (E1) | for every case K of the inventory: the solid of B's file read back against L, `native_mesh::solid_differences` empty (node bits, blocks, node, element and surface sets, derived geometry); and `SolidCase` K_file's `build().model.mesh()` against K's, `solid_differences` empty; the named cases among the K (`s2_e1_built_file_equals_the_generator_mesh`) | 0 differences in every K, both comparisons; the 40 named cases present | the acceptance (b3, b4: bits); the tolerance table, row "Bit-identity of default output" | 0 | 1 | unchanged default output |
| S3 | b4 (E3) | for every K of the inventory: the E3 comparison of K and K_file equal; printed per case with the analysis and the files compared; heavy record, `#[ignore]`, run once with `--ignored` (`s3_e3_every_case_heavy`) | every pair equal; 0 refused on the K_file side where K runs | the acceptance (b4); the tolerance table, row "Bit-identity of default output" | equal | 1 | unchanged default output |
| S3f | b4 (E3) | the E3 comparison on five named cases: `solid_cases/bar_hex8.toml`, `solid_cases/cantilever_tet10.toml`, `solid_cases_si/cyclic_ring.toml`, `solid_cases_si/skew_roller.toml` and the fan blade text with the centrifugal load (`s3f_e3_five_named_cases`) | 5 of 5 equal | as S3 | 5 of 5 | 1 | unchanged default output |
| S4 | b5 | each refused with 1003 at the stated pointer, the message containing the text the case reader gives the legacy case (taken in the test from `SolidCase::parse_toml_in` or `build` of `[mesh] generator = <family>` with the same keys and `[materials.m]`, at the stated key), and the project's bytes unchanged: (a) box without `lengths`, at `/params/lengths` (`mesh.lengths`); (b) box `divisions` [2, 2], at `/params/divisions` (`mesh.divisions`); (c) box with `fan`, at `/params/fan` (`mesh.fan`), naming the five box parameters; (d) box polar `mesh_map` with `origin` [0.0, 0.0, 0.0], at `/params/mesh_map/kind` (`mesh_map.kind`); (e) box `tet4` with `mesh_map` {polar, hex20 true} and origin [1.0, 0.0, 0.0], at `/params/mesh_map/hex20` (`mesh_map.hex20`); (f) fan_blade `divisions` [1, 2, 8], at `/params/divisions` (`mesh.divisions`); (g) fan_blade `blade` 7, at `/params/blade` (`mesh.blade`); (h) fan_blade with `mesh_map`, at `/params/mesh_map` (`mesh_map`), naming the three blade parameters; (i) box `lengths` [1.0, -1.0, 1.0], at `/params` (`mesh`); (j) family `box_2d`, at `/family`, naming `cavity_2d`, `box` and `fan_blade` (`s4_refusals_carry_the_generator_messages`) | 10 of 10 as stated, 0 bytes changed | the acceptance (b5); ADR 0988 C6 | 10 of 10 | 1 | code verification |
| S4g | b5 | `git diff --stat ad089b43 <head> -- crates/rcfd-api crates/rcfd-fem crates/rcfd-io crates/rcfd-mesh` (fixed commits); and `cargo test -p rcfd-api --release --test solid_case_fan_blade_f593` unedited | empty; 0 failed | the acceptance (b5); rule 3 | empty; 0 | 1 | unchanged default output |
| S5 | D6 | (a) after box P3 (the `cyclic_ring.toml` mesh: hex8, origin [0.975, 0.0, -0.05], lengths [0.05, 0.5235987755982988, 0.1], divisions [1, 6, 1], `mesh_map` {polar, hex20 true}) `{name: "p3", verify: true}`: `equal` true, no byte changed; (b) after P2, `verify` of `p2`: `equal` true; (c) the last byte of `p3.rcfdmesh` XOR 1: `equal` false, `first_difference` that offset; (d) the recipe of `p2` with `divisions.value` [12, 2, 9]: `equal` false (`s5_verify_rebuilds_the_solid_file`) | 4 of 4 | the acceptance of F-1088 (verify), carried to these families | 4 of 4 | 1 | code verification |
| D1 | b6 | unedited and passing on the head: `rcfd-workspace` `--lib`; `rcfd-mcp` `build_mesh_f1088`, `build_mesh_same_transform_f1088`, `project_list_f270`, `tool_list_f275`, `golden_every_tool_f1001`, `list_features_f1026`, `doc_counts_f1021`; `rcfd-api` `native_mesh_f1087`, `case_hashes_w48u`, `w48v_case_hashes`, `solid_case_fan_blade_f593` (run with `--no-fail-fast`) | 0 failed | rule 3; the acceptance (b6) | 0 failed | 1 | unchanged default output |
| D2 | b6 | `git diff --name-only ad089b43 <head>` lists only `crates/rcfd-workspace/src/build.rs`, `crates/rcfd-workspace/src/build/solid.rs`, `crates/rcfd-workspace/tests/build_mesh_solid_f1097.rs`, `crates/rcfd-workspace/tests/build_mesh_solid_f1097.mutation.patch`, `docs/mcp-tools.md`, this ADR and `docs/roadmap/proposals/1012-F-1097.json`; `git diff -U0 ad089b43 <head> -- crates/rcfd-workspace/src/build.rs` has exactly 4 hunks (e1 to e4), removing at most 1 line | as stated | the brief (owned files, build.rs's shared code kept) | as stated | 1 | unchanged default output |
| B1 | b6 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass, file unedited | rule 3; the acceptance (b6) | pass | 1 | unchanged default output |

Rule 7 besides: `cargo fmt -p rcfd-workspace --check`, `cargo clippy -p rcfd-workspace --all-targets -- -D warnings`,
`cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check --start 1145
docs/roadmap/proposals/1012-F-1097.json` and `python scripts/process_report.py --check`. Each registered run is made once.

## Negative controls and mutations (rule 16)

Negative controls, in the S2 and S3f tests: **NC1** the E1 comparator on B's file of `bar_hex8.toml` against L with one
coordinate moved by one unit in the last place: at least one difference; **NC2** the E3 comparison of `bar_hex8.toml`
against a K_file naming a file built with `divisions` [x + 1, y, z]: not equal. Each printed and asserted in its test.

| Id | Mutation | Reached by | Expected to be caught by |
|---|---|---|---|
| MU1 | `mesh_map` left out of the minimal case (D2), so the box is built unmapped | S2's four `[mesh_map]` files | S2, S3f (`cyclic_ring.toml`, `skew_roller.toml`) |
| MU2 | `element` `tet10` passed as `tet4` (the mid-edge nodes dropped) | S2's Tet10 files (`cantilever_tet10.toml` and the others) | S2, S3f |
| MU3 | `blade` not passed into the minimal case (always blade 0) | S2's fan blade text of blade 1 | S2 |
| MU4 | verify of a solid family reports `equal` true without comparing | S5 (c), (d) | S5 |
| MU5 | the refusal of a parameter not of the family removed for the solid families | S4 (c), (h) | S4 |
| MU6 | every materialised parameter tagged `default: false` | S1 (a), (b) | S1 |

MU1 is committed as `crates/rcfd-workspace/tests/build_mesh_solid_f1097.mutation.patch`, made with `git diff`, its first
line `# expect-fail: cargo test --release -p rcfd-workspace --target-dir target/mutation --test build_mesh_solid_f1097
s2_e1_built_file_equals_the_generator_mesh`. Each mutation is run on a scratch copy (`git archive` of the head) with its
own target folder under the scratch folder; a mutation that does not compile is not a run.

## Decision rule

Done for F-1097 if every clause holds in its registered run with no amendment (S1 to S5, S4g, D1, D2 and B1 all met), the
defaults are bit-identical (S4g, D1, D2, B1) and each mutation MU1 to MU6 is caught by a registered check; partial
otherwise. A mutation that does not compile, or a run not made, is not a run and makes the item partial. A case of the
inventory whose generator build or run is refused on the generator path itself is printed and is not a miss of F-1097.

## Not covered

The tool's description and schema text in the tools list (open question 1). Solid cases written inline in other test
files than `solid_case_fan_blade_f593.rs` (they are not case files). A solid case on a built file with `[mesh_map]`
(refused today with "applies to the box generator only"; the map is a build option, applied in the file). Shell and beam
meshes, the CHT solids of the flow case, the legacy translator (F-1102) and the Studio.

## Open questions for the maintainer

1. **The tool's description lists only `cavity_2d`.** The description and the `family` and `params` texts of build_mesh in
   `crates/rcfd-mcp/src/project.rs` are fixed by the golden `tools_list_project_f270.json`; adding the solid families
   changes those strings, which is not the additive class of rule 3. (a) A later commit, on the maintainer's word,
   changes the three strings and the golden together, for every family item of ADR 0942 at once (recommended: one golden
   edit for the families of F-1090 to F-1098); (b) this item changes them now, waiting for the maintainer's word at its
   merge; (c) leave the strings, with `docs/mcp-tools.md` as the list of families. Not taken: it changes a golden (rule 6).

## Amendment 1: MU6 in a form that compiles (2026-12-05)

Written after the registered runs of S1 to S5 and of MU1 to MU6, before any run of what it registers. The scratch edit of
MU6 replaced `"default": default` by `"default": false && default` inside the `json!` macro, which does not compile
("no rules expected `&&`"); so MU6 was not run, and by the decision rule the item is partial whatever follows. MU6' is the
same mutation in a form that compiles: in `build` of `crates/rcfd-workspace/src/build/solid.rs`, the line
`let default = !params.get(*p).is_some_and(|v| !v.is_null());` becomes `let default = false;` (every materialised
parameter tagged `default: false`). Reached by S1 (a) and (b); expected to be caught by S1
(`s1_one_call_writes_the_solid_file_and_its_recipe`). Run once, on the scratch copy, with its own target folder. Nothing
else is amended; no check is run again.

## Addendum 1: results (2026-12-05)

Code commit 887151fc6 (the module `build/solid.rs`, the four set-up edits of `build.rs`, the test file, the committed
mutation patch and the build_mesh row of `docs/mcp-tools.md`); amendment 1 at b92ad237b. Each registered run was made once,
in release, with `CARGO_TARGET_DIR` under the scratch folder.

| Id | Limit | Measured | Met |
|---|---|---|---|
| S1 | every item as stated | (a) 3 files changed (`edits.jsonl`, `p1.rcfdmesh` 7924 bytes, `p1.recipe.json` 741 bytes), one `mesh_built` line with 81 nodes and 32 elements; params as registered (`origin` {[0.0, 0.0, 0.0], true}, `mesh_map` {null, true}); the native file holds a solid, no finite-volume mesh, and the recipe; node sets `all` and `xmin` to `zmax`, element set `all`, surface sets `xmin` to `zmax`; (b) `blade` {0, true}, `divisions` {[12, 2, 8], true}, `fan` the default design, true; node sets `all`, `hub`, `tip`, element set `all`, surface sets `hub`, `pressure`, `suction`, `tip`; 1921 nodes against 315 corner nodes; (c) 1004, no byte changed | met |
| S2 (E1) | 0 differences, both comparisons; 40 named cases | 40 cases (the 36 files and the 4 fan blade texts; no docs block is a solid case on the generator), 0 differences against the library and 0 between K_file's and K's model mesh in every case, 0 left out, no named case missing; NC1: 1 difference with one coordinate moved one unit in the last place | met |
| S3 (E3, heavy record) | every pair equal, 0 refused on the K_file side | 39 runs compared, 0 differ, 0 refused (304.5 s); the analyses: static 15 (three of the fan blade texts among them), modal 4, buckling 1, pre-stressed modal 2, rotating 3, cyclic modal 1, harmonic 2, direct harmonic 1, transient 2, nonlinear 3, time stepping 3, fatigue 1, random vibration 1; `cantilever_tet10_amg.toml` not in the E3 set: its generator case does not run (the CG solver with aggregation multigrid stops at a true residual 1.4986694542224546e-7 against the target 2.6352313834736504e-8, by `rcfd solid` on the file) | met |
| S3f | 5 of 5 equal | 5 of 5 compared, 0 differ (`bar_hex8` modal, `cantilever_tet10` static, `cyclic_ring` cyclic modal, `skew_roller` static, the fan blade with the centrifugal load); NC2: not equal on a file with one more division along x | met |
| S4 | 10 of 10, 0 bytes changed | (a) to (j) 1003 at the stated pointers with the reader's texts ("required: the edge lengths of the box", "expected 3 values, got 2", "applies to generator = fan_blade" with the five names, "polar: the inner radius mesh.origin[0] = 0 must be positive", "upgrades a hex8 box, not tet4", "the blade needs n_c >= 2 cells along the chord", "blade 7 does not exist in a fan of 7 blades", "applies to the box generator only" with the three names, "each must be positive", the three family names); no file changed | met |
| S4g | empty; 0 failed | the diff between ad089b43 and 887151fc6 of `crates/rcfd-api`, `crates/rcfd-fem`, `crates/rcfd-io` and `crates/rcfd-mesh` is empty; `solid_case_fan_blade_f593` 4 passed, 1 ignored as on main | met |
| S5 | 4 of 4 | (a) equal, no byte changed; (b) equal; (c) equal false at byte 6078, the changed byte; (d) equal false (184698 bytes rebuilt against 165082) | met |
| D1 | 0 failed | `rcfd-workspace` `--lib` 28 passed; `build_mesh_f1088` 9 (4 ignored), `build_mesh_same_transform_f1088` 1, `project_list_f270` 1, `tool_list_f275` 8, `golden_every_tool_f1001` 1, `list_features_f1026` 7 (2 ignored), `doc_counts_f1021` 4; `native_mesh_f1087` 8, `case_hashes_w48u` 1, `w48v_case_hashes` 0 (1 ignored, as on main), `solid_case_fan_blade_f593` 4 (1 ignored) | met |
| D2 | as stated | in the addendum's own commit, given below | see below |
| B1 | pass, file unedited | 3 passed, 1 ignored, as on main | met |

Mutations, each on a `git archive` copy of 887151fc6 with its own target folder: MU1 (the committed patch, applied with
`git apply`) caught by S2 and by S3f (`cyclic_ring.toml` refused on the K_file side by the cyclic check, the low and high
faces no longer images of each other; `skew_roller.toml` different bytes); MU2 caught by S2 and S3f
(`cantilever_tet10.toml`); MU3 caught by S2 (the fan blade text of blade 1, against the library and against K); MU4 caught
by S5 ((c) and (d) reported equal); MU5 caught by S4 ((c) and (h) located at `/params` without the valid names); MU6 did
not compile (the edit inside `json!`; not a run); MU6' of amendment 1 caught by S1 (every parameter tagged
`default: false`). 6 of 6 registered mutations caught in a form that compiles, MU6 only after amendment 1.

fmt and clippy: `cargo fmt -p rcfd-workspace --check` clean; `cargo clippy --release -p rcfd-workspace --all-targets -- -D
warnings` clean. `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check --start
1145 docs/roadmap/proposals/1012-F-1097.json` and `python scripts/process_report.py --check`: run on the commit of this
addendum and given in the report.

Deviations: amendment 1 (MU6). The run of D2 is made on the head that holds this addendum and is reported with the head
sha. Not run: nothing registered was left out.

Decision by the registered rule: **partial**. Every clause holds in its registered run (S1 to S5, S4g, D1, B1 met) and the
defaults are bit-identical, but MU6 did not compile in its registered form, which the rule counts as a run not made, and
the item needed amendment 1.

Size (actual): partial; 1 (the amendment); 1 (the S3 record, 5 minutes); 1; about 330000.

## Open questions for the maintainer

1. **The tool's description lists only `cavity_2d`.** As registered above: (a) one later commit, on the maintainer's word,
   changes the description and the `family` and `params` texts of build_mesh and the golden `tools_list_project_f270.json`
   together for every family item of ADR 0942 (recommended); (b) this item changes them now, waiting for the maintainer's
   word at its merge; (c) leave them, with `docs/mcp-tools.md` as the list of families.

## For the lead: roadmap entries

> Status of F-1097: partial.

> Note: ADR 1012, 2026-12-05, partial: build_mesh builds the solid families box (element, origin, lengths, divisions, mesh_map as a build option) and fan_blade (fan, blade, divisions) through today's solid generator, unchanged, into a .rcfdmesh with the solid mesh, its sets and mid-edge nodes; the built file equals the library's mesh and the case on it the generator case's mesh with 0 differences on 40 cases, and runs on it give the generator path's report and VTU bytes on all 39 cases that run (static, modal, buckling, pre-stressed, rotating, cyclic, harmonic, transient, nonlinear, time stepping, fatigue, random vibration); refusals carry the generator's messages; MU1 to MU5 caught, MU6 did not compile; its compiling form MU6' of amendment 1 was caught.

> Gap: a re-run of ADR 1012's checks unamended (rule 13), with MU6 in a form that compiles; the build_mesh description and schema text in the tools-list golden still name cavity_2d alone (waits for the maintainer).

The same entries are in `docs/roadmap/proposals/1012-F-1097.json`.

D2, measured at 1d268a833 against ad089b43: the seven files registered and no other; `build.rs` 4 hunks, 1 line removed:
met. `python scripts/process_report.py --check` at 1d268a833: one failure, `docs/adr/index.md` not current (a generated
file, the lead's by rule 9). `docs_site` 2 passed; the proposal check: "F-1097: todo -> partial; gap set".
