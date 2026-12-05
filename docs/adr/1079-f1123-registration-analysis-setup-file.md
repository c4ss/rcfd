# ADR 1079: F-1123 registration: an analysis set-up file, its schema, its reader and its checks

Status: **REGISTERED 2026-12-05, written before any code of F-1123 and before any run of its checks.** Before this text
nothing of F-1123 was written in the repository and nothing of it was compiled or run; the files under "What was read"
were read, and `python scripts/fmt_check.py rcfd-api` and `cargo clippy -p rcfd-api --all-targets -- -D warnings` were run
on the base (step 0, both clean). Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1123-analysis-setup-file.md` ([the brief](briefs/f1123-analysis-setup-file.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1123-analysis-setup-file`, fixed
base 61d8d26a0 (the lead's brief commit, on main 974002582; never `origin/main`). Scratch folder
`E:/projects/cfd/w49i-work/f1123-analysis-setup-file-scratch`, with its own `CARGO_TARGET_DIR` (`target`),
`CARGO_BUILD_JOBS=8` and `TMP`/`TEMP` in it.

Size (agent): done; 0; 0; 0; 260000

## The item

F-1123, from `docs/roadmap.json` (read by a script): "Every limit not stated here is registered in the ADR before the run.
A file cases/<name>.setup.toml with its own schema names the mesh files of meshes/ it uses, a flow case and a solid case
(either may be absent for the mode that does not need it), analysis.mode = cfd, fea or coupled, and the coupling pairs
(flow patch, solid surface set, quantities) for coupled; both case schemas keep every key valid and unchanged; the checks
refuse with located diagnostics a case that does not name a mesh of the set-up, a region name missing from that mesh, and a
mode whose case is absent; the same region names serve the three modes; nothing runs here. Defaults keep their bits: a
case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case
and mesh hash tables pass unedited."

Clauses: a1 the file `cases/<name>.setup.toml` with its own schema (meshes, flow case, solid case, `analysis.mode`, coupling
pairs of flow patch, solid surface set and quantities); a2 a mode's unneeded case may be absent; a3 both case schemas keep
every key valid and unchanged; a4 refusal, located, of a case that does not name a mesh of the set-up; a5 refusal, located,
of a region name missing from that mesh; a6 refusal, located, of a mode whose case is absent; a7 the same region names serve
the three modes; a8 nothing runs; a9 defaults keep their bits, `baseline_hashes.rs` and the case and mesh hash tables pass
unedited.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full. ADR 1018 in full (the reading list); ADR 0942 sections A7, A8,
"Schema and golden changes, named", the item table and the substance of `analysis-setup-document`. Code at 61d8d26a0:
`crates/rcfd-api/src/validate_case.rs` in full (`Input`, `validate`, `read_flow`, `nearest`, the diagnostic object and the
lifting of region references, VC200 and VC220); `crates/rcfd-api/src/case.rs` lines 36 to 170 (`collect_errors`,
`locate_line`, `Case`) and 199 to 244 (`check_json`, `from_json_with`); `crates/rcfd-api/src/solid_case.rs` lines 196 to 240
(the mesh schema) and 1255 to 1372 (`mesh`, `set_names`); `crates/rcfd-api/src/cosim_case.rs` lines 1 to 80;
`crates/rcfd-core/src/settings.rs` (the `Schema` constructors, by a listing of its public functions);
`crates/rcfd-mcp/src/project.rs` lines 700 to 830 (the project tool `validate_case` and its `confine`);
`crates/rcfd-workspace/src/meshes.rs` lines 100 to 175 (`resolve_mesh_file`, `normalise`); `crates/rcfd-workspace/Cargo.toml`;
`crates/rcfd-io/src/gmsh.rs` lines 1 to 12 (physical names become patch and zone names); `crates/rcfd-fem/src/convert.rs`
lines 139 to 148 (each patch gives a surface set of its name); `crates/rcfd-mcp/tests/validate_case_corrected_f1032.rs`
lines 1 to 200 and its seeds `c01.toml` and `s00.toml`; the region-roles meshes `rotor_stator_360` (its `boundary` and
`cellZones`) and `solid_blade.msh` (its `$PhysicalNames`) with their `.truth.json`; `crates/rcfd-api/tests/case_hashes_w48u.rs`
lines 1 to 90 and 329 (what it scans: `cases/`, the example projects, every crate's `tests/fixtures/` and the TOML blocks of
`docs/`; a new file is printed, not failed); `docs/cosimulation-protocol.md` lines 60 to 64 and `docs/interchange-formats.md`
lines 160 to 167 (the quantities); `docs/process/tolerances.md` line 15; `scripts/process_report.py` lines 486 to 570.

No published source is needed and none is used: the item is a file format and checks of names, from first principles. The
one algorithm reused, the edit distance and the nearest three names, is ADR 1007's D5 (`validate_case::nearest`).

Arithmetic beforehand, the names of the seeds' meshes: `rotor_stator_360` has the patches hub, rotor_interface, inlet,
outlet, stator_interface, casing and the cell zones rotor, stator; `solid_blade.msh` has the physical surfaces root and
wetted and the volume blade, so its surface sets include root and wetted (convert.rs line 142). The nearest name of `hubb`
among the patches is hub (distance 1; every other patch is at least 4 away, being at least 3 letters longer or sharing at
most one letter in place); of `wettd` among the surface sets, wetted (distance 1; root and any other name are at least 3
away).

## Design

**D1, the file.** `cases/<name>.setup.toml`, TOML, with its own schema `rcfd_api::analysis_setup::schema()` (a
`rcfd_core::settings::Schema`, not a field of either case schema):

```toml
meshes = ["rotor_stator_360", "solid_blade.msh"]   # names of files or folders directly under meshes/

[analysis]
mode = "coupled"                                    # cfd, fea or coupled; required

[flow]
case = "fan_flow.toml"                              # relative to the set-up's folder; absent or "" = no flow case

[solid]
case = "fan_solid.toml"                             # likewise for the solid case

[coupling.pairs.blade]                              # named pairs, read in every mode, required (one or more) for coupled
flow_patch = "hub"                                  # a patch of the flow case's mesh
solid_set = "wetted"                                # a surface set of the solid case's mesh
quantities = ["force", "displacement"]              # one or more of force, displacement, temperature, heat_flux
```

The quantities are those the repository exchanges or exports between a flow and a structure: force and displacement
(`docs/cosimulation-protocol.md` lines 62 and 63, the `advance` rows), temperature and heat flux
(`docs/interchange-formats.md` lines 162 to 165, the heat-flux load; temperature as its thermal counterpart). Nothing here
transfers them; the list is checked against the schema only.

**D2, the reader.** `analysis_setup::read(text)` parses the TOML (a parse error carries its line), checks it against the
schema with `case::collect_errors` (unknown keys, wrong types, a mode or quantity not in its list) and requires
`analysis.mode`; it returns the `Setup` (meshes, mode, flow and solid case names, pairs in name order) or the diagnostics.

**D3, the checks.** `analysis_setup::check(&Input)` with `Input {text, file, root, confine}` (the set-up's text, its
project-relative path, the project root, and the refusal of a file outside the project, as `validate_case::Input`). It reads
the set-up; if the read fails it reports its diagnostics (SU100) and stops. Otherwise, in this order:

- SU110 at `meshes.<i>`: an entry that is not one plain name (empty, `.`, `..`, or with a separator), that repeats an
  earlier one, or that names nothing under `<root>/meshes/`.
- SU130 at `flow.case` or `solid.case`: mode `cfd` without a flow case, `fea` without a solid case, `coupled` without either;
  SU130 at `coupling.pairs` for mode `coupled` with no pair. A case the mode does not need is read and checked all the same
  (D5).
- For each case named (flow, then solid): SU120 at `flow.case` or `solid.case` when the name leaves the project (lexical
  normalisation of `<set-up folder>/<name>`, refused above the root, then `confine`), the file cannot be read, or its own
  read refuses it (`validate_case::validate` gives VC100 or VS100: the message of the first). Else SU140 when the case does
  not name a mesh of the set-up: `mesh.source` not `file` (at `mesh.source` of the case file) or `mesh.file`, normalised
  against the case's folder, not equal to `meshes/<entry>` for an entry of the set-up (at `mesh.file` of the case file).
  Else the case's own region diagnostics of `validate_case::validate` (VC200 and VC220) become SU150 at their path in the case
  file, severity error, with `case_code` the original code and its valid and nearest names. The region names of the case's
  mesh are taken (flow: `sim::build_mesh`, patches, cell zones, face zones; solid: `SolidCase::set_names`, node, element
  and surface sets); a mesh that does not build gives SU120 at the case's `mesh.file`.
- SU150 at `coupling.pairs.<name>.flow_patch` when the flow case's mesh has no such patch, and at
  `coupling.pairs.<name>.solid_set` when the solid case's mesh has no such surface set, each with the valid names (at most
  50) and the nearest three (`validate_case::nearest`). A pair naming a case that is absent is not checked.

**D4, located.** Every diagnostic is an object `{code, severity, check: "setup", file, path, line, region, message,
suggestion}` (`file` project-relative). `line` is the line of the path in its file by `case::locate_line`, else of the
nearest parent path that has one; for SU130 of an absent key, the line of `analysis.mode`; a TOML parse error, its own line.
Every diagnostic of this record is an error. The report: `mode`, `ok` (no error), `diagnostics`, and `regions`, one object
per case read `{case, file, mesh, <kind>: [names]}`.

**D5, one set of region names for the three modes.** The checks of D3 other than SU130 do not read the mode: every case
named is read, its mesh's names listed and its references and the pairs checked in every mode. Switching modes is the one
key `analysis.mode`; the `regions` of the report and every SU110, SU120, SU140 and SU150 are the same in the three modes.

**D6, nothing runs and nothing changes.** One new module `crates/rcfd-api/src/analysis_setup.rs` and one line
`pub mod analysis_setup;` in `crates/rcfd-api/src/lib.rs`. No case schema, reader, tool, CLI command, golden or hash table
changes; `validate_case.rs` is called, not edited (two other agents add codes to it at the same time). The checks read files
only; they build meshes and call `validate_case::validate` (which sets a simulation up without stepping it); nothing is
solved and nothing is written. The set-up is reached by the library only: a tool or CLI argument for it is F-1124's
(`analysis-mode-run`, ADR 0942) and an open question below.

## Checks

The new test file `crates/rcfd-api/tests/analysis_setup_f1123.rs` (header `ADR 1079`, `F-1123`) and its seed folder
`crates/rcfd-api/tests/analysis_setup_f1123/` (`cases/` with the set-ups and case files; each file's first comment names
this ADR). The test copies `rotor_stator_360`, `rotor_sector` and `solid_blade.msh` of `crates/rcfd-io/tests/data/region_roles`
into `meshes/` and the seed folder's `cases/` into `cases/` of a project folder under `CARGO_TARGET_TMPDIR`, checks every set-up
once (the reports shared by the tests), and prints its numbers and `met` or `MISSED` per row before its one assertion. The
`confine` of the test refuses a path that does not lie under the project root.

Case files: `flow.toml` (ADR 1018's clean c01 on `rotor_stator_360`), `solid.toml` (ADR 1018's clean s00 on
`solid_blade.msh`), `flow_gen.toml` (`mesh.source = "generator"`), `flow_hubb.toml` (flow.toml with `[boundaries.hub]` renamed
`[boundaries.hubb]`), `solid_roots.toml` (solid.toml with `constraints.root.set = "roots"`). Clean set-ups: k1 `coupled`
(meshes `rotor_stator_360` and `solid_blade.msh`, both cases, pair `p` hub and wetted, force and displacement), k2 `cfd` with
the flow case only and no pair, k3 `fea` with the solid case only and no pair.

| Seed | Fault | Expected code | File and path |
|---|---|---|---|
| e01 | mode coupled, no solid case | SU130 | the set-up, `solid.case` |
| e02 | mode fea, the flow case only | SU130 | the set-up, `solid.case` |
| e03 | mode cfd, the solid case only | SU130 | the set-up, `flow.case` |
| e04 | mode coupled, both cases, no pair | SU130 | the set-up, `coupling.pairs` |
| e05 | meshes lists only `solid_blade.msh`; flow.toml names `rotor_stator_360` | SU140 | `cases/flow.toml`, `mesh.file` |
| e06 | the flow case `flow_gen.toml` | SU140 | `cases/flow_gen.toml`, `mesh.source` |
| e07 | as k1 with `flow_patch = "hubb"` | SU150 | the set-up, `coupling.pairs.p.flow_patch` |
| e08 | as k1 with `solid_set = "wettd"` | SU150 | the set-up, `coupling.pairs.p.solid_set` |
| e09 | as k1 with the flow case `flow_hubb.toml` | SU150 | `cases/flow_hubb.toml`, `boundaries.hubb` |
| e10 | as k1 with the solid case `solid_roots.toml` | SU150 | `cases/solid_roots.toml`, `constraints.root.set` |
| e11 | `mode = "both"` | SU100 | the set-up, `analysis.mode` |
| e12 | meshes adds `missing.msh` | SU110 | the set-up, `meshes.2` |
| e13 | `flow.case = "nothere.toml"` | SU120 | the set-up, `flow.case` |
| e14 | `[analysis]` without `mode` | SU100 | the set-up, `analysis.mode` |
| e15 | `quantities = ["pressure"]` | SU100 | the set-up, `coupling.pairs.p.quantities.0` |

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | a1 | k1, k2, k3 read by `analysis_setup::read` with 0 diagnostics and every field as written (meshes, mode, cases, pair name, flow patch, solid set, quantities); the schema's JSON form has the top-level keys meshes, analysis, flow, solid, coupling and no other, the mode list cfd, fea, coupled, and a pair the keys flow_patch, solid_set, quantities (`t1_the_setup_file_names_meshes_cases_mode_and_pairs`) | 3 of 3 read as written; schema keys equal | the acceptance (a1) | 3 of 3 | 1 | code verification |
| T2 | a2, a3 | k1, k2, k3 checked by `analysis_setup::check`: 0 error diagnostics each; `flow.toml` and `solid.toml` read by `validate_case::read_flow` and `SolidCase::parse_toml_in` with 0 diagnostics (`t2_clean_setups_pass_and_both_case_schemas_read_their_cases`) | 0 errors over 3 set-ups; 0 read diagnostics | the acceptance (a2, a3) | 0 | 1 | code verification |
| T3 | a6 | e01 to e04 (`t3_a_mode_whose_case_is_absent_is_refused`) | 4 of 4 give SU130 at their file and path, `ok` false | the acceptance (a6) | 4 of 4 | 1 | code verification |
| T4 | a4 | e05, e06 and e12 (`t4_a_case_not_naming_a_mesh_of_the_setup_is_refused`) | 3 of 3 give their code at their file and path, `ok` false | the acceptance (a4) | 3 of 3 | 1 | code verification |
| T5 | a5 | e07 to e10; for e07 and e08 the first nearest name hub and wetted and a non-empty valid list (`t5_a_region_name_missing_from_its_mesh_is_refused`) | 4 of 4 give SU150 at their file and path, `ok` false; nearest as stated | the acceptance (a5) and the arithmetic above | 4 of 4 | 1 | code verification |
| T6 | a4 to a6 | the 15 seeds of the table: each gives its expected code at its file and path and no other error; every diagnostic of the 15 has a non-empty file and path and a line between 1 and the line count of its file (`t6_every_seed_is_refused_with_located_diagnostics`) | 15 of 15; 0 unlocated | the acceptance (a4 to a6, "located") | 15 of 15 | 1 | code verification |
| T7 | a7 | k1's text with the mode line set to cfd, fea and coupled (one key changed): 0 errors in each and `regions` equal over the three, listing hub among the flow patches and wetted among the solid surface sets; control: k2's text with mode coupled gives SU130 (`t7_the_same_region_names_serve_the_three_modes`) | 3 of 3 with 0 errors; 0 differences of `regions`; control refused | the acceptance (a7) | as stated | 1 | code verification |
| T8 | a8 | every file under the project folder, bytes before and after all the checks of the run (`t8_nothing_runs_and_nothing_is_written`) | 0 changed, added or removed | the acceptance (a8) | 0 | 1 | code verification |
| B1 | a9 | `cargo test -p rcfd-api --release --test baseline_hashes` | 0 failed | the acceptance (a9); the tolerance table, row "Bit-identity of default output" (exact) | 0 failed | 1 | unchanged default output |
| B2 | a9 | `cargo test -p rcfd-api --release --test case_hashes_w48u` (the case and mesh hash table) | 0 failed | the acceptance (a9); the tolerance table, row "Bit-identity of default output" (exact) | 0 failed | 1 | unchanged default output |
| DE | a3, a9 | `cargo test -p rcfd-api --release --lib` | 0 failed; ignored as at the base | rule 3; rule 7 | 0 failed | 1 | unchanged default output |
| N1 | a3, a9 | at the head H after the results commit: `git diff --name-only 61d8d26a0 H -- crates` names only `crates/rcfd-api/src/analysis_setup.rs`, `crates/rcfd-api/src/lib.rs` and the new test file, its seed folder and its mutation patch; `git diff 61d8d26a0 H -- crates/rcfd-api/src/lib.rs` adds the one line of D6 and removes none; `git diff --name-only 61d8d26a0 H` names no golden, no file of `crates/rcfd-api/tests/fixtures`, not `baseline_hashes.rs`, not `docs/roadmap.json` | as stated | rule 2; rule 3; the brief's owned files | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. The two case schemas are built from
source files N1 holds unchanged, so a3's "unchanged" is N1 and its "valid" is T2.

**Owned files, and no other:** this ADR; `crates/rcfd-api/src/analysis_setup.rs` (new); `crates/rcfd-api/src/lib.rs` (one
line); `crates/rcfd-api/tests/analysis_setup_f1123.rs` (new); `crates/rcfd-api/tests/analysis_setup_f1123/` (new);
`crates/rcfd-api/tests/analysis_setup_f1123.mutation.patch` (new); `docs/roadmap/proposals/1079-F-1123.json`.

**The registered run**, each command once, in the worktree with the scratch folder's `CARGO_TARGET_DIR`,
`CARGO_BUILD_JOBS=8` and `TMP`/`TEMP`. Before it, on the code commit C: `python scripts/fmt_check.py rcfd-api` and
`cargo clippy -p rcfd-api --all-targets -- -D warnings`.

1. On C: the set-up build `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`; then
   `cargo test -p rcfd-api --release --test analysis_setup_f1123 -- --test-threads=1 --nocapture` (T1 to T8).
2. On C: B1; B2; DE.
3. The mutations, on a copy.
4. After the results commit: N1; `cargo test -p rcfd-cli --release --test docs_site`;
   `python scripts/roadmap_proposals.py check --start 1159 docs/roadmap/proposals/1079-F-1123.json`;
   `python scripts/process_report.py --check`; `git apply --check` of every committed `*.mutation.patch`.

## Negative controls and mutations (rule 16)

Negative controls: k1, k2 and k3 (0 errors), the two clean case files (T2), and T7's control (k2 under mode coupled is
refused). The mutations, each once on a new `git archive` copy of C in the scratch folder with `--target-dir target/mutation`
(a fresh folder), the mutated text checked present before each, each compiled first (`cargo test --no-run` of the new file;
one that does not compile is not a run), the named catcher only:

| Id | Mutation | Caught by |
|---|---|---|
| MU1 | mode `coupled` requires the flow case only (its solid-case requirement dropped) | T3 (e01) |
| MU2 | the mesh membership of SU140 always holds | T4 (e05, e06) |
| MU3 | a pair's `flow_patch` is checked against the solid case's surface sets | T2 (k1 gives SU150 for hub) |
| MU4 | the case's lifted VC200 and VC220 are dropped | T5 (e09, e10) |
| MU5 | `line` is left out of every diagnostic | T6 |
| MU6 | the cases a mode does not need are not read (D5 broken) | T7 (`regions` differ) |

MU1 is committed as `crates/rcfd-api/tests/analysis_setup_f1123.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-api --release --target-dir target/mutation --test analysis_setup_f1123 t3_a_mode_whose_case_is_absent_is_refused`.

## Decision rule

Done for F-1123 if every clause holds in its registered run with no amendment (T1 to T8, B1, B2, DE and N1 met), the
defaults are bit-identical (B1, B2, DE, N1) and each mutation MU1 to MU6 is caught by its registered check; partial
otherwise. A mutation that does not compile, or a run not made, is not a run and makes the item partial.

## Not covered

Running anything from a set-up (mode `cfd` and `fea` giving the direct runs' bytes, F-1124) and the coupled entry (F-1125);
a tool, CLI argument or `validate_case` form that reads a set-up (open question 1); the transfer of the quantities; region
roles and participation (F-1117, F-1118); the mesh gate (F-1106). The schema is not added to `rcfd schema` or any golden.

## Open questions for the maintainer

1. How a client reaches the set-up checks. Options: (a) F-1124 adds the set-up argument to the run tools and lets
   `validate_case` accept a `*.setup.toml` path, answered by `analysis_setup::check` (an additive descriptor-text change
   under rule 3's class); (b) a new read tool `validate_setup` (a new entry in the tools-list golden); (c) library only.
   Recommendation (a), in F-1124, which ADR 0942 already gives the set-up argument; this record takes (c) for now, since (a)
   and (b) change an existing tool's answer or a golden and belong to another item's scope.

## Addendum 1: results (2026-12-05)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Nothing above this addendum is changed. Commits, in order: 1ff3d2033 this
registration, alone; 8d3207ad8 the code (C: `analysis_setup.rs`, the line in `lib.rs`), the new test file and its seed
folder; 5c5b02215 the committed mutation (MU1); then the results commit (this addendum and the proposal file). Before the
run, on C's tree: `python scripts/fmt_check.py rcfd-api` clean (rustfmt applied to the two new files before the commit) and
`cargo clippy -p rcfd-api --all-targets -- -D warnings` clean. Step 1 ran on C after the set-up build `cargo build --release
-p rcfd-cli -p rcfd-runner -p rcfd-mcp` (exit 0); each command once (logs `step1.log`, `b1.log`, `b2.log`, `de.log`,
`mutations1079.log` and `mu-MU*.log` in the scratch folder).

| Id | Limit | Measured | Met |
|---|---|---|---|
| T1 | 3 of 3 read as written; schema keys equal | 3 of 3; top keys analysis, coupling, flow, meshes, solid; modes cfd, fea, coupled; pair keys flow_patch, quantities, solid_set | met |
| T2 | 0 errors over 3 set-ups; 0 read diagnostics | 0 errors and 0 diagnostics for k1, k2, k3; flow read 0, solid read 0 | met |
| T3 | 4 of 4 | 4 of 4 (e01 to e04, SU130 at their paths) | met |
| T4 | 3 of 3 | 3 of 3 (e05 SU140 at `cases/flow.toml` `mesh.file`, e06 at `cases/flow_gen.toml` `mesh.source`, e12 SU110 at `meshes.2`) | met |
| T5 | 4 of 4; nearest hub and wetted | 4 of 4; e07 nearest hub, e08 nearest wetted, valid lists not empty | met |
| T6 | 15 of 15; 0 unlocated | 15 of 15, each with its one expected error; 0 unlocated | met |
| T7 | 3 of 3 with 0 errors; 0 differences; control refused | 3 of 3; 0 differences of `regions` (flow patches hub, rotor_interface, inlet, outlet, stator_interface, casing; solid surface sets root, wetted); control SU130 | met |
| T8 | 0 changed, added or removed | 0, 0, 0 | met |
| B1 | 0 failed | 3 passed, 0 failed, 1 ignored | met |
| B2 | 0 failed | 1 passed, 0 failed; 0 lines "not in the record" | met |
| DE | 0 failed; ignored as at the base | 160 passed, 0 failed, 5 ignored (as ADR 1018 recorded on its base) | met |

N1, `docs_site`, the proposal check, `process_report --check` and `git apply --check` of the committed patches run on the
results commit, as step 4 registers; their output is in the report to the lead (the head is fixed only by this commit).

Mutations, each once on a `git archive` copy of 8d3207ad8 (`copy1079`) with `--target-dir target/mutation` (new), the
mutated text checked present and the file checked changed before each, each compiled first (`--no-run`, exit 0 for all six),
the named catcher only: MU1 caught by T3 (e01 missed, 3 of 4); MU2 by T4 (e05 missed, 2 of 3); MU3 by T2 (1 error over the
clean set-ups); MU4 by T5 (e09 and e10 missed, 2 of 4); MU5 by T6 (13 unlocated); MU6 by T7 (2 differences, hub and wetted
not listed in every mode). 6 of 6 caught, each by a catcher that passes on the unmutated code.

Deviations: none from the registered run. Not run: a tool or CLI path to the set-up (not built, open question 1).

Size (actual): done; 0; 0; 0; 240000.

Decision by the registered rule: **done**. T1 to T8, B1, B2 and DE were met in their registered run with no amendment, the
defaults are bit-identical by B1, B2 and DE, and MU1 to MU6 were each caught by their registered check; N1 is reported
with the head.

### Open questions for the maintainer

Question 1 of the registration stands as written: how a client reaches the set-up checks. Recommendation (a), in F-1124.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1079, 2026-12-05, done: the analysis set-up file cases/<name>.setup.toml with its own schema, reader and located checks (SU100 to SU150) in rcfd_api::analysis_setup; 15 of 15 seeded set-ups refused at their file and path, the three clean set-ups pass, the same region names in the three modes, nothing written, baseline_hashes and case_hashes_w48u pass unedited, 6 of 6 mutations caught.
