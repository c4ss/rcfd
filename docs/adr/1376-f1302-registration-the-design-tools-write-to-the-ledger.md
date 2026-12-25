# ADR 1376: F-1302 registration: the design tools write to the ledger

Status: **REGISTERED 2026-12-23, written before any code of F-1302 and before any run of its checks.** Files were read; nothing was compiled or run.
Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1302-design-tools-ledger.md` and under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1302-design-tools-ledger` from ee62a9bc5 (the base B), which holds F-1292
([ADR 1371](1371-f1292-registration-the-design-loop-varies-a-build-parameter.md)). Scratch folder `E:/projects/cfd/w49i-work/f1302-design-tools-ledger-scratch`.

Size (agent): done; 0; 0; 1; 320000

## The acceptance, in clauses

- **c1** `design_run_study`, `design_evaluate` and `design_record` take one optional argument that names a design ledger file and gives the unit of every parameter and of every metric that is an objective, a constraint or recorded.
- **c2** A missing unit, or a path outside the sandbox, is refused by name before anything is evaluated or written.
- **c3** Every (record, condition) pair of the study's store has exactly one entry in the ledger, also for records stored before the argument was given and after a repeated call.
- **c4** Each entry equals the one that the library's `LedgerSink` writes for the same study, but for the time stamp, with `geometry_hash` and `settings.mesh` for a study with a build parameter, whose mesh can be built again from the entry alone.
- **c5** Without the argument the three tools give the same results, `study.json`, `evaluations.jsonl`, entries of runs and journal lines, byte for byte, as before.
- **c6** The goldens `tools_list_default.json` and `tools_list_project_f270.json` change only in these three tools; the exact text goes to the maintainer before the edit is made.

## What was read

ADR 1371 and of ADR 0623 the sink; `study_ledger.rs`, `ledger.rs`, `store.rs`, `study.rs`, `tools.rs` and `case_eval.rs` of `rcfd-api/src/design`; `design.rs` of `rcfd-workspace`; the schemas of `rcfd-mcp/src/lib.rs`; the tests that read the two goldens. What the code says:

- `LedgerSink::check` asks for the units of parameters, objectives and constraints only. A metric that the evaluator returns beside them and that has no unit stops the study **after** its record was stored. A case returns every report it has.
- `Study::set_ledger_sink` first appends the entry of every pair of the store that the ledger does not hold, then every new record is logged after its store line. A pair is known by the study's **name**, the parameter values and the condition: a study of the same name with another base case, in the same ledger, would be taken for the same one.
- One sink has one evaluator, one version and one tier for all records. A store can hold both: records that rcfd evaluated and records that `design_record` was given (`source` is `recorded`).
- `design_ledger_append` writes no journal line of the project.

## Design

- **D1, the argument.** `ledger`, an object: `file` (in the sandbox), `param_units` {parameter: unit}, `metric_units` {metric: unit}, and `recorded` {`evaluator`, `evaluator_version`, `fidelity`}, optional. An unknown key, a missing one, a wrong type or an empty text is refused. The unit of a dimensionless quantity is `1`. The schema names all of it, so an assistant needs no page; the three tools' descriptions stay.
- **D2, units before work.** Needed are the units of every parameter, objective and constraint; of every metric in the study's store; for `design_run_study` and `design_evaluate` of every report of the base case, since each is recorded; for `design_record` of every metric given. The refusal names the quantity. It comes right after the study was read, before the store is opened for writing, a mesh is built or a run is queued.
  A report that a condition would add is not foreseen; such a study stops as the library does, and the next call with the unit completes the ledger.
- **D3, who evaluated.** Records of rcfd have the evaluator `rcfd.case`, the tier `cfd`, and as evaluator version the study's signature: the hash of what determines a candidate's metrics (base case, parameters, conditions, chaining, step cap, base mesh). The version of rcfd is in `solver_version`, as always. Records given to `design_record` were computed elsewhere, so only the caller can say by what:
  `recorded` is needed by `design_record`, and by the other two when the store has such a record that the ledger lacks. `recorded.evaluator` may not be `rcfd.case`, and the tier `measured` is refused, as in `design_ledger_append`.
- **D4, writing.** Two sinks of the library, one for each kind of record, over one ledger; the pairs that the ledger lacks are appended first, those of the kind that the call does not make before the other kind. Then the study runs with the sink of its kind attached. Nothing is written twice; a torn last line stays a skipped line, and its pair is written again. The order of a store with one kind of record is the library's.
- **D5, another study.** Refused before anything is evaluated or written: a ledger with entries of `rcfd.case` for a study of this name with another signature; a ledger in which a pair of the store has other metric values than the store; a file that has lines but no ledger entry; and the study's own `evaluations.jsonl` or `study.json`.
- **D6, the reply** has one more key, `ledger`: `file` and `entries_appended`. Without the argument there is no such key and no line of this item's code changes what is written.
- **D7, the goldens.** The property `ledger` is added to three entries in both files. The branch does not edit them: the tests that compare them with the live list fail on the branch, by name, until the maintainer's word. The exact entries are the patch `goldens.patch` in the scratch folder, proven in a copy (G1).

No unit is guessed from a report's type: a ledger's units are the caller's statement, as in ADR 0623. Nothing here is numerical; no published source is needed and no vendor document was read.

## Set-ups

- **S1**, the cavity of ADR 1371 S1 on the generator's mesh of 8 x 8 cells (lid 1, SIMPLEC, `tolerance_u` 1e-6, at most 2000 iterations; reports: volume average `mean` and maximum `top` of the speed). Parameter `nu` from 0.05 to 0.2, `factorial` with 3 levels; conditions `base` and `slow` (lid 0.5), chained; objective: least `mean`. `top` is neither objective nor constraint.
- **S2**, the cavity on the built mesh, `recipe:cavity.nx` over 0, 4 and 8, one condition: the first mesh does not build.
- **S3**, the fan passage of ADR 1371 S2 on its built mesh of 13332 cells; one candidate by `design_evaluate`: `hub_stagger` 36 degrees, `tip_chord` 0.07 m.

"The library's lines" are those that a `LedgerSink` with the ids of D3 writes for a copy of the same store, in the test. Lines are compared as text without `recorded_at_ms`.

## Checks

T is `crates/rcfd-mcp/tests/design_tools_ledger_f1302.rs`; it runs the real `rcfd-mcp`, with `--project` (then with `rcfd-runner` and `rcfd`) and in process. "Bit" is the tolerance table's row "Bit-identity of default output".

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V1 | c1, c4 | S1 by `design_run_study` with the argument on the project's runner: the ledger against the library's lines; the reply's `entries_appended` | equal, 6 of 6 lines; 6 | the acceptance (c4); Bit | equal | 1 | code verification |
| V2 | c1, c4 | the same on a server without a project | equal, 6 of 6 lines | the acceptance (c4); Bit | equal | 1 | code verification |
| V3 | c3 | S1 (i) run without the argument, then called with it; (ii) called again; (iii) run in two calls, the first of one evaluation; (iv) the last line of the ledger cut in half, then called again | (i) and (iii) the library's 6 lines; (ii) 0 appended, bytes unchanged; (iv) 1 appended, 6 entries, 1 skipped line, every pair once | the acceptance (c3); ADR 0623 D1 | as stated | 1 | code verification |
| V4 | c1, c3, c4 | S1 by hand: `design_evaluate` of one candidate without the argument, `design_record` of another with it, `design_evaluate` of a third with it, and the first again (cached): each pair once; evaluated ones by `rcfd.case` with the signature, recorded ones by the evaluator given; each kind equal to the library's lines for it | 6 entries, 4 and 2; equal | the acceptance (c3, c4) | as stated | 1 | code verification |
| V5 | c4 | S2 with the argument: against the library's lines; the failed candidate's entry is `diverged` with a reason that names the mesh file, an empty `geometry_hash` and the recipe asked for | equal, 3 of 3; as stated | the acceptance (c4); ADR 1371 D6 | equal | 1 | code verification |
| V6 | c4 | S3: from the one ledger line alone, its mesh built in an empty project by `build_mesh`: `content_hash`, and the bytes of file and recipe | equal, 1 of 1 | the acceptance (c4); Bit | equal | 1 | code verification |
| V7 | c5 | S1 without the argument beside V2's run in the same folder tree: the stores' bytes, and the replies less `ledger`, `dir` and the paths; the reply without the argument has no key `ledger` | equal | the acceptance (c5); Bit | equal | 1 | unchanged default output |
| N1 | c2 | negative controls, each refused by name, with no store, ledger, mesh or run made: no unit for the parameter; for the objective; for `top`; an empty unit; no `file`; an unknown key; a file outside the sandbox; the study's own store; a file that is no ledger; `design_record` without `recorded`; with `measured`; with the evaluator `rcfd.case`; with a metric without a unit | 13 of 13 | the acceptance (c2); D1, D2, D3, D5 | 13 | 1 | code verification |
| N2 | c3 | negative controls, refused with ledger and store unchanged: a study of the same name with another base case and the same ledger; a ledger in which one metric value of a pair was changed; `design_run_study` over a store with an unlogged recorded candidate and no `recorded` | 3 of 3 | D3, D5 | 3 | 1 | code verification |
| G1 | c6 | in a copy of the branch with `goldens.patch`: every test of `rcfd-mcp` that reads a golden; the patched files differ from the unpatched in the three entries' `inputSchema.properties.ledger` only | 0 failed; as stated | the acceptance (c6) | 0 | 1 | code verification |
| G2 | c6 | the same tests on the branch without the patch | failures only in tests that compare the design tools' entries with a golden, each named in the addendum | the acceptance (c6) | `default_f1`, `project_list_f270`, perhaps others | 1 | code verification |
| B1 | c5 | without the argument, by the servers of B and of the branch in one project path: the two studies and the map of ADR 1371 B1, and one `design_evaluate` and one `design_record`: the replies, `study.json`, `evaluations.jsonl`, `map.json`, `map.csv`, the runs' case, variant, condition, entries and launch settings, and the journal lines, run ids and times taken out | equal bytes | the acceptance (c5); Bit | equal | 1 | unchanged default output |
| B2 | c5 | `rcfd-api`: `baseline_hashes`, `case_hashes_w48u`, `design_e2e_w32c`, `--lib`; `rcfd-workspace`: `design_f274`, `design_journal_f274`, `adopt_f288`, `--lib`; `rcfd-mcp`: `design_f249`, `design_f260`, `design_f297`, `design_runner_f274`, `design_runner_f287`, `adopt_f288`, `design_journal_f274`, `design_build_parameter_f1292` | 0 failed, files unedited | the acceptance (c5); rule 3 | 0 | 1 | unchanged default output |

**The registered run**, when the lead gives the word: each row once; release, `CARGO_BUILD_JOBS=2`, two test threads, on the commit that holds code and tests, `rcfd` and `rcfd-runner` built first; clippy of the crates touched is read before the first row. B and the copy of G1 have their own target folders. Beside it `rustfmt --check` on every tracked file, `docs_site`,
the proposal check, every committed mutation patch with `git apply --check`, and `process_report.py --check`. A compile error of T is mended before its run; that is not a run.

## Negative controls and mutations

N1 and N2 are the controls. Mutations, each on a scratch copy with its own target folder, once against T:

| Id | Mutation | Caught by |
|---|---|---|
| MU1 (committed) | the units of the base case's reports are not asked for | N1 |
| MU2 | the pairs already in the store are not appended: the sink is attached without them | V3 |
| MU3 | recorded candidates are logged as evaluated by `rcfd.case` | V4 |
| MU4 | the signature of the entries in the ledger is not compared | N2 |
| MU5 | the entries have no mesh | V5, V6 |

## Decision rule

**Done** if every row is met in its one run and every mutation is caught, and the goldens' edit is approved or lands with the maintainer's word; until that word the item is **partial**, with the golden edit as its only gap. **Partial** also if a row is missed with its cause known; **todo** otherwise. A difference in V1, V2, V7 or B1 is a known miss with a diagnosis, never a tolerance.

## What is not covered

Units from the reports themselves. A journal line for the ledger. A ledger written by two servers at once (single writer, ADR 0121). Operating maps, whose rows are not evaluations of a study. The library-only drivers (surrogate, fidelity), which have sinks of their own.

## Existing tests and goldens

No test file needs an edit as far as reading shows; G1 decides it. The two goldens need the edit of D7, the maintainer's.

## Open questions for the maintainer

1. **The two goldens.** May the property `ledger` be added to the entries of `design_run_study`, `design_evaluate` and `design_record` in both goldens, exactly as in the patch? (a) Yes (recommended): without it the tools cannot take the argument. (b) No: the item is dropped, and the ledger stays a library call.

## Amendment 1: the comparison of V5 (2026-12-23, before the corrected run)

T ran once on 6d9fec294: V1 to V4, V6, V7, N1 and N2 met, **V5 missed**. Its three lines equal the library's, and the entry of the failed candidate is `diverged`, has an empty `geometry_hash`, the recipe with `nx` 0 and the reason
"condition 'base': failed: meshes/cavity_vd1e2ae3772299a2c.rcfdmesh (recipe:cavity.nx = 0) is not built: ...". The row asks for a reason that names the mesh file. The test looked in it for the text of `settings.mesh.file`, which is `../meshes/cavity_vd1e2ae3772299a2c.rcfdmesh`: the entry gives the path from the case's folder, the reason the one from the project. A fault of the test, not of the code.

The test now looks for the file's name without its folders, which holds the hash of the candidate's parameters. The limit of V5 does not change, and no code outside the test does. V5 runs once more, on the commit of this amendment; the other rows of T are not run again.

## Amendment 2: the argument is named `design_ledger` (2026-12-23, before the corrected runs)

V5 (its second run) and B2 are met on 18f4c11b6, B1 on 6d9fec294. G2 failed as expected in 7 tests that compare a golden, and in one more. **G1 is missed**, 1 test failed, and that miss of the first form stays in the record: `design_tests::t1_permissions` of the library's own tests (`crates/rcfd-mcp/src/design_tests.rs`, line 118). It fails with and without the patch.
The test gives each `design_*` tool those of one set of arguments that its schema has, and the set holds `"ledger": "l.jsonl"`, the file of the `design_ledger_*` tools. The three study tools now had an argument of that name too, an object, and refused the text.
"No test file needs an edit as far as reading shows" was wrong: the reading covered the tests that read a golden, not this one.

The test is right and is not edited. `ledger` is a path in all other tools and stays so. In D1, D2, D5, D6 and D7 the argument, the reply's key and the names in the refusals become `design_ledger`. Its content, the descriptions, all rules, rows, limits and mutations stay. The acceptance gives no name.
`goldens.patch` is made again with that name. The first one, already with the maintainer, is void and kept as `goldens-v1.patch`; question 1 is now asked for the property `design_ledger`.

All tests of `rcfd-mcp` and the Studio's were searched for others that build calls from a schema's properties: only `args_for` of the same file does (its set has no `design_ledger`). The others compare entries or read named properties, and are in G1, or look at tools that this item leaves alone.

The code changes, so c, T, B1, B2, G1 and G2 run once more on the corrected commit, and the mutations for the first time. The base's outputs of B1 are made again with the branch's.

## Addendum 1: results (2026-12-23)

All rows and mutations below are on 4e5f2d3a9 (amendment 2), one run each. The code of amendment 2 compiled at the first try; clippy is clean with `-D warnings`.

| # | Limit | Measured | |
|---|---|---|---|
| V1 | equal, 6 of 6 lines; 6 | 6 of 6; the reply says 6 | met |
| V2 | equal, 6 of 6 lines | 6 of 6 | met |
| V3 | as stated | (i) 6 lines, equal; (ii) 0 appended, bytes unchanged; (iii) equal; (iv) 1 appended, 6 entries, 1 skipped line | met |
| V4 | 6 entries, 4 and 2; equal | 6; appended 4, 2 and 0 by the three calls; equal by kind | met |
| V5 | equal, 3 of 3; as stated | 3 of 3; the failed one by name, the others with their hash | met |
| V6 | equal, 1 of 1 | 1 of 1: `d4a9d27e350991e3` both times, bytes equal | met |
| V7 | equal | stores and replies equal; no key without the argument | met |
| N1 | 13 of 13 | 13 of 13 | met |
| N2 | 3 of 3 | 3 of 3 | met |
| G1 | 0 failed; as stated | 0 failed: `--lib` 19 and the 15 files; as parsed JSON the goldens differ in the three `inputSchema.properties.design_ledger` only | met |
| G2 | only golden comparisons, named | 7 failed, named below | met |
| B1 | equal bytes | equal: 9 files, 17 runs and 34 journal lines on each side | met |
| B2 | 0 failed | 0 failed: `rcfd-api` 3, 1, 1 and `--lib` 169; `rcfd-workspace` 8 and `--lib` 35; `rcfd-mcp` 30 | met |

**G2, the tests that fail on the branch until the goldens are edited**: `default_f1` `f1_tools_list_without_project_is_the_golden_plus_create_project`; `design_uq_sobol_f339` `g1_the_list_without_a_project_is_the_golden_with_two_tools_added` and
`g2_the_project_list_gains_the_same_two_tools`; `inspect_mesh_list_f1023` `c11_tool_list_gains_only_inspect_mesh_against_the_golden` (its part C11d); `project_list_f270` `a2_tools_list_with_project_is_the_golden_with_the_f271_changes`;
`solid_tools_f405` `g2_project_list_after_amendment_2`; `tool_list_f275` `c5l_project_list_has_no_session_only_tool`. With the patch all of them pass (G1).

**Mutations**: five of five caught, each by the rows named for it. MU1: N1. MU2: V3, and V1, V2, V4, V5. MU3: V4. MU4: N2. MU5: V5, V6. MU2 says less than planned: it breaks the library function that also writes the test's reference, so those rows stopped at a missing reference file, not at a difference between two ledgers.

**Misses of the first form**, which stay misses: V5 on 6d9fec294, a fault of the test (amendment 1); G1 on 18f4c11b6, the name `ledger` that an existing test already gives as a path (amendment 2).

**Beyond the acceptance.** A ledger that holds entries of another study of the same name is refused (D5, N2). The acceptance does not ask for it; the lead accepted it.

Beside the run: `docs_site` 2 passed; rustfmt 0 differences on every tracked `.rs` file; every committed mutation patch applies; `process_report` names only `docs/adr/index.md`, which the lead writes. The proposal check gives `unknown-item`, since this branch's roadmap has no F-1302 yet; the same file named for an item that exists passes.

**What the rows do not show.** The units are the caller's word: a wrong one is written as given. The studies are a coarse cavity and one coarse passage; no fan study was logged. The ignored tests of B2 and G1 were ignored before this item.

**Deviations.** Amendments 1 and 2, and with them a second run of c, T, B1, B2, G1 and G2. The mutations ran in two parts, MU5 after a pause that the lead asked for. The base's copy and binaries in B1 are those of the first run, its outputs are new.

Size (actual): partial; 0 further registrations, 2 amendments; 0 heavy runs; 1 question; about 85000 bytes of diff.

**Decision**, by the registered rule: **partial**. Every row is met and every mutation is caught; the only gap is the goldens' edit, which waits for the maintainer (question 1, for `design_ledger`). The branch is not merged before it, since the 7 tests above would fail. With a yes, `goldens.patch` is applied as it is and the item is done.

### For the lead: roadmap entries

- Status: `partial`; gap and note as in `docs/roadmap/proposals/1376-F-1302.json`. No follow-up.
- `goldens.patch`: in the scratch folder, sha256 `683e1af01d2408a96fd552e374b3e5c9d87fce685311f700fd4c0dd75f779c2d`.

## Note (2026-12-23): the approved edit is in

Approved by the maintainer's answer of 2026-12-23, item 29, and applied in ddb2c785c: `design_ledger` of the three design tools in both goldens, which equal the live lists. With the edit on the branch the decision rule gives **done**.
