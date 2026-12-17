# ADR 1156: F-1201 registration: the shard split from recorded times scaled by each shard's build time

Status: **REGISTERED 2026-12-16, written before any code of F-1201 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1201-shard-split-by-machine-speed.md` ([the brief](briefs/f1201-shard-split-by-machine-speed.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1201-shard-split-by-machine-speed`, base 4ef80ad17f400512e1d328424e651d674cb5ec5e (main, with the brief), worktree
`E:/projects/cfd/rcfd/.claude/worktrees/f1201-shard-split-by-machine-speed`, scratch folder
`E:/projects/cfd/w49i-work/f1201-shard-split-by-machine-speed-scratch`. The part is the whole item. The item comes from
open question 1 of [ADR 1138](1138-f1189-registration-a-schedule-only-tier-and-the-split-from-current-times.md).

Size (agent): done; 0; 0; 0; 90000

(Expected done; no further registration; no heavy run (script tests only, no Rust); no question for the maintainer;
about 90 000 bytes read.)

## What was read

AGENTS.md, the rules (version 6) and the brief, whole. The entry of F-1201 in `docs/roadmap.json` (by a script; it has
no note and no gap). ADR 1138 whole (finding 4 and open question 1 are the origin of this item). `scripts/gate_test.py`
(the usage text, `shard_of`, `shard_split`, `main` up to the start of the pool), the job `gate` of
`.github/workflows/gate.yml` (lines 130 to 215, the test step and the order loader at lines 189 to 196) and the step
`decide` (lines 96 to 109), the text checks of `gate.yml` in `scripts/test_gate_shards.py` (class `H3Workflow`),
`scripts/test_gate_limits_f849.py` (class `Workflow`) and the step order of `scripts/test_gate_hooks_f761.py`, and the
scratch scripts of ADR 1138 (`analyse.py`, `quant.py`, `plan.py` in `E:/projects/cfd/w49i-work/f1189-schedule-only-tier-scratch`).

The records: `times.tsv` and `progress.log` of the four `gate-windows-latest-*` artifacts of runs 49646095945 and
49802544622, copied from ADR 1138's scratch folder to this work's scratch folder. The SHA-256 of the four `times.tsv` of
49646095945 begin b07757e4, 872c8f3c, a195c061, 9b31c3e3, the values ADR 1138 recorded; those of 49802544622 begin
0ebc0627, 1afa196c, aa6ddecb, 4e25fa91. The first `gate_test: build finished in` line of each `progress.log` (the
workspace build, 1 372 test binaries; shard 1's log has a second line, the test-hooks build of one binary):
49646095945 shards 1 to 4: 0:23:46, 0:27:42, 0:27:24, 0:38:25; 49802544622: 0:28:25, 0:34:37, 0:22:15, 0:23:35.

Counts of the existing script tests at the base, measured in this conversation before this file was written
(`python -m unittest scripts/<file>.py`, CARGO_BUILD_JOBS=2): `test_gate_test.py` 9 (2 skipped), `test_gate_shards.py`
10, `test_gate_limits_f849.py` 28 (2 skipped), `test_gate_attribute.py` 10 (1 skipped), `test_gate_hooks_f761.py` 8,
`test_gate_schedule_only.py` 12, `test_gate_ledger.py` 11 (1 skipped), `test_push_main.py` 91, `test_select_tests.py` 9;
all OK.

No published source is needed: the design is first principles (below). No vendor document was read.

## Design

### The measure of a machine's speed

Every shard builds the same workspace (`cargo test --workspace --release --no-run`, the same 1 372 binaries) from an empty
target folder before it runs its tests, and `gate_test.py` logs the build's wall time in `progress.log`, which the gate
uploads with `times.tsv`. The build is the same work on every shard, so its time is inversely proportional to the
machine's speed for that work. ADR 1138 finding 3 measured that the build time tracks the test time: in 49646095945 the
build ratio of shard 4 to shard 1 was 1.62 against 1.64 for the median per-test ratio of tests over 5 s. The build time
is the measure; no new measurement is made and `times.tsv` keeps its format.

### Scaling

Let b_k be the build time of shard k of the order run and t its recorded seconds for a test that ran in shard k. The
time the test would take on the slowest machine of that run is t * b_max / b_k, with b_max the largest b_k. The split
deals these scaled times. Scaling to the slowest machine, not to the mean, is chosen so that no scaled time is shorter
than its record: the time limit of a test is clamp(F * record, min, max) (ADR 0129), and in a sharded run `--timeout-min
3600` makes every limit 3600 s anyway, so the choice changes no limit there; the greedy split is unchanged by a common
factor, so the choice of reference does not change the split.

If a shard folder with a non-empty `times.tsv` has no build line (an older artifact, a truncated log), no time is scaled
(all factors 1), so a run never mixes scaled and unscaled times.

### Code

- `scripts/gate_test.py`: a function `read_times(path)` (the existing loop of `--order`, moved, same result: every row
  after the header, `(binary, test) -> float(seconds)`, rows that do not parse skipped, a later row winning), a function
  `build_seconds(text)` (the first `gate_test: build finished in H:MM:SS` line, as seconds; None without one) and a
  function `read_order_dir(root)` that reads each folder under `root` holding a `times.tsv` in sorted order (the order of
  the shell glob `cat` used), scales as above and returns the merged times with a one-line description. A new option
  `--order-dir DIR` uses it in place of `--order`; `--order` is unchanged. The description goes to stderr (progress), not
  to `test.log`.
- `.github/workflows/gate.yml`, the test step only: the line `cat "$RUNNER_TEMP"/order/*/times.tsv > ...order.tsv` and
  the `--order` argument are replaced by `--order-dir "$RUNNER_TEMP/order"`, passed when a non-empty `times.tsv` is under
  that folder. Nothing else of the workflow changes.

A run without `--order-dir` takes the code path it took before (A5). No Rust file changes, so `baseline_hashes`, the
goldens and the hash tables are not touched and no cargo command beyond the existing `test_gate_test.py` set-up runs.

### The plan for equal machines (the acceptance's measure)

As ADR 1138's `quant.py`: the times of a run normalised to its slowest machine (t * b_max / b_k) are the best estimate of
the tests' times on equal machines. The plan is `shard_split` of the tests (rows whose outcome is not `ignored`) by the
seconds `read_order_dir` returns, N = 4, and each planned shard's load is summed in the normalised seconds. The
measure is the longest load over the even share (the sum over N). For the raw record the plan is `shard_split` by the
unscaled seconds, loads summed in the normalised seconds.

## Checks (rule 14)

New tests in `scripts/test_gate_order_dir_f1201.py` (ADR 1156, F-1201), run with `python -m unittest`. The replay is a
scratch script, `replay.py`, in the scratch folder, run with the head's `scripts/` on its path.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R0 | `git log --reverse --stat 4ef80ad17..HEAD`: this file is the first commit, alone | first and alone | rule 1 | as stated | exact | code verification |
| G0 | `git diff --name-only 4ef80ad17 <head>` | only `scripts/gate_test.py`, `.github/workflows/gate.yml`, `scripts/test_gate_order_dir_f1201.py`, `scripts/test_gate_order_dir_f1201.mutation.patch`, this ADR, `docs/roadmap/proposals/1156-F-1201.json` | the brief's list of owned files | as stated | exact | unchanged default output |
| C1 | `test_times_are_scaled_to_the_slowest_build` | two shard folders, builds 0:10:00 and 0:20:00: a test of 10 s in the fast one reads 20.0, a test of 10 s in the slow one 10.0 | F-1201 acceptance ("scaled by its job's build time"); the design above | as stated | exact | code verification |
| C2 | `test_the_first_build_line_is_the_workspace_build` | a log with lines 0:10:00 then 0:00:11 gives 600 s; a log without one gives None | the design (shard 1's log holds the test-hooks build after it) | as stated | exact | code verification |
| C3 | `test_no_time_is_scaled_when_a_folder_lacks_a_build_time` | the times equal `read_times` of each file, unscaled | the design | as stated | exact | code verification |
| C4 | `test_the_split_of_scaled_times_is_the_split_of_true_times` | true times on equal machines T (20 tests), recorded on shards of speed factor 1 and 2 (builds 600 and 1200 s): `shard_split` of the scaled record gives the same order, parts and digest as that of 2 T | F-1201 acceptance ("the plan for equal machines") | as stated | exact | code verification |
| A5 | `test_read_times_is_the_old_order_reading` and `test_equal_builds_give_the_concatenated_record` | `read_times` equals the old loop's dict on a file with a header, a short row and a bad number; with equal build times `read_order_dir` equals `read_times` of the concatenated files | rule 3 (defaults unchanged) | as stated | exact | unchanged default output |
| W1 | `test_gate_yml_feeds_the_order_folder` | in the sharded branch of the test step: `--order-dir "$RUNNER_TEMP/order"` once, no `cat` of `times.tsv` and no `--order "` argument | the design; F-1201 acceptance ("before the next run's split") | as stated | exact | code verification |
| P1 | `replay.py` on the record of 49646095945 | longest planned shard <= 1.01 of the even share | F-1201 acceptance ("within 1 % of the even share") | 1.000 (ADR 1138 finding 4) | 1.01 | code verification |
| P2 | `replay.py` on the record of 49802544622 | <= 1.01 of the even share | F-1201 acceptance | 1.00 to 1.002 | about 1.01 | code verification |
| P0 | negative control, `replay.py` on the raw record of 49646095945 | rounds to 1.049 (three decimals) | F-1201 acceptance ("4.9 % for the raw record"); ADR 1138 finding 4 | 1.049 | exact | code verification |
| E1 | the existing script tests, unchanged: the nine files above | OK with the counts at the base listed in "What was read" | F-1201 acceptance ("keep their tests passing unchanged"); the brief | as stated | exact | unchanged default output |
| Q1 | `python scripts/roadmap_proposals.py check --start 1204` and `python scripts/process_report.py --check` | pass; the second may fail only on a generated file that is not current | rules 7 and 9 | pass | exact | code verification |

The raw ratio of 49802544622 is recorded by `replay.py` with no limit.

**The registered run is local.** A full gate on GitHub is registered as not needed: the brief's paragraph "What the lead
decided" sets it so (the hosted runners are saturated, push nothing), against its Task item 4 and the goal line, which
describe a full gate; this registration follows the lead's decision, which is the specific instruction for this item.
The reason it suffices: no Rust file changes, so a full gate would run main's tests, red as in base run 49646095945; the
one changed line of `gate.yml` is checked as text (W1) and the function it calls by C1 to C4 and P0 to P2. The first
sharded gate on main after the merge is the first real use of `--order-dir`; its `decide` log and the `gate_test:
order from` line of each shard's `progress.log` show it. The registered run is the tests above, each run once, on the
final head.

## Negative controls and mutations (rule 16)

On a scratch copy of `scripts/`, each against `scripts/test_gate_order_dir_f1201.py` (M5 against W1 on a copy of
`gate.yml`):

- M1: no scaling (every factor 1). Expected caught by C1 and C4. **Committed** as
  `scripts/test_gate_order_dir_f1201.mutation.patch`, first line `# expect-fail: python -m unittest
  scripts/test_gate_order_dir_f1201.py`.
- M2: the factor inverted (b_k / b_max). Expected caught by C1.
- M3: the last build line taken instead of the first. Expected caught by C2.
- M4: a folder without a build line gets factor 1 while the others are scaled. Expected caught by C3.
- M5: `gate.yml` keeps the `cat` and `--order`. Expected caught by W1.

P0 is the negative control of P1 and P2: the same measure on the raw record must show the 4.9 % the item names.

## Decision rule

Done for this item if every check above is met with no amendment, the defaults are as stated (G0, A5, E1) and each
mutation is caught; partial otherwise.

## Not covered

A full gate on GitHub (above). The speed of the machines of the run itself, which no split made before the run can know
(ADR 1138 finding 4: 64.8 min against 53.0 min). The linux runner (its artifacts are named `gate-ubuntu-*`; the code is
the same). `docs/test-process.md` (not a file of this item).

## Addendum 1: results (2026-12-16)

Commits after the registration b53077ebd: 15b62c962 (`gate_test.py` `--order-dir`, the line of `gate.yml`, the new
tests), 7abff36a4 (the committed mutation), then this addendum with the proposal file. Every check ran once, on the code
of 15b62c962 (unchanged since in `scripts/gate_test.py` and `gate.yml`), with no amendment.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| R0 | first and alone | b53077ebd holds this file only, first after 4ef80ad17 | met |
| G0 | owned files only | `gate_test.py`, `gate.yml`, `test_gate_order_dir_f1201.py`, its `.mutation.patch`, this ADR, the proposal | met |
| C1 | 20.0 and 10.0 | ok | met |
| C2 | 600 s; None without a line | ok | met |
| C3 | unscaled times | ok | met |
| C4 | same order, parts and digest as 2 T | ok | met |
| A5 | `read_times` equals the old loop; equal builds give the concatenated record | ok (both tests) | met |
| W1 | `--order-dir "$RUNNER_TEMP/order"` once, no `cat`, no `--order "` | ok | met |
| P1 | <= 1.01 | 49646095945 (builds 1 426, 1 662, 1 644, 2 305 s; 6 852 tests): 1.0000, loads 12 561 s each in seconds of the slowest machine | met |
| P2 | <= 1.01 | 49802544622 (builds 1 705, 2 077, 1 335, 1 415 s; 6 852 tests): 1.0000, loads 11 300 s each | met |
| P0 | rounds to 1.049 | raw record of 49646095945: 1.0487 (loads 13 060, 13 173, 11 935, 12 075 s) | met |
| E1 | the base counts, all OK | 9 (2 skipped), 10, 28 (2 skipped), 10 (1 skipped), 8, 12, 11 (1 skipped), 91, 9; all OK | met |
| Q1 | pass, or only a generated file not current | in the report | see report |

Recorded with no limit: the raw record of 49802544622 gives 1.0368 of the even share.

Mutations, each on a scratch copy (`mutate.py` in the scratch folder) against `scripts/test_gate_order_dir_f1201.py`:
M1 (no scaling) caught by `test_times_are_scaled_to_the_slowest_build` and
`test_the_split_of_scaled_times_is_the_split_of_true_times`, and as the committed patch applied in the worktree (2
failures of 7); M2 (factor inverted) by the same two; M3 (last build line) by
`test_the_first_build_line_is_the_workspace_build`; M4 (a folder without a build time unscaled, the others scaled) by
`test_no_time_is_scaled_when_a_folder_lacks_a_build_time`; M5 (`gate.yml` keeps `cat` and `--order`) by
`test_gate_yml_feeds_the_order_folder`. Five of five caught.

Deviations: none from the registration. The new code opens its files as the old `--order` loop did (`open(...).read()`),
which gives a ResourceWarning under unittest and changes nothing else.

Not run: a full gate on GitHub (registered as not needed; nothing was pushed); `docs_site` (a cargo test; `docs/` gains
only this ADR and the proposal, whose links were checked by a script); fmt and clippy (no Rust file changed). The first
sharded gate on main after the merge is the first real use of `--order-dir`: each shard's `progress.log` then has the
line `gate_test: order from ...: 4 folders, scaled to the slowest build, ...`.

Size (actual): done; 0; 0; 0; 110000.

Decision: **done**, by the registered rule: every check met with no amendment, the defaults unchanged (G0, A5, E1) and
five of five mutations caught.

## Open questions for the maintainer

None.

## For the lead: roadmap entries

> F-1201: done.

> ADR 1156, 2026-12-16, done: gate_test.py --order-dir scales each shard's recorded times by its build time over the run's longest build (progress.log) before the split, and gate.yml's sharded test step passes the downloaded artifacts as that folder; the plan for equal machines is 1.0000 of the even share for the records of runs 49646095945 and 49802544622 (1.0487 and 1.0368 raw); existing script tests unchanged and passing.

The same entries are in `docs/roadmap/proposals/1156-F-1201.json`.

## Amendment 1 (2026-12-16): a check of the wiring of `--order-dir` in `main()`

Written after Addendum 1, at the lead's request, before any code or run of the check it adds. The risk Addendum 1 named:
the lines of `main()` that read `--order-dir` and hand its times to the split had no test, and they are the only path
the sharded gate uses. `main()` starts with the cargo build, and the existing tests drive it only through a cargo crate
(`test_gate_test.py`), so the change splits two functions out of `main()` without changing its behaviour:
`parse_args(argv=None)` (the parser as it is, returning `ap.parse_args(argv)`) and `order_of(a)` (the parsed arguments to
the seconds the run orders and splits by: `read_order_dir`'s times, with its line on stderr, when `--order-dir` names a
folder; else `read_times` of `--order` when it exists; else an empty dict). `main()` calls both in place of the lines
they hold.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| C5 | `test_main_passes_the_order_folder_to_the_split` in `scripts/test_gate_order_dir_f1201.py`: `order_of(parse_args(["--order-dir", root, "--shard", "1/2"]))` | two shard folders with builds 0:10:00 and 0:20:00 (a 10 s test in each): {fast: 20.0, slow: 10.0}; a folder set with one build time missing: the unscaled times; `--order FILE` alone: `read_times(FILE)`; neither: {} | the lead's request of 2026-12-16; F-1201 acceptance ("before the next run's split") | as stated | exact | code verification |
| E1' | E1 again on the new head, the nine existing files unchanged, and the seven tests of C1 to W1 | the base counts, all OK; 7 OK | as E1 | as stated | exact | unchanged default output |

Mutation M6: `order_of` keeps reading the option but does not pass `--order-dir`'s times on (its branch removed, so the
run falls back to `--order` or nothing). Expected caught by C5. Run on a scratch copy as M1 to M5. The committed patch
stays M1.

Decision rule: the registered rule says done only "with no amendment", so by its letter this amendment makes the item
partial. The lead's reading, recorded here as his and not as the rule's: a check added after the run at the lead's
request does not change a done verdict if every earlier check stands and the added check is met.

Note for the merge: f1186-gate-selection-input changes `main()` and `gate.yml`, and F-1190 changes the build and test
steps of `gate.yml`; the lead merges this branch after the first and sends any conflict back.

## Addendum 2: results of amendment 1 (2026-12-16)

Commits after amendment 1 (39d8568b8): 3f994de1b (`parse_args` and `order_of` split out of `main()`, the test C5), then
this addendum. Each check ran once, on 3f994de1b.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| C5 | scaled {20.0, 10.0}; unscaled with a build time missing; `--order` alone as `read_times`; neither: {} | ok | met |
| E1' | the nine existing files at the base counts, all OK; the seven earlier new tests OK | 9 (2 skipped), 10, 28 (2 skipped), 10 (1 skipped), 8, 12, 11 (1 skipped), 91, 9, all OK; 8 of 8 in the new file | met |

M6 (the `--order-dir` branch of `order_of` removed) was caught by `test_main_passes_the_order_folder_to_the_split`, the
only failure of 8. The committed patch (M1) still applies at 3f994de1b and fails 3 of 8 (C1, C4 and now C5).

Decision. By the letter of the registered rule ("with no amendment") the item is **partial**: amendment 1 exists. Every
earlier check stands and C5 is met; by the lead's reading recorded in amendment 1 (a check added after the run at his
request does not change a done verdict) it is done. The proposal file keeps "done" for the lead to apply by that
reading; if the rule's letter is applied instead, the status is partial with the gap "none in the acceptance; partial
only by the registration's no-amendment rule (amendment 1, a test of the wiring added at the lead's request, met)".

Merge note: f1186-gate-selection-input changes `main()` and `gate.yml`, and F-1190 the build and test steps of
`gate.yml`; this branch merges after the first, and the lead sends back any conflict.

Size (actual, with the amendment): partial by the letter, done by the lead's reading; 1; 0; 0; 125000.

## Amendment 2 (2026-12-16): how this item meets F-1186's selected run (ADR 1134)

Written at the lead's request, before the merge it covers and before any run of the checks it adds. The lead merges the
local branch `f1186-gate-selection-input` (head e4c20dd32, ADR 1134) before this one, and the two conflict in
`scripts/gate_test.py` `main()`. This branch merges e4c20dd32 into itself as a merge commit, after this amendment, and
reconciles them so:

- `parse_args(argv=None)` carries that branch's options unchanged, in its order: `--only-file`, `--resolve-selection`,
  `--only`, `--select-base`, `--head`, `--selector`, then main's `--schedule-only`, `--scheduled` and the positional
  selection; `--order-dir` stays after `--order`. `main()` begins `a = parse_args()` and then that branch's lines as they
  are (`--resolve-selection`, the checks of `--only-file`, the schedule-only list, the selected targets).
- `--resolve-selection` prints its lines and returns before any order is read: `order_of(a)` is called only after the
  build, where `prev` was read before, so the early return comes first.
- `--order-dir` applies to a selected run as to a full one. The order run is always a full run (that branch's `decide`
  skips an artifact with `selected.txt`), so every folder has a full workspace build and the factors are those of a
  full run. `order_of` reads and scales the times of every test of the record; the split then looks up only the tests
  of the run (`prev.get` of each selected test, in `shard_split`), so the recorded times of tests outside the selection
  are read and do not enter the split: the split of a selection is the split of its own scaled times, the same whether
  or not the record holds other tests (with the same build times).
- `gate.yml`: this branch's two lines stay inside `if [ "$SHARDS" != "1" ]` of the test step, after `gh run download
  "$ORDER_RUN"`, and before that branch's block that writes `gate-out/selected.txt` and adds `--only-file`; `decide` is
  that branch's, unchanged. Without order files (as in that branch's rendering tests, whose `gh` is a stub) neither the
  old nor the new lines add an argument, so the rendered plans of its tests D1b and D3 stay as they were.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| C6 | `test_resolve_selection_returns_before_any_order_is_read` (this file's test file): `main()` with argv `--resolve-selection --order-dir X`, `order_of` replaced by one that raises | exit 0, stdout `mode=`, `only=`, `selection=`; `order_of` not called | the lead's request of 2026-12-16 | as stated | exact | code verification |
| C7 | `test_the_split_of_a_selection_uses_only_its_own_scaled_times` | record of two shards (builds 600 and 1200 s) with six tests, selection of three: `shard_split` of the selection by `order_of`'s times equals its split by the scaled times written out, and equals the split from a record that holds only the three (same build lines) | the lead's request; F-1201 acceptance | as stated | exact | code verification |
| E2 | after the merge, every script test of both branches: the ten of `test_gate_order_dir_f1201.py`, `test_gate_selection_f1186.py`, `test_gate_schedule_only.py`, and the nine files of E1 | OK, no failure and no error (skips as each file has them) | the lead's request; F-1201 acceptance ("keep their tests passing unchanged") | as stated | exact | unchanged default output |
| M | the three committed mutation patches, `test_gate_order_dir_f1201.mutation.patch`, `test_gate_selection_f1186.mutation.patch`, `test_gate_schedule_only.mutation.patch`, each applied to the merged head | `git apply --check` passes and its `# expect-fail:` command fails; reverted after | rule 16; the lead's request | as stated | exact | code verification |
| W2 | the text of the merged `gate.yml` test step | `--order-dir` line inside the sharded block, after `gh run download "$ORDER_RUN"`, before `gate-out/selected.txt`; W1 and that branch's D1b, D2, D3 pass (in E2) | the lead's request | as stated | exact | code verification |

Mutation M7: `order_of(a)` called at the start of `main()`, before `--resolve-selection` returns. Expected caught by C6.
Run on a scratch copy.

The decision stays as amendment 1 records it: partial by the letter of the registered rule, done by the lead's reading,
if every check stands.

## Addendum 3: results of amendment 2 (2026-12-16)

Commits after amendment 2 (1eca5934c): 6527a10a0 (the merge of e4c20dd32; one conflict, in `main()`, resolved as
amendment 2 says: `parse_args` holds that branch's options, `main()` begins `a = parse_args()` and then that branch's
lines unchanged), 21f9feec9 (C6 and C7), then this addendum. Each check ran once, on 21f9feec9.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| C6 | exit 0, three lines, `order_of` not called | ok | met |
| C7 | the selection's split equals the split by 20.0, 14.0, 30.0 and that of the record without the other tests | ok | met |
| E2 | all OK | `test_gate_order_dir_f1201.py` 10 OK; `test_gate_selection_f1186.py` 23 OK (5 skipped); `test_gate_schedule_only.py` 12; `test_gate_test.py` 9 (2 skipped); `test_gate_shards.py` 10; `test_gate_limits_f849.py` 28 (2 skipped); `test_gate_attribute.py` 10 (1 skipped); `test_gate_hooks_f761.py` 8; `test_gate_ledger.py` 11 (1 skipped); `test_push_main.py` 91; `test_select_tests.py` 9; all OK | met |
| M | each patch applies and its command fails | this item's: 4 failures of 10; `test_gate_selection_f1186`'s: 1 failure of 23 (`test_o2_an_unknown_or_malformed_name_is_an_error_before_any_build`); `test_gate_schedule_only`'s: 1 of 12 (`test_a_row_that_names_no_test_ends_the_run`); each reverted | met |
| W2 | placement as stated; W1, D1b, D2, D3 pass | the `--order-dir` line is inside `if [ "$SHARDS" != "1" ]`, after `gh run download "$ORDER_RUN"`, before the `selected.txt` block; `decide` is ADR 1134's unchanged; the four tests pass (in E2) | met |

M7 (`order_of(a)` at the start of `main()`) was caught by `test_resolve_selection_returns_before_any_order_is_read`, the
only failure of 10.

Decision: as amendment 1 records it; every earlier check stands and C6, C7, E2, M and W2 are met.
