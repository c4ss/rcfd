# ADR 1102: F-736 registration: first GitHub runs of the daily gate (ADR 0653 checks on the runner)

Status: **REGISTERED 2026-12-16, written before any code of F-736 and before any run of its checks**, except the reading
of one scheduled run disclosed under "What was read" (S1). Results go in addenda at the end; nothing above them is
changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f736-daily-gate-first-runs.md` ([the brief](briefs/f736-daily-gate-first-runs.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f736-daily-gate-first-runs`
from f8e778cf3, worktree `E:/projects/cfd/rcfd/.claude/worktrees/f736-daily-gate-first-runs`, scratch folder
`E:/projects/cfd/w49i-work/f736-daily-gate-first-runs-scratch`. Item F-736, a follow-up of F-723
([ADR 0653](0653-f723-registration-daily-full-gate-with-failures-attributed-to-adrs.md)).

Size (agent): partial; 0; 1; 3; 160000

(Expected partial: the skip clause cannot be shown while the gate on main is red, and the dispatch waits for the lead and
the maintainer; no further registration expected; one heavy run, the release build behind `docs_site`; three questions;
about 160 000 bytes read, the gate logs included.)

## The acceptance (from `docs/roadmap.json`, read with a script)

> Every limit not stated here is registered in the ADR before the run. The first scheduled run after the push runs the
> gate with a non-empty last-green SHA and passes fmt with one line per package; a scheduled run with no push since a
> green run is skipped; a dispatch on a commit with one failing test (a test branch that is not merged) produces
> attribution.json with that test, its re-run, its ADRs and a candidate list, the bisect with input bisect finds the
> commit that broke it within bisect_minutes, and input open_issues opens one issue and no duplicate on a second run.

Clauses: **a1** the first scheduled run after the push runs the gate with a non-empty last-green SHA; **a2** it passes
fmt with one line per package; **a3** a scheduled run with no push since a green run is skipped; **a4** a dispatch on a
commit with one failing test produces attribution.json with that test, its re-run, its ADRs and a candidate list;
**a5** the bisect finds the commit that broke it within bisect_minutes; **a6** open_issues opens one issue; **a7** no
duplicate on a second run.

## What was read before this text (disclosed)

- AGENTS.md, the rules, the brief, ADR 0653 whole; `.github/workflows/gate.yml`, `scripts/gate_attribute.py` whole; the
  usage text of `scripts/gate_test.py` and `scripts/adr_test_index.py`; `scripts/process_report.py` (the registration
  lint); the F-736 entry of `docs/roadmap.json` (by a script).
- `gh run list --workflow "Full gate"` (all 65 runs). The push of ADR 0653 stage 1 is d55c43c46 (2026-11-16 17:32 UTC).
  The first scheduled run after it is **44060003415** (2026-11-17, d56933a88); the dispatch 43919555816 before it is not
  scheduled. Scheduled runs were green from 45005965135 (2026-11-22) to 46248518280 (2026-11-29, 5c543260b) and red from
  46403583992 (2026-11-30) to 49646095945 (2026-12-15, c7260ba40). Every scheduled run since 2026-11-17 has a head SHA
  different from the green run before it, by the listing.
- **S1 was read before this text**, because designing the checks needed it: in the job log of 44060003415, decide printed
  `last green Windows gate on main: eef6c09479bbd8cfdf344a8342afcf048967a463; this run: d56933a88f602a4402892432704145ae5c3cbc03
  (schedule, refs/heads/main); run: true`; the gate job ran; its step fmt concluded `success` and printed 24 lines
  `fmt <package>` (first `fmt rcfd-core`, last `fmt rcfd-studio`); the step tests then timed out at 290 min. The number of
  workspace members at d56933a88 (S2) was not looked at.
- The attribution artifacts of the red runs 46403583992, 46713851695, 47506974577, 47634447379 and 49646095945. Every
  failure in them is a test of `write_new_f998`, `feature_registry_f1112`, `feature_registry_f1113`,
  `analysis_setup_f1123`, `view::pictures::tests::u2_f1006_...` or `sa_beam_opt_ins_default_f672_bits`, and every one has
  base 5c543260b (`base_found: true`). The gate scripts and the workflow are byte-identical between 5c543260b and
  f8e778cf3 (`git diff --stat` of `gate.yml`, `gate_test.py`, `gate_attribute.py`, `adr_test_index.py`,
  `gate_limits.tsv`, `gate_shards_check.py`: empty).
- `crates/rcfd-core/Cargo.toml` at 5c543260b: no workspace dependency (serde, serde_json, thiserror only).

No source outside the repository is used: nothing here is numerical, and what the gate does is read from its own files
and logs.

## Design

**D1 (a1, a2, a3) from runs that exist.** The scheduled runs are read, read-only, with `gh run view --log --job` and
`gh run list`; each is named by its number. a3 needs a scheduled run whose SHA equals the SHA of the last green Windows
gate on main; since 2026-11-29 no gate on main is green, and before that every scheduled run had a new SHA, so a3 is
expected to be **not shown** by the runs that exist (S3). It can be shown only after a green gate on main followed by a
scheduled run with no push between (question Q1).

**D2 (a4 to a7) a probe branch.** A branch `f736-gate-probe`, made by me locally as five commits on top of **5c543260b**
(the last green Windows gate on main, so the only failing test of the branch is the probe's; current main fails in three
of four shards). It is never merged. The five commits, oldest first, each touching only
`crates/rcfd-core/tests/gate_probe_f736.rs` (rcfd-core has no workspace dependency, so a probe builds only that crate and
its three dependencies):

- P1 `F-736 gate probe 1: a passing test (ADR 1102)` adds the file:

  ```rust
  // ADR 1102, F-736: a probe of the daily gate's failure attribution, on the branch f736-gate-probe only (never merged).
  //! One test that passes until the third commit of the probe branch breaks it (ADR 1102).

  #[test]
  fn f736_probe_sum_of_one_to_three() {
      let sum: u32 = (1..=3).sum();
      assert_eq!(sum, 6);
  }
  ```

- P2 `F-736 gate probe 2: a comment only (ADR 1102)` appends the line `// Probe commit 2: a comment only.`
- P3 `F-736 gate probe 3: the test is broken (ADR 1102)` changes `assert_eq!(sum, 6);` to `assert_eq!(sum, 7);`
- P4 `F-736 gate probe 4: a comment only (ADR 1102)` appends `// Probe commit 4: a comment only.`
- P5 `F-736 gate probe 5: a comment only (ADR 1102)` appends `// Probe commit 5: a comment only.`

The index maps the test to ADR 1102 by its leading comment (E0) without ADR 1102 on the branch. With base 5c543260b the
candidates are P1 to P5 (all `direct`); the bisect probes P2 (index (-1+4)//2 = 1, passes), then P3 (fails) and returns
**P3** after two probes. The commits are kept as a bundle and as patches in the scratch folder; their SHAs are recorded
in the addendum. I do not push them: the push, the dispatch and the issue are the lead's, after the maintainer's word
(Q3). The commands, in order:

1. Precondition, read-only: the last green Windows gate on main is still 5c543260b (the decide query of `gate.yml`:
   `gh api "repos/c4ss/rcfd/actions/workflows/gate.yml/runs?branch=main&status=success&per_page=20" --jq '.workflow_runs[0].head_sha'`
   gives 5c543260b...). If it is not, the base would not be an ancestor of the probe branch, the bisect would probe
   commits before P1, where the test does not exist; stop, and the work goes on only after an amendment.
2. `git push origin <P5>:refs/heads/f736-gate-probe`
3. `gh workflow run "Full gate" -R c4ss/rcfd --ref f736-gate-probe -f os=windows-latest -f shards=4 -f bisect=true -f bisect_minutes=30 -f open_issues=true`
4. When it has completed: the run number R from `gh run list -R c4ss/rcfd --workflow "Full gate" --branch f736-gate-probe`;
   `gh run download R -R c4ss/rcfd -p "gate-attribution-*"`; `gh run download R -R c4ss/rcfd -p "gate-windows-latest-*"`;
   `gh run view R -R c4ss/rcfd --json jobs` (the steps' start and end); the log of the job `issues`;
   `gh issue list -R c4ss/rcfd --state all --search "gate_probe_f736 in:title" --json number,title,state,createdAt`.
5. The second run (a7): `gh run rerun R -R c4ss/rcfd --job <databaseId of the job issues>`; when done, its log and the
   issue list of step 4 again.
6. After the readings, the lead's clean-up: `gh issue close <n> -R c4ss/rcfd` and `git push origin --delete f736-gate-probe`.

Shards 4 (the scheduled default), because an unsharded dispatch runs close to the 290 min limit of the tests step (the
scheduled run of 2026-11-20 ran out of it, ADR 0653 amendment 4). bisect_minutes 30 is the input's default.

**D3 the local rehearsal.** Before the hand-over, the same path runs on this machine on the probe commits, in a detached
worktree under the scratch folder, with `CARGO_TARGET_DIR` in the scratch folder and `CARGO_BUILD_JOBS=2`:
`scripts/gate_test.py` restricted to the probe test, then `scripts/adr_test_index.py` and `scripts/gate_attribute.py
attribute --rerun --bisect` with its own cargo probe, then `issues --dry-run`. This checks the probe branch and the
scripts, not the runner.

**D4 no code on this branch.** This branch adds this ADR, `docs/roadmap/proposals/1102-F-736.json` and one mutation patch
`scripts/test_gate_attribute.f736.mutation.patch` (rule 16). No Rust file, no workflow, no script, no golden, no hash
table changes; `baseline_hashes` is not run (rule 3 asks for it after a change of a shared solver file only).

## Checks (rule 14)

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R | `git log --reverse --stat f8e778cf3..HEAD`: this file is the first commit, alone | first and alone | rule 1 | as stated | exact | code verification |
| C0 | `git diff --name-only f8e778cf3 HEAD` | only this ADR, `docs/roadmap/proposals/1102-F-736.json`, `scripts/test_gate_attribute.f736.mutation.patch` | rule 3; the brief's owned files | as stated | exact | unchanged default output |
| S1 (a1, a2) | run 44060003415 (first scheduled run after d55c43c46): decide's line; the gate job; the step fmt's conclusion and its `fmt <package>` lines | last green non-empty (40 hex) and `run: true`; the gate job not skipped; fmt `success`; lines = S2's count | the acceptance (a1, a2) | read before this text: as disclosed | exact | code verification |
| S2 (a2) | workspace members at d56933a88: `git show d56933a88:Cargo.toml`, entries of `members` | equals the 24 fmt lines of S1 | the acceptance (a2, "one line per package") | 24 | exact | code verification |
| S3 (a3) | every scheduled run of "Full gate" from 44060003415 to 49646095945: decide's line and the gate job's conclusion | at least one run with `run: false` and the gate job skipped | the acceptance (a3) | none (miss expected: no scheduled run on the SHA of a green gate) | exact | code verification |
| S4 | the same runs: decide's `run` against its own last green and SHA | every run: `run: false` exactly when SHA = last green (event schedule, ref main), and the gate job skipped exactly then | ADR 0653 D3 | all consistent | exact | code verification |
| L1 | rehearsal at P5: `python scripts/gate_test.py --no-doc --tsv l1_times.tsv -- -p rcfd-core --test gate_probe_f736 > l1_test.log` | exit non-zero; `l1_times.tsv` one row, `gate_probe_f736`, `f736_probe_sum_of_one_to_three`, `FAILED` | design D2 | as stated | exact | code verification |
| L2 (a4, a5) | rehearsal at P5: `adr_test_index.py --out l2_index.json`; `gate_attribute.py attribute --tsv l1_times.tsv --log l1_test.log --index l2_index.json --base 5c543260b --head HEAD --rerun --bisect --bisect-minutes 30 --work <scratch>/bisect --json l2_attribution.json --summary l2_attribution.md` | one failure, crate rcfd-core; re-run `FAILED`, `flaky: false`; `1102` in `adrs` and `primary_adr` 1102; `base_found: true`; candidates exactly P1 to P5 in order, all `direct`; bisect `first_failing` P3, `budget_exhausted: false`; the command's wall time at most 30 min | the acceptance (a4, a5: bisect_minutes = 30) | wall time 10 min | 3 | code verification |
| L3 (a6) | `gate_attribute.py issues --json l2_attribution.json --dry-run` | exactly one line, `would open: Gate failure: rcfd-core/gate_probe_f736::f736_probe_sum_of_one_to_three` | the acceptance (a6) | as stated | exact | code verification |
| L4 | at P5 and at P3: `cargo fmt -p rcfd-core -- --check`; `cargo clippy -p rcfd-core --all-targets --locked -- -D warnings` | exit 0 each (the gate on the runner reaches its tests step) | `gate.yml` steps fmt and clippy | exit 0 | exact | code verification |
| L5 | negative control, at P2: the command of L1 | exit 0; the one row `ok` | design D2 (the bisect assumes a pass before P3) | as stated | exact | code verification |
| M | mutations of `scripts/gate_attribute.py` on scratch copies in the probe worktree, each run as L2 (and L3) once | each caught (a limit of L2 or L3 missed) | rule 16 | caught | exact | code verification |
| P | `python -m unittest scripts/test_gate_attribute.py` on this branch, then with `scripts/test_gate_attribute.f736.mutation.patch` applied on a scratch copy | passes; fails | rule 16 | as stated | exact | code verification |
| G0 | step 1 of D2 before the dispatch | head SHA 5c543260b... | design D2 | as stated | exact | code verification |
| G1 (a4) | the dispatched run R: `attribution.json` of the shard whose times hold the probe test | the test `rcfd-core/gate_probe_f736::f736_probe_sum_of_one_to_three` with outcome `FAILED`, re-run `FAILED`, `flaky: false`, `1102` in `adrs`, `base_found: true`, candidates P1 to P5 in order | the acceptance (a4) | as stated | exact | code verification |
| G2 (a4) | run R: the rows `FAILED` or `TIMEOUT` of every shard's `times.tsv` whose re-run is not `ok` | exactly one, the probe test ("a commit with one failing test") | the acceptance (a4) | one | exact | code verification |
| G3 (a5) | run R: the probe's `bisect` in `attribution.json`; the duration of the step `failure attribution` of that shard (jobs API, `completed_at - started_at`) | `first_failing` P3, `budget_exhausted: false`; duration at most 30 min (an upper bound of the bisect's time; above 30 min the clause is recorded as not shown) | the acceptance (a5: bisect_minutes = 30) | 15 min | 2 | code verification |
| G4 (a6) | run R: the log of the job `issues`; the issue list of step 4 | the job `success`; exactly one issue URL printed; exactly one issue whose title contains `gate_probe_f736`, its title `Gate failure: rcfd-core/gate_probe_f736::f736_probe_sum_of_one_to_three` | the acceptance (a6) | one | exact | code verification |
| G5 (a7) | the re-run of the job `issues` (step 5) | the job `success`; its log prints `open issue exists: Gate failure: rcfd-core/gate_probe_f736::f736_probe_sum_of_one_to_three` and no issue URL; still exactly one issue with `gate_probe_f736` in its title | the acceptance (a7) | as stated | exact | code verification |
| D | `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1184`; `python scripts/process_report.py --check` | pass; pass; pass, but a generated file that is only not current | rules 7 and 9; the brief | pass | exact | code verification |

S1's numbers were seen before this text (disclosed above); its limits are those of the acceptance, not chosen after it.
Every run of this table is made once. G0 to G5 are made only after the lead's push and dispatch; until then they are
"not run".

## Mutations (rule 16)

Each on a scratch copy of `scripts/gate_attribute.py`, run as L2 (and L3) on the probe worktree, once:

- **M1** the bisect returns the last passing candidate: `return {"first_failing": cands[hi]["sha"], ...` becomes
  `cands[lo]["sha"]` in the final return. Must be caught by L2 (`first_failing` P2, not P3). This one is committed as
  `scripts/test_gate_attribute.f736.mutation.patch`, first line
  `# expect-fail: python -m unittest scripts/test_gate_attribute.py` (its test `test_bisect_finds_first_failing`).
- **M2** flaky inverted: `rec["flaky"] = rec["rerun"]["outcome"] != "ok"`. Must be caught by L2 (`flaky: true`, no
  bisect) and L3 (no line).
- **M3** the direct relation dropped: the first loop of `relation` returns nothing. Must be caught by L2 (no candidate
  `direct`).

## Decision rule

**done** for F-736 if every clause a1 to a7 holds in its registered check (a1, a2: S1 and S2; a3: S3; a4: G1 and G2;
a5: G3; a6: G4; a7: G5) with no amendment, and C0 holds (the defaults are bit-identical: no code changes); **partial**
otherwise. A clause whose run was not made is not met. L1 to L5, M and P are checks of the probe and the scripts on
this machine; they do not stand in for a G row.

## What is not covered

- a3 until a green gate on main is followed by a scheduled run with no push between (Q1).
- The time the bisect itself took on the runner: `attribution.json` does not record it, so G3 bounds it by the step's
  duration, which also holds the index build and the re-run (Q2).
- The scheduled run's own attribution, bisect and issues (open_issues and bisect are dispatch inputs only).

## Questions for the maintainer (registered now; answers go under their own heading)

- **Q1** a3 cannot be shown while the gate on main is red (since 2026-11-30). Options: (a) the lead records the first
  scheduled run after a green gate on main with no push between, in an addendum here; (b) treat ADR 0653's S5 (the
  decide step with a stub) as enough and drop a3 from the runner. Recommendation: (a).
- **Q2** G3 can only bound the bisect by the step's duration. Options: (a) accept the bound; (b) a follow-up item that
  writes the bisect's seconds into `attribution.json` (a change of `gate_attribute.py`, not made here: the brief allows
  new files only). Recommendation: (a), and (b) only if G3's step runs past 30 min.
- **Q3** D2 needs the maintainer's word: a push of the probe branch to the public repository, one dispatch of about 400
  runner minutes (four shards), one issue opened and one re-run of the job `issues`, then the issue closed and the branch
  deleted. Options: (a) yes, as D2; (b) no, F-736 stays partial on L1 to L5. Recommendation: (a). The second run of a7 is
  a re-run of the job `issues` and not a second dispatch; taken on the maintainer's standing instruction of 2026-11-11
  (take the recommendation): it tests the same duplicate check for a fifth of a minute instead of 400 runner minutes.

## Amendment 1 (2026-12-16, after L2 and before L2', L3, M and every G run): the probe branch needs ADR 1102 in its tree

**What L2 showed.** L2 (run once, at P5 = e5983015b) met every limit but one: the probe test's `adrs` were `['0653']` and
its `primary_adr` 0653, not 1102. Re-run `FAILED`, `flaky: false`, `base_found: true`, the candidates P1 to P5 all
`direct`, the bisect's `first_failing` P3 (621622bbc) after two probes (P2 pass, P3 fail), `budget_exhausted: false`,
95 s in all. L2 is recorded as a **miss** of that one limit; its limit is not changed.

**Cause.** `header_adr` of `scripts/adr_test_index.py` gives E0 only "when that ADR exists" in the tree it reads (its
docstring and its last line, `n in known`). ADR 1102 is not in the tree of 5c543260b, so the header line gave no E0; the
index then mapped the test by E1 (`f736` in the file name gives F-736, whose roadmap note names ADR 0653). The index
did what it is written to do; design D2 was wrong to say that E0 needs no ADR file. The runner would give the same, so
G1's limit "`1102` in `adrs`" would miss for the same set-up cause.

**Correction of the set-up.** The probe branch gets a first commit **P0** `F-736 gate probe 0: ADR 1102 in the tree, for
the index (ADR 1102)`, which adds `docs/adr/1102-f736-registration-first-github-runs-of-the-daily-gate.md` exactly as it
is in the registration commit 4ebb0ef51, and nothing else. P1 to P5 follow with the same content and subjects as
registered, so their SHAs change; the new SHAs are recorded in the addendum. P0 touches only `docs/`, which is neither
rcfd-core's folder nor a dependency's nor a root manifest, so it is not a candidate: the candidates and the bisect stay
P1 to P5 and P3. The tree of `crates/` at each Pk is byte-identical to the registered one, so L1, L4 and L5 (already
run on the registered commits) are not run again; they stand for the corrected branch.

**The corrected runs, each once.** L2' is L2 with its registered command and limits, at the new P5. L3, which has not
been run, reads L2' 's `attribution.json`. M1 to M3 run as registered, against L2' and L3. G0 to G5 use the new SHAs;
the push of step 2 of D2 pushes the new P5. L2 stays as recorded above. By the decision rule, an amendment means the
item cannot be done under this registration.

## Addendum 1: results (2026-12-16)

Each run made once, except the deviation below. Logs in the scratch folder: `s3.tsv` (S3, S4), `r44060003415_decide.log`
and `r44060003415_gate.log` (S1), `l1_*`, `l5_*`, `l4_*`, `l2.log`, `l2_attribution.json`, `l2a_*`, `l3.log`,
`mut/` (M1 to M3), `p_unmodified.log`; the probe branch as `f736-gate-probe.bundle` (amendment 1) and
`f736-gate-probe-registered.bundle` (as registered), and as patches in `probe-patches-a1/`.

Probe commits as registered: P1 34dac8503, P2 f0e238b45, P3 621622bbc, P4 120d4645b, P5 e5983015b. After amendment 1
(the branch to push): P0 9c1a2b538c583ab1f20ab25efb5168eeec4b92c1, P1 57f4fbb7b15e9a82101626e46934a475e561bfed,
P2 8d016ad299dce2e66297b3113723a117840fb778, P3 72eb7aff5359cd3b5c03e3ba103a142b58b24cde,
P4 7fab110590054a47dcc692ba01324f7a8581cce3, P5 17495ab00156e43eefbb1241441939880c4a8124. `git diff e5983015b
17495ab00` is the ADR file alone.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| R | the registration first and alone | 4ebb0ef51, one file; amendment 1 f9beea2c5 before L2', L3, M and G | yes |
| C0 | only this ADR, the proposal, the mutation patch | the same three files (shown before the report) | yes |
| S1 (a1, a2) | last green non-empty, `run: true`, gate ran, fmt `success`, lines = S2 | `last green ...: eef6c09479bbd8cfdf344a8342afcf048967a463; this run: d56933a88... (schedule, refs/heads/main); run: true`; the gate job ran (its tests step then timed out at 290 min); fmt `success`, 24 lines `fmt <package>` (read before the registration, as disclosed) | yes |
| S2 (a2) | members at d56933a88 = 24 fmt lines | 24 members, the same 24 names as the fmt lines | yes |
| S3 (a3) | at least one scheduled run with `run: false` and the gate skipped | 28 scheduled runs, 44060003415 to 49646095945: none; each SHA differs from its last green (the ten runs at c7260ba40 from 2026-12-06 have last green 5c543260b) | **no (miss: not shown)** |
| S4 | `run: false` exactly when SHA = last green; gate skipped exactly then | 28 of 28 consistent: SHA differs, `run: true`, gate jobs ran | yes |
| L1 | exit non-zero, one row FAILED | exit 101, one row `gate_probe_f736 f736_probe_sum_of_one_to_three FAILED 0.02` | yes |
| L2 | registered limits | every limit met but one: `adrs` `['0653']`, primary 0653 (cause in amendment 1); bisect P3 after 2 probes, 95 s | **no (miss)** |
| L2' | the limits of L2, on the corrected branch | one failure, rcfd-core, re-run `FAILED`, `flaky: false`; `adrs` `['0653', '1102']`, primary 1102 (E0, E2, E3, E7, E8); `base_found: true`, 6 commits, candidates P1 to P5 all `direct` (P0 not one); `first_failing` 72eb7aff5 (P3), probes P2 pass, P3 fail, `budget_exhausted: false`; 58 s | yes |
| L3 | exactly one `would open` line | `would open: Gate failure: rcfd-core/gate_probe_f736::f736_probe_sum_of_one_to_three`, one line | yes |
| L4 | fmt and clippy exit 0 at P5 and P3 | 0, 0 at e5983015b; 0, 0 at 621622bbc | yes |
| L5 | at P2 exit 0, row `ok` | exit 0, `ok 0.02` | yes |
| M | each mutation caught | M1, M2, M3 caught (below) | yes |
| P | passes; fails with the patch | OK (10 run, 1 skipped); with the patch `test_bisect_finds_first_failing` and `test_bisect_in_worktrees_with_probe_cmd` fail | yes |
| D | docs_site, proposals check, process report | in addendum 2 | - |
| G0 to G5 | as registered | not run: they wait for the maintainer's word (Q3) and the lead's push and dispatch | not run |

| Mutation | Caught by | Result |
| --- | --- | --- |
| M1 bisect returns the last passing candidate | L2' | `first_failing` 8d016ad29 (P2), not P3 |
| M2 flaky inverted | L2', L3 | `flaky: true`, no bisect; L3 prints no line |
| M3 direct relation dropped | L2' | no candidate |

**Deviation.** P's run on the unmodified file was made twice: the first run's result line was cut off by `tail -3`
(the test's own prints came after it), so it showed no result; the second run kept the whole output (`exit 0`,
`OK (skipped=1)`). Nothing changed between them.

**Size (actual):** partial; 0 (one amendment); 1 (the release build behind `docs_site`); 3; about 200 000 bytes read.

**Decision by the registered rule: partial.** a3 is not shown (S3), a4 to a7 are not run (G0 to G5 wait for the
dispatch), and amendment 1 was needed; a1 and a2 hold (S1, S2), and the defaults are unchanged (C0, no code).

For the dispatch, the commands of D2 apply with the corrected P5: step 2 is
`git push origin 17495ab00156e43eefbb1241441939880c4a8124:refs/heads/f736-gate-probe` (if the objects are gone:
`git fetch E:/projects/cfd/w49i-work/f736-daily-gate-first-runs-scratch/f736-gate-probe.bundle HEAD` first).

## For the lead: roadmap entries

> Proposed status: partial.

> ADR 1102, 2026-12-16, partial: the first scheduled run after the push of ADR 0653 stage 1 (44060003415) ran the gate with last green eef6c094 and passed fmt with 24 lines for 24 members; none of the 28 scheduled runs to 2026-12-15 was skipped because none fell on the SHA of a green gate (every decide line consistent); the dispatch clauses were rehearsed locally on a probe branch, where the bisect found the breaking commit in two probes and, after amendment 1, the index named ADR 1102.

> Gap: Missing: a scheduled run skipped with no push since a green gate (none yet: the gate on main is red since 2026-11-30), and the dispatch on the probe branch f736-gate-probe with bisect and open_issues, registered in ADR 1102 as G0 to G5 (attribution.json with the probe test, the bisect on its third commit within 30 min, one issue, no duplicate on a re-run of the job issues), which waits for the maintainer's word, the lead's push and dispatch.

The same entries are in `docs/roadmap/proposals/1102-F-736.json`. No follow-up item is proposed.

## Open questions for the maintainer

Q1 to Q3 as registered above, with their options and recommendations: Q1 (a3 waits for a green gate on main; recommend
recording it then), Q2 (the bisect time is bounded by the step's duration; recommend accepting the bound), Q3 (the
push, the dispatch and one issue on the public repository; recommend yes).

## Addendum 2: row D (2026-12-16)

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| D | docs_site passes; the proposal check passes; the process report passes but a generated file only not current | `cargo test -p rcfd-cli --release --test docs_site`: 2 passed, exit 0 (after the build of 9 min 53 s with `CARGO_BUILD_JOBS=2`); `python scripts/roadmap_proposals.py check --start 1184 docs/roadmap/proposals/1102-F-736.json`: `F-736: todo -> partial; gap set`, exit 0; `python scripts/process_report.py --check`: one failure, `docs/adr/index.md` not current (generated, left to the lead by rule 9) | yes |

The first call of the proposal check was made without the file argument and stopped at argparse's usage error before
any check; the call with the file is the run. This addendum changes only this file; its links were already checked in
addendum 1's tree, and it adds none. The decision stays **partial** (addendum 1).

## Addendum 3: the dispatched run (2026-12-16)

The lead pushed `f736-gate-probe` at 17495ab00 and dispatched run 49804427834 (four shards, bisect, bisect_minutes 30,
open_issues). Read read-only with `gh run view`, `gh run download` and `gh issue view`; the artifacts are in the scratch
folder under `g-49804427834/`. Shards 2 and 4 green, 1 and 3 red; `issues` success at 15:13 UTC; `complete` success.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| G0 | last green on main 5c543260b | decide: `last green Windows gate on main: 5c543260b7c72690ec5f1f5671e518d3ec5ff799; this run: 17495ab00... (workflow_dispatch, refs/heads/f736-gate-probe); run: true` | yes |
| G1 (a4) | the probe test FAILED, re-run FAILED, not flaky, `1102` in `adrs`, `base_found`, candidates P1 to P5 | shard 3's `attribution.json`: all as limited; `adrs` `['0653', '1102']`, primary 1102, 6 commits, candidates 57f4fbb7b to 17495ab00 all `direct` | yes |
| G2 (a4) | exactly one non-flaky failure over the shards, the probe test | two: the probe test (shard 3) and `rcfd-cli/docs_site::docs_site_builds_with_no_broken_links` (shard 1, re-run `FAILED`, no candidate) | **no (miss)** |
| G3 (a5) | `first_failing` P3, budget not used up, step at most 30 min | `first_failing` 72eb7aff5 (P3), probes P2 pass and P3 fail, `budget_exhausted: false`; the step `failure attribution` of shard 3 took 56 s (14:58:21 to 14:59:17) | yes |
| G4 (a6) | job success; exactly one issue URL; exactly one issue with `gate_probe_f736`, the registered title | job success; **two** URLs: #50 (`Gate failure: rcfd-cli/docs_site::docs_site_builds_with_no_broken_links`) and #51 (`Gate failure: rcfd-core/gate_probe_f736::f736_probe_sum_of_one_to_three`); exactly one issue with `gate_probe_f736`, #51, the registered title | **no (miss: two issues)** |

**Cause of the second failure (diagnosed, the probe branch's own doing, not main's).** The docs_site test failed with
`[("adr/1102-f736-registration-first-github-runs-of-the-daily-gate.html", "briefs/f736-daily-gate-first-runs.html")]`
as a relative link that does not resolve. P0 of amendment 1 put ADR 1102 into the tree of 5c543260b, whose
`docs/adr/briefs/` has no file `f736-daily-gate-first-runs.md` (`git cat-file -e` fails there); the brief came to main
later. Amendment 1 did not check P0 against `docs_site` on the probe tree. The attribution was right not to list a
candidate: P0 touches only `docs/`, which the candidate rule does not relate to a crate (a limit of ADR 0653's rule,
noted, not a defect of this run). The gate itself, the attribution and the issues path behaved as designed; the set-up
had two failing tests instead of one.

G5 follows in addendum 4, after the lead's re-run of the job `issues` (job 153523050648).

## Addendum 4: G5 and the decision (2026-12-16)

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| G5 (a7) | job success; `open issue exists: Gate failure: rcfd-core/gate_probe_f736::f736_probe_sum_of_one_to_three`, no issue URL; still one issue with `gate_probe_f736` | the lead's re-run (attempt 2, job 153555283880, 15:45 UTC): success; `open issue exists: ...docs_site...` and `open issue exists: ...gate_probe_f736::f736_probe_sum_of_one_to_three`; no URL; the issues with `Gate failure` in the title are still #50 and #51 only | yes |

**Clauses:**
- a1 and a2 hold (S1, S2).
- a3 is not shown (S3).
- a4 holds for the probe test (G1). The run did not have one failing test (G2 missed, the set-up cause is in addendum 3).
- a5 holds (G3: P3, two probes, step 56 s).
- a6 missed as registered (G4: two issues opened, one per non-flaky failure, so one for the probe test).
- a7 holds (G5).

**Decision by the registered rule: partial.** a3 is not shown, G2 and G4 missed, and amendment 1 was needed.

**For the lead, the clean-up:** close #50 and #51, and delete the branch `f736-gate-probe`. Both issues come from the probe branch: #51 by design, and #50 from P0's link to a brief that the tree of 5c543260b does not have. Neither issue reports a defect of main.

The entries of addendum 1 are replaced by `docs/roadmap/proposals/1102-F-736.json` as it is at this commit (note and gap
updated to the run).
