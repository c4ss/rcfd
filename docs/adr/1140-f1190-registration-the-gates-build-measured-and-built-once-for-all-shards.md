# ADR 1140: F-1190 registration: the gate's build measured, and built once for all shards

Status: **REGISTERED 2026-12-16, written before any code of F-1190 and before any run of its checks.** What was done
before this text: reading (below), and arithmetic on job data of finished gate runs (the base numbers of D1), with a
scratch script `nontest.py` in the scratch folder. No code is written in the worktree, nothing is built, pushed or
dispatched. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1190-gate-build-time.md` ([the brief](briefs/f1190-gate-build-time.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1190-gate-build-time`, at the
brief's commit c7d19d74a (`c7d19d74a43b07b74169b22603e4937227be3fd4`), the base B of every comparison of files below. Scratch folder
`E:/projects/cfd/w49i-work/f1190-gate-build-time-scratch` (S below). The lead's goal line for this work names two
registered runs: a build-only run with timings, then one full dispatched gate; this registration follows it.

Size (agent): done; 0; 0; 1; 120000

## The item

The acceptance of F-1190 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. One dispatched run with build timings states where a shard's build minutes go (dependencies, libraries, compiling and linking the test binaries). Then the median minutes of a shard not spent running tests, over the shards of a full dispatched gate, are at most a registered share of their median at the base, by the option the measurement favours (building once for all shards, a shard building only what it runs, a cache), with every test's name and outcome the same as in a full gate of the base, baseline_hashes unchanged and the scheduled gate's meaning unchanged. Renaming or merging test binaries is not part of this item.

Clauses: **a** one dispatched run with build timings states the minutes of dependencies, libraries, compiling the test
binaries and linking them; **b** the median non-test minutes of a shard of a full dispatched gate are at most a
registered share of the base's median, by the option the measurement favours; **c** every test's name and outcome as in
a full gate of the base; **d** baseline_hashes unchanged; **e** the scheduled gate's meaning unchanged.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work. ADR 1137 in full (the scoping
record and the maintainer's answers). The scout's notes `E:/projects/cfd/w49i-work/gate-time-scoping/2-build-time.md` in
full. `.github/workflows/gate.yml` in full; `scripts/gate_test.py` in full; of `scripts/gate_attribute.py` the function
`attribute` (lines 340 to 400: a re-run uses the executable named in test.log, not cargo); of `scripts/test_gate_shards.py`
the class `H3Workflow` and of `scripts/test_gate_hooks_f761.py` the class `Workflow` (what they pin of gate.yml); of
`scripts/process_report.py` the registration lint (lines 487 to 570); the head of `scripts/test_gate_test.py`; the hunk
head of `scripts/test_gate_limits_f849.mutation.patch` (lines 150 to 156 of gate_test.py); the triggers of
`.github/workflows/ci.yml` (pull requests and pushes to main only, so a push of a `gate/` branch starts no CI run).
`git grep` at B of the tests that use `env!("CARGO")`, `CARGO_BIN_EXE_*`, `CARGO_TARGET_TMPDIR`, `OUT_DIR`,
`current_exe`, `crate-type`, of `build.rs` files and of `.cargo/`. Bytes read: about 120 000.

Documentation of the tools, opened and read here (the brief asks for it before relying on a tool; these are descriptions
of the platform the gate runs on, not sources of an algorithm, so rule 4's ban on vendor sources is not touched: nothing
here is computed from them):

1. The Cargo book, "Reporting build timings" (https://doc.rust-lang.org/cargo/reference/timings.html): `--timings`
   "writes an HTML report in `target/cargo-timings/cargo-timing.html`"; a unit is "a single compiler invocation"; the last
   table lists "the total time and "codegen" time spent on each unit". No link time per unit, no JSON output on stable.
2. `actions/upload-artifact` README (https://github.com/actions/upload-artifact): with several paths "the least common
   ancestor of all the search paths will be used as the root directory of the artifact"; "a limit of 500 artifacts" per
   job; compression level 0 to 9, default 6; retention at most 90 days, settable per upload; v4 and later artifacts are
   immutable. No per-artifact size limit is stated.
3. GitHub-hosted runners (https://docs.github.com/en/actions/reference/runners/github-hosted-runners): standard Windows
   x64 runner for public repositories, 4 CPU, 16 GB RAM, 14 GB SSD.
4. Actions limits (https://docs.github.com/en/actions/reference/limits): a job runs at most 6 hours; 20 concurrent jobs
   on the free plan; artifact storage 500 MB on GitHub Free. Actions billing
   (https://docs.github.com/en/billing/concepts/product-billing/github-actions): standard runners are free in public
   repositories, and "For private repositories, usage is measured against" the storage allowance; the page does not say
   that artifact storage of a public repository is measured. This repository is public; whether an upload of several GB
   is accepted is therefore measured by run M (D2), not assumed.

What the reading shows, before any code:

1. **Each shard builds the whole workspace.** `gate_test.py` runs `cargo test --workspace --release --no-fail-fast
   --no-run --message-format=json-render-diagnostics`, keeps the `compiler-artifact` messages with `profile.test` and an
   executable, lists every binary, then picks its shard by test (ADR 0653 Amendment 3). No cache exists.
2. **Base numbers (arithmetic, S/tools/nontest.py).** Non-test minutes of a shard job, defined in D1, over the 36
   Windows shard jobs of the 8 runs of 2026-12-16 the scout read (49810342732, 49809554737, 49808198901, 49807757997,
   49807321918, 49806872090, 49806774205, 49804427834) and the base run 49646095945: **median 32.57** (build median 27.85,
   test median 52.71, job wall median 85.70). Of 49646095945 alone: 31.43. The summed non-test runner-minutes of a run
   (the `decide` job's wall plus the non-test minutes of its four shards), over those 9 runs: **median 134.18**.
3. **The base run.** 49646095945 at c7260ba40: 8 769 test keys (binary, test) in its four `times.tsv`, 6 848 ok, 1 917
   ignored, 4 FAILED: `sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`,
   `rcfd_workspace::view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`,
   `feature_registry_f1113::z3c_solid_files_accepted_and_no_violation`,
   `feature_registry_f1112::z3c_solid_files_accepted_and_no_violation`. Doc-tests exit 0. `git diff --stat c7260ba40
   c7d19d74a -- crates` is empty: the tests at B are those of the base run.
4. **What a test needs of the build at run time.** The four workspace binaries through `CARGO_BIN_EXE_*` (`rcfd`,
   `rcfd-mcp`, `rcfd-runner`, `rcfd-solid-run`, in `target/release/`); `CARGO_TARGET_TMPDIR` (`target/tmp`, 59 files);
   `env!("CARGO")` in one test (`workspace_graph.rs`, `cargo metadata`, the toolchain's path, the same in every job of
   the run); `CARGO_MANIFEST_DIR`, which gate_test sets and which `env!` bakes in as the checkout path (the same in every
   hosted job, `D:\a\rcfd\rcfd` on Windows). No test reads `OUT_DIR`, no crate is a `cdylib`, there is no `build.rs` and
   no `.cargo/config.toml`.
5. **What existing tests pin of gate.yml.** `test_gate_shards.py` H3 requires the jobs to be exactly `complete`,
   `decide`, `gate`, `issues` and the job `gate` to have 12 steps (when PyYAML is installed; it is, 6.0.3, here);
   `test_gate_hooks_f761.py` W3 also 12 steps and W1 the order of the steps; H3 one `--shard` in the tests step and
   `"${args[@]}" > gate-out/test.log`. A job of its own for the build would fail H3; existing tests are not edited
   (rule 2, the brief). Hence D3's placement.

## Design

**D1. The measure.** For a shard job: *non-test minutes* = the job's wall (`completed_at - started_at` of the jobs API)
less the test wall of its workspace test step (gate_test's first line `gate_test: tests finished in H:MM:SS`) less the
steps whose name holds "attribution" (they run only after a failure; the base runs are red too). Doc-tests and the
test-hooks step count as non-test (they hold builds). For a run: *summed non-test runner-minutes* = the wall of `decide`
plus the non-test minutes of each shard. Computed by `S/tools/nontest.py` for base and new runs alike.

**D2. Run M, the build-only run (clause a).** One dispatch on `gate/f1190-gate-build-time`, at a temporary commit T that
adds to the code of D3 only: `--timings` on the build of `decide`; the job `gate` switched off (`&& false` in its `if`,
so `complete` and `issues` are skipped); two temporary jobs. `timings_fetch` (after `decide`, on the gate's OS): downloads
the binaries' artifact with `gh run download`, as a shard of D3 does, timing it, then runs
`gate_test.py --binaries <file> --shard 400/400 --no-doc` (listing every binary from the downloaded files and running
about 1/400 of the tests). `timings_link` (on its own, windows-latest): the same build with `--timings` and the linker
replaced by a wrapper (a 30-line Rust file compiled with `rustc` in the job, no crate) that runs MSVC's `link.exe` found
through `vcvars64.bat`, and appends the seconds and the `/OUT:` file of every link to a log. Both jobs upload their
reports as one artifact `gate-build-timings-*` (retention 7 days). The commit after T removes these four changes; run F is
at a head without them. Quantities read from run M:

- B_M, the build minutes of `decide` (gate_test's `build finished` line); S_M, the bytes uploaded; U_M, the upload
  step's minutes; D_M, the download minutes of `timings_fetch`;
- from `cargo-timing.html` of `decide` (the units' start and duration in its embedded data): the units grouped as
  *dependency* (a package that is not a workspace member), *library* (a unit of a workspace member that is not built
  for a test target: libraries, binaries), *test* (a unit of a test target, or a library or binary built as a unit test);
  P_dep, the minutes from the build's start until the last dependency unit ends; P_lib, from then until the last library
  unit ends; P_test, from then until the build ends (the test units' compile and link, overlapped as cargo ran them);
- from the link log of `timings_link`: the summed link seconds of the test executables (the `/OUT:` paths that are
  test executables in that job's `compiler-artifact` messages) over the summed unit seconds of the test units in that
  job's report, the link share λ; the link minutes of P_test are reported as λ·P_test and the compile minutes as
  (1-λ)·P_test (an apportioning of overlapped work, stated as such).

The wrapper's behaviour (rustc running a custom linker on MSVC) is not read from a document; if `timings_link` fails,
λ is not obtained and clause a is missed for the split of compile and link, which is recorded; `decide`'s numbers stand.

**D3. Option A, built once (built before the pick of D4, as run M measures its transport; removed if D4 does not pick
it).** For a sharded run on `windows-latest`:

- `decide` runs on the gate's OS (`${{ inputs.os || 'windows-latest' }}`) with `actions/setup-python` (its step calls
  `python3`, which a Windows runner may lack; it calls `python` after the change) and a longer timeout. After its step
  `d`, when `run` is true, `n` is not 1 and the OS is `windows-latest`: checkout, the gate's toolchain, then
  `python scripts/gate_test.py --save-build target/release/gate-binaries.json` (the build of today, the same function
  and command, then the kept `compiler-artifact` messages written as JSON lines; the exit status is the build's), then an
  upload of `target/release/gate-binaries.json`, `target/release/*.exe` and `target/release/deps/*.exe` as
  `gate-binaries-<os>-<sha>` (retention 1 day, compression level 6). The build and the upload are `continue-on-error`,
  so a failure of either leaves `decide` green, and `decide` outputs `built=true` only when both succeeded.
- In the tests step of `gate`, before the existing lines: when `built` is true, `gh run download` of that artifact into
  `target/release`, then `mkdir -p target/tmp`; if the file `gate-binaries.json` is then there, gate_test gets
  `--binaries target/release/gate-binaries.json`, placed before `"${args[@]}"`. No step is added.
- `gate_test.py --binaries FILE` reads the messages from FILE instead of building, and prints
  `gate_test: <n> test binaries from FILE, build skipped`. If FILE is missing, unreadable, empty, or names an executable
  that is not there, it prints why and builds as today (the fallback). Without the option nothing changes.
- shortcut: Linux (`ubuntu-24.04`) keeps today's build in each shard: its executables have no `.exe` and lose the
  executable bit in an artifact; the maintainer's gate is Windows. A run with one shard keeps today's build.

**D4. The rule that picks the option (registered before run M).** With r = 0.5 (D6) and N0 = 32.57:

- **A** is picked when (R1) the upload of run M succeeded and S_M ≤ 7.0 GB (half the runner's 14 GB SSD, the other half
  for the checkout, the toolchain and shard 1's doc-test build); (R2) D_M ≤ B_M - (1 - r)·N0 = B_M - 16.29 minutes (a
  shard's non-test minutes become about N0 - B + D, which is at most r·N0 only then); (R3) in `timings_fetch` the listing
  from the downloaded files ends without error and names as many test binaries as the build kept.
- Otherwise no option is built in this part: D3 is removed, the work stops there, and the report gives the numbers,
  with P_dep + P_lib against B_M for a cache and P_test for a shard building only what it runs, as follow-ups.

**D5. Why the results cannot depend on the option.** A shard of option A runs the same executables, byte for byte, that
its own build would have made: the same commit, command, profile, flags (none set; no `target-cpu`), toolchain and
runner image label; `decide` and the shards check out to the same path, so the paths baked in by `env!` agree; gate_test
runs each binary from the same directory with the same `CARGO_MANIFEST_DIR`. A test's outcome is a function of the
executable, its inputs and its environment, none of which the option changes. The generic x86-64 code does not depend on
the machine that compiled it. So baseline_hashes and every other test hold or fail as they would have; run F checks it.

**D6. The share r = 0.5.** The acceptance hands the share to the registration. Under A a shard keeps checkout, toolchain,
fmt, clippy, the listing and the summary (about 4.7 of the base's 32.57 minutes not in the build, D1 medians) and adds the
download: about 32.57 - 27.85 + D. With D of 2 to 6 minutes that is 6.7 to 10.7 minutes, a share of 0.21 to 0.33; r = 0.5
asks for at least a halving with room for a slow download.

**D7. The scheduled gate's meaning (clause e).** A scheduled run still tests the commit it runs on, every test once, in
release, from a build made in the same run from that commit; the skip rule and the last-green query of `decide` are not
changed (they query `branch=main` only, so no run of this work can be taken as main's last green gate). What changes is
that one job builds and four run. `docs/releasing.md` and the comment at the head of gate.yml are read in the code
commit; if either states that each shard builds, it is amended there.

## Checks

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| M1 | a | run M (D2): the minutes P_dep, P_lib, P_test of `decide`'s build and the compile and link minutes of P_test by λ, each obtained as defined | four parts stated with numbers | F-1190 acceptance, sentence 2 | obtained | exact | code verification |
| M2 | a, D4 | run M: R1, R2, R3 of D4 evaluated and the option picked by D4 | as D4 | D4 | A picked | exact | code verification |
| F1 | b | run F: median over its 4 shard jobs of non-test minutes (D1) | ≤ 0.5 × 32.57 = 16.29 min | F-1190 acceptance (the share handed to the registration), D6 | 8.7 min | 1.9 | code verification |
| F2 | b | run F: summed non-test runner-minutes of the run (D1, `decide` included) | ≤ 0.75 × 134.18 = 100.6 min | F-1190 acceptance (no saving moved into the build job), D1, D6 | 69 min | 1.5 | code verification |
| F3 | b | run F: each of the 4 shards' logs has the line `gate_test: <n> test binaries from target/release/gate-binaries.json, build skipped`, with n the count `decide` built | 4 of 4, n equal | D3 | 4 of 4 | exact | code verification |
| F4 | c | run F: the keys (binary, test) of its four `times.tsv` equal those of 49646095945; each key's outcome equals the base's, except at the base's 4 FAILED keys; F's failed keys are a subset of the base's 4; the `complete` job succeeds; shard 1's doc-tests exit 0 and its test-hooks step has 0 failed, as at the base | as stated | F-1190 acceptance, sentence 2; the brief's rule of the run | holds | exact | unchanged default output |
| F5 | d | run F: every test of the binary `baseline_hashes` is ok, the file unchanged B to head | all ok, no diff | F-1190 acceptance; rule 3 | holds | exact | unchanged default output |
| S1 | D3 | `Load.test_s1_a_complete_file_is_used_and_nothing_is_built`: a file of messages whose executables exist gives those binaries, in file order, and the build is not called | passes | D3 | passes | exact | code verification |
| S2 | D3 | `Load.test_s2_a_missing_file_falls_back_to_the_build`: FILE absent: the build is called once with today's command and its binaries are used; the printed reason names FILE | passes | D3 (fallback) | passes | exact | code verification |
| S3 | D3 | `Load.test_s3_a_missing_executable_falls_back_to_the_build`: one listed executable absent: as S2, the reason names it | passes | D3 | passes | exact | code verification |
| S4 | D3 | `Load.test_s4_an_empty_or_broken_file_falls_back`: an empty file, and a line that is not JSON: as S2 | passes | D3 | passes | exact | code verification |
| S5 | D3 | `Save.test_s5_save_build_writes_what_a_run_would_run`: `--save-build` with a fake build writes exactly the messages a run keeps (test profile, an executable), exits with the build's status, and writes no file after a failed build | passes | D3 | passes | exact | code verification |
| S6 | D3, e | `Workflow.test_s6_decide_builds_only_a_sharded_windows_run_and_a_shard_falls_back`: in gate.yml, `decide`'s build step's `if` holds `run == 'true'`, `n != '1'` and `windows-latest`, it and the upload are `continue-on-error`, `built` is an output; the tests step downloads only when `built` is true, passes `--binaries` only when the file exists, makes `target/tmp`, and puts `"${bins[@]}"` before `"${args[@]}"`; the `issues` job's `if` still holds `inputs.open_issues`; `decide` still queries `branch=main` | passes | D3, D7 | passes | exact | code verification |
| S7 | D5 | `Save.test_s7_one_command_for_both`: the argv of the build of `--save-build` equals that of a run without options | passes | D5 | passes | exact | unchanged default output |
| L1 | - | at the head, `python -m unittest` of `scripts/test_gate_test.py`, `test_gate_limits_f849.py`, `test_gate_hooks_f761.py`, `test_gate_shards.py`, `test_gate_attribute.py`; and `python -m unittest discover -s scripts -p "test_*.py"` at the head and at B (a `git archive` copy each) | the five pass; the head's failures of the discover run a subset of B's | rule 2; the brief | as stated | exact | unchanged default output |
| L2 | - | `git apply --check scripts/test_gate_limits_f849.mutation.patch` at the head | exit 0 | rules 2, 16 | exit 0 | exact | unchanged default output |
| L3 | - | `git diff --name-only` B to the head | only `.github/workflows/gate.yml`, `scripts/gate_test.py`, `scripts/test_gate_build_f1190.py`, `scripts/test_gate_build_f1190.mutation.patch`, this ADR, `docs/roadmap/proposals/1140-F-1190.json`, and `docs/releasing.md` if D7 amends it | the brief's owned files; rule 3 | as stated | exact | unchanged default output |

F1 to F5 are timings and outcomes of the one full run on GitHub that the brief and the lead name; the brief's "register no
check that needs a timing" is about this machine, where nothing is timed. Locally only the script tests run (no cargo:
the work changes no Rust file, so rule 7's fmt and clippy have no crate to run on; stated in the addendum).

## Mutations and negative controls (rule 16)

Run on a scratch copy of `scripts/`, each against `scripts/test_gate_build_f1190.py`:

- **MU1 (committed as `scripts/test_gate_build_f1190.mutation.patch`, `# expect-fail: python -m unittest
  scripts/test_gate_build_f1190.py`):** the loader takes the file without checking that each executable exists. Must be
  caught by S3.
- **MU2:** a missing file ends the run with an error instead of building. Caught by S2.
- **MU3:** `--save-build` writes every `compiler-artifact` message, not only the ones a run keeps. Caught by S5.
- **MU4:** the tests step passes `--binaries` without the test that the file exists. Caught by S6.
- **MU5:** `decide`'s build step without `continue-on-error`. Caught by S6.

Negative controls: S2 to S4 (a shard without usable binaries builds as today); run M's `timings_fetch` is the end-to-end
control that downloaded binaries list and run (R3).

## Runs

1. **Run M**, once: `git push origin <T>:refs/heads/gate/f1190-gate-build-time`, then `gh workflow run gate.yml --ref
   gate/f1190-gate-build-time -f os=windows-latest -f shards=4`; `open_issues` stays false (no issue), the `gate` job is
   off at T, and `decide`'s last-green query reads main only.
2. **Run F**, once, at the final head (T's changes removed): the same push (forced onto the same gate branch name) and the
   same dispatch; waited for in the background; its jobs, step times, `gate-*` artifacts and logs read; then
   `git push origin --delete gate/f1190-gate-build-time`. Before it, the lead is sent run M's result and the option D4
   picked (the lead's instruction), without waiting for an answer.

If D4 picks no option, run F is not made (nothing to measure) and is reported as not run.

## Decision rule

Done for F-1190 if M1 and M2 hold with A picked, F1 to F5, S1 to S7 and L1 to L3 hold in their registered runs with no
amendment, and each of MU1 to MU5 is caught. Partial otherwise, the missed rows named. A miss stays a miss: no limit
changes after a run and no run is repeated to pass.

## What is not covered

Linux shards (D3's shortcut); the wall-clock of a run (reported, no limit: under A the shards start after the build, so
the run's wall is about the build plus the longest shard, near today's); a cache and a split by binary (built only if D4
does not pick A, and then as follow-ups); option B of ADR 1137 (renaming or merging test binaries, not this item); the
variance between runners (one run F, as the brief sets).

## Open question for the maintainer

1. **Where the build runs.** (a) As steps of `decide`, as built here, because a job of its own changes the job list and
   the step count that `test_gate_shards.py` H3 pins (taken on the maintainer's standing instruction of 2026-11-11, take
   the recommendation, as it edits no existing test); (b) a job `build` of its own, which is clearer to read and needs
   the maintainer's word to edit H3's two lines (the job list, and nothing else). Recommendation: (b) at the next change
   of H3, (a) until then.

## Addendum 1: results (2026-12-16)

Commits after the registration (348941e16, alone): 961db7966 the code (gate.yml, gate_test.py, the new script test and
its patch); 6c2ad4041 the temporary changes of run M (D2); the commit after it removes them, so the tree of the head
equals 961db7966's. No amendment. Both runs were dispatched once each on `gate/f1190-gate-build-time`, which was deleted
from origin after run F was read. Measurements in S (`runM/`, `runF/`, `tools/nontest.py`, `tools/phases.py`,
`tools/compare.py`).

**Run M, 49848531336** (at 6c2ad4041; `decide` 32.03 min, `timings_fetch` 4.02, `timings_link` 28.95; `gate`, `complete`
and `issues` skipped, no issue opened). B_M = 28.02 min (gate_test `build finished in 0:28:01`, 1 372 test binaries).
1 380 files of 6 668 733 264 bytes uploaded as an artifact of 2 512 873 001 bytes, U_M = 3.08 min; target folder
12 731 914 573 bytes. D_M = 151 s = 2.52 min. In `timings_fetch` gate_test read `1372 test binaries from
target/release/gate-binaries.json, build skipped`, listed 6 852 tests and ran its 17 (shard 400/400), 0 failed.
Timing report of `decide`: 77 dependency units, 26 library units, 1 372 test units. The link job logged 1 396 links,
1 372 of them of the test executables, 726.5 s of link in 5 637.1 s of test-unit time, so λ = 0.129.

**Run F, 49868126014** (at a9a8f7a41, conclusion failure from the base's four red tests; wall 114.9 min, 18:09:24 to
20:04:20; the base run 49646095945 took 109.9). `decide` 42.60 min, its build 38.05 (gate_test 0:38:02, a slower runner
than run M's) and its upload 3.68. Shards (wall / tests / attribution / non-test, minutes): 1: 44.4 / 34.2 / 0.8 / 9.4
(shard 1's doc-tests built from cold in 3:19, exit 0); 2: 72.1 / 64.7 / 1.3 / 6.1; 3: 71.8 / 64.3 / 1.3 / 6.2;
4: 63.3 / 57.4 / 0.0 / 5.9. Downloads 146, 102, 85, 109 s.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| M1 | four parts stated with numbers | P_dep 3.37 min, P_lib 19.83 min, P_test 4.79 min, of it link 0.62 and compile 4.17 (λ 0.129) | met |
| M2 | D4 | R1: 6.67 GB ≤ 7.0 (2.51 GB compressed), upload succeeded; R2: 2.52 ≤ 28.02 - 16.29 = 11.73; R3: 1 372 = 1 372, listing without error. Option A picked | met |
| F1 | ≤ 16.29 min | median 6.17 min (ratio 0.19 of 32.57) | met |
| F2 | ≤ 100.6 min | 42.60 + 9.4 + 6.1 + 6.2 + 5.9 = 70.2 min | met |
| F3 | 4 of 4, n equal | 4 of 4 `1372 test binaries from target/release/gate-binaries.json, build skipped`; `decide` wrote 1 372 | met |
| F4 | as stated | keys 8 769 = 8 769, none in two shards; failed: the base's 4 and no other; 0 other outcomes differ; `complete` success (`4 shards, parts [1710, 1712, 1715, 1715], total [6852]`); doc-tests exit 0; test-hooks 7 passed, 0 failed | met |
| F5 | all ok, no diff | file unchanged B to head; `heated_cavity_paths_match_registered_hashes`, `cavity_paths_match_registered_hashes`, `shipped_cases_match_registered_hashes` ok; `rotating_channel_matches_pre_adr0005_hash` ignored, as at the base (`#[ignore]` in its source, never run by a gate) | met (see deviation 2) |
| S1 to S7 | pass | 7 of 7 ok (`python -m unittest scripts/test_gate_build_f1190.py -v`, at 961db7966) | met |
| L1 | five pass; head's failures ⊆ B's | five files: 65 tests OK (5 skipped, the end-to-end tests that need GATE_TEST_E2E=1); discover: head 409 OK, B 402 OK (5 skipped each), no failure | met |
| L2 | exit 0 | exit 0 | met |
| L3 | the owned files | gate.yml, gate_test.py, test_gate_build_f1190.py and its patch, this ADR, and (in the commit of this addendum) the proposal file | met |

Mutations, on a scratch copy against `scripts/test_gate_build_f1190.py` (`S/tools/mutate.py`): MU1 (the committed patch)
caught by S3; MU2 by S2, S3 and S4; MU3 by S5; MU4 by S6; MU5 by S6. Five of five caught.

Deviations. 1. The five existing script test files were run twice at 961db7966: the first call's output was cut by a
`tail` before its summary line, and the second was saved to a file; it did not change a result. 2. F5's wording "every
test ... is ok" did not set aside the one test of `baseline_hashes` that is `#[ignore]` in its source; it is ignored at
the base too and no gate runs it; the three the gate runs are ok. 3. `timings_link` ran after `decide` (it was given
`needs: decide`), not beside it; its numbers are from its own runner. 4. The phases of D2 overlap: 1 013 of the 1 372 test
units start before the last library unit ends, so P_lib holds much of the test units' compile; in summed unit-seconds the
build is dependencies 178 s, libraries 875 s, test units 5 600 s. 5. `docs/test-process.md` (line 609, "In a sharded
run every shard builds the workspace") is now out of date; it is not a file of this work (L3), so it is left to the
lead. `docs/releasing.md` stays true (the build starts from an empty target folder).

Not run: fmt and clippy (no crate is touched); cargo locally (none needed); Linux shards (D3's shortcut).

What was seen beyond the checks: the run's wall did not shrink (114.9 against 109.9 min): the build now precedes every
shard, and this run's `decide` drew a slow runner (38 min). The runner-minutes not spent on tests fell from a median of
134.2 to 70.2.

Size (actual): done; 0; 0; 1; 150000

**Decision by the registered rule: done.** M1 and M2 hold with A picked, F1 to F5, S1 to S7 and L1 to L3 hold in their
registered runs with no amendment, and five of five mutations are caught. Every clause of F-1190's acceptance is met by
this part (a: M1; b: F1; c: F4; d: F5; e: D7, S6).

### Open questions for the maintainer

1. **Where the build runs** (the registration's question 1): (a) steps of `decide`, as built; (b) a job `build` of its
   own, which needs the maintainer's word to edit `test_gate_shards.py` H3's job list. Recommendation: (b) at the next
   change of H3, (a) until then.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1140, 2026-12-16, done: a build-only run (28.0 min: dependencies 3.4, libraries 19.8, test binaries 4.8 of which link 0.6) picked building once; the gate's `decide` now builds the test binaries once for a sharded Windows run and the shards download them (2.5 GB, about 2 min), so in a full dispatched gate a shard's median non-test minutes fell from 32.6 to 6.2, with the same 8 769 tests and outcomes as the base and baseline_hashes unchanged.

## Amendment 1: the merge with batch 4 and F-858 (2026-12-16), written before the merge and its checks

The lead asked this work to merge 58195c682 (batch 4: the selected gate of ADR 1134, `--order-dir` of ADR 1156, the
schedule-only tier of ADR 1138) and then c678ab41a (F-858, ADR 1161) into this branch. A trial merge, reset without a
commit, showed that two existing tests of `scripts/test_gate_selection_f1186.py` fail with this work's `decide`:
`Render.test_d2_decide_is_unchanged_without_inputs_and_skips_a_selected_artifact` (`render_decide` runs `s["run"]` of
every step of `decide`, and the build needs `uses:` steps there; its stubs replace `python`, which step `d` now calls)
and `Render.test_d1b_the_full_plan_per_shard_is_unchanged` (the tests step gains the environment line `BUILT`, and F-858
changes three lines of the plan). The work stopped and reported the lines.

**The question and the answer.** The lead asked the maintainer: "May the F-1190 and F-858 agents edit
`scripts/test_gate_selection_f1186.py`, limited to the three lines F-1190 listed and the plan comparison for F-858's
workflow change?", option (a) recommended. The maintainer answered (2026-12-16): "go with your reccommendations". So
option (a); these edits, and no other in that file:

1. `render_decide`, before the line `        outs[s.get("id")] = bash_step(s["run"], env, DECIDE_STUBS, tmp, ws)[3]`:
   old: nothing; new: `        if "run" not in s:` / `            continue` (a `uses:` step has no shell to render).
2. `ctx_for`, after `        "needs.decide.outputs.order_run": "777",`: old: nothing; new:
   `        "needs.decide.outputs.built": "",` (a full run rendered without the build: `BUILT` expands empty and is dropped).
3. `DECIDE_STUBS`, after `python3() { command python "$@"; }`: old: nothing; new: `python() { command python "$@"; }`
   (step `d` and `sel` call `python`, the name setup-python gives on Windows, where `decide` now runs).
4. `test_d1b_the_full_plan_per_shard_is_unchanged`: old: `self.gate(self.base, ctx)`; new: `self.gate(expected, ctx)`,
   where `expected` is the base workflow (BASE stays `3fd054ea0`) with exactly F-858's three lines applied, each found
   once: `--test edit_lock_f755 > gate-out/test_hooks.log` becomes `--test edit_lock_f755 --test edit_lock_f855 >
   gate-out/test_hooks.log`; after `python scripts/process_report.py --check --history > gate-out/process_report.txt 2>&1
   || true` comes the line `python scripts/gate_keep_edit_lock.py --tsv gate-out/times.tsv gate-out/times_hooks.tsv --out
   gate-out || true`; `--feature-binary edit_lock_f755=test-hooks` becomes `--feature-binary edit_lock_f755=test-hooks
   --feature-binary edit_lock_f855=test-hooks`. The lead named F-858's "two workflow lines"; c678ab41a changes three
   (the third is the attribution's), and all three are named here.

**What `d1b` and `d2` still pin after the edits.** `d1b`: the plan (label, `if:`, non-empty environment, `with:`, the
stubbed commands, exit code and summary) of every step of every shard of a full run (schedule with 4 shards, dispatch
with 1 and with 4) equals that of the base workflow with only F-858's three lines; so the tests step of a full run is
unchanged when `built` is empty, and any other change to a step of `gate` fails it. `d2`: the outputs `run`,
`last_green`, `n`, `shards`, `order_run` of `decide` without inputs equal the base's, the selection outputs are empty,
and a selected artifact is passed over in the choice of the order run.

**The three interactions, decided, each with a new test in `scripts/test_gate_build_f1190.py`:**

| Id | Interaction | Decision | Honoured on downloaded binaries | Test, limit |
| --- | --- | --- | --- | --- |
| I1 | binaries + selection (`--only-file`) | a selected run builds its own targets: `decide` does not build when `steps.sel.outputs.mode` is not empty, and gate_test with both options prints `--binaries not used: --only-file builds its selection` and builds the selection | yes: the selection is run exactly, by its own build | `Interact.test_i1_a_selected_run_builds_its_selection`: the build's argv ends with the selection's target filters, the line is printed, `selected 1 of 1`; in gate.yml each of `decide`'s three build-side `if:`s holds `steps.sel.outputs.mode == ''`. Passes |
| I2 | binaries + `--order-dir` | unchanged code: the order and the split read the order run's times as before; a shard on downloaded binaries logs no `build finished` line, so an order run made under build-once gives `not scaled` | partly: the order and the split hold (every test in exactly one shard, one digest); F-1201's per-machine scaling is off once the order run used build-once | `Interact.test_i2_order_dir_splits_downloaded_binaries_without_scaling`: shards 1/2 and 2/2 with `--binaries` and an order folder whose logs have the build-skipped line run disjoint sets whose union is every test, print the same split digest and `not scaled`; the same folders with `build finished` lines print `scaled`. Passes |
| I3 | binaries + schedule-only | unchanged code: the list filters after the listing, whatever made the binaries | yes | `Interact.test_i3_schedule_only_leaves_out_a_listed_test_of_downloaded_binaries`: with `--binaries` and a list of one row the row's test is not run, the other three are, and the line `schedule-only ...: 1 rows, 1 tests left out` is printed. Passes |

The loss of I2 is recorded as a miss of no registered check (F-1201's tests are not changed) and is proposed as a
follow-up item in the addendum of this amendment.

**Checks of the merge** (at the head after the merge and the edits): `python -m unittest discover -s scripts -p
"test_*.py"` all pass; every committed `scripts/*.mutation.patch` applies (`git apply --check`) and its `# expect-fail:`
command fails with it applied (on a scratch copy), this work's included. Negative control, on a scratch copy: a
deliberate extra argument in the tests step (`--heartbeat 300 --x "${bins[@]}"`) fails `d1b`. Mutations on a scratch
copy: MU6, gate_test loads `--binaries` beside `--only-file` (caught by I1); MU7, `decide`'s build `if:` without
`steps.sel.outputs.mode == ''` (caught by I1). No hosted gate is run for this amendment (the lead's instruction).

### Addendum to amendment 1 (2026-12-16): results

Merges: 25728da0d (58195c682, conflicts in gate.yml and gate_test.py resolved as amendment 1 decides) and 6a717321d
(c678ab41a, no conflict). The edits to `scripts/test_gate_selection_f1186.py` are the four listed in amendment 1 and no
other (commit 7bab377c7, 14 lines added, 1 changed). `decide`'s comment says a selected run builds its selection.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| I1 | as registered | passes | met |
| I2 | as registered | passes: same digest, every test in one shard, `not scaled` from build-skipped logs, `scaled` from build logs | met |
| I3 | as registered | passes: t2 left out, t1, t3, t4 run, no cargo build | met |
| d1b, d2 and the other f1186 tests | pass | 23 run, OK (5 skipped, as before) | met |
| all script tests | pass | `python -m unittest discover -s scripts -p "test_*.py"`: 499 run, OK (11 skipped), run once | met |
| committed mutation patches | each applies and its expect-fail command fails | 26 of 26 apply and fail (exit 1), this work's MU1 patch included | met |
| negative control | `--x` in the tests step fails d1b | d1b fails (exit 1) | met |

Mutations (scratch clone, each restored after): MU1 caught by S3; MU2 by S2, S3, S4 and I1; MU3 by S5; MU4 and MU5 by S6;
MU6 by I1; MU7 by I1.

**The loss of I2.** Once a sharded run builds once, its shards log `gate_test: N test binaries from ..., build skipped`
and no `build finished` line, so a later run that takes it as its order run reads `not scaled`: F-1201's per-machine
scaling (ADR 1156) is off from the first build-once order run on. The order and the split themselves hold. F-1201's tests
are not changed. Proposed follow-up (in the proposal file, key `gate-scale-downloaded`, deps F-1190 and F-1201): a
speed measure that a shard on downloaded binaries records, and --order-dir scaling by it.

No hosted gate was run for this amendment. In the first sharded gate on main after the merge, look for: `decide` builds
and uploads (built true); each shard prints `build skipped`; a selected dispatch shows `decide`'s build steps skipped and
each shard printing `--binaries not used: --only-file builds its selection`; the hooks step runs edit_lock_f855.

`process_report.py --check` at this head: two failures, both generated files not current, docs/adr/index.md and
docs/reference-data.md. The second is already stale at 58195c682 itself; this work regenerates neither (the lead does at
merge).

## Amendment 2 (2026-12-16): the tests of this work do not read the repository's schedule-only list, written before the change

The lead reported that in the batch-5 merge (lead-f1128-perf at 5068a665c), with f1189-longest-tests-evidence (783be87e6)
merged, `python scripts/test_gate_build_f1190.py` run from the repository root fails 6 of 10 (I2, S1, S2, S3, S4, S7) with
`SystemExit: gate_test: the schedule-only row pressure_interp_f246::m3_w_levels_16_32 names no test of this run (4 such
rows)`, and passes from inside scripts/.

**A test set-up fault, not a fault of the gate.** `schedule_default` (gate_test.py line 369) returns the relative path
`scripts/gate_schedule_only.tsv` when it exists from the working directory, so a test that calls `gate_test.main()` on
made-up binaries reads the repository's real list from the root and none from scripts/; once 783be87e6 adds four rows,
those rows name no test of the made-up run and line 385 ends it. In a real run the list is applied to every test of every
binary (line 697 builds `jobs` from all listings, line 700 filters it) before the shard split (line 707), and with
`--binaries` the binaries are `decide`'s full `--workspace` build, the same set a shard builds itself; so a row naming a
test of another shard does not raise.

**The change.** In `scripts/test_gate_build_f1190.py` only: both helpers that call `gate_test.main()` (`main_with` and
`Interact.go`) replace `gate_test.schedule_default` with one that returns None, so no test reads the repository's list;
I3 keeps its own list, given by `--schedule-only`. No other file changes; gate_test.py is unchanged.

**Checks.** On a scratch copy of this branch with 783be87e6 merged (not committed here): `python
scripts/test_gate_build_f1190.py` from the root, and `python -m unittest discover -s scripts -p "test_*.py"` from the root
and `python -m unittest discover -p "test_*.py"` from scripts/, all pass; the 26 committed script mutation patches apply
and their expect-fail commands fail. Mutation MU8: the replacement removed from `main_with` is caught by S1 run from the
root of that copy.
