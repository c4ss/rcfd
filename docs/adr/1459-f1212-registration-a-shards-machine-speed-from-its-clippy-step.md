# ADR 1459: F-1212 registration: a shard's machine speed from its clippy step

Status: **REGISTERED 2026-12-24, written before any code of F-1212 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1212-shard-machine-scaling.md` ([the brief](briefs/f1212-shard-machine-scaling.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1212-shard-machine-scaling` at 6cbad4a1e.

Size (agent): done; 0; 0; 0; 160080

## Acceptance

From `docs/roadmap.json`, F-1212.

- **a1** A measure of each shard machine's speed that a shard on downloaded binaries records is chosen and registered.
- **a2** `gate_test.py --order-dir` scales by it when every folder of the order run has it.
- **a3** A test shows a split from such folders equal to the split of the true times on equal machines, as F-1201's test does for build times.
- **a4** F-1201's tests are not changed.

From the lead: the measure costs a shard at most about a minute and is shown to order real machines rightly (**a5**); a change of the workflow is additive, and a gate without `--order-dir` behaves as before (**a6**).

## The measure

Every shard runs `cargo clippy --workspace --all-targets` from an empty target folder before its tests, downloaded binaries or not. That is the same work on every machine of a run, as the build was in [ADR 1156](1156-f1201-registration-the-split-from-times-scaled-by-build-time.md), and it is already paid for. Its wall time is the measure.

It was compared with the tests themselves, before this text. The API keeps the times of each step, so finished gates can be used. The reference speed of a machine is fitted from the tests: log t = a(test) + b(machine), by alternating medians over tests of 5 s or more that ran on at least four machines. This works because the same test ran on different machines in different gates.

On the 19 finished four-shard Windows gates from 51128539866 to 51458735494 (76 machines, 1,153 tests):

| | clippy | fmt | no measure |
|---|---|---|---|
| correlation with b (logarithms) | 0.96 | 0.91 | |
| spread around b (standard deviation) | 5.4 % | 8.2 % | 18.8 % |
| longest shard over the even share, mean; worst | 1.011; 1.022 | | 1.034; 1.089 |

Of the pairs of machines in one run whose reference speeds differ by 10 % or more, clippy orders 63 of 63 rightly. The third row deals each gate's record into four shards and sums the loads in seconds of equal machines. fmt and clippy together gave 1.011 and 1.026, so clippy alone is taken.

A timed workload of its own was not taken. It would cost each shard up to a minute, and its worth could not be shown on finished gates.

## Design

**D1. The record.** The clippy step of `gate.yml` writes its duration in whole seconds to `gate-out/clippy_seconds.txt`, which is uploaded with the logs. The step's name, its command, its limit and its exit status stay. No file is written when clippy fails; the job then stops anyway. The workflow must change, because no program of ours runs during that step and the artifact holds no step times.

**D2. The scaling.** `read_order_dir` takes the first of these that every folder of the order run has: the build time, as today; the clippy time; nothing. A time t of shard k is multiplied by c_max / c_k. The line in the log says which measure was used.

**D3. A build line that is not the workspace's.** Shard 1 of a gate with downloaded binaries logs one build line, that of the test-hooks step (15 s in run 51458735494). It is harmless while the other shards have none. If one of them fell back to its own build, and all the others did too, 15 s would be taken for shard 1's build. So a folder whose log says `build skipped` has no build time.

A run with `--order`, or with neither option, takes the same path as before.

## Checks

H1 to H3 use **gates not looked at so far**: the completed four-shard Windows gates among the newest 100 runs of `gate.yml` that are older than 51128539866 and have the clippy step and four `times.tsv`. The reference is fitted on those alone, with the script used above. U1 to U6 are `scripts/test_gate_clippy_scale_f1212.py`.

| Row | Claim | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| H1 | a5 | pairs of machines of one gate whose reference speeds differ by 10 % or more, ordered rightly by clippy | at least 95 % | the lead's "order real machines rightly"; 5 % for a machine whose speed changed after the step | 100 % | 1.05 | validation |
| H2 | a5 | mean over the gates of longest shard over even share, less 1: scaled by clippy against raw | at most half | the purpose of the item (ADR 1156: up to 5 % lost to unscaled times); the half is mine | 0.32 | 1.6 | validation |
| H3 | a5 | number of gates with a better plan scaled than raw | more than half | as H2 | 90 % | 1.8 | validation |
| C1 | a5 | time added to a shard | at most 1 s; at most 60 s is the lead's limit | the lead | below 1 s | 60 | code verification |
| U1 | a2 | two folders without a build time, clippy 100 s and 200 s, a 10 s test in each | 20 s and 10 s | acceptance a2 | as stated | 1 | code verification |
| U2 | a3 | true times recorded on machines of speed 1 and 2 | order, parts and digest of the split of the true times | acceptance a3 | as stated | 1 | code verification |
| U3 | a2 | one folder without the file, or with an empty, zero or malformed one | times as recorded; the line says `not scaled` | acceptance a2 | as stated | 1 | code verification |
| U4 | a6 | every folder has both measures | scaled by the build time, as today | D2 | as stated | 1 | unchanged default output |
| U5 | a2 | D3: shard 1 with `build skipped` and a 15 s line, the other with a workspace build, both with clippy | scaled by clippy | D3 | as stated | 1 | code verification |
| U6 | a1, a6 | the clippy step of `gate.yml`, run in bash with a stand-in for cargo | the file holds the seconds; exit status 0; with a failing cargo, no file and its exit status | D1 | as stated | 1 | code verification |
| G1 | a1 | one hosted run of my own, `-f only` of one small binary, two shards | each artifact has the file with a positive number that agrees with the API's time of the step to 2 s; `read_order_dir` on the two artifacts names a measure | the lead's permission | as stated | 1 | code verification |
| A1 | a4, a6 | all unit tests of `scripts`; diff of existing tests | pass; 0 bytes | acceptance a4 | as stated | 1 | unchanged default output |

## Mutations

- **M1** (committed as `scripts/test_gate_clippy_scale_f1212.mutation.patch`): the clippy time is not read. U1, U2 and U5 must fail.
- **M2**: the factor is inverted. U1 must fail.
- **M3**: a folder without the file counts with factor 1 while the others are scaled. U3 must fail.
- **M4**: D3 is left out. U5 must fail.
- **M5**: the workflow step writes no file. U6 must fail.

## Decision rule

Done if every row meets its limit. Partial if H2 or H3 is missed and the rest holds. Todo if H1, a U row or A1 is missed.

## Not covered

- The machines of the run itself: a split made before the run cannot know them (ADR 1138). Two shards with equal loads still end at different times.
- Linux. Its shards build for themselves, so D2 keeps the build time. The file is written there too.
- The scaling in a full gate with an order run that has the file. The first two sharded gates on `main` after the merge show it.

## Addendum 1: results (2026-12-24)

H1 to H3 were run once, on the 27 gates from 50947089555 to 51116937502 that met the registered condition (108 machines). None of them had been looked at before.

| Row | Limit | Measured | Met |
|---|---|---|---|
| H1 | at least 95 % | 103 of 105 pairs, 98.1 % | yes |
| H2 | at most half | 1.34 % against 4.11 %, a ratio of 0.33; worst gate 3.0 % against 8.4 % | yes |
| H3 | more than half | 25 of 27 gates | yes |
| C1 | at most 1 s | not timed on a hosted machine: the step gains one `mkdir`, two `date` and one `echo` | not measured |
| U1 to U6 | as stated | as stated | yes |
| G1 | the file in both artifacts of a hosted run | **no result**: run 51492694138 stopped at the `fmt` step, before clippy | **no** |
| A1 | pass; 0 bytes | 591 run, OK, 11 skipped; no existing test file has a diff | yes |

**G1.** `cargo fmt -p rcfd-api` failed with "The filename or extension is too long. (os error 206)". cargo puts the root files of all targets of a package on one command line, and `rcfd-api` has 500 test files at this branch's base. This branch changes no Rust file and not that step. The lead's gate 51486110025 stopped in the same place on all four Windows shards. One hosted run was allowed, and it was used; the branch it ran on is deleted.

**In place of G1**, with no limit: the committed `read_order_dir` was run on a copy of the artifacts of 51458735494. As they are, it says `not scaled`. With the API's clippy seconds written into the copy, it says `scaled to the slowest clippy step, 171 s (clippy steps [165, 155, 171, 140])`. U6 runs the text of the step itself in bash.

**The two gates that got worse** were 50990217919 (1.5 % to 1.8 %) and 51116937502 (0.4 % to 1.4 %). Their machines were nearly equal, so the error of the measure was larger than what it corrects.

**Mutations.** M1 was caught by U1, U2 and U5; M2 by U1, U2 and U5; M3 by U3; M4 by U5; M5 by U6. The unchanged copy passed. M1 is committed. All 569 mutation patches of the repository apply.

**Deviations.** The first version of the code replaced the lines that the committed mutation of F-1201 changes, so that patch no longer applied. The code was moved beside them; U1 to U6, the mutations and A1 were run again on the final code. H1 to H3 deal with `shard_split` and the clippy times directly, not through `read_order_dir`.

**Not run.** `docs_site` and any local cargo command.

Size (agent), actual: partial; 0; 0; 0; about 200000

Decision by the registered rule: **partial**, because G1 has no result. Every other row that was measured meets its limit.

## For the lead: roadmap entries

> Status: partial.

> ADR 1459, 2026-12-24, partial: the gate's clippy step, the same work on every shard, writes its seconds to `gate-out/clippy_seconds.txt`, and `gate_test.py --order-dir` scales an order run's times by them where the shards have no build time. On 27 finished Windows gates not looked at before, it orders 103 of 105 pairs of machines that differ by 10 % or more, and the longest shard is 1.3 % above the even share on average instead of 4.1 %. It costs a shard nothing but the writing of the file.

> Gap: no hosted run has recorded the clippy seconds yet: the one allowed run stopped at the fmt step (os error 206 for rcfd-api on Windows, which stops every Windows gate at present). Wanted: a sharded gate whose artifacts all hold `clippy_seconds.txt`, equal to the step's time to 2 s, and a later gate whose log says `scaled to the slowest clippy step`.

## Amendment 1 (2026-12-24, before the second hosted run)

The lead allows a second hosted run for G1. Its branch is this one with one more commit that is never merged: in the `fmt` step, `cargo fmt -p "$p" -- --check` becomes `python scripts/fmt_check.py "$p"`, which passes the files in batches. The row G1, its limit and the inputs of the run (`-f only=rcfd-core/table_expr -f shards=2`) stay.

## Amendment 2 (2026-12-24, before the log of the second hosted run is read)

C1 did not say how the added time is measured. It is bounded from the timestamps in the job logs of run 51494674373, for each shard: (a) from the last line of the clippy step's header to cargo's first line, plus (b) from cargo's `Finished` line to the first line of the next step. That sum holds the added commands and also cargo's own start and the runner's change of step, so it is an upper bound. C1 is met if the sum is at most 1 s on both shards. If it is larger, the bound decides nothing and C1 stays unmeasured. The limit stays.

## Addendum 2: the second hosted run (2026-12-24)

Run 51494674373 passed (`only=rcfd-core/table_expr`, two Windows shards, this branch's code of amendment 1 with the batched `fmt` step). The branch it ran on is deleted.

| Row | Limit | Measured | Met |
|---|---|---|---|
| G1 | the file in both artifacts, within 2 s of the API; `read_order_dir` names a measure | 172 s and 161 s in the files; 172 s and 161 s by the API; `scaled to the slowest build, 430 s (builds [430, 401])` | yes |
| C1 | at most 1 s | the bound of amendment 2 is 3.24 s and 2.95 s, so it decides nothing | **not measured** |

**G1 names the build, not clippy.** A gate with `only` builds in each shard, so its folders have a build time, and that goes first. With the build lines of a copy replaced by `build skipped`, the same two artifacts give `scaled to the slowest clippy step, 172 s (clippy steps [172, 161])`. No gate on downloaded binaries has recorded the file yet, and no gate has been split by it.

**C1, for comparison only.** The same sum on the four Windows shards of 51458735494, whose clippy step does not have the added commands, is 2.51 to 3.13 s, mean 2.84 s. The mean with them is 3.10 s. The bound is thus mostly cargo's start and the runner's change of step. The difference of 0.26 s is within the spread between machines; it was looked at after the result and is not a measurement of C1.

Decision by the registered rule: **partial**. It says done only if every row meets its limit, and C1 has no result. Every other row meets its limit. These entries replace those of addendum 1.

## For the lead: roadmap entries (after addendum 2)

> Status: partial.

> ADR 1459, 2026-12-24, partial: the gate's clippy step, the same work on every shard, writes its seconds to `gate-out/clippy_seconds.txt`, and `gate_test.py --order-dir` scales an order run's times by them where the shards have no build time. On 27 finished Windows gates not looked at before, it orders 103 of 105 pairs of machines that differ by 10 % or more, and the longest shard is 1.3 % above the even share on average instead of 4.1 %. A hosted run recorded the file on both shards, equal to the step's time.

> Gap: the time the added commands cost a shard (limit 1 s) is not measured: the log's bound of 3 s holds cargo's start and the runner's change of step too. No gate on downloaded binaries has recorded or used the file yet. Wanted: that cost timed on a hosted shard, and a sharded gate whose log says `scaled to the slowest clippy step`.

## Amendment 3 (2026-12-24, before the third hosted run)

The lead allows a third hosted run, for C1 only. It runs on `windows-latest`, as two jobs, each on a machine of its own. Each job runs the added lines of the clippy step (`mkdir -p gate-out`, `t=$(date +%s)`, `echo "$(( $(date +%s) - t ))" > gate-out/clippy_seconds.txt`), copied by script from `gate.yml` with the cargo line left out, 30 times in the step's own shell (`bash`, `-e -o pipefail`). `gate-out` is removed before each repetition, outside the timed part. The clock is bash's own `EPOCHREALTIME`, which starts no process.

**The number that counts** is the larger of the two medians. The limit stays 1 s. The first repetition of each machine and the largest single value are reported beside it: a shard runs these lines once, so the first is the nearest to real use. If the median meets the limit and a first repetition does not, the addendum says so and C1 counts as missed.

If C1 is met, every row has met its limit and the registered rule gives done. That a gate on downloaded binaries has not yet recorded or used the file stays named as not shown.

## Addendum 3: the added time, measured (2026-12-24)

Run 51497498277, two jobs on `windows-latest`, runners 1000011394 and 1000011395 (both report the host name of their image, `runnervm8z2it`), 30 repetitions each. The branch is deleted.

| Row | Limit | Machine 1 | Machine 2 | Met |
|---|---|---|---|---|
| C1, larger of the two medians | at most 1 s | 44.7 ms | **49.9 ms** | yes |
| first repetition, also the largest | reported | 76.5 ms | 83.9 ms | |

Decision by the registered rule: **done**. Every row now meets its limit: H1 to H3, U1 to U6 and A1 (addendum 1), G1 (addendum 2), C1 (here). The decisions of addenda 1 and 2 were partial for want of G1 and C1; no limit was changed.

**Not shown yet.** No gate on downloaded binaries has recorded the file, and no gate has been split by it. On such folders the choice of the clippy seconds is shown by the unit tests and by copies of real artifacts only.

These entries replace those of addenda 1 and 2.

## For the lead: roadmap entries (after addendum 3)

> Status: done.

> ADR 1459, 2026-12-24, done: the gate's clippy step, the same work on every shard, writes its seconds to `gate-out/clippy_seconds.txt`, and `gate_test.py --order-dir` scales an order run's times by them where the shards have no build time. On 27 finished Windows gates not looked at before, it orders 103 of 105 pairs of machines that differ by 10 % or more, and the longest shard is 1.3 % above the even share on average instead of 4.1 %. It costs a shard 0.05 s. A hosted run recorded the file on both shards, equal to the step's time. Not shown yet: a gate on downloaded binaries that records the file, and a gate split by it.
