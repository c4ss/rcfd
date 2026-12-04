# ADR 0949: F-1028 registration: solid case node sets selected by cylinder, radius band or named surface

Status: **REGISTERED 2026-11-30, written before any code of F-1028 and before any run of its checks.** Before this text
nothing of F-1028 was written in the repository and none of its checks was run; the files under "What was read" were read
and one existing test was run on the unchanged library to confirm a digest (below). Results go in the addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1028-solid-node-set-selectors.md` ([the brief](briefs/f1028-solid-node-set-selectors.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1028-solid-node-set-selectors`, at the brief's commit cfd91ab4. Scratch folder
`E:/projects/cfd/w49i-work/f1028-solid-node-set-selectors-scratch`. Parent: the scoping proposal
[ADR 0932](0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md) (key
`solid-node-set-selectors`, problem 5).

Size (agent): done; 0; 0; 1; 200000

## The item

The acceptance of F-1028, read from `docs/roadmap.json` by a script (the item alone):

> node_sets.<name> of the solid case file takes an optional by = box (default, today's selection), cylinder, radius_band or surface (the nodes of a named boundary set of the mesh file) with the parameters each needs; on a blade mesh a radius band at the root selects exactly the nodes whose distance from the axis lies in the band, checked node by node, and a surface set equals the nodes of that set's faces; a selection that is empty is a located error; a solid case without by gives every result bit-identical. The schema golden gains only the new keys; that golden edit is additive and needs the maintainer's approval. Every limit not stated here is registered in the ADR before the run; every new key is optional, a case without it keeps its bits and its case hash, and generator meshes give identical results.

Clauses: **c1** `node_sets.<name>.by` is optional, one of `box` (the default, today's selection), `cylinder`,
`radius_band`, `surface`, each with the parameters it needs; **c2** on a blade mesh a radius band at the root selects
exactly the nodes whose distance from the axis lies in the band, checked node by node; **c3** a `surface` set equals the
nodes of that surface set's faces; **c4** an empty selection is a located error; **c5** a solid case without `by` gives
every result bit-identical; **c6** the schema golden gains only the new keys (an additive edit that waits for the
maintainer's word); **c7** every new key is optional, a case without it keeps its bits, and generator meshes give
identical results. The solid case file has no case hash of its own (`solid_case.rs` computes none; a grep for `hash` in it
finds only the module comment); a case file without the new keys keeps its bytes, so any hash of those bytes is kept.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full; ADR 0932 in full (problem 5: "The solid case selects node sets
by a box only (`node_sets`, `crates/rcfd-api/src/solid_case.rs:473`)"; the item `solid-node-set-selectors`:
"`node_sets.<n>.by = box | cylinder | radius_band | surface`, default `box`"). Code, at cfd91ab4:

- `crates/rcfd-api/src/solid_case.rs`: the module comment (1 to 42), `len3` (90 to 92), `schema` (182 to 480; the node
  set item at 227 to 230 with `box_min` and `box_max`, the table at 473), `diag`, `line_of`, `sorted_names`, `f64_at`,
  `str_at`, `floats`, `vec3_of` (659 to 709), `parse_toml_in`, `load`, `data`, `given` (711 to 823), `semantic_errors`
  (825 to 1000; the node set keys at 889 to 896: both corners required, 3 values each), `mesh` (1187 to 1270: the box,
  `fan_blade` and file sources, then `mapped`) and `build` (1275 to 1305: the box selection, inclusive per component; an
  empty one is "the box of node set '<name>' selects no node" at `node_sets.<name>.box_min`; a failure of `add_node_set`
  at `node_sets.<name>`).
- `crates/rcfd-fem/src/mesh.rs`: `add_node_set` and `check_members` (726 to 760: an empty, out-of-range or duplicate
  member list is refused), `add_surface_set` (770 to 805: an empty surface set cannot exist), `face_nodes` (924 to 930:
  the global nodes of a face in local face order, six for a Tet10 face, eight for a Hex20 face), `surface_set_nodes`
  (1030 to 1043: the sorted, unique nodes of a surface set's faces), `face_incidence`.
- `crates/rcfd-fem/src/convert.rs` lines 1 to 150 (`from_mesh`: each Gmsh patch gives a surface set and a node set of its
  name) and `crates/rcfd-fem/src/builders.rs` lines 200 to 400 (`upgrade_to_tet10`: surface sets keep their faces, a node
  set gains the mid-edge node of each edge whose two ends it holds; `fan_blade_tet4`: node `(i, k, j)` lies on the
  cylinder of radius `r_hub + (r_tip - r_hub) j / n_s` about the z axis through the origin, as `[r cos(s/r), r sin(s/r),
  z]`; sets `hub`, `tip` (node and surface) and `pressure`, `suction` (surface); `computer_fan_blade_tet10`).
  `crates/rcfd-mesh/src/fan_design.rs` lines 216 to 256 (`ComputerFan::default()`: `r_hub = 0.0215`, `r_tip = 0.058`).
- The flow-side selectors of F-1027 (ADR 0946, on its branch `f1027-mesh-recipes-define-region`, read with `git show`):
  the module comment of `crates/rcfd-io/src/recipe.rs` (lines 1 to 22), `parse_select` (lines 320 to 390) and
  `axial_radial` (lines 470 to 477): `cylinder` {`origin`, `axis`, `radius`, optional `axial` [h0, h1]}, `radius_band`
  {`origin`, `axis`, `r_min`, `r_max`}, `origin` default `[0, 0, 0]`, `axis` default `[0, 0, 1]`; with `d = x - origin`,
  `h = d . a` (`a` the unit axis) and `r = |d - h a|`: cylinder `r <= radius` and `h0 <= h <= h1`, band
  `r_min <= r <= r_max`; `radius > 0`, `r_min >= 0`, `r_max > r_min`, `h0 < h1`.
- The schema digests held by existing tests: `crates/rcfd-api/tests/solid_case_nonlinear_default_bits_f973.rs` (B0, the
  bits of every file of `tests/solid_cases/` and `tests/solid_cases_si/`, and S0, the digests of `schema()` and
  `intermediate_schema()`, `S0 = [0xa82e677d48228c0a, 0xa2522fa6b9efe42a]`); the S1 tests of
  `f616_superelement_case_default_bits.rs` and `solid_case_reduction_keys_f889.rs`; the G1 checks of
  `solid_case_fan_blade_f593.rs` (lines 640 to 690) and `solid_case_hyperelastic_f621.rs` (lines 550 to 600). Each of
  these five digests the whole of `schema().to_json_schema()` (less its own item's keys), so any key added to `schema()`
  changes them: they are the schema golden of the solid case file. `crates/rcfd-api/tests/si_solid_case_default_bits.rs`
  (S1 of F-403, the nine basic files). `crates/rcfd-api/src/features.rs` lines 470 to 660 and
  `crates/rcfd-api/rules/feature_registry.json` (`node_sets` is listed as not a feature; the coverage check walks tables,
  and this item adds no table). The eval set's `crates/rcfd-io/tests/data/region_roles/solid_blade.msh` and
  `solid_blade.truth.json` (F-1022: a hand-written MSH 2.2 twisted plate of 3 x 1 x 4 hexahedra along z, physical surfaces
  `root` (tag 2) and `wetted` (tag 3), volume `blade`).
- `docs/solid-case-file.md` (the table of tables, the fan blade section), the
  [tolerance table](../process/tolerances.md), `crates/rcfd-api/tests/solid_case_fan_blade_f593.mutation.patch` (the form of
  a committed mutation) and ADR 0944 (the form of a registration).

**Run beforehand, on the unchanged library**: `cargo test -p rcfd-api --release --test
solid_case_nonlinear_default_bits_f973 -- s0_schemas_unchanged`, to confirm that S0's first digest is that of the schema at
cfd91ab4 (check A1 below takes it as its reference). The result is in addendum 1; if it did not pass, A1's reference would
be wrong and A1 is recorded as not deciding.

**Arithmetic beforehand: the blade band.** The fan blade at the solid case's defaults is
`computer_fan_blade_tet10(&ComputerFan::default(), 0, [12, 2, 8])`: `r_hub = 0.0215`, `r_tip = 0.058`, `n_s = 8`, so the
span rows lie at `r_j = 0.0215 + 0.0045625 j`. The root band is `[r_hub - dr / 4, r_hub + 5 dr / 4]` with `dr = 0.0045625`:
`r_min = 0.020359375`, `r_max = 0.027203125` (lengths in m). It holds rows `j = 0` and `j = 1` (`0.0215`, `0.0260625`) and
the Tet10 mid-edge nodes between them and along them; a mid-edge node on a straight chord between rows `j` and `j + 1` lies
inside the cylinder of the larger radius and, for the blade's angular steps (a chord step of at most about 0.003 m at
radius 0.0215, so at most about 0.14 rad), outside about `0.99 r_j`; so mid-edge nodes along row 0 lie near
`0.0215 cos(0.07) = 0.02145 > r_min`, and those between rows 1 and 2 near `0.0283 > r_max`. The nearest node to either
limit is then about `dr / 4 = 1.1e-3` m away. This is an estimate for the guard of B1, not the check: B1 tests every node.

**The oblique selectors.** On the Tet10 box of origin `(0, 0, 0)`, lengths `(1, 1, 1)`, divisions `(4, 4, 4)` (nodes at
multiples of `1/8`), with `origin = [0.1, -0.2, 0.3]` and `axis = [1, 2, 2]` (length 3): `40 d` is an integer vector, so
`h = (40 d . [1, 2, 2]) / 120` is a multiple of `1/120` and `r^2 = |40 d x [1, 2, 2]|^2 / 14400` a multiple of `1/14400`.
The limits `h0 = 0.23` (27.6 / 120), `h1 = 1.07` (128.4 / 120), `radius = r_max = 0.41` (`r^2 = 2420.64 / 14400`) and
`r_min = 0.21` (`635.04 / 14400`) are on no such value, so no node lies on a limit: the nearest is at least `0.4 / 120` in
`h` and `0.36 / 14400` in `r^2` (about `3e-5` in `r`) away.

No published source is needed: the selectors are point-in-cylinder and point-in-band tests from the definition of the
distance of a point from a line (`r = |d - (d . a) a|` for a unit `a`), the same definition F-1027 uses, and the surface
selector is the union of the nodes of a surface set's faces. No vendor document was read or used (rule 4).

## Design

**D1. Keys.** `[node_sets.<name>]` gains these keys, each optional, added to the node set item of `schema()` after
`box_min` and `box_max`; no existing key, document string or default changes:

| Key | Schema | Used by |
|---|---|---|
| `by` | enumeration `box` (default), `cylinder`, `radius_band`, `surface` | all |
| `origin` | 3 lengths, empty = `[0, 0, 0]` | `cylinder`, `radius_band` |
| `axis` | 3 numbers, empty = `[0, 0, 1]`; any length but not zero | `cylinder`, `radius_band` |
| `radius` | length, required, above 0 | `cylinder` |
| `axial` | 2 lengths `[h0, h1]`, `h0 < h1`; empty = unbounded | `cylinder` |
| `r_min`, `r_max` | lengths, both required, `0 <= r_min < r_max` | `radius_band` |
| `surface` | string, required: a surface set of the mesh | `surface` |

**D2. Selection.** In `build`, after the mesh is built and mapped, as today, each node set in ascending name order:
`box` takes the existing code unchanged (same loop, same message, same path). `cylinder` and `radius_band`: with
`a = axis / |axis|`, `d = p - origin`, `h = d . a`, `r = |d - h a|` (the definition of F-1027's `axial_radial`), a
cylinder takes the nodes with `r <= radius` and, if `axial` is given, `h0 <= h <= h1`; a band takes `r_min <= r <= r_max`.
`surface` takes `SolidMesh::surface_set_nodes(surface)`, the sorted unique nodes of the set's faces (every face node: six
for a Tet10 face, eight for a Hex20 face). Node indices are ascending in every case.

**D3. Refusals, each with its key and line.** At read (`semantic_errors`): `box_min` and `box_max` stay required only for
`by = box`; for another `by`, a key of another selector is refused as "applies to by = <its selector>" at that key, and the
required keys of D1 are refused when missing; a zero or non-finite `axis`, a non-finite `origin`, `radius <= 0`, an
`axial` of other than 2 values or with `h0 >= h1`, `r_min < 0` or `r_max <= r_min`, and an empty `surface` name are refused
at their keys. At build: an empty cylinder or band selection is "the cylinder (or radius band) of node set '<name>' selects
no node" at `node_sets.<name>.radius` (or `.r_min`); a `surface` that the mesh does not hold is refused at
`node_sets.<name>.surface` with the surface sets it holds; a duplicate name keeps today's refusal at `node_sets.<name>`.
One change of a message follows: a box-only file that gave a selector key (`radius`, say) was refused as an unknown
setting and is now refused as "applies to by = cylinder"; a file that read before reads the same.

**D4. Code and page.** The selection and its checks in `crates/rcfd-api/src/solid_case.rs` (the node set item of
`schema`, the node set loop of `semantic_errors`, the node set loop of `build`; a helper function for the geometric
test), the test file `crates/rcfd-api/tests/solid_node_set_selectors_f1028.rs` (header `ADR 0949`, `F-1028`) with its
mutation patch, and the row `[node_sets.<name>]` and one paragraph in `docs/solid-case-file.md`.

## Checks

Each test prints its numbers and `met` or `MISSED` per row before its one assertion. Cases are TOML texts of the test
file read by `SolidCase::parse_toml_in`; the blade is `[mesh] generator = "fan_blade"` at its defaults (blade 0,
`[12, 2, 8]`); the oblique box is `generator = "box"`, `element = "tet10"`, `lengths = [1, 1, 1]`,
`divisions = [4, 4, 4]`. Every case also holds one material, one constraint on the selected set and no load, so that
`build` runs; the node set is read from `SolidSetup`'s model mesh. The registered run, once each, in the worktree with
`CARGO_TARGET_DIR` the scratch folder's `target` and `CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-api --release --test solid_node_set_selectors_f1028 -- --test-threads=1 --nocapture` (K1, K2, B1,
   B2, G1, S1, S2, E1, P1, A1);
2. `cargo test -p rcfd-api --release --lib` (DE);
3. the named existing files (DE): `cargo test -p rcfd-api --release --test sb_solid_case --test si_solid_case --test
   si_solid_case_default_bits --test solid_case_nonlinear_default_bits_f973 --test f616_superelement_case_default_bits
   --test solid_case_reduction_keys_f889 --test solid_case_fan_blade_f593 --test solid_case_hyperelastic_f621 --test
   feature_registry_f1108 --test native_mesh_f1087 -- --nocapture`;
4. `cargo test -p rcfd-api --release --test baseline_hashes` (BH);
5. after the separate golden commit (D5 below), once: the five digest tests named in G2.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K1 | c1, c7 | `schema()`'s node set item: `by` is an enumeration of exactly `box`, `cylinder`, `radius_band`, `surface` with default `box`; the eight keys of D1 are present and none is required by the schema; a text of each selector reads and builds (`k1_keys_and_defaults`) | as stated, 8 of 8 keys, 4 of 4 selectors build | the acceptance (c1, c7) | as stated | 1 | code verification |
| K2 | c1, c5 | each of the nine files of `tests/solid_cases/`, read with its `base_dir` there, against the same text with `by = "box"` added under every `[node_sets.*]` header: the report of `run` (its JSON text, `outputs` removed) and the node sets of the built model equal (`k2_box_by_default`) | 9 of 9 equal | the acceptance (c1, "default, today's selection"); the tolerance table, row "Bit-identity of default output" (exact) | 9 of 9 | 1 | unchanged default output |
| B1 | c2 | the blade, `[node_sets.root] by = "radius_band", r_min = 0.020359375, r_max = 0.027203125` with `axis` and `origin` not given (the defaults): for every node, member if and only if `r_min <= hypot(x, y) <= r_max` (`f64::hypot`, a second route to the distance from the z axis); guard: the smallest distance of a node's `hypot` from either limit; the set is neither empty nor all nodes (`b1_blade_root_band_node_by_node`) | 0 mismatched nodes; guard `>= 1e-9` m; `0 < n < N` | the acceptance (c2, "exactly", "node by node"); the guard from the arithmetic above (estimate `1.1e-3` m) and the tolerance table, row "Same discrete problem by two routes" (`1e-12` relative where only rounding separates two routes, `1e-12 x 0.027 < 1e-9`) | 0; `1.1e-3` m | 1 | code verification |
| B2 | c1, c2 | the blade, `by = "cylinder", radius = 0.027203125`, no `axial`, default axis and origin: member if and only if `hypot(x, y) <= radius`; guard as B1 (`b2_blade_cylinder_node_by_node`) | 0 mismatched; guard `>= 1e-9` m | as B1 | 0 | 1 | code verification |
| G1 | c1 | the oblique box, `origin = [0.1, -0.2, 0.3]`, `axis = [1, 2, 2]`: (a) `cylinder` with `radius = 0.41`, `axial = [0.23, 1.07]`; (b) `radius_band` with `r_min = 0.21`, `r_max = 0.41`; each node tested by the test's own route `h` as the dot product of `d` and `[1, 2, 2]` over 3, `r` as the length of their cross product over 3; guard: smallest distance from a limit in `h` and in `r`; each set neither empty nor all nodes (`g1_oblique_axis_and_origin_node_by_node`) | 0 mismatched in (a) and (b); guards `>= 1e-9` | as B1; the guard from the arithmetic above (`3e-5`) | 0; `3e-5` | 1 | code verification |
| S1 | c3 | the blade, one node set `by = "surface"` for each of its surface sets `hub`, `tip`, `pressure`, `suction` (named `s_hub` and so on): each equals the union over the set's faces of `face_nodes`, and every face gives 6 nodes (`s1_blade_surface_sets_are_the_nodes_of_their_faces`) | 4 of 4 equal; 6 nodes per face | the acceptance (c3); the tolerance table, row "Bit-identity of default output" (exact set equality) | 4 of 4 | 1 | code verification |
| S2 | c3 | `solid_blade.msh` of the eval set (`[mesh] source = "file"`), node sets `by = "surface"` of `root` and `wetted`: the coordinates of the selected nodes equal, as a set of bit patterns, the coordinates of the nodes of that physical group's quadrilaterals read by the test from the file's own `$Nodes` and `$Elements` (`s2_gmsh_surface_sets_match_the_file`) | 2 of 2 equal | the acceptance (c3, "the nodes of a named boundary set of the mesh file"); exact | 2 of 2 | 1 | code verification |
| E1 | c4 | `build` of four texts whose selection is empty: a cylinder of radius 0.01 about an axis through `[10, 10, 10]`; a band `r_min = 5, r_max = 6`; a box outside the mesh (today's message, held); a `surface = "nowhere"`; each is `Err` with one diagnostic at `node_sets.far.radius`, `.r_min`, `.box_min`, `.surface` respectively, whose `line` is the line of that key in the text, and whose message contains `selects no node` (the first three) or `nowhere` and the names of the mesh's surface sets (the fourth) (`e1_empty_selections_are_located`) | 4 of 4 as stated | the acceptance (c4, "a located error") | 4 of 4 | 1 | code verification |
| P1 | c1 | negative controls at read, each refused with its key and line: `cylinder` without `radius`; `axis = [0, 0, 0]`; `radius = 0`; `axial = [1, 0]`; `radius_band` with `r_max = r_min`; `r_min = -1`; `surface` without `surface`; `by = "cylinder"` with `box_min`; `by = "box"` (default) with `radius`; `by = "sphere"` (`p1_parameter_refusals`) | 10 of 10 refused at the stated key, with a line | the acceptance (c1, "the parameters each needs"); rule 16 | 10 of 10 | 1 | code verification |
| A1 | c6 | `schema().to_json_schema()` with the eight keys of D1 removed from the node set item: its FNV-1a digest as compact JSON equals F-973's `S0[0] = 0xa82e677d48228c0a` (the schema at cfd91ab4); and `intermediate_schema()` and `nonlinear_schema()` give F-973's `S0[1]` and their digest at cfd91ab4 unchanged (`a1_schema_gains_only_the_new_keys`) | equal | the acceptance (c6, "gains only the new keys"); the tolerance table, row "Bit-identity of default output" | equal | 1 | unchanged default output |
| DE | c5, c7 | runs 2 and 3: every test of the named files passes, except exactly the five schema digest tests of G2, which fail on the digest alone before D5 | 0 other failures; the five fail on the digest only | rule 3; the acceptance (c5, c7) | as stated | 1 | unchanged default output |
| BH | c5 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |
| G2 | c6 | after D5: `s1_schema_without_the_keys` (F-616), `s1_schema_without_the_new_keys` (F-889), `s0_schemas_unchanged` (F-973), `g_schema_and_page` of `solid_case_fan_blade_f593` and of `solid_case_hyperelastic_f621` | 5 of 5 pass | rule 3 (the class of additive golden edits) | 5 of 5 | 1 | unchanged default output |

The digest of `nonlinear_schema()` at cfd91ab4 for A1 is not held by any test; A1 holds `intermediate_schema()` against
`S0[1]` and checks `nonlinear_schema()` only by its not being touched (no line of it changes; the diff of the code commit
shows it). No row is of kind validation: the item claims no agreement with a measured case. Every limit is exact or a
guard far from its estimate, so the margins are 1 for the checks.

Beside these, by rule 7: before the registered run `python scripts/fmt_check.py rcfd-api` and
`cargo clippy -p rcfd-api --all-targets -- -D warnings`; after it `cargo test -p rcfd-cli --release --test docs_site`,
`python scripts/roadmap_proposals.py check --start 1127 docs/roadmap/proposals/0949-F-1028.json` and
`python scripts/process_report.py --check`. Each is made once.

**D5. The schema golden (rule 3, additive).** The five tests of G2 hold digests of the whole solid schema, so D1 changes
them, and only by the added keys (A1). After the registered run, a separate commit on this branch re-records exactly those
five constants (`S1` of `f616_superelement_case_default_bits.rs`, `S1` of `solid_case_reduction_keys_f889.rs`, `S0[0]` of
`solid_case_nonlinear_default_bits_f973.rs`, `S1_F616` and `S1_F889` of `solid_case_fan_blade_f593.rs` and of
`solid_case_hyperelastic_f621.rs`) to the digests the run printed, and nothing else; this is the additive golden edit
the acceptance names, and the merge waits for the maintainer's word. `baseline_hashes.rs` and every case hash table are
not touched.

## Negative controls and mutations (rule 16)

P1, E1 and the guards of B1, B2 and G1 are the negative controls. Planned mutations, each run once on a `git archive` copy
of the code commit in the scratch folder made a git repository of its own, with `--target-dir target/mutation`,
`git diff --stat` checked before each:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | the axis not normalised (`h` and `r` computed with `axis` as given, not with its unit vector) | G1 |
| M2 | the band compares `r^2` with `r_min` and `r_max` | B1 |
| M3 | the surface selector takes only the corner nodes of each face | S1 |
| M4 | the empty test of the cylinder and band removed (an empty list given to `add_node_set`) | E1 |
| M5 | the cylinder's `axial` limits ignored | G1 |
| M6 | `origin` ignored (taken as zero) | G1 |
| M7 | the default axis `[1, 0, 0]` instead of `[0, 0, 1]` | B1, B2 |

M2 is committed as `crates/rcfd-api/tests/solid_node_set_selectors_f1028.mutation.patch`, first line
`# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test solid_node_set_selectors_f1028 b1_blade_root_band_node_by_node`.

## Decision rule

Done for F-1028 if every clause holds in its registered run with no amendment (K1, K2, B1, B2, G1, S1, S2, E1, P1, A1, DE,
BH met), the defaults are bit-identical (K2, A1, DE, BH), the five digests of G2 pass after the additive edit and each
mutation M1 to M7 is caught by a registered check; partial otherwise. A mutation that does not compile is not a run and is
reported as such; it makes the item partial. The additive golden edit waiting for the maintainer does not make the item
partial; a refusal of it by the maintainer would.

## Not covered

Node sets of a flow mesh, recipes and `define_region` (F-1027). Selecting element sets or surface sets by these selectors
(only node sets are asked). A `surface` selector on a native mesh file's solid surface sets is the same code path
(`surface_set_nodes` of the built mesh) and is not tested separately. An `axial` limit on the band (F-1027's band has
none; question 1). The Studio, the CLI and the MCP tools (which read the case file through the same library and gain the
keys without change of their own).

## Open questions for the maintainer

1. **`axial` on `radius_band`.** (a) As F-1027: the band has no axial limits, the cylinder has (recommended: one meaning
   for the same selector name on both sides, and a band with limits is a cylinder minus a cylinder); (b) give the band
   optional `axial` too. Taken (a) on the maintainer's standing instruction of 2026-11-11 (take the recommendation): it
   changes no default, golden or scope.
2. **The schema golden.** The edit of D5 is additive (A1 checks it) and is made as its own commit; it waits for the
   maintainer's word at the merge, as the acceptance says. Not taken here.

## Amendment 1 (2026-11-30): K1's "none is required by the schema"

Written and committed after the registration and before any code commit or run of a check. While writing the schema lines
(not yet committed) it was read that the JSON Schema of `rcfd_core::settings` lists every field of an object that is not
itself an optional object in that object's `required` array, whether or not it has a default: `Schema::optional` applies
to objects only (`crates/rcfd-core/src/settings.rs` lines 215 to 227, and 341 to 357 for `required`). `box_min` and
`box_max` are in it today, and the eight new keys will be too. K1's phrase "none is required by the schema" would then
fail on a property of the export, not of the case file. It is replaced, before any run, by:

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K1' | c1, c7 | the JSON Schema of `schema()`'s node set item: `by` has `enum` exactly `box`, `cylinder`, `radius_band`, `surface` and `default` `box`; `radius`, `r_min`, `r_max` are numbers with `default` 0 and `surface` a string with `default` empty; `origin`, `axis`, `axial` are arrays; the eight keys are in `properties`; a text of each selector reads and builds; and the nine files of K2, whose node sets give none of the eight keys, read (`k1_keys_and_defaults`) | as stated, 8 of 8 keys, 4 of 4 selectors build, 9 of 9 files read | the acceptance (c1, c7) | as stated | 1 | code verification |

A1's removal takes the eight keys out of the item's `required` array as well as out of `properties` (as the F-593 and
F-621 procedures do for their keys). Nothing else of the registration changes.

## Amendment 2 (2026-11-30): K2 missed by a defect of its set-up; K2' corrected

Written after the registered run 1 (on 2e4bfc7d) and before any corrected test or run. K2 missed: 8 of 9 files equal,
limit 9 of 9. The one file that differed, `cantilever_tet10_amg.toml`, is refused at run time (its CG with aggregation
multigrid stops at 54 iterations and 3 restarts, true residual `1.4986694542224546e-7` against the target
`2.6352313834736504e-8`; the same in both texts), and the refusal is a diagnostic with the line of `[solver]`: line 46 in
the file, line 48 in K2's text, because K2 inserts one line `by = "box"` after each of the file's two `[node_sets.*]`
headers and so moves every later line by two. The digests compared include that line number. Diagnosed on a scratch copy
of 2e4bfc7d (a temporary test that ran the file twice as it is and once with the insertion: the two plain runs gave the
same text at line 46, the other the same text at line 48). The node sets of the two texts were equal; the selection is
not the cause. Rule 2: K2 stays in the test file as the ignored record `k2_box_by_default_known_miss` with its limit
(9 of 9) and the measured 8 of 9.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K2' | c1, c5 | as K2, except that `by = "box"` takes the place of the blank line above each `[node_sets.*]` header (the header moves up one line and `by` follows it), so that no other line of the file moves; a `[node_sets.*]` header with no blank line above it is counted as a set-up failure; the run once (`k2_box_by_default_lines_kept`) | 9 of 9 equal | as K2 | 9 of 9 | 1 | unchanged default output |

The decision rule is not changed: with this amendment the item is partial whatever K2' gives, since a clause was not met in
its registered run without amendment.

## Addendum 1: results (2026-11-30)

Commits: registration 4a464125; amendment 1 6e55ea47; code, tests and page 2e4bfc7d; amendment 2 6a131a2e; K2 as a
record and K2' dc6bb84b; K2' as a record 9912ddd5; the committed mutation e6c840e5; the
additive schema golden edit 67fd11b2. Runs in the worktree, `CARGO_TARGET_DIR` the scratch folder's `target`,
`CARGO_BUILD_JOBS=8`, each once.

Before the code: S0 of F-973 on the unchanged library gave `[0xa82e677d48228c0a, 0xa2522fa6b9efe42a]`, passed, so A1's
reference holds. By rule 7, before the run: `python scripts/fmt_check.py rcfd-api` found differences in the new test file
only (formatted with `rustfmt`, then clean); `cargo clippy -p rcfd-api --all-targets -- -D warnings` refused two
`map_or(true, ...)` (it proposes `is_none_or`, newer than the workspace's 1.75) and one manual range test, rewritten as a
`match` and `contains` before the code commit; then clean.

| Id | Measured | Met |
|---|---|---|
| K1' | 8 of 8 keys; `by` enum `box`, `cylinder`, `radius_band`, `surface`, default `box`; numbers default 0, `surface` empty, three arrays; 4 of 4 selectors build; 9 of 9 files read | met |
| K2 | 8 of 9 equal: `cantilever_tet10_amg.toml` differed only in the line of its run-time refusal (46 against 48), moved by K2's inserted lines (amendment 2); node sets equal in all 9 | **missed** (record `k2_box_by_default_known_miss`) |
| K2' | reports and node sets 9 of 9 equal; the set-up condition false: `[node_sets.corner_hi]` of `box_exact_bounds.toml` (line 13) has no blank line above it, so its lines after it moved by one (that file runs, its report holds no line) | **missed** on its set-up condition (record `k2_box_by_default_lines_kept_known_miss`) |
| B1 | 0 of 1921 nodes mismatched; guard `1.120e-3` m; 339 of 1921 nodes; the generator's `hub` (113 nodes) inside | met |
| B2 | 0 of 1921 mismatched (339 members); guard `1.131e-3` m | met |
| G1 | (a) 0 of 729 (193 members), (b) 0 of 729 (178 members); guards `h` `3.33e-3`, `r` `3.08e-4` | met |
| S1 | hub 113, tip 113, pressure 425, suction 425 nodes, each equal; 6 nodes per face | met, 4 of 4 |
| S2 | root 8 and wetted 40 nodes, coordinates equal to the file's groups bit for bit | met, 2 of 2 |
| E1 | lines 11 (`radius`), 10 (`r_min`), 9 (`box_min`), 10 (`surface`, naming hub, pressure, suction, tip); one diagnostic each | met, 4 of 4 |
| P1 | 10 of 10 refused at the stated key and line | met |
| A1 | schema less the eight keys `0xa82e677d48228c0a`, intermediate `0xa2522fa6b9efe42a`, both equal; whole schema now `0x979a761322874b6d` | met |
| DE | `--lib` 160 passed (4 ignored before); named files: `feature_registry_f1108` 6, `native_mesh_f1087` 8, `sb_solid_case` 8, `si_solid_case` 5, `si_solid_case_default_bits` 1 (9 of 9 files' report and `.vtu` bits), `solid_case_nonlinear_default_bits_f973` B0 30 of 30 digests; failed exactly the five digest tests of G2, each on the digest alone | met |
| BH | `baseline_hashes` 3 passed, 1 ignored before | met |
| G2 | after 67fd11b2: 5 of 5 pass | met |

**Mutations**, on a `git archive` copy of 2e4bfc7d made a git repository of its own, `--target-dir target/mutation`,
`git diff --stat` one file and one line before each, each compiled, the tree restored clean after each; the whole test
file run (at 2e4bfc7d K2 was not yet a record, so it failed in every mutant as in the registered run):

| Id | Caught by |
|---|---|
| M1 | G1 |
| M2 | B1 (and G1 (b), K1') |
| M3 | S1 (0 of 4) and S2 (1 of 2) |
| M4 | E1 (2 of 4) |
| M5 | G1 (a) (53 mismatched) |
| M6 | G1 (a) and (b) |
| M7 | B1 (657 mismatched), B2 (1466) |

Seven of seven caught. M2 is the committed patch `crates/rcfd-api/tests/solid_node_set_selectors_f1028.mutation.patch`;
`git apply --check` passes.

**The additive golden edit (D5)**, commit 67fd11b2, for the maintainer's word at the merge: the eight keys `by`, `origin`,
`axis`, `radius`, `axial`, `r_min`, `r_max`, `surface` added to the node set item of the solid schema, nothing removed or
changed (A1). Digests re-recorded: F-616 `S1` `0x59a159cc8e64601f` to `0x6815dd29bda83d62`; F-889 `S1`
`0x827229243bf4e705` to `0x3ec6a70829a1e5d2`; F-973 `S0[0]` `0xa82e677d48228c0a` to `0x979a761322874b6d`; F-593
`S1_F616` `0x5cf897b9378cb73e` to `0xae3c092e547be3ed`, `S1_F889` `0x3438264b24364046` to `0x4211527325044547`; F-621
`S1_F616` `0x15aa3ec002d766ce` to `0x72d0c562b8a484fd`, `S1_F889` `0x6bf0beceaa9e45f6` to `0x9dc410d8122f6237`,
`S1_F616_OLD` `0xc611735ab88857f7` to `0xc01afe058f94d1ca`, `S1_F889_OLD` `0x36594e64f4f9fb2d` to `0x12e2175f7491b4aa`.

**Deviations.** D5 named two constants of F-621; its G1 holds four (two of them digest the schema less F-593's keys as
well, which still holds the new keys), so four were re-recorded there: nine constants in five files, in place of seven.
Run 3 was given `--no-fail-fast`, so that every named file ran past the five expected failures. No limit was changed, no
registered run repeated, no test ignored except the two records of rule 2.

**Not run.** Nothing registered was left out.

**Size (actual):** partial; 0; 0; 1; 230000.

**Decision by the registered rule: partial.** K2 missed in its registered run (a set-up defect, diagnosed) and its
correction K2' missed on its own set-up condition, so a clause (c1, c5) was not met in its registered run without
amendment. Every other check was met, the defaults are bit-identical by DE (F-403's S1 9 of 9, F-973's B0 30 of 30), A1
and BH, K2 and K2' found the node sets equal in 9 of 9 files and the reports equal in 9 of 9 in K2', and seven of seven
mutations were caught.

### Open questions for the maintainer

1. **The additive schema golden edit** (67fd11b2, above). (a) Accept it (recommended: A1 shows it adds the eight keys
   only); (b) refuse it, which leaves the new keys out. It waits for the maintainer's word.
2. **A clean default-bits check of `by = "box"`.** (a) A follow-up registration under F-1028 (rule 13) whose K2'' inserts
   `by = "box"` without moving any line that a report or diagnostic can hold, for example by comparing the diagnostics'
   path and message without their line (recommended, so that F-1028 can be done); (b) take K2' (9 of 9 equal) with DE as
   enough and mark the item done; (c) leave it partial.

### For the lead: roadmap entries

> Status of F-1028: partial.

> ADR 0949, 2026-11-30, partial: node_sets.<name>.by = box (default), cylinder, radius_band or surface in the solid case file; on the fan blade a root band and a cylinder select exactly the nodes in range (0 of 1921 mismatched), oblique axes 0 of 729, surface sets equal the nodes of their faces (blade 4 of 4, Gmsh 2 of 2), empty selections and bad parameters located; defaults bit-identical and the schema gains only the eight keys (additive edit waiting for the maintainer); 7 of 7 mutations caught; the box-by-default check K2 and its correction missed on line numbers of their own set-up.

> Gap of F-1028: the check that by = "box" equals no by (K2) missed on its set-up: inserted lines moved a refusal's line number (8 of 9); its correction K2' gave 9 of 9 equal reports but moved lines in one file. A clean re-check under F-1028 is needed; the additive schema golden edit waits for the maintainer's word.

## Answers of the maintainer (2026-12-04), written by the lead

The additive schema golden edit (the solid schema digests, the F-973 S0 digest among them) is approved, the maintainer's answer of 2026-12-04 ("approve all recommendations", to the lead's decision brief of that day). F-1028 is merged partial on its addendum (K2 and K2' missed on their set-up) after the branch is brought up to main.

## Addendum 2: brought up to main (2026-12-04)

The branch was brought up to `origin/main` 8aa82b72 (253 commits) by the merge 9d51fa85, with no conflict. Since cfd91ab4
main changed `crates/rcfd-api/src/solid_case.rs` only in the reading of a mesh file (the Exodus and CalculiX branches of
F-1036 and F-1037), not in `schema()`, and touched none of the five digest files, so the nine approved digests of
67fd11b2 stand unchanged and none was re-derived; A1 still finds the schema less the eight keys equal to F-973's
`0xa82e677d48228c0a`. No committed mutation's code was touched by the merge, so no mutation was run again. F-1028 stays
partial (K2 and K2' missed on their set-up, addendum 1).

Checks, each once, on the merge, `CARGO_TARGET_DIR` the scratch target, `CARGO_BUILD_JOBS=8`:

| Check | Limit | Measured | Met |
|---|---|---|---|
| `python scripts/fmt_check.py rcfd-api` | clean | clean | met |
| `cargo clippy -p rcfd-api --all-targets -- -D warnings` | 0 warnings | 0 | met |
| `solid_node_set_selectors_f1028` | 0 failed | 9 passed, 2 ignored (the records of K2 and K2') | met |
| the five digest files of G2: `f616_superelement_case_default_bits`, `solid_case_reduction_keys_f889`, `solid_case_nonlinear_default_bits_f973`, `solid_case_fan_blade_f593`, `solid_case_hyperelastic_f621` | 0 failed | 2, 12, 2, 4 (1 ignored), 4 (1 ignored) passed | met |
| the named files of DE: `sb_solid_case`, `si_solid_case`, `si_solid_case_default_bits`, `native_mesh_f1087`, `feature_registry_f1108` | 0 failed | 8 (4 ignored), 5, 1, 8, 6 (1 ignored) passed | met |
| main's tests on the same schema and solid case: `feature_registry_f1109`, `_f1110`, `_f1112`, `_f1113`, `_f1140`, `exodus_solid_f1036`, `calculix_solid_f1037` | 0 failed | 3 (2 ignored), 6, 6, 7, 4 (1 ignored), 2, 2 passed | met |
| `baseline_hashes` | pass, unchanged | 3 passed, 1 ignored as on main | met |
| `cargo test -p rcfd-cli --release --test docs_site` | pass | 2 passed | met |
| `python scripts/roadmap_proposals.py check --start 1143 docs/roadmap/proposals/0949-F-1028.json` | pass | F-1028 todo to partial, gap set, passed | met |
| `python scripts/process_report.py --check` | only `docs/adr/index.md` | 1 failure: `docs/adr/index.md` not current (the lead's, rule 9) | met |
