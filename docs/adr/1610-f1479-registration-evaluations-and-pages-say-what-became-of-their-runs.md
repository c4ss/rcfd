# ADR 1610: F-1479 registration: evaluations of a study and exported pages say what became of the runs behind their values

Status: **REGISTERED 2026-12-27, written before any code of F-1479 and before any run of its checks.** Results go in addenda at the end; nothing
above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md` version 10, for the brief
`docs/adr/briefs/f1479-study-run-state.md`. Branch `f1479-study-run-state`, base 46b761a97. It carries on
[ADR 1595](1595-f1456-registration-every-value-of-a-run-says-its-state.md), which left these two places out.

Size (agent): done; 0; 0; 1; 600000

## What was read

`design.rs`, `value_state.rs` and `view.rs` of `rcfd-workspace`; `tools.rs`, `store.rs`, `study_ledger.rs`, `tool_ledger.rs`, `ledger.rs` and `opmap.rs` of the
design tools; the dispatch of `rcfd-mcp`; the tests and mutation patches that touch them. What they fix in advance:

- `design_tools_ledger_f1302` compares ledger lines byte for byte, `design_build_parameter_f1292` compares stored lines and the points of a map,
  `design_journal_f274` the keys of the journal lines. So a run id can go neither into `evaluations.jsonl`, `map.json`, the ledger or the journal, nor into the rows
  of an answer that these tests compare.
- No stored evaluation says which run it came from. `design_run_study` lists the runs it made, and that list is gone after the call.

## Design

**D1, the link.** In project mode each evaluation of a study at a condition, and each point of a map, writes one line to `.rcfd/evaluation_runs.jsonl` when it
is evaluated, before the study's store or the map's table holds it: the folder, the study's signature, the parameters (for a map the point's settings), the condition,
a hash of what was found (status, iterations, metrics), and the run, null when no run was made. When a map begins, one line says so, and
the earlier lines of its folder no longer count. The reader takes the newest line that is equal in all of these. So a stored evaluation without a line,
one whose line is lost, one given by `design_record` and one that was changed by hand all have no run. Nothing else on the disk changes.

**D2, the answers.** Two members are added to the answer and nothing else in it changes:

- `value_runs`: one row for each evaluation at a condition whose values the answer has: `index` (of the study's record or the ledger's entry) or
  `point`, `condition`, `run` and `state`. `state` is that of `value_state.rs`, worked out by the same function; without a run it is `not_known`, and `run` is null.
- `value_states`: the records of `value_state.rs` by run id, whole, for at most 5 runs and while the answer stays under 39500 bytes, the two limits
  of that record. Otherwise it is left out, because each row has the state.

Without a project no evaluation has a run that is kept, and the answers stay as they are.

**D3, where.**

| Tool | Rows for |
|---|---|
| `design_run_study`, `design_list_study` | the best record |
| `design_evaluate`, `design_get_metrics` | the record |
| `design_compare_variants` | each record compared |
| `design_run_operating_map`, `design_get_metrics` with `map_dir` | each point |
| `design_ledger_query` | each entry of the tier `cfd` in `entries`, `best` and its `trace` |
| `design_ledger_rerun_check` | the recorded entry, when it is of the tier `cfd` |

The others return no value of a run: `design_create_study`, `design_create_variant` and `design_propose` give definitions and candidates;
`design_record`, `design_ledger_append` give back what the caller said; `design_ledger_export` writes a file and answers with a count; `design_uq` and `design_sobol` evaluate the
reduced-order model, which makes no run. `history` of a ledger query lists values of a parameter, not of a run.

**D4, the page of `export_view`.** Under a panel, for each run whose files the panel shows, one short line when the state is not `own_rule_met`, in the words of the
Studio's windows (the second amendment of that record); a panel of several runs names the case and the step before it, as its table does. In the panel's folded provenance, for every run:
the sentence of the engine and the record; for a panel of a stored field with `field_drift`. The answer of `export_view` is unchanged.

**D5, the list.** `v5_a_tool_that_is_in_no_list_fails` holds these tools as "an evaluation of a study" and "a picture written to a file". The
acceptance asks that it no longer does. They go to a third list, of the tools whose answers the new test checks.

**D6, open pull requests.** 1443 makes a run that ran away end as `diverged` with no metrics; `ran_away` holds before and after, because the state is read from the
finish event. So the tests ask for the state and not for `ok`. 1450 changes the signature of a study: a link follows the signature it was
written with. 1446 is not touched.

## Checks

The runs are made by the real runner. Bad states: `ran_away` the channel of ADR 1415 with `linear_upwind` for the turbulence; `stopped_early` a cavity with the study's step limit;
`own_rule_not_met` a cavity at its iteration limit; `running` a run whose status says so; `not_known` a run without `metrics.json`. Good: a cavity that meets its targets.

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| E1 | each tool of D3 on evaluations of all six states: the run named is the one tagged with that evaluation, and its state | 0 wrong | acceptance | 0 | exact | code verification |
| E2 | the records of `value_states` against `run_status` of the same runs | equal | acceptance (same function) | equal | exact | code verification |
| E3 | the page: a panel of each kind that shows a run (`run`, `table`, `plot`, `field`, `picture`, `monitor`) on runs of the six states, one of them really running | the state in each, a visible line only when it is not `own_rule_met` | acceptance | as stated | exact | code verification |
| E4 | evaluations without a link: the file of links removed (a store of before), a line of it cut, `design_record`, a base case outside the project | `not_known`, `run` null | the lead's order | as stated | exact | code verification (negative control) |
| E5 | each answer of D3 without the two members, against the same method of the service without the project | equal | acceptance (only additive) | equal | exact | unchanged default output |
| E6 | a map run again in the same folder with other results | the new runs | D1 | as stated | exact | code verification |
| E7 | the list of tools: `export_view` and the tools of D3 are not in the list of those without the record | none | acceptance | none | exact | code verification |
| E8 | the size of the tool list | at most 99200 bytes | ADR 1599 | unchanged | exact | unchanged default output |
| E9 | the existing tests of `rcfd-mcp` and `rcfd-workspace`, unedited but for the list of D5 and the golden below | pass | rule 3 | pass | exact | unchanged default output |

Planted faults: **MA** the link names the first run of the call instead of the evaluation's own (E1); **MB** the page leaves the line out (E3). Both are committed as patches.

## A golden that the maintainer has to look at

`design_journal_f274.tsv` holds, for Windows, hashes of the replies of the design tools. Replies 03 to 07, 09 and 10 get the two members, so these 7
hashes change; the hashes of the 10 design files must not. The file is not edited here. On Linux the test compares the names only.

## Decision

Done when E1 to E9 are met and both faults are caught, once the golden is approved. A miss is recorded with its number.

## Not covered

Whether a value is right. Studies that ran before this change, and those of the command line (`rcfd study`), have no links. A study folder that is moved loses them.
The ledger's exported table and the files of a study do not have the state.

## Amendment 1 (2026-12-27, with the code written and before any run)

1. **E1.** `design_run_study` and `design_list_study` give the values of the best record alone, and a study without a usable candidate has none. So
   their answers have rows only for the states that a usable evaluation can have; the other tools are checked on all six. An answer without any evaluation
   gets neither member.
2. **E1, the state `running`.** An evaluation is stored when its run has ended, so a stored one is `running` only when the status of its run says so. The test
   writes that status. The page is checked on a run that really computes.
3. **E1 for a map** covers four states (`own_rule_met`, `own_rule_not_met`, `stopped_early`, `ran_away`): the way from a run to its state is the same code as for a study.
4. **E5 for a map** compares the points with `map.json`, because the service without the project would compute the map anew.
5. **The record on the page** is the JSON of the record in the folded provenance; a panel of more than 5 runs has the state alone there.

## Addendum 1 (2026-12-27): results

Runs of GitHub Actions, all of commit 081c5d0bb: 52078968935 (Linux, 43 selected test files, 169 tests, none failed), 52078991258 (the checks of pull request 1463 on
Windows, not at their end when this was written), 52083703536 and 52086250407 (Windows, the replies of main and of this change side by side).

| Check | Limit | Result | |
|---|---|---|---|
| E1 | 0 wrong | 0 wrong for studies, ledger and maps, on Linux; for studies and ledger on Windows too | met |
| E2 | equal | equal | met |
| E3 | as stated | the page of six states and the table, one run computing | met on Linux; Windows not read yet |
| E4 | `not_known`, `run` null | as stated in all four cases, on both | met |
| E5 | equal | equal; and on Windows six replies of a real session differ from main's in the two members alone | met |
| E6 | the new runs | the new runs, also with the same results in the same folder | met on Linux; Windows not read yet |
| E7 | none | none | met |
| E8 | 99200 bytes | the size test passes unedited | met |
| E9 | pass | on Linux the 41 selected existing test files of the two crates and the unit tests pass; on Windows, in the one of two shards that has ended, `design_journal_f274::b_the_bytes_of_main` fails | **missed**, see below |
| MA, MB | caught | not read yet: their shards still run | open |

**E9, the golden.** Two statements of the section "A golden that the maintainer has to look at" were wrong.

1. Six replies change, not seven: 03, 04, 05, 07, 09 and 10. The study of reply 06 has no usable record, so its answer gets neither member. The other 42 of the 48 items are
   equal byte for byte.
2. New hashes alone cannot be recorded. The test replaces run ids in texts but not in the names of members, and `value_states` is by run id: without an edit of the test
   the six replies had other hashes in the second recording than in the first.

Two ways were tried on Windows, neither is in this change:

| Way | Edit | Result |
|---|---|---|
| A | the test takes `value_runs` and `value_states` out of a reply before it is compared: 6 lines added, 1 removed; the golden stays | the golden holds unchanged, all 9 tests of the file pass |
| B | the test replaces run ids in the names of members too: 1 line; and six new hashes in the golden | three recordings are equal |

**A fault of my own script.** The first of the two comparison runs ended red because the script cut the recorded texts at line ends, and some have several lines. The recordings
were complete; the second run has the repaired script. No limit was changed.

Size (actual): partial; 0; 0; 2; not measured

**Decision.** Not done yet: MA and MB have to be read, and both edits below need the maintainer. By the registered rule it is partial until then.

## Open questions for the maintainer

1. May `design_journal_f274.rs` leave the two new members out of the comparison (way A)? Recommended: yes. Every other member stays compared with main, and the golden is not
   recorded again. The other choice is way B.
2. May the lists in `value_state_f1456.rs` no longer name these nine tools as tools without the record (17 lines added, 12 removed)? The acceptance asks for it. Recommended: yes.

## For the lead: roadmap entries

> F-1479: partial, ADR 1610, 2026-12-27: eight design tools and the page of export_view say what became of the run behind each value, with the engine function of ADR 1595; all registered checks but one are met on Linux, and the edits of two existing tests wait for the maintainer.

> Gap of F-1479: the two planted faults and the rest of the Windows checks are not read yet, and the edits of design_journal_f274.rs and value_state_f1456.rs need the maintainer's yes.

## Addendum 2 (2026-12-27): the maintainer's answers and the rest of the results

The maintainer said yes to both open questions of addendum 1 on 2026-12-27, 10:28 UTC.

1. Way A is applied to `design_journal_f274.rs` as it was proposed, in commit 245a4c20b. The golden `design_journal_f274.tsv` is unchanged.
2. The lists in `value_state_f1456.rs` stay as they are in this change since commit 081c5d0bb.

Read since addendum 1, all in run 52078991258 (Windows, commit 081c5d0bb, before way A):

| Check | Limit | Result | |
|---|---|---|---|
| E3 | as stated | `e3_the_exported_page_says_what_became_of_each_run` passes in test shard 1 | met on Windows too |
| E6 | the new runs | `e1_e6_a_map_says_what_became_of_each_run` passes in test shard 1 | met on Windows too |
| E9 | pass | test shard 1: 0 of 2111 fail; test shard 2: 1 of 2110 fails, the golden test that way A answers. With way A all 9 tests of that file passed on Windows, in run 52086250407 | met, except that the whole set has not run with way A yet |
| MA | caught | `e1_the_design_tools_say_what_became_of_each_run` fails with the fault: a run that met its rule has no record | caught |
| MB | caught | `e3_the_exported_page_says_what_became_of_each_run` fails with the fault: the page has no line for the run | caught |

One of the eight mutation shards, number 7, had not ended when this was written. It does not hold MA or MB, which are both in shard 8.

Size (actual): done; 0; 0; 2; not measured

**Decision.** Done, on one condition: the checks of pull request 1463 pass on the commit that holds way A. If one fails because of this change, F-1479 stays partial.

## For the lead: roadmap entries

> F-1479: done, ADR 1610, 2026-12-27, on condition that the checks of pull request 1463 pass with the approved edit of design_journal_f274.rs: eight design tools and the page of export_view say what became of the run behind each value, with the engine function of ADR 1595; all registered checks are met and both planted faults are caught.
