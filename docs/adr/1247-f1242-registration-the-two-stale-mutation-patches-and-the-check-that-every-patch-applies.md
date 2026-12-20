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
