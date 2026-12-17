# ADR 1153: F-1160 registration: a solid case key that reads prism meshes through the opt-in wedge entries

Status: **REGISTERED 2026-12-16, written before any code of F-1160 and before any run of its checks.** Before this text
nothing of F-1160 was written, compiled or run: the files under "What was read" were read, and the failed tests of two
gate runs were listed from their logs. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1160-solid-prism-case-key.md` ([the brief](briefs/f1160-solid-prism-case-key.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1160-solid-prism-case-key`, at
the brief's commit 4ef80ad17 (`4ef80ad17f400512e1d328424e651d674cb5ec5e`), the base B of this work. Scratch folder
`E:/projects/cfd/w49i-work/f1160-solid-prism-case-key-scratch` (S below), cargo target folder `S/target`, used by this
work alone. Parent: [ADR 1000](1000-f1042-registration-wedge6-and-wedge15-elements.md) (F-1042, its row W6 and its D6).

Size (agent): done; 0; 0; 1; 160000

## The item

The acceptance of F-1160, read from `docs/roadmap.json` with a script (the item's record only):

> A solid case key, off by default, makes the solid case read its Gmsh mesh with gmsh_solid::read_file_with_prisms; a case without the key keeps its bits (baseline_hashes); a case of prisms with the key solves the cantilever of ADR 1000 W6 within that row's limits; limits not stated here are registered in the ADR before the run.

Clauses: **a1** a solid case key, off by default, makes the solid case read its Gmsh mesh with
`gmsh_solid::read_file_with_prisms`; **a2** a case without the key keeps its bits (`baseline_hashes`); **a3** a case of
prisms with the key solves the cantilever of ADR 1000 W6 within that row's limits (relative `<= 2e-2` with Wedge15,
`<= 5e-2` with Wedge6). The brief gives the whole item to this registration.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. ADR 1000 in full (D6, the row W6 and its
derivation, Addendum 2 with W6's measured values 4.023744 and 3.994820 against the beam's 4.024). From ADR 0920 its D1 (the
key `rotating.campbell` read from the raw file outside the schema, because a schema digest of an existing test holds the
schema) and the title and note of ADR 0923 (F-1014, two keys read the same way). Code, at B:

- `crates/rcfd-api/src/solid_case.rs`: `schema()` (lines 196 to 240, the table `mesh` with `source`, `file`,
  `quadratic`); `parse_toml_in` (lines 775 to 851: the tables taken out, `without_campbell` and `without_creep_temperature`,
  `collect_errors(&schema(), main, ..)` and `SettingsTree::from_json(schema(), main)`); `given` (lines 879 to 888, reads
  `raw`); `semantic_errors` lines 906 to 954 (the keys of `mesh` by source); `mesh()` (lines 1259 to 1355: a `.msh`,
  `.exo`/`.e` or `.inp` file goes through its reader and `rcfd_fem::convert::from_mesh`, then `mesh.quadratic` through
  `upgrade_to_tet10`); `run` and `report_json` (lines 2061 to 2175).
- `crates/rcfd-io/src/gmsh_solid.rs` lines 1 to 130: `read_file_with_prisms(path, &SolidImportOptions)` reads through
  `from_mesh_with(.., ConvertOptions::with_prisms())`; with no shell group and linear volume elements its volume part is
  "exactly" the mesh of `from_mesh(gmsh::read_bytes(..))` (module text, ADR 0991 D1).
- `crates/rcfd-fem/src/recover.rs` lines 354 to 373 and 434 to 494: a wedge has no extrapolation matrix, so its nodes get no
  nodal stress (`None`, written as NaN by `rcfd_post::solid_output::solid_fields`, lines 90 to 162), which the report skips
  (`max_by_index` takes finite values only).
- `crates/rcfd-fem/tests/sb_wedge_f1042.rs` lines 400 to 433 (`prism_box`) and 546 to 594 (W6);
  `crates/rcfd-io/tests/data/gen_wedge_samples_f1042.py` (the Gmsh layout of prisms); `crates/rcfd-api/tests/calculix_solid_f1037.rs`
  lines 1 to 140 (the form of a test that runs a solid case from text).
- The tests that hash the solid schema, each an existing test that is not edited: `solid_case_nonlinear_default_bits_f973.rs`
  `s0_schemas_unchanged` (lines 157 to 167), `solid_case_elastic_bbar_f1010.rs` `g_schema_and_page` (lines 418 to 437),
  `solid_case_fan_blade_f593.rs` `g_schema_and_page` (lines 655 to 690), `solid_case_nl_transient_f1142.rs`
  `s1_schemas_gain_only_the_new_keys` (lines 734 to 770), and those of F-616, F-621 and F-889 that commit 67fd11b26
  re-recorded for ADR 0949's keys. A new field of `schema()` changes every one of these digests.
- `crates/rcfd-api/rules/feature_registry.json` lines 694 and 711 (`mesh` of the solid case is a not-feature: "the mesh and
  its generator's build options"); `crates/rcfd-api/src/service.rs` lines 516 to 525 (`settings.schema` is the flow case's
  schema and the monitors only); `apps/studio-web/capabilities/inventory.json` (its `settings.schema` rows are flow keys;
  no solid case key is in it).
- The [tolerance table](../process/tolerances.md).
- The gate runs: 49646095945 (main, c7260ba40, three shards failed: `b_m_the_record_of_main`,
  `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`, `z3c_solid_files_accepted_and_no_violation`, from its
  `gate-windows-latest-*` artifacts' `test.log`) and 49811001639 (`gate/gate-red-four-test-fixes`, 0c0f3f895, an ancestor of
  B, every job a success: no failed test).

## Sources

No published source is needed: the work reads a key and calls two existing functions. The cantilever's reference value is
the one of ADR 1000 W6 (Timoshenko's tip deflection, derived from first principles there, 4.024) and its limits are that
row's, as the acceptance says. No vendor documentation, code or manual was read.

## Design

**D1, the key `mesh.prisms`, outside the schema.** A boolean, off by default. It is not added to `schema()`: the solid
schema's digest is held by at least seven existing tests (above), so a new field would fail them, and their edit is not
this work's (rules 2 and 3; question 1). As ADR 0920 D1 did for `rotating.campbell`: in `parse_toml_in`, when the main
table's `mesh` has the key `prisms`, a copy of the main table without it is what `collect_errors` and
`SettingsTree::from_json` see; `raw` keeps it and the case reads it from `raw`. A file without the key takes exactly the
path it took before (nothing is copied or removed).

**D2, its values and refusals**, each a diagnostic at the path `mesh.prisms`, only when the key is given:
- a value that is not a boolean: "expected true or false";
- with `source = generator` (box or fan blade): "applies to source = file", in the lists that already say so for `file`
  and `quadratic`;
- with a file that is not a Gmsh `.msh` (`.rcfdmesh`, `.exo`, `.e`, `.inp`): "applies to a Gmsh .msh file (read by
  gmsh_solid::read_file_with_prisms)".

**D3, the read.** In `mesh()`, a `.msh` file with `prisms = true` is read by
`rcfd_io::gmsh_solid::read_file_with_prisms(&path, &SolidImportOptions::default())`, its mesh taken and its report left; a
refusal is reported at `mesh.file` as `"<path>: <message>"`, as the other readers are. `mesh.quadratic` then applies as
before (`upgrade_to_tet10`, which refuses a mesh of wedges with its own message). `prisms = false` and no key take the
existing branch (`gmsh::read_file` and `from_mesh`). `validate_case` and `set_names` call `mesh()`, so they read the same
mesh.

**D4, the page.** The `[mesh]` row of `docs/solid-case-file.md` names `prisms` (ADR 1153), outside any generated section.

No other file of the library changes: no schema, golden, hash table, feature registry, CLI help, tool list or
`Cargo.toml`; no existing test.

## Checks

Every check below runs once, as registered, in the release profile with `CARGO_BUILD_JOBS=2` and `CARGO_TARGET_DIR=S/target`
locally, and again in the registered gate run. New test file: `crates/rcfd-api/tests/solid_case_prisms_f1160.rs` (header
naming ADR 1153 and F-1160). It writes its Gmsh files at run time into `CARGO_TARGET_TMPDIR`, format 2.2 ASCII, the layout
of `prism_box` of ADR 1000: the box `[0, L] x [0, b] x [0, h]`, `L = 10`, `b = h = 1`, each square of the `(x, y)` grid
split by its diagonal from its lowest corner into two triangles swept through `z`; physical volume `solid`, physical
surfaces `xmin` (the faces on `x = 0`) and `xmax` (on `x = L`) of quadrilaterals. Files: Wedge6, 80 x 2 cells by 4 layers
(type 6, faces type 3); Wedge15, 20 x 1 cells by 2 layers (type 18, mid-edge nodes at `0.5 (a + b)`, faces type 16). The
case: E = 1, nu = 0, `xmin` constrained in x, y and z, a traction `[0, 0, P / (b h)]` with `P = 1e-3` on `xmax`, static,
direct solver. Each test prints its numbers and `met` or `MISSED` per row before one assertion.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a1 | the case with `prisms = true` on each of the two files: the built model's mesh equals the mesh of `gmsh_solid::read_file_with_prisms(file, &SolidImportOptions::default())` (`SolidMesh` equality) (`c1_key_reads_through_read_file_with_prisms`) | 2 of 2 equal | the acceptance (a1); the tolerance table, row "Bit-identity of default output" (the same calls) | 2 of 2 | 1 | code verification |
| C2 | a3 | the cantilever of ADR 1000 W6 by the case with `prisms = true`: mean `u_z` of the nodes of the surface set `xmax` against Timoshenko's 4.024 (`c2_cantilever_of_adr_1000_w6`) | relative `<= 2e-2` (Wedge15), `<= 5e-2` (Wedge6) | the acceptance (a3): ADR 1000 row W6 | 6.4e-5 (Wedge15), 7.3e-3 (Wedge6): ADR 1000 Addendum 2 on the same meshes | 315; 6.9 | code verification |
| C3 | a1 | a linear Hex8 file (`crates/rcfd-io/tests/data/exodus_cantilever_hex8.msh`, the case of `calculix_solid_f1037.rs`'s `cantilever` with the node sets by box) with `prisms = true` against the same case without the key: displacements bit for bit (`c3_linear_file_reads_the_same_with_the_key`) | 0 differing values | ADR 0991 D1 (the volume part is exactly `from_mesh`'s mesh); the tolerance table, row "Bit-identity of default output" | 0 | 1 | code verification |
| B1 | a2 | the same Hex8 case with `prisms = false` against it without the key: displacements bit for bit; negative control N1: the Wedge6 file without the key is refused at `mesh.file` with the message of `from_mesh` (`cell 0: a prism (5 faces) is not converted`) (`b1_without_the_key_the_old_path`) | 0 differing values; the message as stated | rule 3; the tolerance table, row "Bit-identity of default output" | 0; as stated | 1 | unchanged default output |
| B2 | a2 | in the gate run: `baseline_hashes` and the seven solid-schema digest tests named under "What was read", unedited, each `ok` in its test log | ok | the acceptance (a2); rules 2 and 3 | ok | 1 | unchanged default output |
| R1 | a1 | refusals of D2, each at `mesh.prisms` with its words: `prisms = "yes"` ("true or false"); `prisms = true` with the box generator ("applies to source = file"); `prisms = true` with `crates/rcfd-io/tests/data/calculix_cantilever_hex8.inp` ("applies to a Gmsh .msh file"); negative control N2: `prisms = true` and `quadratic = true` on the Wedge6 file refused at `mesh.quadratic` (`r1_refusals_of_the_key`) | 4 of 4 | D2; the acceptance (a1: the key reads Gmsh meshes only) | 4 of 4 | 1 | code verification |
| I1 | a2 | `git diff --name-only B <head>` names none of the sources of the Studio inventory (`crates/rcfd-api/src/schema.rs`, `crates/rcfd-api/src/service.rs`, `crates/rcfd-api/src/schema_ui.toml`, `crates/rcfd-cli/src/`, `crates/rcfd-mcp/src/`) and not `apps/studio-web/capabilities/inventory.json`: the inventory gains 0 rows (it holds as well after any later edit that adds only rows) | as stated | the brief (the inventory golden is not edited); rule 3 | as stated | 1 | unchanged default output |
| G1 | a2 | `git diff --name-status B <head>` names only `crates/rcfd-api/src/solid_case.rs`, the test file and its mutation patch, `docs/solid-case-file.md`, this ADR and `docs/roadmap/proposals/1153-F-1160.json` (fixed commits, never `origin/main`) | as stated | rule 3; rule 9; the brief's owned files | as stated | 1 | unchanged default output |
| GATE | a1 to a3 | the registered run (below) | met by the rule below | the brief | met | 1 | unchanged default output |

**The registered run.** One full gate on GitHub, on the final head, dispatched once after the local runs:
`git push origin HEAD:refs/heads/gate/f1160-solid-prism-case-key`, then
`gh workflow run gate.yml --ref gate/f1160-solid-prism-case-key -f os=windows-latest -f shards=4`. The base of its failed
set is run 49811001639 (0c0f3f895, an ancestor of B, the latest completed Windows full gate of main's line at or before B:
no failed test). The brief also names run 49646095945 (c7260ba40, older); its three failed tests are listed above and a
failure of this run that is among them is reported with that fact, but the rule is read against 49811001639. **The run is
met** when every test of `solid_case_prisms_f1160.rs` is in its test log as `ok` and its set of failed tests holds no test
that is not failed in the base run; a failed test outside the base's is this work's miss until shown otherwise, with the
evidence. After the run is read: `git push origin --delete gate/f1160-solid-prism-case-key`.

Then, locally: `cargo fmt -p rcfd-api --check` (by `scripts/fmt_check.py` if it is the house form), `cargo clippy -p
rcfd-api --all-targets -- -D warnings`, `python scripts/roadmap_proposals.py check --start 1204` on the proposal, the links
of this ADR by a script, and `python scripts/process_report.py --check`. `docs_site` and `baseline_hashes` run in the gate
only (the brief: this machine is not the gate).

## Negative controls and mutations (rule 16)

Negative controls: N1 (B1) and N2 (R1). Mutations, each on a `git archive` copy of the code commit in S, with the target
folder `S/target`, the mutated text checked present, the named test file run once:

| Id | Mutation | Data that reaches the line | Expected to be caught by |
|---|---|---|---|
| M1 | `mesh()` ignores the key: a `.msh` file always through `gmsh::read_file` and `from_mesh` | every case with `prisms = true` | C1, C2 (the prism files refused) |
| M2 | the key on by default (`prisms` absent read as `true`) | B1's case without the key, N1 | B1 (N1 reads the prism file instead of refusing it) |
| M3 | the key not taken out of the copy the schema checks | every case that gives the key | C1, C2, C3 (refused as an unknown key: `collect_errors`, `crates/rcfd-api/src/case.rs` lines 60 to 70, refuses a key that is no field) |
| M4 | the refusal of a file that is not `.msh` removed | R1's `.inp` case | R1 |

M1 is committed as `crates/rcfd-api/tests/solid_case_prisms_f1160.mutation.patch` (made with `git diff`), its first line
`# expect-fail: cargo test -p rcfd-api --release --test solid_case_prisms_f1160 -- c1_key_reads_through_read_file_with_prisms`.

## Decision rule

Done for F-1160 if every clause holds in the registered run with no amendment (C1, C2, C3, B1, B2, R1, I1, G1 met and the
GATE row met by its rule), the defaults are bit-identical (B1, B2, G1) and each mutation is caught by a registered check;
partial otherwise.

## Not covered

- The key in the solid schema (`schema()`), so the Studio, `list_features` and `validate_case`'s resolved spec do not
  name it (question 1).
- Prisms in a native mesh file, an Exodus file or a CalculiX deck (`calculix::read_file_with_prisms` of F-1159 exists; a
  key for it is not this item's); shell groups of `gmsh_solid` from the case; nodal stresses of wedges (none, ADR 1000
  Deviation 2); wedges in the VTK output (`rcfd-post` refuses them, so a case with `[output]` VTK refuses).

## Open questions for the maintainer

1. **The key in the schema.** (a) Keep `mesh.prisms` outside `schema()`, as `rotating.campbell` (ADR 0920 D1) and F-1014's
   keys are: no existing test or golden changes. (b) Add it to `schema()` and re-record the solid-schema digests of the
   seven tests named under "What was read" (an edit of existing tests, as commit 67fd11b26 did for ADR 0949, which needs
   the maintainer's word). Recommendation: (a) now, which this registration takes because it changes no default result,
   golden or hash table; (b) when a later change of the solid schema re-records those digests anyway.

## Addendum 1 (2026-12-16): local results, before the gate run

The code is commit `5f9352b27` (`solid_case.rs`, the test file, the page row), the committed mutation `340794b84`. The
registered local run of `solid_case_prisms_f1160.rs` was made once on the code of `5f9352b27` before its commit (the file
was then put in the house format by `rustfmt`, which changed line breaks only), release, `CARGO_BUILD_JOBS=2`, target
`S/target`: 5 passed, 0 failed (log `S/run/try1.log`).

| Id | Limit | Measured (local) | Met |
|---|---|---|---|
| C1 | 2 of 2 equal | Wedge6 file 1280 elements, Wedge15 file 80 elements: both meshes equal to `read_file_with_prisms`'s | met |
| C2 | `<= 2e-2` (Wedge15), `<= 5e-2` (Wedge6) | beam 4.024000; Wedge15 4.023744, 6.352e-5 (13 tip nodes); Wedge6 3.994820, 7.252e-3 (15 tip nodes): the values of ADR 1000 Addendum 2 | met |
| C3 | 0 differing values | 567 values, 0 differing | met |
| B1 | 0 differing; N1's message | 567 values, 0 differing; N1 refused at `mesh.file` with `cell 0: a prism (5 faces) is not converted ...` | met |
| R1 | 4 of 4 | `expected true or false`; `applies to source = file`; `applies to a Gmsh .msh file (read by gmsh_solid::read_file_with_prisms)`; N2 `mesh.quadratic: block 0: element kind Wedge6 is not supported by upgrade_to_tet10` | met |

fmt (`python scripts/fmt_check.py rcfd-api`) clean after the `rustfmt` of the test file; `cargo clippy -p rcfd-api
--all-targets -- -D warnings` exit 0.

**Mutations**, on one `git archive` copy of `5f9352b27` in `S/mut`, each applied alone and its text checked present, the
test file run once (logs `S/run/mut_M*.log`):

| Id | Caught by | As expected |
|---|---|---|
| M1 | C1 (2 of 2), C2 (both refused), R1 (N2 refused at `mesh.file`) | yes |
| M2 | B1 (N1 "ran, not refused") | yes |
| M3 | C1, C2, C3, B1, R1 (`unknown setting 'prisms'`) | yes |
| M4 | R1 (the `.inp` case ran into its own node set refusal, not the key's) | yes |

B2, I1, G1 and the GATE row follow in Addendum 2, after the registered gate run on this addendum's commit.

## Addendum 2 (2026-12-16): the registered gate run, the decision

The registered run is gate run 49887405765 (`gate.yml`, windows-latest, 4 shards) on `842e65db8612f2bee934830e985947b9e1938c40`,
dispatched once: every job a success. Its `gate-windows-latest-*` artifacts' `test.log` hold no `FAILED` test and no
`test result` line with a failure; the base 49811001639 had none either, so the failed set holds no test outside the base's.
The gate branch was deleted from origin after the run was read.

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1, C2, C3, B1, R1 | `ok` in the gate's test log | `c1_key_reads_through_read_file_with_prisms`, `c2_cantilever_of_adr_1000_w6`, `c3_linear_file_reads_the_same_with_the_key`, `b1_without_the_key_the_old_path`, `r1_refusals_of_the_key`: each `ok` (values as in Addendum 1) | met |
| B2 | ok | `baseline_hashes` ok (its ignored test ignored as before); `s0_schemas_unchanged`, `s1_schemas_gain_only_the_new_keys`, the three `g_schema_and_page` and every other solid-schema digest test ok, none edited | met |
| I1 | 0 inventory sources | 0 (on `842e65db8` against B) | met |
| G1 | the owned files only | `solid_case.rs`, the test file and its patch, `docs/solid-case-file.md`, this ADR, the proposal (on `842e65db8` against B) | met |
| GATE | every new test ok; no failed test outside the base's | 5 of 5 ok; 0 failed | met |

**Deviations.** (1) The test file was put in the house format by `rustfmt` after its local run (line breaks only). (2) The
brief names two base runs; the registration chose 49811001639 and gave its reason before the run. No limit, test or check
was changed after a run; no amendment.

**Not run:** `docs_site` and `baseline_hashes` locally (the brief: this machine is not the gate); both ran in the gate.

Size (actual): done; 0; 0; 1; 230000.

**Decision by the registered rule: done.** Every clause held in the registered run with no amendment, the defaults are
bit-identical (B1, B2, G1) and 4 of 4 mutations were caught.

## Open questions for the maintainer

1. **The key in the schema** (the registration's question 1). The lead took option (a) on 2026-12-16 under the standing
   instruction: `mesh.prisms` stays outside `schema()`; its schema entry goes to a follow-up that re-records the
   solid-schema digests once, together with F-1073's `[transient.speed_history]`. Nothing open remains for this work.

## For the lead: roadmap entries

> Status of F-1160: done.

> Note: ADR 1153, 2026-12-16, done: the solid case key mesh.prisms (off by default, read outside the schema as rotating.campbell is) reads a Gmsh .msh through gmsh_solid::read_file_with_prisms; the cantilever of ADR 1000 W6 from case files gives 6.35e-5 (Wedge15) and 7.25e-3 (Wedge6) of Timoshenko, a case without the key keeps its bits, 4 of 4 refusals and 4 of 4 mutations caught; gate run 49887405765 with no failed test.
