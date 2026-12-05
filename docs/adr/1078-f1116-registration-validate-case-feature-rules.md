# ADR 1078: F-1116 registration: validate_case evaluates the feature registry's requirements and conflicts

Status: **REGISTERED 2026-12-05, written before any code of F-1116 and before any run of its checks.** Before this text
nothing of F-1116 was written in the repository and nothing of it was compiled or run: the files under "What was read"
were read, the set-up build `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` was made at the base, and that
build's `rcfd-mcp` (the base's `validate_case`, which knows nothing of this item) was called on the candidate seeds in the
scratch folder to confirm that each reads, builds its mesh or its sets, and gives the existing diagnostics quoted below.
Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1116-validate-case-feature-rules.md` ([the brief](briefs/f1116-validate-case-feature-rules.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1116-validate-case-feature-rules`, fixed base B = e3e65a071e5bf0b114e382fc8f943f71fca8ddf6 (e3e65a07, the lead's briefs
commit on main 97400258; never `origin/main`). Scratch folder `E:/projects/cfd/w49i-work/f1116-validate-case-feature-rules-scratch`,
with its own `CARGO_TARGET_DIR` (`target`), `CARGO_BUILD_JOBS=8` and `TMP`/`TEMP` in it.

Size (agent): done; 0; 0; 1; 300000

## The item

F-1116 (roadmap acceptance, read by a script): "Every limit not stated here is registered in the ADR before the run.
validate_case reports, with stable codes, a switched-on feature whose requirement fails, two features that conflict, and
an attachment to a region of the wrong kind or one the mesh lacks; on at least ten seeded broken cases each expected code
appears at the expected path; no existing diagnostic changes its code, path or text; the shipped examples raise no new
error. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before,
and baseline_hashes.rs and the case and mesh hash tables pass unedited."

Clauses: **a1** a switched-on feature whose requirement fails is reported with a stable code; **a2** two features that
conflict are reported with a stable code; **a3** an attachment to a region of the wrong kind or one the mesh lacks is
reported with a stable code; **a4** at least ten seeded broken cases, each expected code at the expected path; **a5** no
existing diagnostic changes its code, path or text; **a6** the shipped examples raise no new error; **a7** a case, mesh or
call that does not use the new capability gives the bytes it gave before; `baseline_hashes.rs` and the case and mesh hash
tables pass unedited.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full; ADR 1018 in full (the reading list); ADR 0942 lines 120 to 145
(A5: "`validate_case` (F-1032) evaluates requirements and conflicts against the region inventory") and its table rows for
`feature-rules-in-validate-case` and F-1032; the F-1116, F-1108 and F-1032 entries of `docs/roadmap.json` (by a script).
Code, at B: `crates/rcfd-api/src/validate_case.rs` in full; `crates/rcfd-api/src/features.rs` lines 1 to 470 (the types,
`parse`, `conditions`, `merge_conditions`, `builtin`), 600 to 700 (`is_on`, `violations`, `eval`) and 960 to 1114
(`merge_group_conditions`, `mesh_properties`, `solid_settings`); `crates/rcfd-api/rules/feature_registry.json` by scripts
(69 features, 41 flow and 28 solid; 326 requirements and conflicts: flow 56 requirements and 161 conflicts, solid 8 and
104; one condition reads the mesh, `mr_revolution` on `$mesh.mrf_non_axisymmetry`; three are enforced by the F-240 rules
SV001, SV002 and SV010, all three of severity error in `rules/setup_rules.json`, the rest by functions that refuse the
case); `crates/rcfd-api/tests/feature_registry_f1110.rs` lines 60 to 90 and 590 to 800 (how the group items evaluate a
condition: flow on `case.tree.to_json()` with `mesh_properties` only for a `$mesh.` condition, solid on `solid_settings`);
`crates/rcfd-mcp/tests/validate_case_corrected_f1032.rs` lines 1 to 330 and 515 to 829 and its seed folder's `c01`,
`b12`, `s00`, `s03`; `crates/rcfd-mcp/tests/common/mod.rs` lines 40 to 220; `crates/rcfd-mcp/src/project.rs` line 444 (the
tool's description, which lists the codes) and lines 712 to 780 (`validate_case`); `crates/rcfd-mcp/src/main.rs` lines 1
to 80; `crates/rcfd-mcp/Cargo.toml` (dev-dependencies `rcfd-fv`, `rcfd-mesh`); `crates/rcfd-api/src/schema.rs` lines 2305
to 2320 (radiation models) and `crates/rcfd-api/src/cht.rs` lines 75 to 105 (the zone keys of `solids`); the brief of
F-1079 (`docs/adr/briefs/f1079-validate-case-mesh-topology.md`), whose codes are MG002 to MG007.

ADR 0942 names "the region inventory" (F-1023, ADR 0938, `rcfd-workspace`'s `inventory.rs`); `rcfd-api` cannot depend on
`rcfd-workspace`, and `validate_case` already lists the mesh's regions by kind (patches, cell zones, face zones; node,
element and surface sets) from the same mesh, which is what the attachment check of a3 needs. No published source is
needed and none is used: the evaluation is the F-240 engine of the registry (ADR 0947), and the rest is bookkeeping.

## Design

- **D1, where.** A new file `crates/rcfd-api/src/validate_case/feature_rules.rs` (a submodule of `validate_case`, so
  `lib.rs` is not touched), and in `crates/rcfd-api/src/validate_case.rs` one `mod feature_rules;` line and the body of
  `validate`: the report of `flow` or `solid` is made as at B, unchanged, and `feature_rules::append(input, &mut report)`
  then appends the new diagnostics at its end. `flow` and `solid` are not edited, so the F-1079 work in the same file
  (MG codes, kept apart as the lead asked) and this one touch different lines.
- **D2, the settings.** A flow case: `read_flow` (ADR 1018 R1) of the same text, `case.tree.to_json()`; a case that
  `read_flow` refuses (VC100) gets no new diagnostic. A solid case: `features::solid_settings(text)` (the raw file, ADR
  0965 D1', as the group items evaluate solid conditions); a text that does not parse gets none. Both as the registry's
  own tests evaluate them, so the registry means here what it means there.
- **D3, the evaluation.** For each feature of the case's kind (`flow` or `solid`) in registry order that is on
  (`FeatureRegistry::is_on`), its requirements then its conflicts in registry order: a requirement whose condition
  evaluates to false (`features::eval(..) == Some(false)`) gives **VC240**; a conflict whose condition evaluates to true
  gives **VC250**. This is `FeatureRegistry::violations`, written out so that the condition itself is at hand. A condition
  that reads `$mesh.` is evaluated on `mesh_properties(case, geometry)` when one of the on features has such a condition
  and the mesh builds (the case's `mesh.file` through the caller's `confine` first, as `flow` does; the build and the
  geometry under `catch_unwind`); otherwise `eval` gives `None` and nothing is reported for it.
- **D4, the diagnostic.** `{"code", "severity": "error", "check": "features", "path", "region": null, "message",
  "suggestion", "feature", "condition", "enforced_by", "with", "line"?}`. `path` is the feature's switch path (for
  example `turbulence.model`, `solids`, `analysis.type`); `condition` the condition's id, or null for one written inside
  its feature; `enforced_by` the registry's; `with` the other features of the same kind that are on and whose switch path
  the condition reads (a `path` or `count` key anywhere in it, not the `@.` keys of a `where`), in registry order; `line`
  as `coded` locates a TOML path. Severity: every condition is enforced by a refusing function or by SV001, SV002 or
  SV010, which are errors, so the registry's reading is error. Messages: VC240 "the feature '<f>' is on (<path>) and its
  requirement <id> does not hold: <condition as JSON> (enforced by <x>)"; VC250 "the feature '<f>' is on (<path>) and
  conflicts with <with, or "the settings it reads"> (<id>): <condition as JSON> (enforced by <x>)". Suggestions: VC240
  "change the settings the condition reads so that it holds, or turn the feature off at <path> (list_features gives its
  switch)"; VC250 "turn off one of the conflicting features, or change the settings the condition reads".
- **D5, a3 by the existing codes.** An attachment to a region the mesh lacks is VC200 and one of another kind VC220,
  reported by F-1032's `check_refs` from the registry's attachment paths of the features that are on; ADR 1018 seeded them
  on `boundaries`, `sources`, `regions`, `materials` and `constraints`. A new code for the same fault would change no
  existing diagnostic but would report it twice; so a3 is met by VC200 and VC220 and checked here on attachment paths not
  seeded before (`mixing_plane.upstream_patch`, `dynamic_mesh.moving_patches`, `loads.<name>.set`). Taken on the
  maintainer's standing instruction of 2026-11-11 (take the recommendation); the other option, new codes VC260 and VC270
  that repeat VC200 and VC220, is not taken.
- **D6, nothing else.** No change to the registry, the schemas, the rules, the tool's descriptor, `page` or any other
  file of the library; the tool's description (which lists the codes) is not changed, since that would change an entry of
  the tools-list golden (open question 1).

## The seeded cases

The new test file `crates/rcfd-mcp/tests/validate_case_feature_rules_f1116.rs` (header `ADR 1078`, `F-1116`) and its seed
folder `crates/rcfd-mcp/tests/validate_case_feature_rules_f1116/`. Each case is c01 (flow, on `rotor_stator_360`) or s00
(solid, on `solid_blade.msh`) of ADR 1018 with the seeded fault added; the project is made as
`validate_case_corrected_f1032.rs` makes it. Each was called through the base's `validate_case` before this registration
(`seedcheck-base.json` in the scratch folder): the base's diagnostics are quoted in short.

| Case | Seeded fault | Expected code at path (feature, condition) | The base's diagnostics |
|---|---|---|---|
| f01 | `turbulence.model = "rsm"` on the default `simplec` | VC240 at `turbulence.model` (turbulence, tu_rsm) | VC101 at `turbulence.model` "available with the transient algorithms" and five at `boundaries.*.turbulence`; mesh built |
| f02 | `radiation.model = "p1"`, energy off | VC240 at `radiation.model` (radiation, ra_energy) | VC101 at `radiation.model` "coupled through the energy equation" |
| f03 | `multiphase.enabled = true` on `simplec` | VC240 at `multiphase.enabled` (multiphase, mp_alg) | VC101 at `solver.algorithm` "the free-surface solver is transient" and five more |
| f04 | `electric.enabled = true`, flow not frozen | VC240 at `electric.enabled` (electric, el_frozen) | VC101 at `electric.enabled` "available with solver.frozen_flow = true" and three more |
| f05 | `solids.s1` on zone `rotor`, frozen flow, energy, `turbulence.model = "k_omega_sst"` | VC250 at `solids` (cht_solids, cs_turbulence, with turbulence) | VC101 at `turbulence.model` "cannot be combined with solid zones" and five more |
| f06 | `solver.algorithm = "compressible"`, `statistics.enabled = true` | VC250 at `statistics.enabled` (statistics, the SV010 condition, with compressible_density_based) | VC101 and SV010 at `statistics.enabled` |
| f07 | `sources.l1` of type lorentz on zone `rotor`, `electric.enabled = true` (frozen flow, energy) | VC250 at `sources` (lorentz, lo_electric, with electric) | VC101 at `sources.l1.type` "cannot be combined with electric.enabled" and four more |
| s11 | `analysis.type = "modal"` and a `[nonlinear]` table | VC250 at `analysis.type` (modal, md_nonlinear, with nonlinear) | VS100 at `analysis` "does not apply with [nonlinear]" and `nonlinear.steps` |
| s12 | a `[cyclic_modal]` table without `[cyclic]` | VC240 at `cyclic_modal` (cyclic_modal, cy_cyclic) | VS100 at `cyclic` "[cyclic_modal] requires the cyclic constraint" and two more |
| s13 | `viscoelastic_materials.v` without `[time_stepping]` | VC240 at `viscoelastic_materials` (viscoelastic_materials, vm_time_stepping) | VS100 at `viscoelastic_materials.v` "runs only on [time_stepping]" and five more |
| a01 | `mixing_plane.enabled`, `upstream_patch = "rotor_interfce"` | VC200 at `mixing_plane.upstream_patch` | VC200 there, nearest rotor_interface first; VC101 at `mixing_plane.bands` |
| a02 | `dynamic_mesh.enabled`, `moving_patches = ["rotor"]` (a cell zone) | VC220 at `dynamic_mesh.moving_patches` | VC220 there "'rotor' is a cell zone of the mesh, not a patch"; VC101 at `dynamic_mesh.enabled` |
| s14 | `loads.p.set = "wettd"` | VC200 at `loads.p.set` | VC200 there, nearest wetted first; VS110 there |
| s15 | `loads.p.set = "blade"` (an element set) | VC220 at `loads.p.set` | VC220 there "'blade' is a element set of the mesh"; VS110 there |

14 seeded cases, 14 expected pairs: VC240 on 6 cases (4 flow, 2 solid), VC250 on 4 (3 flow, 1 solid), VC200 and VC220 on 4.
The clean controls n01 (c01) and n00 (s00): the base gives no error (VC210 infos only). Each fault's condition was
evaluated by hand on the case: for example f01, tu_rsm is `any(not model = rsm, algorithm in [piso, pimple])`, false
for rsm on simplec; f06, the SV010 condition `algorithm in [simple, simplec, compressible]`, true, and
compressible_density_based's switch `solver.algorithm` is read by it and on (`compressible`); s12, cy_cyclic is
`cyclic ne null`, false on the raw file without `[cyclic]`.

## Checks

The new test file calls the tool through `McpServer` with the project policy (every case once, the calls shared by the
tests), prints its numbers and `met` or `MISSED` per row before its one assertion.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | a1 | f01 to f04, s12, s13: a VC240 at the expected path with the expected feature and condition, severity error (`r1_a_failing_requirement_is_vc240`) | 6 of 6 | the acceptance (a1) | 6 of 6 | 1 | code verification |
| R2 | a2 | f05, f06, f07, s11: a VC250 at the expected path with the expected feature and condition, and `with` holding the other feature (`r2_two_conflicting_features_are_vc250`) | 4 of 4 | the acceptance (a2) | 4 of 4 | 1 | code verification |
| R3 | a3 | a01, s14: VC200 at the path; a02, s15: VC220 at the path; each with `valid` and `nearest` (`r3_an_attachment_to_a_missing_or_wrong_region`) | 4 of 4 | the acceptance (a3) | 4 of 4 | 1 | code verification |
| R4 | a4 | the 14 seeded cases of the table: each expected code at its path (`r4_seeded_broken_cases_raise_their_codes_at_their_paths`) | 14 of 14 pairs; at least 10 cases | the acceptance (a4) | 14 of 14 | 1.4 (cases) | code verification |
| R5 | a1, a2, a5 | the controls n01 and n00 have no VC240 or VC250; every VC240 and VC250 of the run is well formed (fields of D4, severity error, `feature` on, `path` its switch path) and comes after every other diagnostic of its case (`r5_controls_form_and_order`) | 0 on the controls; 0 malformed; 0 out of order | the acceptance (a5); D4 | 0 | 1 | code verification |
| R6 | a6 | the 13 shipped example case files (every project under `example-projects`, copied without `runs`): VC240 and VC250 diagnostics (`r6_shipped_examples_raise_no_new_diagnostic`) | 0 | the acceptance (a6) | 0 | 1 | unchanged default output |
| R7 | a1, a2 | every case of R4, R5 and R6: the tool's (feature, requires or conflicts, enforced_by) of VC240 and VC250 equal, as multisets, those of `FeatureRegistry::violations` on the settings of D2 loaded by the test (the mesh properties where a `$mesh.` condition of an on feature asks for them) (`r7_the_tool_agrees_with_the_registry`) | 0 differences | the acceptance (a1, a2); ADR 0942 A5 | 0 | 1 | code verification |
| D1 | a5, a7 | the base's and the head's `rcfd-mcp` (the set-up build at R and the build at C, each its `release/rcfd-mcp.exe` copied to the scratch folder), `validate_case` on every page of: the 16 cases of the new seed folder, the 17 of `validate_case_corrected_f1032/` (that test's project) and the 13 examples (each project copied without `runs`); scratch script `mcpcall.py` and `compare.py` | 0 cases whose head diagnostics less VC240 and VC250 differ from the base's (code, path, message, every key, order); 0 cases without VC240 or VC250 whose pages differ (each tools/call result as JSON); 0 cases whose spec differs | the acceptance (a5, a7); the tolerance table, row "Bit-identity of default output" (exact) | 0 | 1 | unchanged default output |
| E1 | a5 | the existing files at C: `cargo test -p rcfd-mcp --release --test validate_case_corrected_f1032 -- --test-threads=1` and `--test validate_case_f1032` | 0 failed; ignored 0 and 4 (the files' `#[ignore]` marks at B) | rule 2; rule 7 | 0 failed | 1 | unchanged default output |
| B1 | a7 | `cargo test -p rcfd-api --release --test baseline_hashes` and `--test case_hashes_w48u` (the case and mesh hash table) at C | 0 failed | the acceptance (a7); rule 3 | 0 failed | 1 | unchanged default output |
| DE | a7 | `cargo test --release --lib -p rcfd-api -p rcfd-mcp` at C | 0 failed | rule 7 | 0 failed | 1 | unchanged default output |
| N1 | a5, a7 | at the head H: `git diff --stat B H` names only the owned files below; `git diff --name-only --diff-filter=MD B H -- crates docs` names only `crates/rcfd-api/src/validate_case.rs`; `git diff B H` of `crates/rcfd-mcp/tests/golden`, `crates/rcfd-api/tests`, `crates/rcfd-mcp/src` and the two `validate_case_*f1032*` files, folders and patches is empty | as stated | rule 2; rule 3; the brief (owned files) | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. D1's base build is made at the
registration commit R, whose library is B's; its head build at the code commit C.

**Owned files, and no other:** this ADR; `crates/rcfd-api/src/validate_case.rs` (the `mod` line and `validate`'s body);
`crates/rcfd-api/src/validate_case/feature_rules.rs` (new); `crates/rcfd-mcp/tests/validate_case_feature_rules_f1116.rs`
(new); `crates/rcfd-mcp/tests/validate_case_feature_rules_f1116/` (new, 16 cases);
`crates/rcfd-mcp/tests/validate_case_feature_rules_f1116.mutation.patch` (new); `docs/roadmap/proposals/1078-F-1116.json`.

**The registered run**, each command once, in the worktree with the scratch `CARGO_TARGET_DIR` and `CARGO_BUILD_JOBS=8`.
Before it, on C: `python scripts/fmt_check.py rcfd-api rcfd-mcp` and `cargo clippy -p rcfd-api -p rcfd-mcp --all-targets
-- -D warnings`.

1. On C: `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`; then
   `cargo test -p rcfd-mcp --release --test validate_case_feature_rules_f1116 -- --test-threads=1 --nocapture` (R1 to R7).
2. On C: D1 (the head binary of step 1 against the base binary of R); E1; B1; DE.
3. The mutations, on copies.
4. After the results commit: N1; `cargo test -p rcfd-cli --release --test docs_site`;
   `python scripts/roadmap_proposals.py check --start 1159 docs/roadmap/proposals/1078-F-1116.json`;
   `python scripts/process_report.py --check`; that every committed `*.mutation.patch` applies (`git apply --check`).

## Negative controls and mutations (rule 16)

Negative controls: n01 and n00 (R5); the 13 examples (R6, D1); the 17 cases of ADR 1018's folder (D1: their existing
diagnostics unchanged).

Each mutation is run once on a new `git archive` copy of C in the scratch folder, with `--target-dir target/mutation`
inside that copy (a fresh folder), by a scratch script that applies the edit, stops if the mutated text is not present
(the guard) or the copy's `git diff --stat` is empty, compiles first (`cargo test --no-run` of the new file; a mutation
that does not compile is not a run), and then runs the named catcher alone.

| Id | Mutation (in `feature_rules.rs`) | Catcher |
|---|---|---|
| MU1 | a requirement is reported when it holds (the requirements' firing value `false` made `true`) | R1 |
| MU2 | `with` always empty | R2 |
| MU3 | the `is_on` filter dropped: every feature of the kind evaluated | R5 |
| MU4 | `path` is the empty string in place of the switch path | R4 |
| MU5 | a solid case gets no new diagnostic | R2 |
| MU6 | the new diagnostics put before the report's own (inserted at the front) | R5 |

MU1 is committed as `crates/rcfd-mcp/tests/validate_case_feature_rules_f1116.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-mcp --release --target-dir target/mutation --test validate_case_feature_rules_f1116 r1_a_failing_requirement_is_vc240`.

## Decision rule

Done for F-1116 if every check of this record (R1 to R7, D1, E1, B1, DE, N1) is met in its registered run with no
amendment, the defaults are bit-identical (D1, E1, B1, DE) and each mutation MU1 to MU6 is caught by its named catcher;
partial otherwise. A mutation that does not compile, or a run not made, is not a run and makes the item partial.
Open question 1 does not change the verdict.

## Not covered

- The one mesh condition (`mr_revolution`, `$mesh.mrf_non_axisymmetry`) is evaluated by D3 but not seeded: no mesh of the
  evaluation set gives an MRF zone that is not a solid of revolution. R7 holds it against the registry where an example
  has an MRF source.
- Set-up features (`case = "setup"`): `validate_case` reads flow and solid cases only.
- A requirement or conflict of a feature that the case's read refuses (VC100, or a solid file that is not TOML) is not
  evaluated: there are no settings to evaluate it on.
- The tool's description and the `validate_case` row of `docs/mcp-tools.md` keep their code lists (open question 1).

## Open questions for the maintainer

1. **The codes in the tool's description.** The description of `validate_case` (`crates/rcfd-mcp/src/project.rs` line 444,
   held by the tools-list golden) and its row in `docs/mcp-tools.md` list the codes; VC240 and VC250 are not added, since
   the golden edit would change an existing entry, which rule 3's additive class does not cover. Options: (a) add one
   sentence for VC240 and VC250 to both at the merge, with the golden re-recorded on the maintainer's word, together with
   F-1079's MG codes so that the entry changes once; (b) leave the description as it is and document the codes in
   `docs/mcp-tools.md` only; (c) leave both. Recommendation: (a).

## Addendum 1: results (2026-12-05)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Nothing above this addendum is changed. Commits, in order: 71d2b7317 this
registration, alone; 5574d364c the code (`validate_case.rs`: the `mod` line and `validate`'s body; the new
`validate_case/feature_rules.rs`), the new test file and its 16 seeded cases; a6439125e the committed mutation (MU1); then
the results commit (this addendum and the proposal file). Before the code commit: `python scripts/fmt_check.py rcfd-api
rcfd-mcp` (three formatting differences in the new files, corrected by `rustfmt` before the commit, then clean) and
`cargo clippy -p rcfd-api -p rcfd-mcp --all-targets -- -D warnings` clean. The set-up build was made at B before this
record was written and again at R (a no-op; the two `rcfd-mcp.exe` are byte-equal, `cmp`), and that binary is D1's base.
Step 1 ran on 5574d364c after `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`; each command once (logs
`step1-test.log`, `d1.log`, `e1-*.log`, `b1-*.log`, `de.log`, `mutations.log` in the scratch folder).

| Id | Limit | Measured | Met |
|---|---|---|---|
| R1 | 6 of 6 | 6 of 6 (f01 tu_rsm, f02 ra_energy, f03 mp_alg, f04 el_frozen, s12 cy_cyclic, s13 vm_time_stepping, each at its switch path, error) | met |
| R2 | 4 of 4 | 4 of 4 (f05 cs_turbulence with turbulence; f06 the SV010 condition, id null, with compressible_density_based; f07 lo_electric with electric; s11 md_nonlinear with nonlinear) | met |
| R3 | 4 of 4 | 4 of 4 (a01 VC200 nearest rotor_interface first; a02 VC220; s14 VC200 nearest wetted first; s15 VC220) | met |
| R4 | 14 of 14 pairs; at least 10 cases | 14 of 14 over 14 cases | met |
| R5 | 0; 0; 0 | 0 on n01 and n00; 19 new diagnostics in the run, 0 malformed, 0 out of order | met |
| R6 | 0 | 13 examples, 0 VC240 or VC250 | met |
| R7 | 0 differences | 29 cases with settings, 19 registry violations, 0 differences | met |
| D1 | 0; 0; 0 | 46 cases (16 + 17 in one project made by `setup.py`, the 13 examples in 3 projects), 10 with VC240 or VC250; diagnostics less the new differ in 0, pages of the 36 others differ in 0, spec differs in 0 | met |
| E1 | 0 failed; ignored 0 and 4 | `validate_case_corrected_f1032` 11 passed, 0 ignored; `validate_case_f1032` 6 passed, 4 ignored; 0 failed | met |
| B1 | 0 failed | `baseline_hashes` 3 passed, 1 ignored; `case_hashes_w48u` 1 passed; 0 failed | met |
| DE | 0 failed | `rcfd-api` lib 160 passed, 5 ignored; `rcfd-mcp` lib 18 passed, 1 ignored; 0 failed | met |

N1, `docs_site`, the proposal check, `process_report --check` and the patch check run on the results commit, as step 4
registers; their output is in the report to the lead (the head is fixed only by this commit).

Mutations, each once on a new `git archive` copy of 5574d364c with a fresh `target/mutation`, guard passed, `git diff
--stat` one file, compiled first (`--no-run`, exit 0 for all six): MU1 caught by R1 (0 of 6); MU2 by R2 (0 of 4); MU3 by
R5 (30 new diagnostics on the controls); MU4 by R4 (4 of 14 pairs); MU5 by R2 (3 of 4, s11 missed); MU6 by R5 (10 cases
out of order). 6 of 6 caught by their named catchers, each of which passes on the unmutated code.

Deviations: D1 ran the 16 new cases and ADR 1018's 17 in one project (the same meshes as that test's project; no name is
shared) rather than in two. Not run: `npm run capabilities` (no Studio file touched); `show_view_section_f1007` (no docs
page edited).

Size (actual): done; 0; 0; 1; 330000.

Decision by the registered rule: **done**. Every check of this record (R1 to R7, D1, E1, B1, DE) was met in its
registered run with no amendment, the defaults are bit-identical (D1, E1, B1, DE) and MU1 to MU6 were each caught by
their named catcher; N1 is reported with the head. Open question 1 does not change the verdict.

### Open questions for the maintainer

1. The codes in the tool's description, as above: options (a) add VC240 and VC250 to the description and to the row of
   `docs/mcp-tools.md` at the merge, the tools-list golden re-recorded on the maintainer's word, together with F-1079's MG
   codes; (b) the docs row only; (c) neither. Recommendation: (a).

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1078, 2026-12-05, done: validate_case appends VC240 (a requirement of a switched-on feature that fails) and VC250 (a conflict that holds, with the other features named) from the feature registry, and a3 is met by F-1032's VC200 and VC220; 14 of 14 seeded pairs over 14 cases, 0 new diagnostics on the 13 examples, the tool agrees with the registry on 29 cases, 46 cases bit-identical less the new codes, 6 of 6 mutations caught.
