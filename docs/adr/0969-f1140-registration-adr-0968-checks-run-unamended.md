# ADR 0969: F-1140 registration: ADR 0968's checks of the per-patch refusals in the feature registry run again on main, with Y2a over 37 conditions from the start and no amendment

Status: **REGISTERED 2026-12-01, written before any code of F-1140 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the estimates below are ADR 0968's measured numbers from its Addendum 1, not measured again. Results go in
the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1140-per-patch-unamended.md` ([the brief](briefs/f1140-per-patch-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1140-per-patch-unamended`,
at the brief's commit f5555604 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1140-per-patch-unamended-scratch`. This is a further registration of roadmap item F-1140
under rule 13; its parent is
[ADR 0968](0968-f1140-registration-per-patch-refusals-of-the-group-1-checks-in-the-registry.md), whose checks it runs
again.

Size (agent): done; 0; 0; 0; 70000

## The item and the lead's decision

The acceptance of F-1140 (read from `docs/roadmap.json` by a script; 976 items at f5555604), unchanged and equal to the
text ADR 0968 quotes:

> Every limit not stated here is registered in the ADR before the run. The per-patch refusals of the group 1 checking functions that ADR 0956 left uncovered and ADR 0963 question 1 handed on are in the registry, each taken from the check the code makes today and cited by file and function; on at least two seeded cases per condition the registry's rule fires exactly where the existing check refuses; refusals the condition grammar cannot express are listed as not covered. Every existing test, ignored record and committed patch stays unedited. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Its gap on main: "The seeded agreement of the per-patch conditions passed only after an amendment (ADR 0968: Y2 missed
on a seed of bp_co_mach that the schema refuses; Y2a 74 of 74 on the other 37 conditions). A registered run of that check
with no amendment is missing."

The lead's decision of 2026-11-30 (in the brief, and question 2 option (a) of ADR 0968's answers): ADR 0968's checks are
run again on main, with Y2a in amendment 1's form registered from the start (Y2 stays ADR 0968's ignored record
`y2_registry_fires_exactly_where_the_check_refuses_known_miss` and is not run), the other checks and the mutations M1 to
M6 as ADR 0968 registered them, limits unchanged, no code or data change and no amendment, as ADRs 0855, 0856 and 0874
did for F-683, F-633 and F-528, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option
always). ADR 0968's clauses are kept: **c1** the per-patch refusals are in the registry, each taken from today's check
and cited by file and function; **c2** on at least two seeded cases per condition the registry's rule fires exactly where
the existing check refuses; **c3** refusals the grammar cannot express are listed as not covered; **c4** every existing
test, ignored record and committed patch stays unedited; **c5** defaults keep their bits, `baseline_hashes.rs` and the
case and mesh hash tables pass unedited. Scope that ADR 0968 names as not covered (with `bp_co_mach`, moved there by its
amendment 1) is not this work's.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full. ADR 0968 in full (clauses, D1 to D4, the checks Y1, Y2, Y3,
NC, N1p, DE1 to DE4, H1, B1 and P1, the mutations M1 to M6, the decision rule, "Not covered", amendment 1, Addendum 1 and
the answers of 2026-11-30). ADR 0967 in full, for the form of a re-run. In the test file on main
`crates/rcfd-api/tests/feature_registry_f1140.rs` (759 lines): its header, the names and lines of its tests and the one
assertion of each, and the bodies of `y1_conditions_listed_merged_and_cited` (lines 544 to 591, limit 38, 38, 0),
`y2a_registry_fires_on_the_seeds_the_schema_holds` (lines 617 to 637, limit 74 of 74 over 37 conditions, `bp_co_mach`
filtered out) and the ends of `y3_role_predicates_agree_with_turb_role` (limit 900 of 900) and `n1_wrong_inputs_are_refused`
(limit 4 of 4). In `crates/rcfd-api/rules/feature_registry.json` the lines of the mutation sites (8, 10, 34, 37, 41) and in
`crates/rcfd-api/src/features.rs` line 449 (the merge of `conditions_f1140`). The first line of the committed patch
`crates/rcfd-api/tests/feature_registry_f1140.mutation.patch`. ADR 0968's mutation script
`E:/projects/cfd/w49i-work/f1140-registry-per-patch-refusals-scratch/mutate.py` and its driver `runmut.sh` (read only),
whose six line edits are the ones run here. The row "Bit-identity of default output" of
[the tolerance table](../process/tolerances.md).

Commands run before this text, none a registered check: `git fetch` and `git log -1 origin/main` (f5555604, equal to the
head); `git apply --check` of the committed patch on f5555604 (it applies); `git diff --stat 648874c9 HEAD -- crates`,
which shows only F-1140's own four files (the data file, `features.rs`, the test file and its patch) since ADR 0968's
base, and `git diff --stat 433ac4dd HEAD -- crates`, which shows only the patch. So the checking functions (`turb.rs`,
`comp.rs`, `vd.rs`, `vof.rs`, `electric.rs`, `radiation.rs`, `bc_cat.rs`) are as ADR 0968 read them, and its numbers are
the estimates.

No arithmetic beyond the margins (limit over ADR 0968's measured number). No published source is needed (ADR 0968: the
registry is data about the code's own keys and checks, compared with the code's own output). No vendor document was read
or used (rule 4).

## Design

No design of its own. The design is ADR 0968 D1 to D4 with its amendment 1; the code is the library, the data file and
the test file on main, none changed. No new test is written: every clause has a test on main (the table below gives the
assertion of each), and Y2a, which amendment 1 of ADR 0968 added, is registered here from the start with its limit 74 of
74 over 37 conditions, the limit its assertion holds (line 630: `agree == total && total == 74 && per.len() == 37`).

The model of every check is the data file at f5555604 read by `FeatureRegistry::builtin`, against the seeded settings
and `Case`s of ADR 0968 D4 (Y2a, N1p), the 900 boundary entries of D4 (Y3), and the existing tests named (DE1 to DE4,
H1, B1).

## Checks

The registered run, each command once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-api --release --test feature_registry_f1140 -- --test-threads=1 --nocapture` (Y1, Y2a, Y3, N1p;
   the ignored record of Y2 is not run);
2. `cargo test -p rcfd-api --release --test feature_registry_f1108 -- --test-threads=1` (DE1);
3. `cargo test -p rcfd-api --release --test feature_registry_f1109 --test feature_registry_f1109_restore -- --test-threads=1`
   (DE2);
4. `cargo test -p rcfd-api --release --test feature_registry_f1110 --test feature_registry_f1112 --test feature_registry_f1113 -- --test-threads=1`
   (DE3);
5. `cargo test -p rcfd-api --release --lib` (DE4);
6. `cargo test -p rcfd-api --release --test case_hashes_w48u --test w48v_case_hashes --test case_schema_page` (H1);
7. `cargo test -p rcfd-api --release --test baseline_hashes` (B1);
8. P1's commands: `git apply --check` of each of the seven `feature_registry_f11*.mutation.patch` files, and `git diff
   --stat 648874c9 -- crates/rcfd-api/tests`.

Every limit is ADR 0968's (with amendment 1's for Y2a), unchanged. Estimates are ADR 0968's measured numbers; every limit
is exact, so each margin is 1. The line is that of the test's one assertion.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| Y1 | c1 | `conditions_f1140` holds exactly the 38 ids of ADR 0968 D2, each merged into `boundary_conditions`, each with `enforced_by` a cited function; 0 schema and reference problems (`y1_conditions_listed_merged_and_cited`, line 590) | 38 ids, 38 merged, 0 problems | ADR 0968 Y1: the acceptance (c1) | 38, 38, 0 | 1 | code verification |
| Y2a | c1, c2 | for each of the 37 conditions other than `bp_co_mach` two seeds, one violating and one holding; the registry's rule fires exactly when the enforcing function returns the condition's diagnostic (`y2a_registry_fires_on_the_seeds_the_schema_holds`, line 636) | 74 of 74 seeds agree, 2 per condition, 37 conditions | ADR 0968 amendment 1 (Y2a): the acceptance (c2) | 74 of 74 | 1 | code verification |
| Y3 | c1, c2 | the role predicates WALL and INLET read from the registry against `turb::role` on 900 entries (`y3_role_predicates_agree_with_turb_role`, line 702) | 900 of 900 agree on both predicates | ADR 0968 Y3: the acceptance (c1) | 900 of 900 | 1 | code verification |
| NC | c3 | ADR 0968's "Not covered" with `bp_co_mach` added by its amendment 1 lists every refusal site of its listing that no condition checks; the code it lists is unchanged since 648874c9 (`git diff --stat` above; read by the lead at the merge) | every site a row of D2 checked by Y2a or an item of "Not covered" | ADR 0968 NC: the acceptance (c3) | all | 1 | code verification |
| N1p | c1, c2 | the four negative controls (a) to (d) of ADR 0968 (`n1_wrong_inputs_are_refused`, line 758) | 4 of 4 refused as stated | ADR 0968 N1p: rule 16 | 4 of 4 | 1 | code verification |
| DE1 | c4, c5 | `feature_registry_f1108` unedited (run 2) | 6 passed, 0 failed, 1 ignored (its record) | ADR 0968 DE1: ADR 0955's limits | 6 passed | 1 | code verification |
| DE2 | c4, c5 | `feature_registry_f1109` and `feature_registry_f1109_restore` unedited (run 3) | 5 passed, 0 failed, 2 ignored (its known-miss records) | ADR 0968 DE2: ADR 0960's limits | 5 passed | 1 | code verification |
| DE3 | c4, c5 | `feature_registry_f1110`, `feature_registry_f1112` and `feature_registry_f1113` unedited (run 4) | 19 passed, 0 failed | ADR 0968 DE3: the limits of ADRs 0963, 0965 and 0967 | 19 passed | 1 | code verification |
| DE4 | c5 | `cargo test -p rcfd-api --release --lib` (run 5) | 0 failed | ADR 0968 DE4: rule 7 | 0 failed (160 passed) | 1 | unchanged default output |
| H1 | c5 | `case_hashes_w48u`, `w48v_case_hashes` and `case_schema_page` unedited (run 6) | 0 failed | ADR 0968 H1: rule 3; the acceptance (c5) | 0 failed | 1 | unchanged default output |
| B1 | c5 | `baseline_hashes` unedited (run 7) | 0 failed | ADR 0968 B1: rule 3; the acceptance (c5); the tolerance table, row "Bit-identity of default output" | 0 failed | 1 | unchanged default output |
| P1 | c4 | `git apply --check` of the seven feature registry patches, and `git diff --stat 648874c9 -- crates/rcfd-api/tests` naming only F-1140's two files (run 8) | 7 of 7 apply; 2 files, both F-1140's | ADR 0968 P1: the acceptance (c4); rule 2 | 7 of 7; 2 | 1 | code verification |

No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7 and the brief, each once: before the registered run `python scripts/fmt_check.py rcfd-api` and
`cargo clippy -p rcfd-api --all-targets -- -D warnings` (no crate is touched by this work; `rcfd-api` is the crate whose
tests run); after the addendum `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py
check --start 1141 docs/roadmap/proposals/0969-F-1140.json` and `python scripts/process_report.py --check`.

**Defaults (rule 3).** No library, data, test, golden, schema, CLI help, tools list, case hash table or
`baseline_hashes.rs` is touched; the only files of this work are this ADR and its proposal file. DE4, H1 and B1 check the
bits.

## Negative controls and planned mutations (rule 16)

N1p holds the negative controls. The mutations are ADR 0968's M1 to M6, the same line edits (its `mutate.py`, copied to
this work's scratch folder unchanged), each run once on a `git archive` copy of this branch's head (made a git repository
of its own) in the scratch folder, with `--target-dir target/mutation`; before each run `git diff --stat` must show one
file changed, after it the copy is restored and shown clean; each runs the whole of `feature_registry_f1140` with
`--test-threads=1 --nocapture`.

| Id | Mutation (file, line at f5555604) | Expected to be caught by |
|---|---|---|
| M1 | the data file: `bp_vd_heat_flux` counts `temperature` fixed instead of heat_flux (`feature_registry.json` line 34), applied as the committed patch with `git apply` | Y2a (both `bp_vd_heat_flux` seeds) |
| M2 | `features.rs`: the call that merges `conditions_f1140` removed (line 449 emptied) | Y1, Y2a |
| M3 | the data file: `bp_tu_moving_wall` loses its "not SST" clause (line 10) | Y2a (the holding seed, k_omega_sst) |
| M4 | the data file: `bp_mp_pressure` also allows freestream (line 37) | Y2a (the violating seed, pressure freestream) |
| M5 | the data file: `bp_el_off` loses its "not LP" clause (line 41) | Y2a (the holding seed, a lorentz source of potential solve) |
| M6 | the data file: the WALL predicate of `bp_tu_rsm_wall` loses its WM branch (line 8) | Y3 (auto entries with a wall-motion kind and bc_kind none) |

The committed mutation is ADR 0968's M1 patch `crates/rcfd-api/tests/feature_registry_f1140.mutation.patch`, reused as
it applies on f5555604; no new patch is committed. Its `# expect-fail:` command (`cargo test -p rcfd-api --release
--target-dir target/mutation --test feature_registry_f1140 -- y2a_registry_fires_on_the_seeds_the_schema_holds`) names a
test that exists and runs.

A mutation that does not compile, or a run that fails for lack of disk space, is not a run and is reported as not run.

## Decision rule

Done for F-1140 if every clause holds in its registered run with no amendment (Y1, Y2a, Y3, NC, N1p, DE1 to DE4, H1, B1
and P1 all met in runs 1 to 8), the defaults are bit-identical (DE4, H1, B1, no golden or table touched) and each
mutation M1 to M6 is caught by a registered check; partial otherwise. A mutation not run or not caught makes the item
partial. A check that misses is recorded as a miss with its number and cause and is not run again.

## What is not covered

Everything ADR 0968 names as not covered, with `bp_co_mach` (its violating value is refused by the schema's lower bound
0 of `mach_value`; its entry stays in `conditions_f1140` and Y1 counts it): the refusals the grammar cannot state (the
wave-inlet patch's velocity, the film patches of the gas shear, the `y_plus` report's patch), the blank-only expressions
the code trims, refusals whose violating value the schema cannot hold, refusals on a boundary entry's own keys only,
refusals that need the mesh, and the count requirements on a case without boundary entries (ADR 0968 question 1, answered
with option (a)). Y2, ADR 0968's ignored record, is not run.

## Open questions for the maintainer

None of scope at registration. Any that the run raises go in the addendum.

## Addendum 1: results (2026-12-01)

Commits: registration 0fb32e0b (alone, the first commit of this work); this addendum and the proposal file in the commit
after it. No library, data, test, golden or mutation patch was changed. Each registered run was made once, in the
worktree at 0fb32e0b, with `CARGO_TARGET_DIR` the scratch folder's `target` and `CARGO_BUILD_JOBS=8`.

Before the run, by rule 7: `python scripts/fmt_check.py rcfd-api` exited 0 (325 files in 9 batches, no difference);
`cargo clippy -p rcfd-api --all-targets -- -D warnings` exited 0.

| Id | Limit | Measured | Met |
|---|---|---|---|
| Y1 | 38 ids, 38 merged, 0 problems | 38, 38, 0 | met |
| Y2a | 74 of 74 over 37 conditions | 74 of 74 over 37 conditions | met |
| Y3 | 900 of 900 | 900 of 900 | met |
| NC | every site a row of D2 checked by Y2a or an item of "Not covered" | as ADR 0968 lists them with its amendment 1; the code it lists unchanged since 648874c9 | met |
| N1p | 4 of 4 | 4 of 4: (a) both `bp_vd_heat_flux` seeds differ; (b) "feature 'turbulence' is of group F-1109, not F-1110"; (c) "duplicate id tu_energy"; (d) "unknown key 'colour'" | met |
| DE1 | 6 passed, 0 failed, 1 ignored | 6 passed, 0 failed, 1 ignored | met |
| DE2 | 5 passed, 0 failed, 2 ignored | `feature_registry_f1109` 3 passed, 2 ignored; `feature_registry_f1109_restore` 2 passed | met |
| DE3 | 19 passed, 0 failed | `feature_registry_f1110` 6, `feature_registry_f1112` 6, `feature_registry_f1113` 7 passed, 0 failed | met |
| DE4 | 0 failed | 160 passed, 0 failed, 4 ignored before this work | met |
| H1 | 0 failed | `case_hashes_w48u` 1 passed, `case_schema_page` 2 passed, `w48v_case_hashes` 0 passed (its one test ignored before this work), 0 failed | met |
| B1 | 0 failed | `baseline_hashes` 3 passed, 0 failed, 1 ignored before this work | met |
| P1 | 7 of 7 apply; 2 files, both F-1140's | 7 of 7 apply; the test file and its patch | met |

Run 1 gave 4 passed, 0 failed, 1 ignored (Y2's record, not run).

**Mutations**, on a `git archive` copy of 0fb32e0b made a git repository of its own, `--target-dir target/mutation`, the
whole of `feature_registry_f1140` run for each; `git diff --stat` showed one file changed before each; each compiled; the
copy was clean after the runs and was deleted.

| Id | Caught by |
|---|---|
| M1 | Y2a (72 of 74: both `bp_vd_heat_flux` seeds) and N1p (3 of 4); applied from the committed patch |
| M2 | Y1 (0 merged), Y2a (0 of 74), Y3 (no condition to read, a panic) and N1p (1 of 4) |
| M3 | Y2a (73 of 74: the holding `bp_tu_moving_wall` seed, k_omega_sst) |
| M4 | Y2a (73 of 74: the violating `bp_mp_pressure` seed) |
| M5 | Y2a (73 of 74: the holding `bp_el_off` seed with the lorentz source) |
| M6 | Y3 (891 of 900) |

Six of six caught, each by a registered test that runs. The committed patch is ADR 0968's, unchanged.

After the run: `python scripts/roadmap_proposals.py check --start
1141 docs/roadmap/proposals/0969-F-1140.json` (F-1140 partial to done, gap removed, exit 0) and
`cargo test -p rcfd-cli --release --test docs_site` (2 passed, 0 failed). `python scripts/process_report.py --check`:
one failure, `docs/adr/index.md` not current, a generated file left to the lead (rule 9).

**Deviations.** None. No amendment, no limit changed, no registered run repeated, and no existing test, ignored record,
committed patch, golden or table edited.

**Not run.** Y2, ADR 0968's ignored record, as registered. Nothing registered was left out.

**Size (actual):** done; 0; 0; 0; 75000.

**Decision by the registered rule: done.** Every check (Y1, Y2a, Y3, NC, N1p, DE1 to DE4, H1, B1, P1) met in its
registered run with no amendment, the defaults are bit-identical (DE4, H1, B1, nothing touched) and M1 to M6 were each
caught by a registered check.

### Open questions for the maintainer

None.

### For the lead: roadmap entries

> Status of F-1140: done.

> ADR 0969, 2026-12-01, done: ADR 0968's checks run again on main with Y2a over 37 conditions from the start and no amendment: 38 conditions listed and merged with 0 problems, 74 of 74 seeds agree, the role predicates 900 of 900, 4 of 4 negative controls, existing registry tests, hash tables and baseline_hashes pass, 6 of 6 mutations caught.

## Answers of the maintainer (2026-11-30), written by the lead

No open questions. Merged at f3f61885; F-1140 recorded done.
