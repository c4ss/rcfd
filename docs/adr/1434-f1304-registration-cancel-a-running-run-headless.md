# ADR 1434: F-1304 registration: a cancel ends a running run_headless at the next step

Status: **REGISTERED 2026-12-23, written before any code of F-1304 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1304-cancel-run-headless.md` ([the brief](briefs/f1304-cancel-run-headless.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1304-cancel-run-headless` on 9cc134a4e ("the base", the tip of F-1305, ADR 1416). Scratch folder `E:/projects/cfd/w49i-work/f1304-scratch`.

Size (agent): done; 0; 2; 0; 120000

## The acceptance, by clause

- **a.** A cancel of a running `run_headless` ends the run at the next step, as `stop_file` does.
- **b.** The files already written stay.
- **c.** No answer is sent.
- **d.** An uncancelled `run_headless` gives the same answer and files as before, byte for byte. An answer and a status file hold elapsed times (`elapsed_s`, `wall_s`), which differ between any two runs of one program; they are masked, and nothing else is.

## Where it stands

`run_headless` counts as writing from its start (ADR 1370 D5), so a cancel after its start has no effect and the call answers. The driver (`runctl::drive`) asks before every step whether it shall stop: through the session's stop flag, then the `stop_file`. A run stopped there writes its last restart file, its field store and the result files of `out_dir`, and ends with the state `interrupted`.

Leaving the token open during the run would be wrong. The looks of ADR 1370, 1384 and 1416 in the linear solvers unwind the work in the middle of a step; the driver takes that for a panic of the solver, the run ends as `failed` and the fields are those of half a step.

## Design

- **D1. A third way to end.** The token gets the state *by steps*, entered with `cancel::by_steps()`. In it the looks (`point`, `step`) do nothing. A cancel changes it to *ending*: nothing unwinds, `cancel::asked()` becomes true, and the request gets no answer when its work has ended. `begin_write` leaves *by steps* for *begun*, after which a cancel has no effect; it leaves *ending* as it is and lets the writes go on. Each change is one compare-and-exchange, as before.
- **D2.** `call_tool` calls `by_steps` for `run_headless` instead of `begin_write`. The headless driver of the service asks `cancel::asked()` beside the session's stop flag, so a cancelled run ends where a stopped one ends, with its reason `stop requested`. When the driver has returned the write is begun: a cancel after that has no effect and the call answers.
- **D3.** A cancel during the set-up of the run (mesh, continued fields) ends it before its first step, as a `stop_file` does that is there at the start. The set-up itself is not cut short.
- **D4.** Only the tool `run_headless`. `run.headless` of `rcfd serve` still finishes and answers: S2 of ADR 1370 registers that, and the acceptance names the tool.
- **D5.** `docs/mcp-tools.md` keeps the tool in the list that the test of ADR 1370 D1 compares and names it as an exception, as ADR 1416 did.

D3 and D4 are taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

## Checks

All through `rcfd-mcp`. The case is a laminar cavity, SIMPLEC, with `checkpoint`, `checkpoint_every`, `status_path`, `status_every` 1, `out_dir` and `output.write_interval`; 160 x 160 cells, where one step takes long against the reading of a line.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| H1 | a, c | cancelled after step 20 is in the status file, of 2000 | no answer, one record with `state` running, the next request answered; the status file ends with `finish`, state `interrupted` | the acceptance | met | exact | code verification |
| H2 | a | in H1: the steps the run took after the last one in the status file when the cancel was sent | at most 2: the one that runs, and one that may end between the reading of the file and the arrival of the cancel | the acceptance | 1 | 2 | code verification |
| H3 | a, b | in H1: the files | the same names as those of a run ended by its `stop_file`, for the same number of steps; restart file, snapshots and result files equal in bytes to those of an uncancelled run with `max_steps` set to the steps taken, as far as these do not state a time or the reason of the end | the acceptance | equal | exact | code verification |
| H4 | a | after H1 the session goes on: `run_headless` with `max_steps` 5 | an answer, five more steps | the acceptance (as `stop_file`) | met | exact | code verification |
| H5 | a, b, c | cancelled at once, during the set-up, and with a `stop_file` that is there before the call | no answer against an answer; both 0 steps, the same names, equal bytes as in H3 | D3 | met | exact | code verification |
| H6 | a, b, c | 60 calls of a run of 40 steps on 32 x 32 cells, each cancelled after a delay swept over 0 to 1.3 of its time | each: an answer and a `finish` that is not `interrupted`; or no answer and a `finish`; never `failed`, always the result files; both at least 5 times | D1, D2 | met | exact | code verification |
| U1 | a, c | unit test of the token: by steps a look does not end the work, a cancel is asked for and the work gives no result; after `begin_write` a cancel has no effect; a cancel before `by_steps` ends the work there | met | D1 | met | exact | code verification |
| H7 | d | base against branch, the same paths, uncancelled: 8 calls (steady, transient, turbulent, with and without `out_dir`, `checkpoint`, `status_path`, `stop_file`, `continue_from`), and 2 refusals | replies and files equal in bytes but for the masked times | d | equal | exact | unchanged default output |
| H8 | d | unedited: `cancel_f1281`, `cancel_solid_f1305`, `serve_cancel_f1281`, `relative_root_f1306`, `sv301_mcp_w48z`, `tool_list_f275`, `workflow`, `residual_growth_f1315`, `turbulent_restart_f1314`, `baseline_hashes`; lib tests of `rcfd-core`, `-api`, `-mcp` | pass | rule 3 | pass | exact | unchanged default output |
| Q1 | rule 7 | fmt, clippy `-D warnings` of the crates touched, `docs_site`, every tracked mutation patch applies, the proposal check, `process_report.py --check` | as stated | rule 7 | met | exact | code verification |

H7 is run once, by a script, and stays out of the suite; H1 to H6 run in it. A run that ends before its cancel in H1 is taken again with twice the steps, three times at most, and printed.

**Mutations.** V1, `run_headless` begins its write at the start as before (H1 must fail). V2, the token stays open during the run (H1 or H6 must fail). V3, the driver does not ask (H1 must fail). V2 is committed as `cancel_headless_f1304.mutation.patch`.

**Decision rule.** Done if H1 to H8, U1 and Q1 hold on one commit and all three mutations are caught; else partial.

**Not covered.** How long one step takes: the run ends at the next step, not within a time. The other tools that run a solver (`run`, `run_workflow_task`, the design tools).

## Amendment 1 (2026-12-23, after the first start of H1 to H7, before the corrected run)

No check was reached. The cases themselves were refused: the tests asked for a tolerance of 1e-30, below the smallest the settings take, and the turbulent case of H7 had no `turbulence_length` at its lid. The tests now ask for 1e-14, the smallest allowed, and the case names its length (0.05 m). Limits and code stay. H4 goes on with `continue_from` the restart file of the cancelled run, as a user goes on after a `stop_file`: without it a stopped session starts anew.

## Amendment 2 (2026-12-23, after the first run of H1 to H7, before the corrected run of H5)

H1 to H4, H6 and H7 ran once and met their limits. H5 failed in its set-up: the cancel followed the call at once and reached the server while the call still waited, so no run began and no status file was there to read (ADR 1370: a waiting request is dropped).

- **H5** now waits 100 ms before it cancels, and holds only when the engine's record says `running` and the status file, which is made after the set-up, is not there yet. Else it fails as not carried out. Its limits stay.

## Amendment 3 (2026-12-24, after the second run of H1 to H6, before the corrected run of H6)

H5 met its limits. H6, which had met them in the first run, failed on the same fault of set-up as H5 before: its first delays are nearly zero, and a cancel that comes while the call still waits starts no run, so there is no status file to read.

- **H6** now sets a call aside when it got no answer and its folder is empty: nothing was begun, as ADR 1370 has it. At least 50 of the 60 must have begun, and for these the limits stay as they are.
- V1, V2 and V3 have run by now and H1 caught each. H1 does not change, so they do not run again.
- To see that the tests do not depend on the instant any more, the file runs five times on the final commit; every run counts.

## Addendum 1: results (2026-12-24)

Library code 1283aded8; the commits after it hold the mutation patch, the test and this record. Release builds, 2 threads. H1 to H6 are those of the final test, 54928f648, run five times; every run met every limit. The earlier runs stand in amendments 1 to 3.

| Check | Limit | Measured | Met |
|---|---|---|---|
| H1 cancelled after step 20 | no answer, one record, `interrupted` | five of five; the call ended 116 to 124 ms after the cancel, the last files included | yes |
| H2 steps after the last one seen | at most 2 | 0 each time | yes |
| H3 the files | names as with a stop file, bytes as an uncancelled run of the same steps | 10 files and folders, no other bytes; only `status.jsonl` states a time | yes |
| H4 the way on | five more steps | step 25 | yes |
| H5 during the set-up | 0 steps, files as with a stop file that is there | 0 steps, 7 names and all bytes equal | yes |
| H6 60 cancels at swept times | an answer or an orderly end, always the files, both at least 5 times, at least 50 begun | all of the 59 or 60 that began; 25 to 33 answered | yes |
| U1 | met | met | yes |
| H7 base against branch | equal bytes but for the masked times | 10 of 10 (8 runs, 2 refusals); masked: `elapsed_s`, `wall_s` | yes |
| H8 unedited tests | pass | all: 5 files and the lib tests of `rcfd-mcp`, 4 files and the lib tests of `rcfd-api` (178), `serve_cancel_f1281`, lib tests of `rcfd-core` (58) | yes |

One to two of the 60 cancels of H6 came between the last step and the end of the run in some runs: the run had then reached its limit of steps, all its files were written, and no answer was sent.

**Mutations.** H1 caught all three. V1: the call answered, all three retakes. V2 (committed): the run ended as `failed`, "solver panicked", with other fields. V3: the run went on to step 2000.

**Q1.** Clippy (`-D warnings`, all targets) of `rcfd-core`, `rcfd-api` and `rcfd-mcp` and fmt are clean, `docs_site` passes, every tracked mutation patch applies. `roadmap_proposals.py check` answers `unknown-item`, because F-1304 is not in the roadmap of this base. `process_report.py --check` names only `docs/adr/index.md` as not current, which is the lead's.

**Deviations.** Amendments 1 to 3: cases the settings refuse, and two checks whose cancel could come before the call began. H8 and the mutations ran before amendment 3, which changes only H6; H1, which caught the mutations, is the same.

**Worth knowing.** The status file of a cancelled run says `stop requested`, where a stop file gives its path. A cancel that comes while the call still waits, or before its run begins, starts nothing and writes nothing.

**Decision by the rule: done.** H1 to H8, U1 and Q1 hold and all three mutations are caught.

**Size, actual:** done; 0; 3 heavy runs, where 2 were registered (H8, the mutations, the five repeats); 0; bytes read not counted.

## Open questions for the maintainer

None from this ADR.

## For the lead: roadmap entries

> F-1304: done.

> Note: ADR 1434, 2026-12-24, done: a cancel of a running run_headless ends the run at its next step as stop_file does. The files written so far stay, the restart file and the result files of the end are written, no answer is sent, and the session can go on from the restart file. In seven runs of the test a run cancelled at step 20 ended at step 20, with the bytes of an uncancelled run of 20 steps in every file that states no time. A cancel during the set-up ends the run before its first step. Of 60 calls cancelled at swept times each that began gave an answer or an orderly end, never a failed run. An uncancelled run_headless gives the answers and files of the base byte for byte but for the elapsed times (8 runs, 2 refusals), and baseline_hashes passes unedited. run.headless of rcfd serve still finishes and answers.
