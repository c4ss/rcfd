# ADR 1247: F-1242 registration: the two stale mutation patches and the check that every patch applies

Status: **REGISTERED 2026-12-20, written before any code of F-1242 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Fable 5.2 (`claude-fable-5-2`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1242-stale-mutation-patches.md` ([the brief](briefs/f1242-stale-mutation-patches.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch
`f1242-stale-mutation-patches`, base 4d11a634c722fef230821115607fcfff83e8da72, worktree
`E:/projects/cfd/rcfd/.claude/worktrees/f1242-stale-mutation-patches`, scratch folder and cargo target directory
`E:/projects/cfd/w49i-work/f1242-stale-mutation-patches-scratch`.

Size (agent): done; 0; 2; 0; 120000

(Expected done; no further registration; two heavy runs on the shared machine: the release build of the engine
binaries and of the overset test file with its two runs, and the Studio build with its two runs of one Playwright
spec; no question for the maintainer; about 120 000 bytes read.)

## The acceptance (F-1242, read in full from `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run.
> apps/studio-web/tests/e2e/canvas-f1150.spec.mutation.patch and
> crates/rcfd-fv/tests/overset_fingerprints_adr0748.mutation.patch pass git apply --check on main; each keeps the
> mutation its ADR describes (the same fault in the same function), is applied and its expect-fail command run once
> and fails for the registered reason, and the unmutated test passes; a check that every tracked *.mutation.patch
> applies is run by the push script or the pull-request check with no exception list; each refreshed patch is its own
> commit listed for the maintainer.

## What was read, and what was measured beforehand

AGENTS.md, the rules (version 7) and the brief, whole. `scripts/pr_check.py` whole; of `scripts/push_main.py` the
usage text on mutation patches, `expect_fail`, `patch_paths`, `verify_patch`, `tree_blockers`, the head of `do_run`
and its loop over the patches, `ENGINE_BINARIES`. `scripts/test_pr_check.py` lines 1 to 146 and its mutation patch.
`.github/workflows/pr-check.yml` lines 1 to 60 (the plan job) and the line of `ci.yml` that runs every
`scripts/test_*.py`. The two stale patches whole. ADR 0748: the table of planned mutations (line 201, M1), the
results of M1 (line 320) and amendment A4 (lines 471 to 525). ADR 1052: the table of mutations (line 199, M1), its
results (line 278). The head of `apps/studio-web/tests/e2e/canvas-f1150.spec.ts` (lines 1 to 60) and `findMcp` of
`tests/support/project.ts`. ADR 1240 lines 1 to 120, for the form.

Measured at the base, before this file (no test was run):

- `git apply --check` of each of the 350 tracked `*.mutation.patch`: 348 apply, the two of the item do not; the loop
  takes 9.9 s on this machine.
- The overset patch (commit 0a1abe82) replaces, in `overset_pressure` of `impl OversetSolver` in
  `crates/rcfd-fv/src/overset.rs`, `Amg::new(&a, s.linear.amg_settings())` by
  `Amg::new(&a, rcfd_linalg::AmgSettings::default())`, at line 2029 of its day. The line is on main unchanged, at line
  2077, still in `overset_pressure` (which starts at line 2030 and ends before `prescribed_pressure` at 2136); F-369
  (ADR 1164, commits 2f83461d and 7315c1e9) added lines above it and changed two context lines of the hunk (`conn` is
  now `rows`, and the indentation is one level deeper). A second call of the same form, at line 2223 in another
  function, is not the registered fault and is not touched.
- The canvas patch (commit 9ebf93c2) replaces, in `RunFieldPanel` of
  `apps/studio-web/src/renderer/canvas/Canvas.tsx`, `useMemo(() => new SharedCamera(), [run])` by
  `useMemo(() => (run === '' ? new SharedCamera() : undefined), [run])`, at line 363 of its day. The line is on main
  unchanged, at line 410, in `RunFieldPanel`; F-1151 (ADR 1053, commit fa476b05) added two lines just below it (the
  shared choices), which are the hunk's changed context, and later items moved it down.

So for both patches the mutated code exists and only the hunk's position and context moved. No published source is
needed and no vendor document was read.

## Design

### The two patches

Each patch is made again with `git diff` after the same one-line edit of the same line, with its first line
(`# expect-fail: ...`) kept byte for byte, and committed alone. The expect-fail commands are not changed. No test,
golden, hash table or source file is changed by this item; the mutated source is restored with `git apply -R` and the
tree is clean before each commit.

The runs are made in the worktree, as `push_main.verify_patch` makes them (apply, run the command, remove), with
`CARGO_TARGET_DIR` in the scratch folder and `CARGO_BUILD_JOBS=2`. For the canvas spec the engine binaries
(`push_main.ENGINE_BINARIES`) are built first into the same target directory from the unmutated tree, since the spec
is skipped, and so passes, without `rcfd-mcp`; `npm ci` is run once in `apps/studio-web`. For each patch the unmutated
run is made first, then the patch is applied and its expect-fail command run once.

### The check

`push_main.stale_patches(root)`: the tracked `*.mutation.patch` (`git ls-files`) for which `git apply --check` does
not exit 0, sorted. It takes no list of exceptions and no option that leaves a patch out. It is called in two places:

1. `scripts/pr_check.py plan` (the plan job of `.github/workflows/pr-check.yml`): after the outputs are printed, a
   stale patch is named on standard error and the command exits 1. The plan job then fails and the job "required
   check" is red (`verdict` requires the plan's success). The workflow file is not edited.
2. `scripts/push_main.py --run` (`do_run`): after the working-tree check and before any test, a stale patch stops the
   run with its name; nothing is written to the ledger.

Fallback fixed now: if an existing self-test of `push_main.py` or `pr_check.py` fails with place 2 (for example a
fixture repository that holds a patch that does not apply on purpose), no existing test is edited; place 2 is left
out, the acceptance's "the push script or the pull-request check" is met by place 1 alone, and the addendum says so.

The self-test is a new file, `scripts/test_pr_check_f1242.py` (run by `ci.yml` with every `scripts/test_*.py`), on a
temporary repository: no stale patch gives the empty list and `plan` exits 0; one patch whose context does not match
is named alone and `plan` exits 1 with its name on standard error; a stale patch that the diff does not touch and
that lies under no touched crate is named all the same (no selection, no exception). Its committed mutation
(rule 16) is `scripts/test_pr_check_f1242.mutation.patch`.

## Checks

Each registered run is made once. Limits are the acceptance's own or exact.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| P1 | `git apply --check` of each of the two refreshed patches at the head | exit 0, both | acceptance, clause 1 | exit 0 | exact | code verification |
| P2 | `git apply --check` of every tracked `*.mutation.patch` at the head (the brief) | 0 stale | the brief; acceptance, clause 4 | 0 of 351 | exact | code verification |
| O1 | old and new overset patch: the removed and added lines equal byte for byte, the hunk in `overset_pressure`, first line unchanged | equal; only the `index` line, the hunk header and context lines differ | acceptance, clause 2 ("the same fault in the same function") | as stated | exact | code verification |
| O2 | unmutated: `cargo test --release -p rcfd-fv --test overset_fingerprints_adr0748` | exit 0; 18 passed, 0 failed, 2 ignored | acceptance, clause 3; the counts from ADR 0748 amendment 1, results ("18 passed, 2 ignored") | as stated | exact | code verification |
| O3 | mutated (the new patch applied): the same command, once | exit not 0; the nine tests `*_old_order` (W1 to W9 of ADR 0748) fail and no other test fails | acceptance, clause 2; ADR 0748, M1 "must fail: W1 to W9" and its result "all nine old-order tests fail; the default tests pass" | as stated | exact | code verification |
| C1 | old and new canvas patch: as O1, the hunk in `RunFieldPanel` | as O1 | acceptance, clause 2 | as stated | exact | code verification |
| C2 | unmutated: `cd apps/studio-web && npm run build && npm run package:dir && npx playwright test tests/e2e/canvas-f1150.spec.ts --project=electron` | exit 0; 1 passed, 0 skipped | acceptance, clause 3 | as stated | exact | code verification |
| C3 | mutated (the new patch applied): the same command, once | exit not 0; the one test fails at an expectation of E1 (a moved panel's shown view is not at the moved camera), not at S1, a build step or a time-out of the set-up | acceptance, clause 2; ADR 1052, M1 "must fail: E1" and its result "samples after the move at the framed camera, not moved; S1 held" | as stated | exact | code verification |
| K1 | `python -m unittest scripts/test_pr_check_f1242.py` | OK | acceptance, clause 4 ("a check ... with no exception list"); the brief ("with its own self-test") | OK | exact | code verification |
| K2 | `stale_patches` on the real tree: at the base, and at the head | exactly the two patches of the item; then none | the measurement above; acceptance, clause 4 | as stated | exact | code verification |
| K3 | the existing self-tests, unedited: `python -m unittest scripts/test_pr_check.py scripts/test_push_main.py scripts/test_push_main_built_group.py scripts/test_push_main_docs.py scripts/test_push_main_src_docs.py` | OK | rule 3 and the brief (no existing test edited) | OK, or the fallback above | exact | unchanged default output |
| K4 | the time of `stale_patches` on the real tree, this machine | at most 60 s | [tolerance table](../process/tolerances.md), row "Run time or memory, as a budget" (a stated budget with the estimate beside it) | 10 s (measured above as a shell loop) | 6 | unchanged default output |
| K5 | `python scripts/process_report.py --check` | no failure but a generated page that is only not current | rule 7 | as stated | exact | code verification |

Rule 7's `cargo fmt` and `clippy` do not apply: no Rust file is changed. `npm test` of `apps/studio-web` is not run
whole: no file of the app is changed (the brief: one spec).

### Negative controls and planned mutations (rule 16)

- O3 and C3 are themselves the mutations the item is about; O2 and C2 are their controls.
- K2 at the base is the negative control of the check on real data: it must name the two stale patches before they
  are refreshed.
- KM1 (committed, `scripts/test_pr_check_f1242.mutation.patch`, expect-fail
  `python -m unittest scripts/test_pr_check_f1242.py`): `stale_patches` returns the empty list always. Must fail:
  the test of the one stale patch and the test of the unselected stale patch.
- KM2 (scratch only): `pr_check.py plan` prints the stale patches and exits 0. Must fail: the test that `plan`
  exits 1.

## Decision rule

- **done**: every row above is met in its one run and KM1 and KM2 are caught (with the fallback, place 1 alone).
- **partial**: a patch's fault could not be kept (reported with what replaced the code and a recommendation, no new
  fault invented), or one of O2, O3, C2, C3 is missed or could not be run on this machine (recorded with what was
  seen, not tuned), or a mutation of the check is not caught.
- **todo**: neither patch applies at the head.

## What is not covered

- The check on the hosted Linux runner: it is run here on Windows only. The repository's attributes give the same
  line ends on both (`* text=auto eol=lf`); no hosted run is made, since no Rust source or test changes.
- Whether the 348 other patches are still caught by their commands: only that they apply.
- The push script's own run on a merge (`--run`) is exercised by its self-tests, not by a real merge.

## Amendment before any run (2026-12-20)

Written after the registration (commit ce7663d0) and before any counted run. The maintainer made the acceptance of
F-1242 strict on 2026-12-20 (the lead's commit 26257f6d, merged into this work as 86bbd19d); the lead asked for this
amendment with the exact limits. Where a row below and a row of the table above speak of the same thing, the row
below applies; nothing below is weaker than the row it replaces. Every count is N of N, each run is made once with
no retry, a re-run counts as a failure, no limit is amended after the first counted run, and anything missed makes
the item partial.

### What happened between the registration and this amendment (disclosed; none of it is a counted run)

- The two patches were made again with `git diff` (not yet committed) and `git apply --check` of both passed.
- The check and its self-test were written. The self-test was run while it was being written: its first two runs
  failed from faults of the test's own set-up (a change of a patched file, a base commit not moved), which were
  corrected. The five existing self-test files of K3 were run three times: once with the check inside `do_run`, where
  `test_push_main.Resume.test_a_verified_mutation_patch_is_not_verified_again` failed (it counts every `git apply`
  that `do_run` starts); once with the fallback of the registration; once with the check in `main` before `do_run`
  (the design below), where the 122 tests pass. No existing test was edited.
- A script that would have made the runs O2, O3, C2 and C3 was started and its shells were stopped by me during its
  first step, the release build of the engine binaries; that build was left to finish (6 min 01 s, exit 0). No test
  of the item had started: its log of steps is empty.

### The acceptance as rewritten (read again from `docs/roadmap.json` at 86bbd19d)

> Every limit not stated here is registered in the ADR before the run, and no limit here is amended after the first
> run: a missed limit makes the item partial. (1) apps/studio-web/tests/e2e/canvas-f1150.spec.mutation.patch and
> crates/rcfd-fv/tests/overset_fingerprints_adr0748.mutation.patch pass git apply --check on main. (2) Each plants the
> fault its ADR text describes, in the same function, changing no more lines than the original; the ADR sentence, the
> old patch and the new patch are shown side by side. (3) Before the run the ADR names the test and the assertion
> (file and line) that must fail; the expect-fail command on the mutated tree fails at that assertion and at no
> other, and passes 3 of 3 on the unmutated tree. (4) Every other tracked *.mutation.patch (all of them, counted)
> still applies and a registered sample of at least 20 is run and is caught. (5) A check with no exception list fails
> when any tracked patch does not apply; it is shown failing on the base commit naming exactly the two stale patches,
> failing in its self-test on a patch made stale, and passing after the refresh; it runs in push_main.py and in the
> pull-request check. If the mutated code is gone, no new fault is invented and the item is partial. Each refreshed
> patch is its own commit listed for the maintainer.

### Design changes

- The fallback of the registration is withdrawn: the check runs in both places. In `push_main.py` it is called in
  `main`, on `--run`, after the plan is printed and before `do_run` (so before the regeneration and every check); a
  stale patch prints `push_main: FAILED: mutation patches that do not apply (git apply --check): <names>`, returns 1
  and writes nothing to the ledger. In `pr_check.py plan` as registered.
- The commits, in this order: this amendment; the check with its self-test; the committed mutation of the
  self-test; the overset patch alone; the canvas patch alone; the addendum with the proposal. The tree of the commit
  of the check still holds the two stale patches: it is "the base commit" with the check in it, used by A5a.
- Where the runs are made: in the worktree at the commit that holds both refreshed patches, with
  `CARGO_TARGET_DIR=<scratch>/target`, `CARGO_BUILD_JOBS=2`, and the worktree's ignored `target` folder made a
  directory junction to `<scratch>/target-wt`, so that a command that names `--target-dir target/mutation` is run as
  it is written and still builds in the scratch folder. `npm ci` once in `apps/studio-web`. The engine binaries are
  those of the unmutated tree; `push_main.ENGINE_BINARIES` is built again before C2 and before each Studio patch of
  the sample, since a mutation's command may have rebuilt one of them from a mutated tree.
- A mutated run is `python scripts/pr_check.py mutations <patch>` (one patch per call: `push_main.verify_patch`
  applies it, runs its command, removes it), with its output kept; the tree is clean after each.

### The assertions that must fail, named before the run (clause 3)

Overset, `crates/rcfd-fv/tests/overset_fingerprints_adr0748.rs` (read at 86bbd19d; the lines of ADR 0748 addendum 1,
"W1 line 286, W2 540, W3 and W4 at `check` line 606, W5 1051, W6 1299, W7 1537, W8 1863, W9 2079", carried over the
one later change of the file, 334613c3, which adds 14 lines before W7 and W8 and 32 before W9):

| ADR 0748 | Test | The assertion that must fail (line of the file) |
| --- | --- | --- |
| W1 | `t1_d1c_old_order` | 286, `assert_eq!(f, BASE, "W1: D1c under the old order")` |
| W2 | `t2_d1b_old_order` | 540, `assert_eq!(f, BASE, "W2: D1b under the old order")` |
| W3 | `t3_r2b_old_order` | 606, `assert_eq!(got, want, "{name}")` in `check`, with the name "W3 R2b, old order" |
| W4 | `t4_r2_prime_old_order` | 606, the same line, with a name that starts "W4 R2'" |
| W5 | `t5_f0_old_order` | 1051, `assert_eq!(under_old_order(f0_fingerprints), BASE, "W5: F0 under the old order")` |
| W6 | `t6_r2e_old_order` | 1299, `assert_eq!(got, want, "{name}")` in `check_hash`, with a name that starts "W6 " |
| W7 | `t7_b1_old_order` | 1551, `assert_eq!(q, B1_QUADRATIC, "W7: quadratic stencils under the old order")` |
| W8 | `t8_d1_old_order` | 1877, `assert_eq!(f, BASE, "W8: D1 under the old order")` |
| W9 | `t9_a6_old_order` | 2111, the `assert_eq!` on `h` that starts on that line |

Canvas, `apps/studio-web/tests/e2e/canvas-f1150.spec.ts` (unchanged since the patch's commit 9ebf93c2): the one test
of the file, "S1, E1 to E3: a camera moved in a following panel of a live run is kept across every swap of its two
views", at line 305, `expect(per[0]!.differ).toBe(0);` (ADR 1052 addendum 1: M1 caught at "spec line 305").

### The sample of the other patches, chosen before any run (clause 4)

Rule, fixed before the list was computed: of the 348 tracked `*.mutation.patch` at the base other than the two of the
item, the 20 whose path (as `git ls-files` prints it, UTF-8) has the smallest SHA-256, in ascending order of the
digest. No patch is left out for its cost or for the tool its command needs. The rule gives (digest's first eight
hexadecimal digits; the command is the patch's first line):

| S | Digest | Patch |
| --- | --- | --- |
| 1 | 00281d83 | `crates/rcfd-workspace/tests/shipped_store_adr0748.mutation.patch` |
| 2 | 01594eb2 | `crates/rcfd-api/tests/mesh_interfaces_f1030.mutation.patch` |
| 3 | 01a434ef | `crates/rcfd-io/tests/hdf5_chunked_f014.mutation.patch` |
| 4 | 01c42ec2 | `crates/rcfd-fem/tests/si_nonlinear_rollback.mutation.patch` |
| 5 | 032324cb | `scripts/test_limit_audit_inline.mutation.patch` |
| 6 | 049141e4 | `apps/studio-web/tests/unit/installers-solid-run-f1003.spec.mutation.patch` |
| 7 | 052d7ea5 | `crates/rcfd-api/tests/solid_case_nl_transient_f1142.mutation.patch` |
| 8 | 070376f8 | `scripts/test_push_main.items.mutation.patch` |
| 9 | 080c6038 | `crates/rcfd-fem/tests/sa_damped_visco_clone_refusals.mutation.patch` |
| 10 | 08870fe8 | `crates/rcfd-fem/tests/set_mass_properties_f1068.mutation.patch` |
| 11 | 08895025 | `crates/rcfd-api/tests/f885_kept_gradient_lag.mutation.patch` |
| 12 | 088ff48f | `crates/rcfd-linalg/tests/sa_supernodal.mutation.patch` |
| 13 | 0998d2ac | `crates/rcfd-mcp/tests/define_region_f1027.mutation.patch` |
| 14 | 0a0edcad | `crates/rcfd-fv/tests/mixture_bubble_column_f127.mutation.patch` |
| 15 | 0a8c0e7a | `scripts/test_push_main.resume.mutation.patch` |
| 16 | 0b1691b6 | `crates/rcfd-api/tests/calculix_flow_f1137.mutation.patch` |
| 17 | 0c1f568d | `crates/rcfd-fem/tests/sa_ortho_rotating.mutation.patch` |
| 18 | 0c3cded0 | `crates/rcfd-mcp/tests/design_journal_f274.mutation.patch` |
| 19 | 0c835fcb | `crates/rcfd-fv/tests/harmonic_balance_f138.mutation.patch` |
| 20 | 0c852950 | `apps/studio-web/tests/unit/f891.spec.mutation.patch` |

"Caught" is stricter than the push script's: the patch applies, its command exits with a status other than 0, and
its output shows a failed test (a `test ... FAILED` line of cargo, a failed spec of Playwright, a `FAIL:` or `ERROR:`
of unittest in a test body); a command that fails by a build error, a missing tool, or with no test run is not
caught. A patch of the sample that is not caught is a finding of the report; it is not repaired here, and it makes
A4b missed.

### The table of checks (it replaces P1, P2, O1 to O3, C1 to C3 and K1 to K3; K4 and K5 stay as registered)

Source of every limit: the clause of the acceptance named in the first column. Estimate "as stated" and margin
"exact" for every row. Kind: code verification.

| Id | Clause | Check | Limit |
| --- | --- | --- | --- |
| A1 | 1 | `git apply --check` of each of the two patches at the head | exit 0, 2 of 2 |
| A2a | 2 | overset: old and new patch side by side with the sentence of ADR 0748 (M1) | the same removed line and the same added line byte for byte; 1 line removed and 1 added, as the original; the hunk inside `overset_pressure` (lines 2030 to 2135 of `overset.rs`); the first line unchanged; the added line is what the ADR sentence says ("the AMG build of `overset_pressure` takes `rcfd_linalg::AmgSettings::default()` again") |
| A2b | 2 | canvas: the same with the sentence of ADR 1052 (M1) | the same; the hunk inside `RunFieldPanel`; the added line is the ADR's `useMemo(() => (run === '' ? new SharedCamera() : undefined), [run])` |
| A3a | 3 | overset, unmutated: `cargo test --release -p rcfd-fv --test overset_fingerprints_adr0748`, three runs | 3 of 3 exit 0, each 18 passed, 0 failed, 2 ignored |
| A3b | 3 | overset, mutated, one run | exit not 0; exactly 9 failed and 9 passed, 2 ignored; the failed tests are the nine of the table above, each with one panic, at the line named for it, and no panic at any other line |
| A3c | 3 | canvas, unmutated: the patch's command whole (build, package, the one spec), three runs | 3 of 3 exit 0, each 1 passed, 0 failed, 0 skipped, 0 flaky |
| A3d | 3 | canvas, mutated, one run | exit not 0; the build and the packaging succeed; 1 failed, 0 passed, 0 skipped; the one error Playwright reports is the expectation at line 305 of the spec, and no other error is reported |
| A4a | 4 | `git apply --check` of every tracked `*.mutation.patch` at the head, counted | the 348 others: 348 of 348 apply; with the two and the new one of this item, 351 of 351 |
| A4b | 4 | the sample S1 to S20, each run once | 20 of 20 caught, by the meaning above |
| A5a | 5 | at the commit of the check (the two patches still stale), in a clone in the scratch folder: `python scripts/pr_check.py plan --base HEAD^ --head HEAD`, and `push_main.stale_patches` | `plan` exits 1 and its standard error names exactly the two patches of the item, no other; `stale_patches` returns exactly those two |
| A5b | 5 | the same two at the head, in a clone | `plan` exits 0 with nothing on standard error about patches; `stale_patches` returns the empty list |
| A5c | 5 | `python -m unittest scripts/test_pr_check_f1242.py`, one run at the head | OK, 6 of 6: a patch made stale is named alone by `stale_patches`; `plan` exits 1 naming a stale patch that no diff selects; a change that makes two patches stale names both; `push_main.py --run` (through `main`) returns 1 naming the stale patch and does not reach `do_run`; without a stale patch `plan` exits 0 and `--run` reaches `do_run` |
| A5d | 5 | the function has no exception list | `stale_patches(root)` takes the root alone and reads no file or variable but the patches; shown by its text |
| A5e | 5, rule 3 | the five existing self-test files of K3, unedited, one run at the head | OK, 122 of 122 |
| A5f | rule 16 | mutations of the check, each alone on a scratch clone, the self-test once: KM1 (committed: `stale_patches` returns the empty list), KM2 (`plan` exits 0 with stale patches), KM3 (`main` of `push_main.py` does not call the check) | 3 of 3 caught; KM1 also by `python scripts/pr_check.py mutations scripts/test_pr_check_f1242.mutation.patch` |

Size (agent): the registered line stands as written; with this amendment the expected heavy runs are 4 (the two of
the registration, the three unmutated runs of each patch counted with them, and the sample's cargo builds and its
Studio specs as two more).

### Decision rule (it replaces the registered one)

- **done**: every row A1 to A5f, K4 and K5 is met in its first counted run.
- **partial**: any row is missed or not run, for whatever reason, the machine included; or a patch's mutated code is
  gone (no new fault is invented).
- **todo**: neither patch applies at the head.

## Addendum 1: results (2026-12-20)

Commits: the registration ce7663d0; the merge of the lead's commit 86bbd19d; the amendment 62d54f28; the check with
its self-test 1e33cc93; its committed mutation 9cd9437e; the overset patch alone 048a48e7; the canvas patch alone
ff3903ea. Every counted run below was made once, after 62d54f28, with no retry and no re-run: the Rust runs in the
release profile with `CARGO_BUILD_JOBS=2` and the target directories in the scratch folder (the worktree's `target`
a junction for the time of the runs, removed afterwards), on Windows 11, in the worktree at ff3903ea; A5a and A5b in
clones in the scratch folder. The tree was clean after every run (`git status` counted after each: 0). The limits
are those of the amendment; none was changed.

### Clause 2: the ADR sentence, the old patch and the new patch

Overset. ADR 0748, M1: "in `overset.rs` the AMG build of `overset_pressure` takes
`rcfd_linalg::AmgSettings::default()` again (the way back ignored in the overset solver)".

| | Old (0a1abe82) | New (048a48e7) |
| --- | --- | --- |
| first line | `# expect-fail: cargo test --release -p rcfd-fv --test overset_fingerprints_adr0748` | the same |
| index | `0d40dbd1..0207f6e2` | `4bc407511..5f680e50e` |
| hunk | `@@ -2026,7 +2026,7 @@ impl OversetSolver {` | `@@ -2074,7 +2074,7 @@ impl OversetSolver {` |
| context 1 | `let (a, b) = overset_system(&pm, conn, &scale, &current);` | `let (a, b) = overset_system(&pm, rows, &scale, &current);` |
| context 2, 3 | the two comment lines of ADR 0748 | the same |
| removed | `let amg = Amg::new(&a, s.linear.amg_settings());` | the same |
| added | `let amg = Amg::new(&a, rcfd_linalg::AmgSettings::default());` | the same |
| context 4 to 6 | `*psys = Some(PressureSystem { a, amg, p1: None });`, `b`, `}` | the same |

The changed line is line 2077 of `overset.rs`, inside `overset_pressure` (lines 2030 to 2135). One line removed and
one added, as the original.

Canvas. ADR 1052, M1: "`RunFieldPanel` makes no shared camera (`useMemo(() => (run === '' ? new SharedCamera() :
undefined), [run])`; no panel's run is empty): each view keeps its own, as at the base".

| | Old (9ebf93c2) | New (ff3903ea) |
| --- | --- | --- |
| first line | `# expect-fail: cd apps/studio-web && npm run build && npm run package:dir && npx playwright test tests/e2e/canvas-f1150.spec.ts --project=electron` | the same |
| index | `fae87a18c..4a8a8ec8c` | `4cfff0121..d3763fb43` |
| hunk | `@@ -360,7 +360,7 @@ function RunFieldPanel({ view, run, field, picture }: ...` | `@@ -407,7 +407,7 @@ function RunFieldPanel({ view, run, field, picture, followed }: ...` |
| context 1 to 3 | `const onA = ...`, `const onB = ...`, `// F-1150 (ADR 1052): one camera for the panel's views` | the same |
| removed | `const camera = useMemo(() => new SharedCamera(), [run]);` | the same |
| added | `const camera = useMemo(() => (run === '' ? new SharedCamera() : undefined), [run]);` | the same |
| context 4 to 6 | the comment "the first field view at the last snapshot ...", `const fresh = ...`, `const now: Pair = ...` | `// F-1151 (ADR 1053): and one set of the user's choices`, `const choices = useMemo(() => new SharedChoices(), [run]);`, the comment "the first field view at the last snapshot ..." |

The changed line is line 410 of `Canvas.tsx`, inside `RunFieldPanel`. One line removed and one added, as the
original.

### The table of results

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1 | both patches pass `git apply --check` at the head, 2 of 2 | 2 of 2 | yes |
| A2a | overset: same removed and added line, 1 and 1, in `overset_pressure`, first line unchanged, the ADR's fault | as the table above; `diff` of the removed and added lines of the old and the new patch: no difference | yes |
| A2b | canvas: the same, in `RunFieldPanel` | as the table above; no difference | yes |
| A3a | overset unmutated, 3 of 3 exit 0, each 18 passed, 0 failed, 2 ignored | 3 of 3 exit 0; 18 passed, 0 failed, 2 ignored in each (31.8 s, 23.4 s, 22.9 s) | yes |
| A3b | overset mutated: exit not 0; 9 failed, 9 passed, 2 ignored; the nine named tests, each one panic at its named line, no other | exit not 0; 9 passed, 9 failed, 2 ignored; `t1_d1c_old_order` at 286, `t2_d1b_old_order` at 540, `t3_r2b_old_order` at 606 ("W3 R2b, old order"), `t4_r2_prime_old_order` at 606 ("W4 R2'b, old order"), `t5_f0_old_order` at 1051, `t6_r2e_old_order` at 1299 ("W6 R2e TG_1, implicit Euler chosen, old order"), `t7_b1_old_order` at 1551, `t8_d1_old_order` at 1877, `t9_a6_old_order` at 2111; nine panics, none elsewhere | yes |
| A3c | canvas unmutated, 3 of 3 exit 0, each 1 passed, 0 failed, 0 skipped, 0 flaky | 3 of 3 exit 0; "1 passed" in each (36.8 s, 36.9 s, 33.9 s), no failed, skipped or flaky line; the engine taken from the scratch target directory | yes |
| A3d | canvas mutated: exit not 0; build and packaging succeed; 1 failed, 0 passed, 0 skipped; the one error is the expectation at line 305 | exit not 0; packaged; "1 failed"; one error, `expect(received).toBe(expected)`, expected 0, received 174, at `canvas-f1150.spec.ts:305:26` (`expect(per[0]!.differ).toBe(0)`); S1 printed as held (live true, views 2/2) | yes |
| A4a | the 348 others apply, 348 of 348; 351 of 351 with the two and the new one | 351 of 351 apply, 0 stale | yes |
| A4b | S1 to S20, 20 of 20 caught (exit not 0 through a failed test) | 20 of 20: the 15 cargo commands each end in `test result: FAILED` with 1 failed test and no build error; S5 unittest 1 failure of 1 test; S8 3 failures and S15 1 failure of 91 tests; S6 3 specs failed, 1 passed; S20 1 spec failed, 2 passed | yes |
| A5a | at the commit of the check: `plan` exits 1 naming exactly the two patches; `stale_patches` returns exactly those two | at 1e33cc93: exit 1; standard error "pr_check: mutation patches that do not apply (git apply --check): apps/studio-web/tests/e2e/canvas-f1150.spec.mutation.patch crates/rcfd-fv/tests/overset_fingerprints_adr0748.mutation.patch"; `stale_patches` the same two | yes |
| A5b | at the head: `plan` exits 0, nothing on standard error; `stale_patches` empty | at ff3903ea: exit 0, standard error empty; `[]` | yes |
| A5c | the self-test, OK, 6 of 6 | Ran 6 tests, OK | yes |
| A5d | no exception list | `stale_patches(root)`: `git ls-files -z -- *.mutation.patch`, then `git apply --check` of each name; one parameter, no other input | yes |
| A5e | the five existing self-test files, OK, 122 of 122 | Ran 122 tests, OK | yes |
| A5f | KM1, KM2, KM3 caught, 3 of 3; KM1 also through `pr_check.py mutations` | KM1 (through `pr_check.py mutations` on the committed patch): 4 of 6 tests fail, "1 of 1 mutations caught"; KM2: 2 fail (`test_plan_is_red_for_a_stale_patch_the_diff_does_not_select`, `test_a_patch_changed_out_of_date_by_the_diff_is_stale`); KM3: 1 fails (`test_run_stops_for_a_stale_patch_before_any_check`) | yes |
| K4 | `stale_patches` on the real tree at most 60 s | 12.0 s and 10.5 s (350 and 351 patches) | yes |
| K5 | `process_report.py --check`: no failure but a generated page that is only not current | see "Checks of rule 7" below | see below |

The sample, in the registered order, each with what failed: S1 `d1_restated_under_the_default`; S2
`x1_an_axis_other_than_z_on_the_turned_mesh`; S3 `b3_filters_deflate_shuffle_fletcher32`; S4
`r1_to_r4_n1_n2_corrected`; S5 `test_limit_audit_inline.py` (1 failure); S6 U1 to U3 of
`installers-solid-run-f1003.spec.ts`; S7 `k1_case_reproduces_the_api_run`; S8 `test_push_main.py` (3 failures); S9
`f1015_clone_refusals`; S10 `p1_parallel_axis`; S11 `f885_kg_variants_act`; S12
`t2_t3_supernodal_30_cubed_residual_counts_against_up_looking_and_n2`; S13
`c5_refusals_are_located_and_write_nothing`; S14 `s5_one_d_source_flux`; S15 `test_push_main.py` (1 failure); S16
`f1_flow_case_builds_the_gmsh_twins`; S17 `rq1_rp1_nr1_rotating_per_point`; S18 one of the nine tests of
`design_journal_f274`; S19 `p1_shift_advances_each_harmonic_by_its_phase`; S20 one spec of `f891.spec.ts`. No
finding: no patch of the sample was not caught.

### Deviations and disclosures

- What happened before the amendment is in the amendment. After it, no run was repeated.
- The check in `push_main.py` sits in `main`, not in `do_run`: the existing test
  `test_push_main.Resume.test_a_verified_mutation_patch_is_not_verified_again` counts every `git apply` that `do_run`
  starts and would have needed an edit. `main` is the only caller of `do_run` outside the tests, so every `--run`
  passes the check.
- W3 and W4 of the overset file assert only on Windows (`if cfg!(windows)` in `check` and `check_hash`, as the file
  was registered); on the hosted Linux runner the patch is caught by the other old-order tests. Not run there.
- `--run` of `push_main.py` on a real merge was not made; the self-test drives `main` with `--run` on a temporary
  repository.

### Checks of rule 7

No Rust file and no file of the Studio's sources changed, so `cargo fmt`, `clippy` and `npm test` do not apply.
`python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`: run with this addendum
in the tree; the result is in the commit message of this addendum and in the report.

### Size

Size (agent, actual): done; 0; 4; 0; 150000

(One amendment, before any run, asked for by the lead; four heavy runs: the engine binaries, the overset file four
times, the canvas command four times, the sample's fifteen cargo commands in two target directories.)

### Decision

By the rule of the amendment: **done**. Every row A1 to A5f and K4 is met in its first counted run; K5 as reported.

## Open questions for the maintainer

None. For the maintainer's view before the merge, as the brief asks: the two commits 048a48e7 (the overset patch) and
ff3903ea (the canvas patch), each one patch file alone, shown side by side above.

## For the lead: roadmap entries

Status proposed: done. The same entries are in `docs/roadmap/proposals/1247-F-1242.json`.

> ADR 1247, 2026-12-20, done: the two stale mutation patches (overset_fingerprints_adr0748, canvas-f1150) are made again on the same line of the same function and apply; each is caught at the assertions named beforehand (overset: the nine old-order tests at their nine lines; canvas: line 305 of the spec) and passes 3 of 3 unmutated; 351 of 351 tracked patches apply and a sample of 20 chosen by SHA-256 of the path is caught 20 of 20; push_main.py --run and pr_check.py plan now stop for any tracked patch that does not apply, with no exception list.

No follow-up items.

The proposal's base is 26257f6de6d4e00e292d4b9e5880a43fd8879cf9, the lead's commit that rewrote the item's acceptance (merged as 86bbd19d): against the
branch's first base, 4d11a634, `roadmap_proposals.py check` reports the item as changed (title and acceptance).
