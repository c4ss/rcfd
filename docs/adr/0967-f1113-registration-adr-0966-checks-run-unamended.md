# ADR 0967: F-1113 registration: ADR 0966's checks of the solid model data in the feature registry run again on main, with Z5 at 13 attachments from the start and no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-1113 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the estimates below are ADR 0966's measured numbers from its Addendum 1, not measured again. Results go in
the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1113-model-data-unamended.md` ([the brief](briefs/f1113-model-data-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1113-model-data-unamended`, at the brief's commit a374ea6c (equal to `origin/main` when this was written). Scratch
folder `E:/projects/cfd/w49i-work/f1113-model-data-unamended-scratch`. This is a further registration of roadmap item
F-1113 under rule 13; its parent is
[ADR 0966](0966-f1113-registration-solid-model-data-conditions-and-set-kinds-from-the-checks.md), whose checks it runs
again.

Size (agent): done; 0; 0; 0; 110000

## The item and the lead's decision

The acceptance of F-1113 (read from `docs/roadmap.json` by a script; 976 items at a374ea6c), unchanged and equal to the
text ADR 0966 quotes:

> Every limit not stated here is registered in the ADR before the run. As group 4 for the model-data tables of ADR 0866 and the material tables, with the set kind each attaches to; the shell sections of F-1040 enter the registry in that item's merge or after it, not here. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Its gap on main: "every check of ADR 0966 met and 6 of 6 mutations caught, but Z5's limit was amended before the code
(13 attachments, not 14), and the registered rule makes any amendment partial; a registration under F-1113 (rule 13) that
runs ADR 0966's checks, Z5 at 13, unamended closes it."

The lead's decision of 2026-11-30 (in the brief): ADR 0966's checks are run again on main, with Z5 registered from the
start at 13 attachments (addendum A's form), the other checks and the mutations M1 to M6 as ADR 0966 registered them,
limits unchanged, no code or data change and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528,
on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). ADR 0966's clauses are
kept: **c1** each feature of the group in the registry with switch, attachment, requirements and conflicts from the
checks the code makes today, cited by file and function; **c2** on at least two seeded cases per condition, the registry's
rule fires exactly where the existing check refuses; **c3** the solid case files of the repository: each feature at its
default in at least one, every file accepted and no violation raised; **c4** turning each feature on and off leaves the
case text byte-equal; **c5** the tables refused together are conflicts; **c6** the set kind each attachment takes is the
kind the code looks the name up as; **c7** the shell sections of F-1040 are not entered; **c8** defaults keep their bits,
`baseline_hashes.rs` and the case and mesh hash tables pass unedited. Scope that ADR 0966 names as not covered is not
this work's.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full. ADR 0966 in full (the clauses c1 to c8, D1 to D6, the checks
Z1 to Z5, N1m, DE1 to DE4 and B1, the mutations M1 to M6, the decision rule, addendum A, Addendum 1 and the answers of
2026-11-30). ADR 0955 in full, for the form of a re-run. In the test file on main
`crates/rcfd-api/tests/feature_registry_f1113.rs` (974 lines): its header, the names and lines of its tests and of
their one assertion each, and the body of `z5_attachments_take_the_set_kind_the_code_looks_up` (lines 834 to 857, whose
assertion already holds the limit 13). In `crates/rcfd-api/rules/feature_registry.json` the lines of the mutation sites
(170 to 179 and 614) and in `crates/rcfd-api/src/features.rs` line 447 (the merge of `conditions_f1113`). The first line
of the committed patch `crates/rcfd-api/tests/feature_registry_f1113.mutation.patch`. ADR 0966's mutation script
`E:/projects/cfd/w49i-work/f1113-registry-solid-model-data-scratch/mutate.py` (read only), whose six line edits are the
ones run here; its M5 selector is the corrected one (the attachment's line, 614 on main). The row "Bit-identity of
default output" of [the tolerance table](../process/tolerances.md).

Three commands were run before this text, none a registered check: `git apply --check` of the committed patch on
a374ea6c (it applies); `git fetch` and `git log -1 origin/main` (a374ea6c, equal to the head); and `git diff --stat
b410f52b HEAD` over `crates/rcfd-api/src`, `crates/rcfd-api/rules`, `crates/rcfd-api/tests` and `crates/rcfd-fem/src`,
which shows only F-1113's own four files (the data file 11 lines added, `features.rs` 2, the test file and its patch)
since ADR 0966's base. So `solid_case.rs` and `builders.rs` are as ADR 0966 read them, and its numbers are the estimates.

No arithmetic beyond the margins (limit over ADR 0966's measured number). No published source is needed (ADR 0966: the
registry is data about the code's own keys and checks, compared with the code's own output). No vendor document was read
or used (rule 4).

## Design

No design of its own. The design is ADR 0966 D1 to D6; the code is the library, the data file and the test file on main,
none changed. No new test is written: every clause has a test on main (the table below gives the assertion of each), and
the limit of Z5 that addendum A corrected to 13 attachments is the limit the test on main asserts (line 851:
`res.len() == 13 && equal == 13`), registered here from the start.

The model of every check is the data file at a374ea6c read by `FeatureRegistry::builtin`, against seeded solid case
texts on a 1 by 1 by 1 box (Z2, Z5, N1m), the 38 solid case files of the repository found by ADR 0965 D5's search (Z3a,
Z3c, Z4), and the existing tests named (DE1 to DE4, B1).

## Checks

The registered run, each command once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-api --release --test feature_registry_f1113 -- --test-threads=1 --nocapture` (Z1, Z2, Z3a, Z3c,
   Z4, Z5, N1m);
2. `cargo test -p rcfd-api --release --test feature_registry_f1108 -- --test-threads=1` (DE1);
3. `cargo test -p rcfd-api --release --test feature_registry_f1109 --test feature_registry_f1109_restore --test feature_registry_f1110 --test feature_registry_f1112 -- --test-threads=1`
   (DE4);
4. `cargo test -p rcfd-api --release --lib` (DE2);
5. `cargo test -p rcfd-api --release --test case_hashes_w48u --test w48v_case_hashes --test case_schema_page` (Z3b, DE3);
6. `cargo test -p rcfd-api --release --test baseline_hashes` (B1).

Every limit is ADR 0966's (with addendum A's for Z5), unchanged. Estimates are ADR 0966's measured numbers; every limit
is exact, so each margin is 1. The line is that of the test's one assertion.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| Z1 | c1, c5, c7 | the 13 features of group F-1113 in the built-in registry, each with a switch and a `checked_by`, none a shell section; `conditions_f1113` holds exactly the 9 ids of ADR 0966 D2, each enforced by a function of `solid_case.rs`; 0 schema and reference problems (`z1_group_entries_and_conditions`, line 353) | 13 features, 9 conditions, 0 problems | ADR 0966 Z1: the acceptance (c1, c5, c7) | 13, 9, 0 | 1 | code verification |
| Z2 | c1, c2, c5 | the 23 seeds of ADR 0966 D5: the registry's rule fires exactly when `parse_toml_in` returns the seed's diagnostic (`z2_registry_fires_exactly_where_the_check_refuses`, line 375) | 23 of 23 seeds agree, every condition with at least 2 seeds | ADR 0966 Z2: the acceptance (c2) | 23 of 23 | 1 | code verification |
| Z3a | c3 | for each group feature, the solid files in which it is at its default (`z3_features_at_their_default_in_the_solid_files`, line 455) | at least 1 file for each of the 13 features | ADR 0966 Z3a: the acceptance (c3) | 13 of 13 | 1 | unchanged default output |
| Z3c | c3 | every solid file accepted by `parse_toml_in` and no violation of the group's conditions (`z3c_solid_files_accepted_and_no_violation`, line 508) | at least 38 files, all accepted, 0 violations | ADR 0966 Z3c: the acceptance (c3) | 38, 38, 0 | 1 | unchanged default output |
| Z3b | c3, c8 | `case_hashes_w48u` and `w48v_case_hashes` unedited (run 5); the diff of `solid_case.rs` against b410f52b empty (`git diff --stat`) | pass; empty diff | ADR 0966 Z3b: the acceptance (c3, c8); rule 3 | pass; empty | 1 | unchanged default output |
| Z4 | c4 | the on-and-off round trip of ADR 0966 D4 on every solid file and every group feature (`z4_on_and_off_restores_the_case_text`, line 625) | 0 failures, at least 1 round trip per feature | ADR 0966 Z4: the acceptance (c4) | 0 failures, 489 round trips | 1 | code verification |
| Z5 | c6 | the 32 builds of ADR 0966 D6; for each of the 13 attachments the kinds the code names equal its registered kinds (`z5_attachments_take_the_set_kind_the_code_looks_up`, line 857) | 32 of 32 builds as stated, 13 of 13 attachments equal | ADR 0966 Z5 as corrected by its addendum A: the acceptance (c6) | 32, 13 | 1 | code verification |
| N1m | c1, c2, c4, c6 | the eight negative controls (a) to (h) of ADR 0966 (`n1_wrong_inputs_are_refused`, line 973) | 8 of 8 as stated | ADR 0966 N1m: rule 16 | 8 of 8 | 1 | code verification |
| DE1 | c1, c8 | `feature_registry_f1108` unedited: A1, A2, A3b, A4, A5, N1 on the extended registry, A3 its ignored record (run 2) | 6 passed, 0 failed | ADR 0966 DE1: ADR 0955's limits; the item's note | 6 passed | 1 | code verification |
| DE4 | c1, c8 | `feature_registry_f1109` (3), `feature_registry_f1109_restore` (2), `feature_registry_f1110` (6), `feature_registry_f1112` (6) unedited (run 3) | 17 passed, 0 failed | ADR 0966 DE4: ADRs 0960, 0963 and 0965's limits | 17 passed | 1 | code verification |
| DE2 | c8 | `cargo test -p rcfd-api --release --lib` (run 4) | 0 failed | ADR 0966 DE2: rule 7 | 0 failed (160 passed) | 1 | unchanged default output |
| DE3 | c8 | `case_schema_page` unedited (run 5) | pass | ADR 0966 DE3: rule 3 | pass | 1 | unchanged default output |
| B1 | c8 | `baseline_hashes` unedited (run 6) | pass | ADR 0966 B1: rule 3; the acceptance (c8); the tolerance table, row "Bit-identity of default output" | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7 and the brief, each once: before the registered run `python scripts/fmt_check.py rcfd-api` and
`cargo clippy -p rcfd-api --all-targets -- -D warnings` (no crate is touched by this work; `rcfd-api` is the crate whose
tests run); after the addendum `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py
check --start 1141 docs/roadmap/proposals/0967-F-1113.json` and `python scripts/process_report.py --check`.

**Defaults (rule 3).** No library, data, test, golden, schema, CLI help, tools list, case hash table or
`baseline_hashes.rs` is touched; the only files of this work are this ADR and its proposal file. Z3b, DE2, DE3 and B1
check the bits.

## Negative controls and planned mutations (rule 16)

N1m holds the negative controls. The mutations are ADR 0966's M1 to M6, the same line edits (its `mutate.py`, copied to
this work's scratch folder unchanged), each run once on a `git archive` copy of this branch's head (made a git repository
of its own) in the scratch folder, with `--target-dir target/mutation`; before each run `git diff --stat` must show one
file changed, after it the copy is restored and shown clean; each runs the whole of `feature_registry_f1113` with
`--test-threads=1 --nocapture`.

| Id | Mutation (file, line at a374ea6c) | Expected to be caught by |
|---|---|---|
| M1 | the data file: `ld_rotating` loses its clause not G(buckling) (`feature_registry.json` line 171), applied as the committed patch with `git apply` | Z2 (the gate seed: load, buckling, rotating) |
| M2 | `FeatureRegistry::parse` does not merge `conditions_f1113` (`features.rs` line 447 emptied) | Z1, Z2 |
| M3 | the data file: `vm_time_stepping` requires G(fatigue) instead of G(time_stepping) (line 175) | Z2 (the holding seed with time_stepping) |
| M4 | the data file: `mm_hex20` with `mesh.element` eq tet10 instead of ne hex8 (line 179) | Z2 (the violating seed on tet4) |
| M5 | the data file: the kinds of `constraints.{name}.set` turned to `surface_set` (line 614) | Z5 |
| M6 | the data file: `hy_bbar` counts materials whose `formulation` is full instead of bbar (line 174) | Z2 (the violating seed) |

The committed mutation is ADR 0966's M1 patch `crates/rcfd-api/tests/feature_registry_f1113.mutation.patch`, reused as
it applies on a374ea6c; no new patch is committed. Its `# expect-fail:` command (`cargo test -p rcfd-api --release
--target-dir target/mutation --test feature_registry_f1113 -- z2_registry_fires_exactly_where_the_check_refuses`) names
a test that exists and runs.

A mutation that does not compile, or a run that fails for lack of disk space, is not a run and is reported as not run.

## Decision rule

Done for F-1113 if every clause holds in its registered run with no amendment (Z1, Z2, Z3a, Z3b, Z3c, Z4, Z5, N1m, DE1
to DE4 and B1 all met in runs 1 to 6), the defaults are bit-identical (Z3b, DE2, DE3, B1, no golden or table touched) and
each mutation M1 to M6 is caught by a registered check; partial otherwise. A mutation not run or not caught makes the item
partial. A check that misses is recorded as a miss with its number and cause and is not run again.

## What is not covered

Everything ADR 0966 names as not covered: the refusals of `build` that need the mesh beyond the set look-ups, the checks
no condition states (the split Campbell exception, the polar inner radius, the case's requirement of a material, the
creep activation's temperature), refusals on a feature's own keys only, elastic_material read as off without `kind`
(left to F-1116 by the answers of 2026-11-30), and the shell sections of F-1040.

## Open questions for the maintainer

None of scope at registration. Any that the run raises go in the addendum.
