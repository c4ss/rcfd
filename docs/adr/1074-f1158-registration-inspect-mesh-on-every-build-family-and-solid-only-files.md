# ADR 1074: F-1158 registration: inspect_mesh and list_meshes on every build family and on native files holding a solid mesh only

Status: **REGISTERED 2026-12-05, written before any code of F-1158 and before any run of its checks.** What was done
before this text: reading (below); the plain merge of the branch `f1089-inspect-mesh-recipe` (head 3786ebf51) into this
branch, which made the base 7a8190ea7; the set-up build `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`
at the base into the scratch target (not a check); and step 0 at the base, `python scripts/fmt_check.py rcfd-workspace
rcfd-mcp` and `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings` (not checks of this
registration; their exits are in addendum 1). No code or test of F-1158 was written or compiled. Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1158-inspect-mesh-new-families.md` ([the brief](briefs/f1158-inspect-mesh-new-families.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1158-inspect-mesh-new-families`. Scratch folder `E:/projects/cfd/w49i-work/f1158-inspect-mesh-new-families-scratch`.
Roadmap item F-1158 (dep F-1089), entered by the lead from the section "Not covered" of
[ADR 1065](1065-f1089-registration-adr-1003-checks-run-again-unamended.md).

**The base** `<B>` is the merge commit 7a8190ea7 (`7a8190ea7e77ce6a1d849ed7a9bbb09ea675ef39`): `git merge
f1089-inspect-mesh-recipe` on the brief's commit 7622ebfb9, on the lead's word, because the `inspect_mesh` work of
F-1089 ([ADR 1003](1003-f1089-registration-inspect-mesh-recipe-and-provided-structures.md), ADR 1065) is not on main
yet. Every comparison below is against `<B>`. `<R>` is the commit of this registration, `<H>` the code commit of the run
(the commit that adds the committed mutation, the last commit before the run), `<F>` the final commit with addendum 1.

Size (agent): done; 0; 9; 1; 200000

## The item

The acceptance of F-1158, read from `docs/roadmap.json` by a script (equal to the brief's text):

> Every limit not stated here is registered in the ADR before the run. ADR 1003's check a5 (the built meshes of the build-recipe items) holds on every build family on main at the base (the families of F-1091 and F-1097 included): inspect_mesh's recipe, provided structures and origin equal the file's own for each; a native file holding only a solid mesh is either reported the same way or refused with a coded message, as registered; every other reply equal byte for byte to the base's.

Clauses: **b1** every limit not stated is registered here, before the run; **b2** on every build family at the base
(`cavity_2d`, the six of F-1091 and the two solid families `box` and `fan_blade` of F-1097), `inspect_mesh`'s
`recipe`, `provided` and `mesh_origin` (ADR 1003 amendment 1) equal the file's own; **b3** a native file holding only a
solid mesh is reported the same way or refused with a coded message, as registered (D1 below: reported); **b4** every
other reply equal byte for byte to the base's.

**How b2 and b3 are read together.** The families `box` and `fan_blade` write a native file with the `solid` section and
no finite-volume mesh (ADR 1012 D5); at `<B>` `inspect_mesh {path}` refuses every such file (error 1003, "the native
mesh file holds a solid mesh only", `inventory.rs` `inspect_path`). A refusal gives no `recipe`, `provided` or
`mesh_origin`, so b2 cannot hold on the F-1097 families if b3 is met by the refusal. This registration takes the branch
of b3 that lets b2 hold: such a file is reported, with the keys of ADR 1003 D2 and the solid mesh's own counts (D1).
Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation); it changes no default output
(the only replies that change are the refusals b3 names), no golden and no hash table.

**"Every other reply"** (b4) is every reply of `inspect_mesh` and `list_meshes` that does not name a native file holding
a solid mesh only: the replies of the flow families' native files (which `<B>` already gives with the keys of ADR 1003),
of a case on such a file, of `list_meshes` (whose `.rcfdmesh` rows already carry `origin` at `<B>`, a solid file's
included, since `origin_of` reads only the recipe), of the meshes that are not native files, and of a truncated native
file.

## What was read

At the start of this work, in full: AGENTS.md, the rules (version 6), the brief, and
[ADR 1049](1049-f1148-registration-a-following-panel-finishes-its-picture-before-it-moves.md) (the brief's reading list).
After the merge, at `<B>`: ADR 1003 in full (its design D1 to D5, checks, amendments 1 and 2, addendum 1) and ADR 1065 in
full (its "Not covered" section names the families of F-1091 and F-1097); `crates/rcfd-workspace/src/build.rs` in full
(`FAMILIES`, seven flow families, `family_names`, `build_family`, `native_bytes`, `build_mesh`'s refusal "unknown family
'<name>'; valid: <names>" in `data.diagnostics`); `crates/rcfd-workspace/src/build/solid.rs` in full (`SOLID_FAMILIES`,
`box` and `fan_blade`; the native file of a solid build holds `solid` and `recipe` only, `native_bytes`); of
`crates/rcfd-workspace/src/inventory.rs` the head (lines 1 to 80), the end of `inventory` (lines 480 to 512) and lines
740 to 1084 (`page`, `is_native`, `origin_of`, `provided_json`, `add_native`, `inspect_mesh`, `inspect_case`,
`inspect_path`, the unit test); the diff of `<B>` against 7622ebfb9 over `crates/rcfd-workspace/src/meshes.rs` and
`docs/mcp-tools.md` (ADR 1003's `native_origin` of `list_meshes` and the two tools' rows); `NativeMesh` of
`crates/rcfd-io/src/native_mesh.rs` (lines 105 to 118) and its `to_bytes` (lines 495 to 500: a file with neither mesh is
refused, so no native file holds neither); of `crates/rcfd-fem/src/mesh.rs` the accessors of `SolidMesh` (lines 806 to
862: `nodes`, `blocks`, `n_elements`, `node_set`, `element_set`, `surface_set` and the three name lists, sorted);
`crates/rcfd-mcp/tests/inspect_mesh_recipe_f1089.rs` in full and its mutation patch; of
`crates/rcfd-mcp/tests/build_mesh_annulus_pipe_f1091.rs` its head, its family table and its registered cases R1 to R8
(lines 1 to 240); of `crates/rcfd-workspace/tests/build_mesh_solid_f1097.rs` its check S1 (lines 625 to 720: the `box`
call of P1 and its sets, seven node sets, one element set `all`, six surface sets); the head of
`crates/rcfd-mcp/tests/doc_counts_f1021.rs` and the places where `errors_catalogue_adr0730.rs` and
`show_view_description_f1005.rs` read `docs/mcp-tools.md`; `crates/rcfd-mcp/tests/common/mod.rs` (its helpers'
signatures); `docs/roadmap/proposals/1065-F-1089.json`; the help of `scripts/roadmap_proposals.py check` and the
registration checks of `scripts/process_report.py` (section r). No outside source is used: the work reports what a file
holds and needs no algorithm beyond counting (rule 4).

**Searches and arithmetic beforehand.**

- The build families at `<B>`: `git show <B>:crates/rcfd-workspace/src/build.rs` names `cavity_2d`, `cylinder_ogrid`,
  `annulus_3d`, `annulus_3d_interface`, `annulus_3d_stage`, `annulus_3d_sector`, `pipe_sweep`; `build/solid.rs` names
  `box` and `fan_blade`: nine. origin/main as fetched (53edc37ed) is an ancestor of `<B>`.
- The flow families need no code: their files hold a finite-volume mesh, the recipe and `recipe_counts`, the path ADR
  1003 registered on `cavity_2d`. What is new for them is the measure (K0, F1, F3, F4).
- No test, golden or Studio file holds the refusal "holds a solid mesh only": `grep -rn "solid mesh only"` outside
  `docs/adr/` finds `inventory.rs` alone. The tool-list golden holds `inspect_mesh`'s description, which this work does
  not change.
- Existing tests that call `inspect_mesh` (`git grep -l inspect_mesh -- 'crates/*/tests'`): `inspect_mesh_f1023`,
  `inspect_mesh_list_f1023`, `inspect_mesh_recipe_f1089`, `define_region_f1027`, `project_list_f270`, `tool_list_f275`
  (rcfd-mcp); `import_units_f1024`, `exodus_import_f1036`, `calculix_import_f1037` (rcfd-workspace). None names a native
  file holding a solid mesh only.
- Tests that read `docs/mcp-tools.md`: `doc_counts_f1021`, `show_view_description_f1005`, `show_view_section_f1007`
  (rcfd-mcp), `errors_catalogue_adr0730` (rcfd-api), and `docs_site` (rcfd-cli).

## Design

**D1. A native file holding a solid mesh only.** `inspect_path`, for a native file (ADR 1003 D1) whose `mesh` is absent:
when its `solid` is present it no longer refuses; it returns no finite-volume mesh and the read file. (A native file
with neither cannot be written, `to_bytes`; were one met, today's refusal, its message unchanged, stays.) `inspect_mesh`
then makes the reply of such a file from the solid mesh, in `solid_inventory`:

- the mesh-wide part `solid` {`nodes` (the node count), `elements` (`n_elements`), `blocks` [{`kind` (the block's
  element kind name), `elements`}]}, in place of the finite-volume keys (`cells`, `faces`, `internal_faces`,
  `boundary_faces`, `points`, `volume`, `interfaces`, `interfaces_total`, `node_sets_note`, which a solid mesh does not
  have);
- the regions: the solid mesh's sets, node sets, then element sets, then surface sets, each kind in the mesh's order of
  names (sorted), each {`entity` `solid_set`, `name`, `kind` (`node`, `element` or `surface`), `size`}, paged as every
  region list (`page`, the 36 000-byte budget);
- and, as for every native file, ADR 1003 D2's `mesh_origin`, `recipe`, `provided` (`add_native`, unchanged: `provided`
  is the file's `recipe_counts` and structures, `periodic_pairs` empty with no finite-volume mesh), `source` {`path`,
  `format` `rcfdmesh`}, `axis`, `origin` (the axis point), `regions_total`, `offset`, `regions`, `next_offset`.

The case form is not changed (a flow case cannot name a solid file; Not covered).

**D2. The code.** In `inventory.rs`: `inspect_path` and `inspect_case` return the finite-volume mesh as an `Option`
(always `Some` from `inspect_case` and from every non-solid path); `inspect_mesh` builds the inventory with
`inventory(...)` when there is a mesh and with `solid_inventory(...)` when there is none and the native file holds a
solid mesh, then calls `add_native` as before. In the new `solid_inventory`, the lines that the mutations below change
are written in this form: `"elements": s.n_elements()`, `for n in s.element_set_names() {`; in `inspect_path` the test
`if nm.solid.is_none() {` before today's refusal; in `inspect_mesh` the line `if let Some(nm) = &native {` stays as at
`<B>`. Nothing else of the reply of a finite-volume mesh changes. `meshes.rs` is not changed (`list_meshes` already
gives a solid file's `origin`).

**D3. What does not change.** The tools' descriptions and schemas in `crates/rcfd-mcp/src/project.rs`, every golden,
every existing test, `build.rs`, `build/solid.rs`, `meshes.rs`, `baseline_hashes.rs` and the hash tables.
`docs/mcp-tools.md` gains one sentence in the row of `inspect_mesh` (outside the show_view section). No new tool, crate
or unsafe code.

Files to change: `crates/rcfd-workspace/src/inventory.rs`, `docs/mcp-tools.md`; new:
`crates/rcfd-mcp/tests/inspect_mesh_families_f1158.rs` (header `ADR 1074`, `F-1158`) and its mutation patch, this ADR,
`docs/roadmap/proposals/1074-F-1158.json`.

## Checks (rule 14)

The test file `crates/rcfd-mcp/tests/inspect_mesh_families_f1158.rs` makes a project with the helpers of
`common/mod.rs` and calls the tools through `rcfd_mcp::McpServer` in project mode. Each test prints its numbers and
`met` or `MISSED` per row before its one assertion. "The file's own" is what `rcfd_io::native_mesh::read_file` returns
for the file, taken in the test, never through the workspace code.

**The project Q**: `cases/cavity.toml` (`common::cavity(12, 30)`), `meshes/a.msh`, `meshes/solid_blade.msh` and the
folder `meshes/rotor_sector` (copies from `crates/rcfd-io/tests/data/region_roles`, as ADR 1003's P0); the builds by
`build_mesh` (name: family, params): `c`: `cavity_2d` {`nx` 8, `ny` 5, `lx` 2.0}; `r1` to `r4`, `r6`, `r7`, `r8`: the
families and parameters of F-1091's registered cases R1 to R4, R6, R7 and R8 (`build_mesh_annulus_pipe_f1091.rs`
`reg`, written again in the test: `cylinder_ogrid`, `annulus_3d`, `annulus_3d_interface`, `annulus_3d_stage`,
`annulus_3d_sector`, `pipe_sweep` with `periodic_z` true, `pipe_sweep` without); `sb`: `box` {`element` `hex8`,
`lengths` [2.0, 0.1, 0.1], `divisions` [8, 2, 2]} (F-1097's P1); `sf`: `fan_blade` {} (every parameter its default);
`meshes/si.rcfdmesh`, written by `native_mesh::to_bytes` in the test: the solid mesh of `sb`'s file and nothing else
(no recipe); `meshes/st.rcfdmesh`: the first 64 bytes of `sb`'s file; and `cases/r6.toml` with `mesh.source = "file"`,
`mesh.file` `../meshes/r6.rcfdmesh`.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K0 | b2 | the families built in Q are every build family at the base: the names in `build_mesh {family: "nope"}`'s refusal (`data.diagnostics[0].message`, after "valid: ") equal, as a set, the nine families of Q's builds (`k0_the_families_built_are_every_build_family`) | equal sets, 9 names | the acceptance (b2: every build family at the base) | 9 | 1 | code verification |
| F1 | b2 | for the 8 flow builds `c`, `r1` to `r4`, `r6` to `r8`, `inspect_mesh {path}`: (i) `recipe` equals the JSON of `meshes/<n>.recipe.json` and the file's own recipe; (ii) `mesh_origin` `built`; (iii) `provided.recipe_counts` equals the file's own key by key as integers and is not empty; `lattice`, `layer_stack`, `interface_blocks` null and the file's own absent; `periodic_pairs` equal to the pairs of the file's mesh's patches (each pair once, at its first patch, with its rotation), not empty for `r6` and `r7`; (iv) `cells`, `faces`, `internal_faces`, `boundary_faces`, `points` equal the file's mesh's; (v) `source` {`path`, `format` `rcfdmesh`}; (vi) the recipe's `family` is the family called and each parameter is tagged `default` exactly when the call did not give it (`f1_flow_families_report_the_file_own`) | 8 of 8 builds, 0 differing items | the acceptance (b2); ADR 1003 C1 (a5); tolerance table row "Bit-identity of default output" | 0 | 1 | code verification |
| F2 | b2, b3 | for `sb`, `sf` (built) and `si` (no recipe), `inspect_mesh {path}`: (i) a result, not an error; (ii) `recipe` of `sb` and `sf` equal to the recipe file's and the file's own, of `si` null; (iii) `mesh_origin` `built`, `built`, `imported`; (iv) `provided` equal to {`recipe_counts` {}, `lattice` null, `layer_stack` null, `interface_blocks` null, `periodic_pairs` []} and the file's own `provided` empty; (v) `solid` {`nodes`, `elements`, `blocks` [{`kind`, `elements`}]} equal to the file's solid mesh's; (vi) the regions of every page (from `offset` 0 with `limit` 500, following `next_offset`) equal to the file's own sets as D1 lists them, `regions_total` their number, and for `sb` at least one set of each of the three kinds; (vii) `source` {`path`, `format` `rcfdmesh`}; (viii) none of the keys `cells`, `faces`, `points` (`f2_solid_only_files_are_reported_as_the_file_holds`) | 3 of 3 files, 0 differing items | the acceptance (b2, b3: reported the same way, as registered); ADR 1003 C1 and C3 | 0 | 1 | code verification |
| F3 | b2 | `list_meshes {}` on Q: the rows of the 10 builds have `origin` `built`, `si` `imported`, `st` null; every other row has exactly the keys `path`, `kind`, `bytes`, `files`, `used_by`; the row of `r6` has `used_by` [`cases/r6.toml`] (`f3_list_meshes_gives_the_origin_of_every_family`) | 12 of 12 origins as stated; 0 other rows with another key | the acceptance (b2: origin); ADR 1003 C4 | as stated | 1 | code verification |
| F4 | b2 | `inspect_mesh {case: "cases/r6.toml"}`: `mesh_origin`, `recipe` and `provided` not null and equal to those of `inspect_mesh {path: "meshes/r6.rcfdmesh"}` (`f4_a_case_on_a_new_family_reports_the_same`) | equal | the acceptance (b2); ADR 1003 C2 | equal | 1 | code verification |
| F5 | b2, b3 | the text of `structuredContent` of every reply of F1 to F4 (`f5_replies_stay_under_the_budget`) | at most 36 000 bytes each | the acceptance of F-1023 (the 36 000-byte budget), as ADR 1003 C5 | under 12 000 | 3 | code verification |
| F6 | b3 | negative control: `inspect_mesh {path: "meshes/st.rcfdmesh"}` is refused with 1003 and a message that names `meshes/st.rcfdmesh` (`f6_a_truncated_solid_file_is_refused_with_its_place`) | refused as stated | ADR 0944 D5 (a truncated file refused with a located message); ADR 1003 C6 | as stated | 1 | code verification |
| F7 | b2, b3 | the project's bytes (every file, journal included) are equal before and after all the calls of F1 to F6 (`f7_inspect_and_list_write_nothing`) | 0 files changed | ADR 0938 (nothing is written); ADR 1003 C7 | 0 | 1 | code verification |
| D0 | b4 | on Q, no reply of F1, F3 and F4 and of the calls of the set E that name no solid-only file has the key `solid` or a region of entity `solid_set` (`d0_no_other_reply_gains_a_solid_key`) | 0 replies | the acceptance (b4) | 0 | 1 | unchanged default output |
| D1 | b4 | the replies of the set E, made at `<H>` and at `<B>` by the same test file in the same fixed project folder, as the bytes of the whole JSON-RPC response: every reply that does not name a solid-only file equal byte for byte; the three that do (`sb`, `sf`, `si`) at `<B>` an error with code 1003 whose message holds "holds a solid mesh only", at `<H>` a result (`d1_other_replies_keep_their_bytes_against_the_base`, an ignored record: it needs the base's replies) | every other reply equal byte for byte; the three as stated | the acceptance (b4: every other reply equal byte for byte to the base's); tolerance table row "Bit-identity of default output" | equal | 1 | unchanged default output |
| G0 | b4 | `git diff --stat <B> <H> -- crates/rcfd-mcp/tests/golden crates/rcfd-mcp/src/project.rs crates/rcfd-api/tests/baseline_hashes.rs crates/rcfd-workspace/src/meshes.rs crates/rcfd-workspace/src/build.rs crates/rcfd-workspace/src/build` | empty | rule 3; D3 | empty | 1 | unchanged default output |
| N1 | b4 | `git diff --name-only <B> <F>` | exactly this ADR, `inventory.rs`, `docs/mcp-tools.md`, the new test file, its `.mutation.patch` and `docs/roadmap/proposals/1074-F-1158.json` | the brief (files owned); rule 3; ADR 0996 (fixed commits) | 6 files | 1 | unchanged default output |
| DE | b4 | unedited and passing at `<H>`: `--lib` of `rcfd-workspace` and `rcfd-mcp`; `rcfd-mcp` `inspect_mesh_f1023`, `inspect_mesh_list_f1023`, `inspect_mesh_recipe_f1089`, `define_region_f1027`, `project_list_f270`, `tool_list_f275`, `build_mesh_f1088`, `doc_counts_f1021`, `show_view_description_f1005`, `show_view_section_f1007`; `rcfd-workspace` `import_units_f1024`, `exodus_import_f1036`, `calculix_import_f1037`, `mesh_f272`; `rcfd-api` `errors_catalogue_adr0730`, `case_hashes_w48u`, `w48v_case_hashes` | 0 failed, files unedited | rule 3; rule 7 (the named test files that exercise the code changed and that read the page edited) | 0 failed | 1 | unchanged default output |
| B1 | b4 | `cargo test -p rcfd-api --release --test baseline_hashes` at `<H>` | pass, file unedited | rule 3 | pass | 1 | unchanged default output |
| P1 | b1 | `git apply --check` of the committed patch without its first line at `<H>`; its `# expect-fail:` line names a test of the file | applies; the test exists | rule 16 | applies | 1 | code verification |
| L1 | b1 | after addendum 1: `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --at 7a8190ea7e77ce6a1d849ed7a9bbb09ea675ef39 --start 1159 docs/roadmap/proposals/1074-F-1158.json` | exit 0 each | rule 7; rule 9 | exit 0 | 1 | code verification |

**The set E**, in this order, on Q in the fixed folder `<temp>/rcfd-f1158-d1/proj` (removed and made again by the
test, `TMP` and `TEMP` the scratch folder's `tmp` in both runs, so both see the same paths): `list_meshes {}` and
`list_meshes {limit: 1}`; `inspect_mesh {path}` of `meshes/c.rcfdmesh`, `meshes/r1.rcfdmesh` to `r4`, `r6` to `r8`,
`meshes/a.msh`, `meshes/solid_blade.msh`, `meshes/rotor_sector`, `meshes/st.rcfdmesh`, `meshes/sb.recipe.json`;
`inspect_mesh {case}` of `cases/cavity.toml` and `cases/r6.toml`; then the three that name solid-only files,
`inspect_mesh {path}` of `meshes/sb.rcfdmesh`, `meshes/sf.rcfdmesh`, `meshes/si.rcfdmesh`. With `F1158_REPLIES=<file>`
the test writes every reply to that file; with `F1158_BASE=<file>` as well it compares and asserts.

No row is of kind validation: the item claims no agreement with a measured case. Every limit is exact except F5's,
whose estimate is the largest reply expected (the stage mesh's inventory, its regions paged at 100).

### The registered run

Each command once, in this order, every shell with `CARGO_TARGET_DIR` the scratch folder's `target` (in the worktree),
`CARGO_BUILD_JOBS=8`, and `TMP` and `TEMP` the scratch folder's `tmp`:

1. Before each commit of code: `python scripts/fmt_check.py rcfd-workspace rcfd-mcp` and `cargo clippy -p
   rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings` (rule 7; reported, not rows).
2. The base record: `git archive <B>` into the scratch folder's `base-src`, with the test file of `<H>` copied in,
   `CARGO_TARGET_DIR` the new folder `target-base`; there `F1158_REPLIES=<scratch>/base.json cargo test -p rcfd-mcp
   --release --test inspect_mesh_families_f1158 d1_ -- --ignored --nocapture` (it records and asserts nothing).
3. In the worktree at `<H>`: `cargo test -p rcfd-mcp --release --test inspect_mesh_families_f1158 -- --test-threads=1
   --nocapture` (K0, F1 to F7, D0), then `F1158_REPLIES=<scratch>/head.json F1158_BASE=<scratch>/base.json cargo test
   -p rcfd-mcp --release --test inspect_mesh_families_f1158 d1_ -- --ignored --nocapture` (D1).
4. G0 and P1 by their commands.
5. DE: `cargo test --release --lib -p rcfd-workspace -p rcfd-mcp`; `cargo test -p rcfd-mcp --release --test
   inspect_mesh_f1023 --test inspect_mesh_list_f1023 --test inspect_mesh_recipe_f1089 --test define_region_f1027 --test
   project_list_f270 --test tool_list_f275 --test build_mesh_f1088 --test doc_counts_f1021 --test
   show_view_description_f1005 --test show_view_section_f1007`; `cargo test -p rcfd-workspace --release --test
   import_units_f1024 --test exodus_import_f1036 --test calculix_import_f1037 --test mesh_f272`; `cargo test -p
   rcfd-api --release --test errors_catalogue_adr0730 --test case_hashes_w48u --test w48v_case_hashes`. Then B1.
6. The mutations (below).
7. After addendum 1: L1 and N1, then `python scripts/process_report.py --check` (reported; only a generated file that
   is not current, such as `docs/adr/index.md`, may fail, and it is left to the lead).

**Defaults (rule 3).** No schema, CLI help, case hash table, golden, existing test or `baseline_hashes.rs` is touched,
and no shared solver file is edited. The library change is in `inventory.rs` alone and is reached only by a native
file without a finite-volume mesh (D1); every other reply takes the code of `<B>`.

## Negative controls and mutations (rule 16)

F6 (a truncated solid file, refused before and after) and D0 are the negative controls; `si` (a solid file without a
recipe) is the control of the origin's third value. Mutations, each run once, each from its own fresh copy: `git
archive <H>` extracted into the new folder `mu<k>/src` of the scratch folder, the mutation made there by a scratch
script, then a guard, then `cargo test -p rcfd-mcp --release --test inspect_mesh_families_f1158 --no-run` (compiled
first), then `cargo test -p rcfd-mcp --release --test inspect_mesh_families_f1158 -- --test-threads=1` (every
non-ignored test of the file, D0 among them), `CARGO_TARGET_DIR` the new, empty folder `mu<k>/target`. The guard:
the mutated text (column "Guard") is present in the file and the file differs from `<H>`'s (`cmp`); a guard that fails
or a copy that does not compile is recorded as not a run. A mutation is caught when its named catcher fails in that run;
the other tests' outcomes are recorded beside it. `I` is `crates/rcfd-workspace/src/inventory.rs`.

| Id | Mutation | Guard | Catcher |
|---|---|---|---|
| MU1 | I, `inspect_mesh`: `if let Some(nm) = &native {` changed so that it holds only for a native file with a finite-volume mesh (a filter on `native.as_ref()` whose closure returns `n.mesh.is_some()`): a solid file gets no `recipe`, `provided` or `mesh_origin` | `n.mesh.is_some())` | F2 |
| MU2 | I, `solid_inventory`: `for n in s.element_set_names() {` to `for n in s.element_set_names().take(0) {` (element sets left out) | `element_set_names().take(0)` | F2 |
| MU3 | I, `solid_inventory`: `"elements": s.n_elements()` to `"elements": s.nodes().len()` | `"elements": s.nodes().len()` | F2 |
| MU4 | I, `inspect_path`: `if nm.solid.is_none() {` changed so that it also holds when `nm.recipe.is_none()` (a logical or of the two): a solid file without a recipe is refused | `nm.recipe.is_none() {` | F2 |
| MU5 | I, `provided_json`: before its `json!`, `let mut rc = p.recipe_counts.clone(); rc.pop_last();`, and `"recipe_counts": rc` (ADR 1003's MU2b on the new families) | `rc.pop_last();` | F1 |
| MU6 | I, `add_native`: a first line `whole["solid"] = Value::Null;` (every native reply gains a key) | `whole["solid"] = Value::Null;` | D0 |

The guard texts hold no vertical bar. MU1 is committed as
`crates/rcfd-mcp/tests/inspect_mesh_families_f1158.mutation.patch`, made with `git diff`, first line
`# expect-fail: cargo test --release -p rcfd-mcp --target-dir target/mutation --test inspect_mesh_families_f1158 f2_solid_only_files_are_reported_as_the_file_holds`.

## Size

Size (agent): done; 0; 9; 1; 200000

(Expected outcome done; no further registration; nine heavy runs on the shared machine: the base record's build, the
run at `<H>`, the six mutation copies each built from an empty target, and the DE and B1 runs counted as one; one
question for the maintainer; about 200 000 bytes read.)

## Decision rule

**done** for F-1158 if every row (K0, F1 to F7, D0, D1, G0, N1, DE, B1, P1, L1) is met in its one registered run with
no amendment, the defaults are bit-identical (D0, D1, G0, DE, B1) and each of MU1 to MU6 is caught by its named
catcher; **partial** otherwise, naming the check that missed or the mutation that was not caught or not a run. A missed
limit is recorded with its number and held as a `*_known_miss` record (rule 2). `process_report.py --check` is reported;
a failure it names that is only a generated file not current is left to the lead and does not decide.

## Not covered

- `inspect_mesh {case}` of a solid case (a case read by the solid case reader whose `mesh.file` names a solid native
  file): `inspect_mesh` reads a case with the flow case reader, as at `<B>`; question 1.
- A native file holding both a finite-volume mesh and a solid mesh: its reply is the finite-volume mesh's, as at `<B>`
  (no build family writes one).
- The node sets of a native file's finite-volume mesh (`NativeMesh::node_sets`), as ADR 1003.
- The geometry of the solid mesh (bounds, volumes, element quality) and suggestions for its sets: the reply gives
  counts and names only.
- The tools' descriptions (D3), the Studio, families merged after `<B>`.

## Open questions for the maintainer

1. **The case form of a solid case.** (a) As registered: `inspect_mesh {case}` reads flow cases only, and a solid case
   is refused as at `<B>` (recommended for this item: it keeps every other reply's bytes); (b) a follow-up item in which
   `inspect_mesh {case}` reads a solid case and reports its mesh as D1 does (a change of the case form's reply, with its
   own registration). Recommendation: (a) now, (b) if the Studio or an agent needs a solid case's sets by case.

## Addendum 1: results (2026-12-05)

Written by Claude Opus 5.5 (`claude-opus-5-5`) after the runs; nothing above is changed. Commits: the merge 7a8190ea7
(the base), the registration 11d3bc206 (alone, before any code), the code c41904416, the committed mutation 72f347b60
(`<H>`, the code of every run), then this addendum with `docs/roadmap/proposals/1074-F-1158.json` (`<F>`). Each check
was run once, in the registered order, with no amendment. Every shell set the scratch `CARGO_TARGET_DIR`,
`CARGO_BUILD_JOBS=8` and the scratch `TMP` and `TEMP`. Step 0 at the base: `fmt_check.py rcfd-workspace rcfd-mcp` exit
0, clippy `-D warnings` exit 0. Before the code commit: `fmt_check.py` first reported layout differences in the new code,
which `rustfmt` (the workspace edition) put right, then exit 0; clippy exit 0; before the mutation commit `fmt_check.py`
exit 0. The base record ran once on a `git archive` of `<B>` with the test file of `<H>` (20 replies recorded). Logs are
in the scratch folder.

### Checks

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| K0 | equal sets, 9 names | the refusal lists the 9 names Q builds: cavity_2d, cylinder_ogrid, annulus_3d, annulus_3d_interface, annulus_3d_stage, annulus_3d_sector, pipe_sweep, box, fan_blade | met | code verification |
| F1 | 8 of 8 builds, 0 differing items | 0 differing; recipe equal to the recipe file's and the file's own, mesh_origin built, recipe_counts equal (2 to 6 keys), counts equal (e.g. r4 stage 416 cells 1512 faces 984 internal 528 boundary 720 points); periodic pairs r6 theta_min and theta_max with rotation, r7 zmin and zmax without, none elsewhere, each equal to the file's | met | code verification |
| F2 | 3 of 3 files, 0 differing items | 0 differing; sb built, 81 nodes, 32 Hex8 elements, 14 sets of 3 kinds; sf built, 1921 nodes, 1056 Tet10 elements, 8 sets; si imported, recipe null; provided empty in each, as the file's | met | code verification |
| F3 | 12 of 12 origins; 0 other rows with another key | 25 rows, 12 of 12 origins, 0 other rows changed, r6 used_by cases/r6.toml | met | code verification |
| F4 | equal | mesh_origin, recipe and provided of the case form equal the path form's | met | code verification |
| F5 | at most 36 000 bytes | largest 5516 (cases/r6.toml) | met | code verification |
| F6 | refused as stated | 1003, message names meshes/st.rcfdmesh, truncated at byte 64 in section meta | met | code verification |
| F7 | 0 files changed | 34 files, 0 changed | met | code verification |
| D0 | 0 replies | 27 replies, 0 with a solid key or region | met | unchanged default output |
| D1 | every other reply equal; the three as stated | 17 of 17 other replies equal byte for byte to the base's; sb, sf, si refused at the base with 1003 and the solid-only message, results at the head | met | unchanged default output |
| G0 | empty | the diff of the named paths between the base and 72f347b60 is empty | met | unchanged default output |
| N1 | the 6 files | see addendum line below | met | unchanged default output |
| DE | 0 failed, files unedited | lib 18 passed 1 ignored (rcfd-mcp), 28 passed (rcfd-workspace); build_mesh_f1088 9, define_region_f1027 9, doc_counts_f1021 4, inspect_mesh_f1023 9, inspect_mesh_list_f1023 1, inspect_mesh_recipe_f1089 8, project_list_f270 1, show_view_description_f1005 4, show_view_section_f1007 7, tool_list_f275 8, calculix_import_f1037 1, exodus_import_f1036 1, import_units_f1024 8, mesh_f272 7, case_hashes_w48u 1, errors_catalogue_adr0730 5 passed, w48v_case_hashes 1 ignored; 0 failed (ignored tests are the files' own records) | met | unchanged default output |
| B1 | pass, file unedited | 3 passed, 0 failed, 1 ignored (the file's own) | met | unchanged default output |
| P1 | applies; the test exists | `git apply --check` exit 0; the test f2_solid_only_files_are_reported_as_the_file_holds is in the file | met | code verification |
| L1 | exit 0 each | in addendum 2 | see addendum 2 | code verification |

### Mutations

Each run once from its own `git archive` of 72f347b60 and its own empty target folder; each guard found its text and the
file differing from `<H>`'s; each copy compiled (`--no-run` exit 0) before its run.

| Id | Catcher | Failed in its run | Caught |
|---|---|---|---|
| MU1 (committed) | F2 | F2 (9 differing items) | yes |
| MU2 | F2 | F2 (3 differing items) | yes |
| MU3 | F2 | F2 (3 differing items) | yes |
| MU4 | F2 | F2 (7), F5, F7 (si refused) | yes |
| MU5 | F1 | F1 (8 of 8 builds differ) | yes |
| MU6 | D0 | D0 (18 replies), F2 | yes |

Deviations: none from the registration. Not run: nothing registered was left out. No process of these runs is left
running. The mutation and base target folders were removed from the scratch folder after the runs.

Actual size: done; 0; 9; 1; 200000.

### Decision

By the registered rule: **done**, if addendum 2 finds L1 and N1 met. K0, F1 to F7, D0, D1, G0, DE, B1 and P1 were met in
their one run with no amendment, the defaults are bit-identical (D0, D1, G0, DE, B1) and each of MU1 to MU6 was caught by
its named catcher.

### Open questions for the maintainer

Question 1 above (the case form of a solid case) stays open, recommendation (a) now, (b) if needed.

### For the lead: roadmap entries

> Status of F-1158: done.

> ADR 1074, 2026-12-05, done: inspect_mesh reports a native file holding a solid mesh only (its counts and blocks under solid, its node, element and surface sets as regions, with mesh_origin, recipe and provided) instead of refusing it; on all 9 build families at the base (cavity_2d, the six of F-1091, box and fan_blade) mesh_origin, recipe and provided equal the file's own and the recipe file's, list_meshes gives origin built on each; 17 other replies equal byte for byte to the base's; baseline_hashes and 17 existing test files pass; 6 of 6 mutations caught.

> Follow-ups: none proposed here; question 1 (the case form of a solid case) may become an item at the maintainer's word.

The same entries are `docs/roadmap/proposals/1074-F-1158.json`.

## Addendum 2: the last checks (2026-12-05)

Written after addendum 1 (a10de743b); nothing above is changed, and this addendum adds no link. L1: `cargo test -p
rcfd-cli --release --test docs_site` with addendum 1 and the proposal on disk, 2 passed, 0 failed, exit 0; `python
scripts/roadmap_proposals.py check --at 7a8190ea7e77ce6a1d849ed7a9bbb09ea675ef39 --start 1159
docs/roadmap/proposals/1074-F-1158.json` exit 0 ("F-1158: todo -> done; note + 564 characters"): met. N1: `git diff
--name-only 7a8190ea7 a10de743b` lists the mutation patch, the test file, `inventory.rs`, this ADR, `docs/mcp-tools.md`
and the proposal, and nothing else; this addendum changes only this ADR: met. `python scripts/process_report.py --check`:
one failure, "generated file is not current: docs/adr/index.md", left to the lead (rules 7 and 9). Decision by the
registered rule: **done** (every row met in its one run with no amendment, the defaults bit-identical, MU1 to MU6 each
caught by its named catcher).
