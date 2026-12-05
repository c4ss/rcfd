# ADR 1018: F-1032 registration: validate_case, ADR 1007's checks re-run with corrected seeds

Status: **REGISTERED 2026-12-05, written before any code of F-1032 under this record and before any run of its checks.**
Before this text nothing of this record was written in the repository and nothing of it was compiled or run: the files
under "What was read" were read, and `rcfd validate` (the scratch target's release binary, built after cbc2f77e4; its
command does not call `validate_case.rs`) was run on the candidate seeds in the scratch folder. Results go in the
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. A follow-up of a miss under rule 13:
it adds no acceptance clause and re-runs the checks of [ADR 1007](1007-f1032-registration-validate-case-resolved-spec-and-coded-diagnostics.md)
in corrected form, as that ADR's open question 1, option (a), proposes. It answers the brief
`docs/adr/briefs/f1032-validate-case.md` ([the brief](briefs/f1032-validate-case.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1032-validate-case`, fixed base
cbc2f77e461967846d9256269c4dec83bce41e57 (cbc2f77e4, ADR 1007's results commit; never `origin/main`). Scratch folder
`E:/projects/cfd/w49i-work/f1032-validate-case-scratch`, with its own `CARGO_TARGET_DIR` (`target`) and
`CARGO_BUILD_JOBS=8`. The lead's instruction for this record, taken on the maintainer's standing instruction of
2026-11-26 (go with the recommended option always): ADR 1007's checks in corrected form in a new test file, at least 10
seeded broken cases, each seed's expected code and path confirmed by reading its code path and by `rcfd validate` before
this registration; ADR 1007's limits unchanged; existing tests and ignored known-miss records unedited; the mutations as
registered. The golden edit 114250ef9 stays as it is for the maintainer.

Size (agent): done; 0; 0; 0; 250000

## The item

F-1032's acceptance and its clauses a1 to a10 are those of ADR 1007, section "The item", unchanged. ADR 1007's
Addendum 1 measured V2, V3, V4, V6 and its unit test as misses: four seeds (b02, b08, b09, b12) were refused by the case
read, and the unit test's hand-counted nearest names of `hubb` were wrong.

## What was read

The handoff of the earlier agent (`handoff-1018.md` in the scratch folder); AGENTS.md, the rules (version 6) and the
brief, in full; ADR 1007 in full with its Addendum 1. Code, at cbc2f77e4: `crates/rcfd-api/src/case.rs` lines 144 to 600
(`Case`, `check_json`, `from_json_with`, `parse_toml_with`, `parse_json_with`, `semantic_errors` and the module checks it
calls); `crates/rcfd-api/src/validate_case.rs` lines 170 to 200 (`edit_distance`, `nearest`), 599 to 795 (`coded`, `flow`)
and 925 to 956 (the ignored unit test); `crates/rcfd-api/src/decomp.rs` lines 105 to 125; `crates/rcfd-api/src/regions.rs`
lines 55 to 70; the 21 rules of `crates/rcfd-api/rules/setup_rules.json` and the `regions` feature of
`crates/rcfd-api/rules/feature_registry.json` (by a script); `crates/rcfd-api/src/features.rs` lines 600 to 625 (`is_on`);
`crates/rcfd-api/src/sim.rs` lines 680 to 692 (`build_mesh`); `crates/rcfd-cli/src/main.rs` lines 353 to 390
(`cmd_validate`); `crates/rcfd-mcp/tests/validate_case_f1032.rs` in full, its seed folder, its mutation patch, and the
scratch folder's `mutate.py` and `runs.sh`; `crates/rcfd-mcp/Cargo.toml` (no `toml` dependency).

No published source is needed and none is used; the one algorithm, the Levenshtein distance, is ADR 1007's D5.

## Diagnosis carried in: VC101 cannot be reached

`Case::from_json_with` (case.rs lines 213 to 244), which `parse_toml_with` and `parse_json_with` call, returns
`semantic_errors()` as its own error. So every diagnostic of the semantic checks comes out of the read in
`validate_case::flow` as VC100 and the branch that codes them VC101 (validate_case.rs lines 659 to 663) never runs: no seed
can give VC101 with the code at cbc2f77e4. ADR 1007's diagnosis ("the choice of seeds, not the library") holds for b08,
b09 and b12 but not for b02: the four refusals are all semantic checks (`case.rs` line 363 for b02, `decomp.rs` line 121
for b08, `turb.rs` line 274 for b09, `regions.rs` line 68 for b12), and a corrected seed cannot reach VC101 at all.

**R1, the remedy (taken on the maintainer's standing instruction of 2026-11-26, the recommended option).** Options: (a) the
flow read of `validate_case` follows ADR 1007 D2 as registered: the text is parsed, `Case::check_json` gives VC100, the
tree is built by `SettingsTree::from_json(case_schema(), ..)` as `from_json_with` builds it, and `semantic_errors()` then
gives VC101 (recommended: it is D2's design, it changes no default since the tool is not merged and nothing else calls
it, and the messages are those of the same functions, so V7's comparison with `rcfd validate` is unchanged); (b) keep the
code and let V3 and V6 miss VC101 again. One new public function in `crates/rcfd-api/src/validate_case.rs`,
`pub fn read_flow(text, is_json, base_dir, sandbox) -> Result<Case, Vec<Diagnostic>>`, does the read without the semantic
gate (a TOML parse error carries its line as `parse_toml_with` gives it; a schema error is located by `coded` as now), and
`flow` calls it in place of `parse_toml_with` and `parse_json_with`. Nothing else in the library changes. The test loads
a flow case by `Case::load` and, where that refuses it, by `read_flow` (the test crate has no TOML parser and none is
added), so V2 to V4 and V8 can load b02.

## The corrected seeds

The new test file `crates/rcfd-mcp/tests/validate_case_corrected_f1032.rs` (header `ADR 1018`, `F-1032`) and its seed
folder `crates/rcfd-mcp/tests/validate_case_corrected_f1032/`: the cases of ADR 1007's folder copied with the first comment
line naming this ADR and the new file, except four. Each seed below was run through `rcfd validate` in a scratch project
(`seedcheck2`) before this registration, with the output quoted.

| Case | Seeded fault | Expected code at path | Code path read; `rcfd validate` |
|---|---|---|---|
| b02 | as ADR 1007: `initial.velocity = [1.0, 0.0]` | VC101 at `initial.velocity` | `semantic_errors`, case.rs line 363, reached by R1; "line 31: initial.velocity: expected 3 components [x, y, z] (or an empty list for zero)", exit 3, the semantic message, so `check_json` passed it |
| b08 | `decomposition.method = "bisection"`, `parts = 2` (replaces SV008) | SV201 at `decomposition.method` | rule SV201 (info, `decomposition.method ne none`); "SV201 [info/solver] decomposition.method: the solver runs in one process ...", exit 0 |
| b09 | `solver.tolerance_u = 0.1` (replaces SV013) | SV105 at `solver.tolerance_u` | rule SV105 (warning, simple with a tolerance above 1e-2, path `first_of` tolerance_u); "SV105 [warning/solver] solver.tolerance_u: a residual tolerance above 1e-2 ...", exit 0 |
| b12 | on `rotor_stator_360`, `regions.r1` with `zone = "cell_zone"`, `cell_zone = "rotr"`, no `turbulence` | VC200 at `regions.r1.cell_zone` | the registry's attachment `regions.{name}.cell_zone` (feature `regions`, on when `regions` is not empty); "b12.toml: ok", exit 0, so the read, the mesh and the set-up pass and the region check is reached |

b12 moves from `rotor_sector` to `rotor_stator_360` because `rcfd validate` stops `rotor_sector` with "mesh error:
periodic patches seam_lo/seam_hi are not matched by the periodic transform" (the set-up); the mesh is of the same
evaluation set. Rules that are errors (SV005 to SV010, SV012, SV013) are each repeated by a semantic check, which
`rcfd validate` reports first; SV201 and SV105 are the rules that `rcfd validate` itself reports with their id on a case of
the evaluation set. The other cases and their expectations are ADR 1007's: b01 VC100 at `solver.algoritm`; b03 VC110 at
`mesh.file`; b04 VC120 at `boundaries.hub` and VC200 at `boundaries.hubb`; b05 VC200 and b06 VC220 at
`sources.spin.cell_zone`; b07 VC220 at `boundaries.rotor`; b10 VC230 and VC210 at `mesh`; b11 VC200 at
`boundaries.entity_2_9`; s01 VC200 and VS110 at `materials.steel.element_set`; s02 VC200 and s03 VC220 at
`constraints.fix.set`. 15 seeded cases, 18 pairs; clean cases c01 and s00.

Arithmetic beforehand, the nearest three of `hubb` among `hub`, `rotor_interface`, `inlet`, `outlet`, `casing`: distances
1, 15, 5, 5, 6 (`rotor_interface`, `inlet` and `casing` share no letter with `hubb`, so their distance is the longer
length; `outlet` shares the `u` in second place: o for h, u kept, t for b, l for b, e and t inserted, 5, and no fewer
than its length less the one shared letter); by (distance, name): hub, inlet, outlet.

## Checks

The new test file calls the tool through `McpServer` with the project policy, prints its numbers and `met` or `MISSED`
per row before its one assertion. V1 to V10 are ADR 1007's rows with their limits, with the seeds above and the test names
of ADR 1007 (without `_known_miss`) in the new file.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V1 | a1 | ADR 1007 V1 (`v1_validate_case_is_a_read_tool`) | as stated in ADR 1007 | the acceptance (a1) | as stated | 1 | code verification |
| V2 | a2 | ADR 1007 V2 over every case of the run but b01, the case loaded by `Case::load` or else `read_flow` (`v2_the_spec_tags_every_value`) | 0 entries not as stated | the acceptance (a2) | 0 | 1 | code verification |
| V3 | a3 | ADR 1007 V3 with b08 SV201 at `decomposition.method` and b09 SV105 at `solver.tolerance_u` in place of SV008 and SV013 (`v3_existing_checks_are_coded_and_located`) | 7 of 7 codes; 0 malformed; 0 rule differences | the acceptance (a3) | as stated | 1 | code verification |
| V4 | a4 | ADR 1007 V4 for b04, b05, b11, b12 (on `rotor_stator_360`) and s02 (`v4_a_missing_region_lists_valid_and_nearest_names`) | 5 of 5 | the acceptance (a4) | 5 of 5 | 1 | code verification |
| V5 | a5 | ADR 1007 V5 (`v5_unassigned_regions_dimension_mismatches_and_pairs`) | as stated in ADR 1007 | the acceptance (a5) | as stated | 1 | code verification |
| V6 | a6 | the 15 seeded cases of the table above and of ADR 1007 (`v6_seeded_broken_cases_raise_their_codes_at_their_paths`) | 18 of 18 pairs, 15 cases | the acceptance (a6) | 18 of 18 | 1 | code verification |
| V7 | a7 | ADR 1007 V7, the 13 shipped case files (`v7_shipped_examples_raise_no_error_rcfd_validate_does_not`) | 0 errors not raised by `rcfd validate` | the acceptance (a7) | 0 | 1 | unchanged default output |
| V8 | a8 | ADR 1007 V8 (`v8_the_mesh_context_gains_region_names_only`) | 0 differences | the acceptance (a8); the tolerance table, row "Bit-identity of default output" (exact) | 0 | 1 | unchanged default output |
| V9 | a9 | ADR 1007 V9 (`v9_nothing_is_written`) | 0 bytes changed | the acceptance (a9) | 0 | 1 | code verification |
| V10 | a1 | ADR 1007 V10 (`v10_pages_stay_under_the_budget`) | under 36 000 bytes; equal | `TEXT_BUDGET` of `rcfd-workspace` | under 30 000 | 1.2 | code verification |
| U1 | a4 | `edit_distance` of (kitten, sitting) 3, ("", abc) 3, (hub, hub) 0, and `nearest("hubb", [hub, rotor_interface, inlet, outlet, casing])` equal to hub, inlet, outlet (`u1_edit_distance_of_known_pairs`, in the new file) | equal | ADR 1007 D5 and the arithmetic above | equal | 1 | code verification |
| E1 | a1 to a10 | the existing file: `cargo test -p rcfd-mcp --release --test validate_case_f1032 -- --test-threads=1` | 0 failed; 6 passed and 4 ignored, as at cbc2f77e4 | rule 2; rule 7 | 0 failed | 1 | unchanged default output |
| DE | a8, a9 | `cargo test --release --lib -p rcfd-api -p rcfd-mcp` | 0 failed; ignored as at cbc2f77e4 | rule 3; rule 7 | 0 failed | 1 | unchanged default output |
| N1 | a9, a10 | at the head H after the results commit: `git diff --stat cbc2f77e4 H` names only the owned files below; `git diff --name-only --diff-filter=MD cbc2f77e4 H -- crates` names only `crates/rcfd-api/src/validate_case.rs`; `git diff cbc2f77e4 H` of `crates/rcfd-mcp/tests/validate_case_f1032.rs`, its seed folder and mutation patch, `crates/rcfd-mcp/tests/golden` and `crates/rcfd-api/tests` is empty | as stated | rule 2; rule 3; the lead's instruction | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. `baseline_hashes` and ADR 1007's G1 are
not re-run: no shared solver file, golden or tool descriptor changes (N1 holds that).

**Owned files, and no other:** this ADR; `crates/rcfd-api/src/validate_case.rs` (R1: `read_flow` and the read of `flow`);
`crates/rcfd-mcp/tests/validate_case_corrected_f1032.rs` (new); `crates/rcfd-mcp/tests/validate_case_corrected_f1032/`
(new); `crates/rcfd-mcp/tests/validate_case_corrected_f1032.mutation.patch` (new); `docs/roadmap/proposals/1018-F-1032.json`.

**The registered run**, each command once, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`. Before it, on the code commit C: `python scripts/fmt_check.py rcfd-api rcfd-mcp` and
`cargo clippy -p rcfd-api -p rcfd-mcp --all-targets -- -D warnings`.

1. On C: `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`; then
   `cargo test -p rcfd-mcp --release --test validate_case_corrected_f1032 -- --test-threads=1 --nocapture` (V1 to V10, U1).
2. On C: E1; DE.
3. The mutations, on a copy.
4. After the results commit: N1; `cargo test -p rcfd-cli --release --test docs_site`;
   `python scripts/roadmap_proposals.py check --start 1145 docs/roadmap/proposals/1018-F-1032.json`;
   `python scripts/process_report.py --check`.

## Negative controls and mutations (rule 16)

Negative controls as ADR 1007: c01, the overlapping pair `inlet`/`outlet` of b10, s00, the 13 examples (V7) and the
refused call of V9. The mutations MU1 to MU7 are ADR 1007's, the same edits (`mutate.py` in the scratch folder), each run
once on a new `git archive` copy of C in the scratch folder (`copy1018`) with `--target-dir target/mutation`, `git diff
--stat` checked before each, each compiled first (`cargo test --no-run` of the new file; a mutation that does not compile
is not a run), the named tests of the new file only.

| Id | Mutation | Expected to be caught by |
|---|---|---|
| MU1 | D5: `nearest` takes the first three names in mesh order (b04: hub, rotor_interface, inlet against hub, inlet, outlet) | V4 and U1 |
| MU2 | D8: a leaf the raw holds is always `file` | V2 |
| MU3 | D6: the key `regions` left out of the new context | V8 |
| MU4 | D4: every pair overlaps | V5 (and V6) |
| MU5 | D10: the descriptor's access `write_files` | V1 |
| MU6 | D2: the VC120 diagnostics of `Simulation::new` dropped | V3 (and V6) |
| MU7 | D3: a solid reference checked against the element sets for every kind | V4 and V5 |

MU4 is committed as `crates/rcfd-mcp/tests/validate_case_corrected_f1032.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-mcp --release --target-dir target/mutation --test validate_case_corrected_f1032 v5_unassigned_regions_dimension_mismatches_and_pairs`.

## Decision rule

Done for F-1032 if every check of this record (V1 to V10, U1, E1, DE, N1) is met in its registered run with no amendment
and each mutation MU1 to MU7 is caught by a registered check of the new file; partial otherwise. A mutation that does not
compile, or a run not made, is not a run and makes the item partial. The golden edit 114250ef9 waits for the maintainer's
word; that wait does not change the verdict.

## Not covered

As ADR 1007. In addition: SV008 and SV013 are not seeded, since a case that raises them is refused by a semantic check
first (with R1 both would also come out as rules, but `rcfd validate` cannot confirm them, so they are not expected).

## Addendum 1: results (2026-12-05)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Nothing above this addendum is changed. Commits, in order: 108dae534 this
registration, alone; cee3c6435 the code (R1: `read_flow` and the read of `flow` in `validate_case.rs`), the new test file
and its seed folder; e39524f40 the committed mutation (MU4); then the results commit (this addendum and the proposal
file). Before the run, on cee3c6435's tree: `python scripts/fmt_check.py rcfd-api rcfd-mcp` clean (one import order and
one character literal corrected before the commit) and `cargo clippy -p rcfd-api -p rcfd-mcp --all-targets -- -D warnings`
clean. Step 1 ran on cee3c6435 after `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`; each command once
(logs `step1018-test.log`, `e1-1018.log`, `de-1018.log`, `mutations1018.log` in the scratch folder).

| Id | Limit | Measured | Met |
|---|---|---|---|
| V1 | as stated in ADR 1007 | listed once at 48, after `case_facts`, before `refine_case_mesh`; read, readOnlyHint true, destructiveHint false; properties `case`, `limit`, `offset`; required `case`; answered read-only | met |
| V2 | 0 entries not as stated | 29 cases, 23 448 entries, 0 not as stated; c01 and s00 by hand as stated, s00's derived set `materials.steel.youngs_modulus` | met |
| V3 | 7 of 7; 0 malformed; 0 rule differences | 7 of 7 (VC100, VC101, VC110, VC120, SV201, SV105, VS110 at their paths); 0 malformed; 0 rule differences over 24 cases with a mesh | met |
| V4 | 5 of 5 | 5 of 5; b04 nearest hub, inlet, outlet; b11 entity_2_1, entity_2_2, entity_2_3; b12 rotor, stator | met |
| V5 | as stated in ADR 1007 | b10 VC230 for hub and none for inlet and outlet; c01 VC210 rotor and stator, no VC200, VC220, VC230; VC220 3 of 3 | met |
| V6 | 18 of 18 pairs, 15 cases | 18 of 18 over 15 cases | met |
| V7 | 0 | 13 examples, all exit 0 under `rcfd validate`, 0 tool errors | met |
| V8 | 0 differences | 24 cases with a mesh, 0 | met |
| V9 | 0 bytes changed | 98 calls, 0 changed, added or removed; `../x.toml` refused | met |
| V10 | under 36 000 bytes; equal | largest page 18 501 bytes; c01 1 030 entries in 6 pages and in 21 pages of 50, equal | met |
| U1 | equal | distances 3, 3, 0; nearest of hubb hub, inlet, outlet | met |
| E1 | 0 failed; 6 passed, 4 ignored | 6 passed, 0 failed, 4 ignored (the ADR 1007 known misses, unedited) | met |
| DE | 0 failed | `rcfd-api` lib 160 passed, 5 ignored; `rcfd-mcp` lib 18 passed, 1 ignored; 0 failed | met |

N1, `docs_site`, the proposal check and `process_report --check` run on the results commit, as step 4 registers; their
output is in the report to the lead (the head is fixed only by this commit).

Mutations, each once on a `git archive` copy of cee3c6435 (`copy1018`) with `--target-dir target/mutation`, each
compiled first (`--no-run`, exit 0 for all seven): MU1 caught by V4 (b04, b11, s02 newly missed, 2 of 5) and U1 (hub,
rotor_interface, inlet); MU2 by V2 (s00's derived set empty); MU3 by V8 (24 of 24 contexts); MU4 by V5 (no VC230 for
hub); MU5 by V1 (access `write_files`); MU6 by V3 (b04's VC120 missed, 6 of 7); MU7 by V4 (s02's valid names all, blade)
and V5 (VC220 2 of 3). 7 of 7 caught, each by a catcher that passes on the unmutated code.

Deviations: none from the registered run. R1 is a library change registered before its code; ADR 1007's gap note ("no
library change") did not foresee it. Not run: ADR 1007's G1 and B1 (no golden, descriptor or shared solver file changed,
as N1 holds); `npm run capabilities` (the lead's).

Size (actual): done; 0; 0; 0; 230000.

Decision by the registered rule: **done**. Every check of this record (V1 to V10, U1, E1, DE) was met in its registered run
with no amendment, and MU1 to MU7 were each caught by a registered check of the new file; N1 is reported with the head.
The golden edit 114250ef9 (one `validate_case` entry after `case_facts`, the counts 44 and 65) is additive and waits for
the maintainer's word at the merge; that wait does not change the verdict.

### Open questions for the maintainer

None.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1018, 2026-12-05, done: ADR 1007's checks re-run under rule 13 with corrected seeds and the flow read of validate_case made to follow ADR 1007 D2 (semantic checks coded VC101); V1 to V10 met, 18 of 18 seeded pairs over 15 cases, the 13 examples raise no error rcfd validate does not, 7 of 7 mutations caught.
