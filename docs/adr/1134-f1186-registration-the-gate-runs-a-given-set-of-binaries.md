# ADR 1134: F-1186 registration: the gate runs a given set of test binaries (gate_test.py --only-file, gate.yml inputs only and select_base)

Status: **REGISTERED 2026-12-16, written before any code of F-1186 and before any run of its checks.** What was done
before this text: reading (below); `cargo metadata --no-deps` saved in the scratch folder as `meta.json` (no build); the
`gate-windows-latest-*` artifacts of the base run 49646095945 downloaded to the scratch folder `base/` and read by short
scripts (counts, times, executable names). No code is written in the worktree and no check of this registration was run.
Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1186-gate-selection-input.md` ([the brief](briefs/f1186-gate-selection-input.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1186-gate-selection-input`,
at the brief's commit 3fd054ea0, the base B of every comparison of files below. Scratch folder
`E:/projects/cfd/w49i-work/f1186-gate-selection-input-scratch` (S below).

Size (agent): done; 0; 0; 1; 95000

## The item and this part

F-1186's acceptance (read from `docs/roadmap.json` by a script) asks, among other clauses, that "gate.yml takes it as a
dispatch input; with no input the gate runs everything and the scheduled gate is unchanged". This registration covers
the part the brief gives this branch, clause by clause:

- **p1** `python scripts/gate_test.py --only-file PATH` runs only the binaries listed one per line in PATH
  (`crate/binary`), still sharded, and a name it does not find is an error (interface ii of the brief).
- **p2** `gate.yml` takes two more dispatch inputs, `select_base` (the gate runs the selector for select_base..its head
  and runs that set) and `only` (a list of `crate/binary`); GitHub's limit on a dispatch input is stated with what happens
  above it (interface iii).
- **p3** A selected run does not count as a full gate anywhere: it does not move the last green gate, does not open or
  close gate-failure issues, does not write the times a later full run balances its shards by, and its name and summary
  say that it is selected and how many binaries of how many.
- **p4** With neither input, and on the schedule, the workflow's behaviour is unchanged, shown by the rendered plan of a
  full run before and after (the list and order of commands per shard), not by running one.
- **p5** Whether fewer shards are used for a small set, and whether the build can skip crates no selected binary needs,
  are measured and registered.
- **p6** A fault of the selector selects everything; until `scripts/select_tests.py` exists (branch
  f1186-test-selector), `select_base` is tested against a stand-in script of interface (i).
- **p7** One dispatched selected run of a few fast binaries on `gate/f1186-gate-selection-input` shows that the inputs
  work on the hosted runners; it opens no issue.

The selector itself, its call in `push_main.py`, and the replay are other branches' parts; F-1186 is done only when its
whole acceptance is met.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work. In full: the scoping record
[ADR 1132](1132-running-only-the-tests-a-change-affects-scoping-record.md), `scripts/gate_test.py` (456 lines),
`.github/workflows/gate.yml` (310 lines), `scripts/test_gate_test.py`, `scripts/test_gate_hooks_f761.py`; of
`scripts/test_gate_shards.py` the class `H3Workflow` (lines 112 to 158); of `scripts/test_gate_limits_f849.py` the class
`Workflow` and the head of `EndToEnd` (lines 372 to 460); the `# expect-fail:` line of
`scripts/test_gate_limits_f849.mutation.patch`; of `scripts/process_report.py` the registration lint `sec_r`; the head
and the table of checks of ADR 1101 (the form). The F-1186 entry of `docs/roadmap.json` by a script. `git grep` of the
users of `gate_test` and of the gate's artifact names in `scripts/` and `.github/`. Bytes read: about 95 000.

Sources outside the repository, opened and read in this conversation (neither is a vendor's documentation of an
algorithm; both state the platform's own limits and rules):

- GitHub Docs, "Workflow syntax for GitHub Actions"
  (https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax), section
  `on.workflow_dispatch.inputs`, the note: "The maximum number of top-level properties for `inputs` is 25." and "The
  maximum payload for `inputs` is 65,535 characters." No separate limit of one string input is stated. Section `run-name`:
  "If `run-name` is omitted or is only whitespace, then the run name is set to event-specific information for the
  workflow run."
- The Cargo Book, "Features", section "Feature resolver version 2"
  (https://doc.rust-lang.org/cargo/reference/features.html): "Dev-dependencies do not activate features unless building a
  Cargo target that needs them (like tests or examples)", and under "Resolver version 2 command-line flags" the features
  flags apply to "any of the packages selected on the command-line with `-p` and `--workspace` flags".

What the reading and the scratch measurements show, before any code:

1. **Existing tests fix much of gate.yml's text.** `test_gate_shards.H3Workflow`: the four jobs `complete`, `decide`,
   `gate`, `issues` and no other; 12 steps in `gate`; the gate job's name starts with
   `full gate, ${{ inputs.os || 'windows-latest' }}${{ needs.decide.outputs.n != '1' && ` and ends with `|| '' }}`; the
   artifact names `gate-…` and `gate-attribution-…` are fixed. `test_gate_hooks_f761.Workflow` fixes the step order and
   that the tests step names no `features`; `test_gate_limits_f849.Workflow` that the one gate_test command of the tests
   step holds `--limits scripts/gate_limits.tsv` and `"${args[@]}"`. PyYAML 6.0.3 is installed here, so the YAML
   assertions run. These tests are not edited, so: no new job, no new step in `gate`, the job name keeps its prefix and
   gains a suffix that ends with `|| '' }}`, and the artifact names stay. The selected run is told apart by a marker file
   in its artifact and by its job names, not by other artifact names.
2. **What reads a gate as "the last full gate".** In this repository only `decide`: the last green Windows gate on main
   (runs of `gate.yml` on main with status success that have a successful job whose name starts with
   `full gate, windows-latest`), and the run whose `times.tsv` the shards split by (the newest completed run on main with
   a `gate-$OS-*` artifact holding a non-empty `times.tsv`). The only job that writes issues is `issues`
   (`gate_attribute.py issues`); the gate job has no `issues: write`.
3. **Run titles.** `gh run list --workflow gate.yml` shows the display title `Full gate` (the workflow's name) for the
   dispatches; the base run, a schedule, also has `Full gate`. A `run-name` that gives `Full gate` without inputs keeps
   the title.
4. **Binary names and the total.** `cargo metadata --no-deps` at B: 19 packages; test-enabled targets: 1350 `test`, 18
   `lib`, 4 `bin` (5 examples have `test` false; one example has `required-features`), 1372 in all, which is the base
   run's "1372 test binaries" in each shard's progress log. Two packages have a lib and a bin of the same stem
   (`rcfd-runner/rcfd_runner`, `rcfd-mcp/rcfd_mcp`); `crate/binary` names both. `edit_lock_f755` (rcfd-project) has no
   `required-features`: it is built in the workspace build with no test (its tests need `test-hooks`) and run with the
   feature by the hooks step.
5. **The dispatch input's limit.** The 1370 distinct names of all test binaries joined by spaces are 38 662 characters,
   below the payload limit of 65 535; seven inputs are below 25. A valid `only` list therefore fits at B.
6. **Base run 49646095945** (schedule, c7260ba40, four shards): build 0:23:46, 0:27:42, 0:27:24, 0:38:25 per shard; 6852
   tests split; 38 135 recorded test seconds (10.59 h). `Cargo.lock`, every `Cargo.toml`, the toolchain files and
   `crates/rcfd-core`, `crates/rcfd-project`, `crates/rcfd-runner` are unchanged between c7260ba40 and B
   (`git diff --stat` empty), so executable names (cargo's metadata hash) of these crates are comparable. Its executables:
   `rcfd_core-c9f539a2accff232`, `tabular-562b35fb5b7aedf0`, `rcfd_runner-1a3d1b690941e041` (lib),
   `rcfd_runner-be35b028944d5567` (bin), `edit_lock_f755-f8660c3914a9979a`; recorded tests: rcfd_core 52 (0.52 s),
   tabular 12 (0.13 s), rcfd_runner 37 (5.65 s), edit_lock_f755 0 in the workspace step and 7 in the hooks step; none
   failed.

## Design

**D1 `gate_test.py --only-file PATH`** (opt-in; without it every line of the script runs as at B).
- PATH holds one `crate/binary` per line; empty lines and lines starting with `#` are skipped. `crate` is the package
  name of `cargo metadata`, `binary` the stem gate_test writes in its TSV's binary column (the executable's name before
  its hash: the target's name with `-` as `_`). A line not of the form `^[A-Za-z0-9_-]+/[A-Za-z0-9_]+$` is an error.
- `--only-file` with cargo selection arguments after it is an error: the selection is the workspace.
- First `cargo metadata --no-deps --format-version 1 --locked`: the test-enabled targets of the workspace members (M of
  them). Every name must match at least one (a lib and a bin of one stem both match); names that match none end the run
  with a message naming each, before any build.
- The build is `cargo test --workspace --release --no-fail-fast --no-run --message-format=json-render-diagnostics` with
  target filters: `--lib` if a selected target is a library, then `--bin N`, `--test N`, `--example N`, `--bench N` for
  each selected target of that kind, sorted. The package selection stays `--workspace`, so by the Cargo Book's rule above
  the features are resolved for the same packages as in the full build and dev-dependencies are active as in any test
  build; the units, and so the executable names, should be those of the full build. This is checked (G15, H6), not
  assumed. `--lib` builds the library tests of every member; only the selected ones are kept.
- After the build, only the binaries whose (package, stem) is selected are kept; a selected target that the build did not
  produce is an error. Listing, ordering, sharding (`--shard`), limits and the TSV work on the kept binaries as on all.
- A line `gate_test: selected k of M test binaries (n names from PATH)` goes to stdout and stderr (k kept executables, M
  of D1's metadata count). An empty list builds nothing, prints the line with k = 0 and exits 0.
- `--only-file` implies `--no-doc`: doc-tests are not binaries of the list.

**D2 `gate_test.py --resolve-selection`** (for `decide`; it starts no cargo). Arguments `--only TEXT`, `--select-base
REV`, `--head REV`, `--selector PATH` (default `scripts/select_tests.py`, run with the same Python). It prints three lines
`mode=…`, `only=…`, `selection=…` for `$GITHUB_OUTPUT`:
- neither input (both empty after stripping): `mode=` empty, the full run;
- both: an error (exit 2), so `decide` fails and nothing runs;
- `only`: names split on spaces, commas and newlines, checked by D1's form, duplicates dropped in order; `mode=list`,
  `selection=<n> names from input only`;
- `select_base` (checked against `^[0-9A-Za-z._/~^-]+$`): the selector is run as `--base REV --head HEAD` with a limit
  of 600 s. Output exactly `ALL`: `mode=all`, `selection=ALL from select_tests.py over REV..HEAD`. Names only, each of
  D1's form: `mode=list`, `selection=<n> names from select_tests.py over REV..HEAD`; none: the same with n = 0. Any fault
  (the script is missing, it fails to start, a non-zero exit, the time limit, a line of another form, `ALL` beside names):
  `mode=all`, `selection=ALL (selector fault: <reason>)`. The reason is cut to one line of at most 200 characters.

**D3 `gate.yml`.**
- Inputs `only` and `select_base`: type string, default empty, with descriptions; the payload limit (65 535 characters,
  25 inputs) is stated in the description of `only`. Above it GitHub refuses the dispatch and the workflow never starts;
  a longer set is given by `select_base`, whose selection is made inside the run and has no such limit. Seven inputs
  in all.
- `run-name: ${{ (inputs.only || inputs.select_base) && 'Selected gate' || 'Full gate' }}`.
- `decide`: two new steps before the existing one, both `if: inputs.only || inputs.select_base`: a checkout with the full
  history, and `sel`, which runs D2 with the inputs passed by `env` (never written into the script text) and appends its
  output to `$GITHUB_OUTPUT`. New outputs `mode`, `only`, `selection` (empty when `sel` is skipped). In the existing step:
  the last-green query also requires that the successful job's name does not contain `, selected`; the order search
  passes over a run whose downloaded artifact holds `selected.txt`.
- `gate` job: name suffix `${{ needs.decide.outputs.mode != '' && format(', selected: {0}', needs.decide.outputs.selection)
  || '' }}`; job env `GATE_MODE`, `GATE_ONLY`, `GATE_SELECTION` from `decide`. Tests step: when `GATE_MODE` is set it
  writes `gate-out/selected.txt` (the selection text, then the names); when it is `list` it writes the names one per line
  to `$RUNNER_TEMP/only.txt` and adds `--only-file "$RUNNER_TEMP/only.txt"` to `args`. Hooks step: in `list` mode it runs
  only when the names hold `rcfd-project/edit_lock_f755`, else prints why and exits 0. Summary: its heading says
  `Selected gate` instead of `Full gate` when `GATE_MODE` is set, with a line `selection: …`; the `gate_test: selected k of
  M` line is already copied by its `^gate_test:` grep.
- `issues`: its condition gains `&& !inputs.only && !inputs.select_base`.
- `complete`, the artifact names, the attribution and every full-run command are unchanged. A selected run's attribution
  runs as in a full run (it re-runs failed tests; it writes no issue).

**D4 Shards and build (p5).** A selected run uses the `shards` input as given (dispatch default 1); no automatic rule.
Arithmetic from finding 6: a shard pays the build B once; a selection of a share f of the 10.59 h of test time on N shards
takes about B + f · 10.59 h / N of wall time and N · B + f · 10.59 h of runner time. With the full build (B ≈ 24 to 38
min) and the scoping record's median f ≈ 0.10 (64 min), one shard takes about 1.6 to 1.7 h and four take about 0.8 to
1.0 h for three more builds; which one is wanted is the dispatcher's choice (open question 1). The build of D1 is
narrowed to the selected targets; its time in the dispatched run is recorded beside the base's 23:46 to 38:25 as an
observation, with no limit (the brief: no check that needs a timing).

## Checks (rule 14)

The new script test is `scripts/test_gate_selection_f1186.py` (run as `python -m unittest scripts/test_gate_selection_f1186.py -v`
from the worktree's root). `OnlyFile` runs `gate_test.main()` with `subprocess.run` and `gate_test.run` replaced (a fake
`cargo metadata` of a workspace `alpha` (lib, bin `alpha`, test `ta`), `beta` (lib, test `tb`); M = 5), so no cargo
starts. `Resolve` writes stand-in selectors of interface (i) to a temporary folder. `Render` runs the `run:` blocks of
gate.yml at B (`git show 3fd054ea0:.github/workflows/gate.yml`) and at the worktree with bash
(`bash --noprofile --norc -eo pipefail`, as Actions does) in a temporary folder, `cargo`, `python`, `python3`, `gh` and
`date` replaced by shell functions that append their arguments to a plan file (the `gh` of `decide` returns fixture runs
and writes fixture artifacts); the rendered plan of a job is, per step in order: its name or `uses`, its `if:` text, its
env with expressions replaced by fixed values and empty values left out, the recorded commands, the exit status and the
text written to the step summary. `EndToEnd` (only with `GATE_TEST_E2E=1`, as the existing end-to-end tests) builds a
two-package fixture workspace (`alpha`: lib with a feature `x`, bin `alpha`, test `ta`; `beta`: lib, test `tb`, a
dev-dependency on `alpha` with feature `x`) with cargo in the release profile in temporary target folders.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| G1 | p1 | `OnlyFile.test_o1_the_build_asks_for_the_selected_targets_only`: names `alpha/alpha`, `beta/tb`: the calls are exactly `cargo metadata …` then `cargo test --workspace --release --no-fail-fast --no-run --message-format=json-render-diagnostics --lib --bin alpha --test tb`; no `--doc` call | equal lists | brief, interface (ii); D1 | equal | exact | code verification |
| G2 | p1 | `OnlyFile.test_o2_an_unknown_or_malformed_name_is_an_error_before_any_build`: each of `alpha/nope`, `gamma/ta`, `alpha`, `a b/c` gives a non-zero exit or SystemExit whose message names it; the only cargo call is `metadata` | all four | brief, interface (ii) ("a name it does not find is an error") | all | exact | code verification |
| G3 | p1 | `OnlyFile.test_o3_an_empty_list_builds_nothing`: exit 0, only the metadata call, stdout has `gate_test: selected 0 of 5 test binaries` | exact | D1 | exact | exact | code verification |
| G4 | p1 | `OnlyFile.test_o4_a_cargo_selection_beside_the_list_is_an_error` | error | D1 | error | exact | code verification |
| G5 | p1, p3 | `OnlyFile.test_o5_only_the_listed_binaries_run_and_the_count_is_printed`: a fake build reporting the executables of alpha lib, alpha bin, ta, beta lib, tb and fake test processes; with `alpha/alpha`, `beta/tb` the TSV rows are those of the three selected executables only, the line `gate_test: selected 3 of 5 test binaries (2 names from …)` is printed, and with `--shard 1/2` and `--shard 2/2` the two TSVs together hold each selected test once | exact | brief, interface (ii) ("still sharded"); p3 ("how many binaries of how many") | exact | exact | code verification |
| G6 | p2 | `Resolve.test_r1_neither_input_is_the_full_run`: empty and whitespace-only inputs give `mode=` empty, `only=` empty | exact | brief, interface (iii) | exact | exact | code verification |
| G7 | p2 | `Resolve.test_r2_the_only_list`: `"a/x, b/y\nb/y  c/z"` gives `mode=list`, `only=a/x b/y c/z`, `selection=3 names from input only`; a malformed name, a malformed select_base and both inputs at once are errors | exact | D2 | exact | exact | code verification |
| G8 | p6 | `Resolve.test_r3_the_selector_and_its_faults`: stand-in printing two names gets argv `--base B --head H` and gives `mode=list` with them; printing `ALL` gives `mode=all`; printing nothing gives `mode=list`, `only=` empty, 0 names; exit 1, a missing script, a malformed line and `ALL` beside a name each give `mode=all` and a selection starting `ALL (selector fault:` | all seven | brief ("a fault of the selector selects everything"; interface (i)) | all | exact | code verification |
| G9 | p4 | `Render.test_d1_the_full_plan_per_shard_is_unchanged`: the rendered plan of the gate job for a schedule (4 shards) and a dispatch without inputs (1 shard and 4 shards), every shard, at the worktree equals that at B; the job name at the worktree is B's name followed by the suffix of D3 only | equal | brief, p4 | equal | exact | unchanged default output |
| G10 | p3, p4 | `Render.test_d2_decide_is_unchanged_without_inputs_and_skips_a_selected_artifact`: with fixture runs none of which is selected, the `decide` outputs `run`, `last_green`, `n`, `shards`, `order_run` at the worktree equal B's and `mode`, `only`, `selection` are empty; with a fixture whose newest completed run has `selected.txt` in its artifact, the worktree's `order_run` is the next run and B's is the selected one (the fixture tells them apart) | equal; next run | brief, p3 ("does not write the times a later full run balances its shards by"), p4 | equal | exact | unchanged default output |
| G11 | p3 | `Render.test_d3_a_selected_run`: mode `list` with names `rcfd-core/tabular rcfd-project/edit_lock_f755`: the gate_test command of the tests step ends with `--only-file <file>` holding the two names one per line, `gate-out/selected.txt` is written, the hooks step runs its command; with `rcfd-core/tabular` alone it records no command and exits 0; the summary's first line starts `### Selected gate at`; mode `all`: the commands equal the full run's and `selected.txt` is written | all | brief, p3; D3 | all | exact | code verification |
| G12 | p2, p3 | `Render.test_d4_the_text_of_the_new_parts`: inputs `only`, `select_base` are strings with default `''`; the `issues` condition holds `!inputs.only && !inputs.select_base`; the last-green query holds `(.name \| contains(", selected") \| not)`; no `${{ inputs.` inside a `run:` block of `decide`; the run-name gives `Full gate` without inputs | all | brief, p3 ("does not open or close gate-failure issues", "does not move the last green gate") | all | exact | code verification |
| G13 | p4 | `Render.test_d5_negative_control`: B's text with one argument added to the tests step's command renders a plan that differs from B's | differs | rule 16 (a negative control) | differs | exact | code verification |
| G14 | p1 | `EndToEnd.test_e1_only_the_listed_binaries_run` (`GATE_TEST_E2E=1`): names `alpha/ta`, `beta/beta`: the TSV holds exactly the tests of `ta` and of beta's lib, all ok; stdout has `gate_test: selected 2 of 5 test binaries` | exact | brief, interface (ii) | exact | exact | code verification |
| G15 | p5 | `EndToEnd.test_e2_the_narrowed_build_makes_the_full_builds_executables`: the executable file names (with cargo's hash) of the selected binaries equal those of `cargo test --workspace --release --no-run` in a second empty target folder, alpha's dev-dependency feature included | equal | D1 (the Cargo Book, feature resolver 2) | equal | exact | code verification |
| G16 | p1 | `EndToEnd.test_e3_two_shards_run_the_selection_once`: `--shard 1/2` and `--shard 2/2` with the same list: every selected test once in the two TSVs | exact | brief, interface (ii) ("still sharded") | exact | exact | code verification |
| G17 | p4 | the existing script tests of the touched files, unchanged, in their default mode: `python -m unittest scripts/test_gate_test.py scripts/test_gate_hooks_f761.py scripts/test_gate_limits_f849.py scripts/test_gate_shards.py scripts/test_gate_attribute.py` | 0 failures, 0 errors | brief ("all of the existing ones unchanged and passing") | 0 | exact | unchanged default output |
| H1 | p7 | the dispatched run: event `workflow_dispatch` on `gate/f1186-gate-selection-input`, display title `Selected gate`; `decide` succeeded with `selection=4 names from input only` | all | brief, p7 | all | exact | code verification |
| H2 | p3, p7 | both shard jobs' names contain `, selected: 4 names from input only`; `issues` is skipped; `complete` succeeded | all | brief, p3 | all | exact | code verification |
| H3 | p3 | each shard's `test.log` has `gate_test: selected 5 of 1372 test binaries`; 1372 is the metadata count at B (finding 4) and is used only if the head changes no manifest | exact | brief, p3; finding 4 | exact | exact | code verification |
| H4 | p1, p7 | the two shards' TSVs together hold, each once, the non-ignored tests the base run recorded for the five executables (rcfd_core 52, tabular 12, rcfd_runner 37, edit_lock_f755 0), all `ok`; the met rule of the brief: no failed test that is not failed in the base run (none of these failed there) | exact | brief (step 4's rule); finding 6 | exact | exact | code verification |
| H5 | p7 | shard 1's `test_hooks.log`: edit_lock_f755 ran with the feature, 7 passed, 0 failed (the base's 7) | exact | finding 6 | exact | exact | code verification |
| H6 | p5 | the five executables' file names in the shards' `test.log` equal the base run's (finding 6) | equal | D1; finding 6 | equal | exact | code verification |
| H7 | p3 | each shard's artifact holds `selected.txt`; no doc-test ran (progress log: `doc-tests skipped`) | all | D1, D3 | all | exact | code verification |
| H8 | p3 | the last-green filter: at the dispatch, the old and the new jq filter, run by `gh api --jq` on the live list of main's successful runs, give the same commit, and `decide`'s printed last green is that commit; after the run, the new filter on this run's jobs counts 0 jobs although its shard jobs succeeded | equal; 0 | brief, p3 ("does not move the last green gate") | equal; 0 | exact | code verification |
| H9 | p7 | no issue opened: `gh issue list --state all` filtered to issues created after the dispatch by `github-actions` is empty | 0 | brief, p7 ("Your selected run must open no issue") | 0 | exact | code verification |

Observation without a limit: the build time of each shard of the dispatched run (narrowed build), beside the base's.

### Mutations (rule 16)

Each is applied to a scratch copy of the worktree in S, the named test run against it, the copy removed.

| Id | Mutation | Must be caught by |
|---|---|---|
| X1 (committed) | a name that matches no target is dropped instead of being an error | G2 |
| X2 | the built binaries are not filtered by the list | G5 |
| X3 | `--only-file` does not imply `--no-doc` | G1 |
| X4 | the build has no target filters | G1 |
| X5 | a selector fault gives `mode=list` with no names instead of `mode=all` | G8 |
| X6 | the tests step does not add `--only-file` | G11 |
| X7 | the order search does not pass over an artifact with `selected.txt` | G10 |
| X8 | the `issues` condition loses `!inputs.only && !inputs.select_base` | G12 |
| X9 | the hooks step skips when the names hold edit_lock_f755 and runs when they do not | G11 |
| X10 | the tests step writes no `selected.txt` | G11 |

X1 is committed as `scripts/test_gate_selection_f1186.mutation.patch`, its first line
`# expect-fail: python -m unittest scripts/test_gate_selection_f1186.py`.

## The registered run

The script tests (G1 to G17; G14 to G16 with `GATE_TEST_E2E=1`, CARGO_BUILD_JOBS=2 and their own temporary target
folders), each run once on the final head, then one dispatched selected run, made once on the final head:
`git push origin HEAD:refs/heads/gate/f1186-gate-selection-input`, then
`gh workflow run gate.yml --ref gate/f1186-gate-selection-input -f os=windows-latest -f shards=2 -f only="rcfd-core/rcfd_core rcfd-core/tabular rcfd-runner/rcfd_runner rcfd-project/edit_lock_f755"`,
waited for in the background; `open_issues` keeps its default false and `issues` is excluded by D3 in any case. When it
is read, `git push origin --delete gate/f1186-gate-selection-input`. Two shards, so that the sharded path and `complete`
run on a selection; the four names are fast (6.3 recorded test seconds) in three small crates (rcfd-core, rcfd-project,
rcfd-runner, a chain), and one of them is the hooks binary.

**A full gate run is not needed** and is not made: this work changes no Rust and no test of the workspace; the full
run's commands per shard are shown unchanged by G9 and G10 against B; the hosted runners are saturated today; and the
brief replaces the full gate of its general text with the dispatched selected run for this work.

Then `python scripts/roadmap_proposals.py check --start 1191` and `python scripts/process_report.py --check`. No Rust is
touched, so there is no fmt, clippy or `baseline_hashes` run (rule 7 asks for them for crates touched).

## Decision rule

Done for this part if G1 to G17 and H1 to H9 all meet their limits in the registered run with no amendment, the full
plan is unchanged (G9, G10, G17: the defaults' bits), and X1 to X10 are each caught; partial otherwise. F-1186 itself
stays partial until the selector, its use in push_main and the replay of its acceptance are met.

## Not covered

- The selector (`scripts/select_tests.py`) and its replay; `select_base` is tested against stand-ins only, and the
  dispatched run uses `only`.
- An automatic shard count for a selection (D4), and a selected run that stands in for a full gate (ADR 1132 question 2).
- Feature-gated binaries other than `edit_lock_f755`: none exist at B (finding 4).
- How other scripts treat a selected run: a reader of gate runs (F-1187's gate ledger) tells one by `selected.txt` in
  its artifact, the display title `Selected gate`, or `, selected:` in its job names.

## Open questions for the maintainer

1. Shards of a selected run (D4): (a) the dispatcher chooses with `shards`, default 1 (recommended: the build is paid
   once per shard, and the run that would want more shards is a large selection, which is rare by ADR 1132's median);
   (b) an automatic rule from the recorded seconds of the selection, registered by a follow-up.

## Amendment 1: the job name's suffix is not valid YAML (2026-12-16)

Written after the registered run of the script tests at 017ae5462 and before any change of code or any further run.

**What the registered run gave.** `GATE_TEST_E2E=1 CARGO_BUILD_JOBS=2 python -m unittest scripts/test_gate_selection_f1186.py -v`
at 017ae5462, once: 16 tests, 12 passed (G1 to G8, G13 to G16), 4 errors: G9 (`test_d1`), G10 (`test_d2`), G11
(`test_d3`), G12 (`test_d4`), each `yaml.scanner.ScannerError: mapping values are not allowed here`. These four are
**missed** in the registered run and stay recorded as missed; G17 had not been run.

**Diagnosis.** `yaml.safe_load` of the workflow at 017ae5462 stops at line 150, column 224: the gate job's `name:` is a
plain YAML scalar, and D3's suffix `format(', selected: {0}', needs.decide.outputs.selection)` puts `": "` into it, which a
plain scalar cannot hold. GitHub would refuse the file in the same way, so no run of the workflow could start. The
defect is D3's text, which G9 copies as its expected suffix: with any valid YAML, G9 as written cannot pass. Quoting the
value is not open: `test_gate_shards.H3Workflow` reads the raw line and requires it to start with `full gate, `.

**The correction.** Code: the suffix becomes
`${{ needs.decide.outputs.mode != '' && format(', selected{0} {1}', ':', needs.decide.outputs.selection) || '' }}`, which
gives the same job name text (`, selected: <selection>`), so H2's limit is unchanged; nothing else changes. Tests:
`Render.test_d1_the_full_plan_per_shard_is_unchanged` stays in the file as an ignored record (`@unittest.skip` with the
reason "ADR 1134 amendment 1"), its body unchanged; a corrected test `Render.test_d1b_the_full_plan_per_shard_is_unchanged`
has the same body with the suffix above as its expected suffix.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | p4 | `Render.test_d1b_the_full_plan_per_shard_is_unchanged` on the corrected head: as G9, with the corrected suffix | equal | G9; this amendment | equal | exact | unchanged default output |
| A2 | p3, p4 | `Render.test_d2_…` on the corrected head, unchanged | as G10 | G10 | as G10 | exact | unchanged default output |
| A3 | p3 | `Render.test_d3_a_selected_run` on the corrected head, unchanged | as G11 | G11 | as G11 | exact | code verification |
| A4 | p2, p3 | `Render.test_d4_the_text_of_the_new_parts` on the corrected head, unchanged | as G12 | G12 | as G12 | exact | code verification |

A1 to A4 are run once, by name (`python -m unittest scripts.test_gate_selection_f1186.Render.test_d1b_… …`), on the
corrected head; G17 is run once on that head as registered; the mutations X1 to X10 and the dispatched run (H1 to H9) are
made on it. G1 to G8 and G13 to G16 keep their results of the registered run (the correction does not touch
`gate_test.py`). By the decision rule, which asks for no amendment, this part is **partial** whatever the rest gives.

## Amendment 2: names of the form crate/target, as push_main sends them (2026-12-16)

Written after the dispatch of run 49846530791 (at 193148708) and before any change of code for it, on the lead's message
of that day: push_main (F-1187, branch f1187-leftout-run at 75ff030e1, `scripts/push_main.py` line 416) dispatches
`gh workflow run gate.yml --ref main -f only=<crate/target ...>`, the names joined by spaces.

**What changes.** Separators are already spaces, commas and newlines alike (D2, checked by G7). The names differ: a
`crate/target` name holds the target's name, which for three test-enabled targets at B has a dash where the binary's
stem has an underscore (`rcfd-runner/rcfd-runner`, `rcfd-workspace/rcfd-solid-run`, `rcfd-mcp/rcfd-mcp`, all bins, from
`meta.json`); D1's pattern refuses them. Code: the binary part of a name may hold `-`
(`^[A-Za-z0-9_-]+/[A-Za-z0-9_-]+$`), and a name is matched with `-` read as `_` in its binary part, so
`crate/target` and `crate/binary` select the same binaries (`rcfd-runner/rcfd-runner` the lib and the bin of stem
`rcfd_runner`, as `rcfd-runner/rcfd_runner` does). The printed `only=` keeps the names as given.

**The length.** The 1372 `crate/target` names of B joined by spaces are 38 704 characters, below GitHub's 65 535 for all
inputs together (the other inputs of push_main's dispatch are none), so any left-out set at B fits, the 768 of 075d8fc8f
included. Above the limit GitHub refuses the dispatch and push_main's `owed` path applies; the repair is then to send
`select_base=<the merge's first parent>` for the merge commit (the selector's set, every binary on a fault), not a list.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| B1 | p1, p2 | `OnlyFile.test_o6_a_target_name_with_a_dash_selects_its_binary`: with a fake workspace `gamma` (lib `gamma`, bin `gamma-cli`), `--only-file` naming `gamma/gamma-cli` builds `--bin gamma-cli` and runs that bin's tests; `gamma/gamma_cli` gives the same calls; `resolve_selection` of `"gamma/gamma-cli,a/b\nc/d"` gives `mode=list`, `only=gamma/gamma-cli a/b c/d` | all | the lead's message (interface of push_main); this amendment | all | exact | code verification |

B1 is run once by name on the head that adds it. Mutation Y1 (the `-` to `_` reading removed from the match) must be
caught by B1. The dispatched run 49846530791 is of 193148708 and does not cover this amendment; no further run is
dispatched for it (the runners are saturated and the change is in `gate_test.py` alone, covered by B1 without cargo).

## Addendum 1: results (2026-12-16)

Logs and artifacts are in the scratch folder (`run-new.log`, `run-amend1.log`, `run-g17.log`, `mutations.log`, `run/`).
Commits: the registration b12860b06; code and tests 88a973f21; committed mutation 017ae5462 (the head of the registered
run); amendment 1 44a25b57d, its code 193148708 (the head of A1 to A4, G17, X1 to X10 and the dispatched run);
amendment 2 2434be9fc, its code 8e4a0ac9e, the committed mutation re-based fb4935ce4.

| Id | Limit | Measured | Met |
|---|---|---|---|
| G1 to G8 | as registered | all eight passed (017ae5462) | met |
| G9 | equal plans and suffix | error: the workflow is not valid YAML (amendment 1) | **missed** |
| G10, G11, G12 | as registered | error: the same YAML error | **missed** |
| G13 | differs | passed | met |
| G14 | three rows, `selected 2 of 5` | passed | met |
| G15 | equal | passed: `beta-683db47554f663ca.exe` and `ta-7298ebc87615872e.exe` in both builds | met |
| G16 | each once | passed: 2 + 1 tests | met |
| A1 to A4 | as G9 to G12 | 4 run, 4 ok (193148708) | met |
| G17 | 0 failures | 65 run, 0 failures, 5 skipped (the existing `GATE_TEST_E2E` classes, 2 + 2 + 1) | met |
| B1 | all | passed (8e4a0ac9e) | met |
| H1 | all | run 49846530791, workflow_dispatch, `Selected gate`; decide success, `mode=list`, `selection=4 names from input only` | met |
| H2 | all | both shard jobs `…, selected: 4 names from input only`; issues skipped; complete success | met |
| H3 | `selected 5 of 1372` | `gate_test: selected 5 of 1372 test binaries` in both shards | met |
| H4 | every test ok, no failure outside the base's | the base's 101 tests ran once each across the shards; 14 of the 37 `rcfd_runner` lib tests failed (9 + 5), none failed in the base | **missed** |
| H5 | 7 passed, 0 failed | 7 passed, 0 failed | met |
| H6 | equal | the five executable names equal the base's | met |
| H7 | all | `selected.txt` in both artifacts; `doc-tests skipped (--no-doc)` in both | met |
| H8 | equal; 0 | old and new filter 5c543260b before the dispatch, decide printed 5c543260b; the new filter counts 0 jobs of this run, but so does the old one because the shard jobs failed, so the second half decides nothing | met (second half not decisive) |
| H9 | 0 | no issue by `github-actions` | met |

Observation: the narrowed build took 0:06:51 and 0:06:53 per shard (21 test binaries built) against the base's 0:23:46
to 0:38:25 for 1372.

**Diagnosis of H4.** Each failure panics at `crates\rcfd-runner\src\runner.rs:1323`: `…\target\release\rcfd.exe missing
(cargo build -p rcfd-cli)`. The `rcfd_runner` lib tests start the binary of another crate, `rcfd-cli`'s `rcfd`, from the
target folder. The full workspace build makes every binary; D1's build with target filters makes only the selected
test harnesses and what they link, so `rcfd.exe` is absent. G15 and H6 show that the narrowing keeps the units equal,
but it does not make the binaries a test runs at run time. The miss is this work's (D1). A remedy, not made here: add
`cargo build --release --workspace --bins` (the normal executables of the four bins) to the narrowed build, or build
without target filters; either is a follow-up with its own check (this run's failed set is its case).

Mutations: X1 (committed, by its own `expect-fail` command) caught by G2 (`test_o2`); X2 by G5; X3, X4 by G1; X5 by G8;
X6, X9, X10 by G11; X7 by G10; X8 by G12; Y1 (amendment 2) by B1. 11 of 11 caught. The committed patch was re-based
after amendment 2 changed its context line, and caught again by `test_o2`.

Deviations: the YAML defect and its amendment; amendment 2 on the lead's message after the dispatch, not covered by the
dispatched run; the development smoke of the render helpers on B alone before the registered run (it compared nothing);
the process report's lint reads G12's escaped `\|` as cell borders and names its kind `all` (it is code verification);
the row cannot be re-typed by an amendment, so it needs a line of the lead's `docs/process/exceptions/registration-kind.txt`.
Not run: no Rust is touched, so no fmt, clippy or `baseline_hashes`; no full gate (registered as not needed).

Size (actual): partial; 2 amendments; 0 heavy runs on the shared machine (one hosted selected run); 1 question; about
130000 bytes read.

**Decision by the registered rule: partial.** G9 to G12 and H4 missed and two amendments were made.

### What F-1186 still lacks

The selector and its replay (f1186-test-selector), push_main's use of it, and a narrowed build that also makes the
binaries tests start at run time (H4).

### Open questions for the maintainer (added)

2. H4's remedy: (a) the narrowed build also builds the workspace's normal binaries, `cargo build --release --workspace
   --bins` (recommended: four bins, their units are the full build's, and the build stays about a fifth of the full);
   (b) no target filters, the full build in every selected run (about 24 to 38 minutes a shard).

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1134, 2026-12-16, partial: gate_test.py --only-file and gate.yml's dispatch inputs only and select_base run a selected set of test binaries (crate/binary or crate/target, separated by spaces, commas or newlines; a selector fault selects everything); a selected run is titled and named as selected, carries selected.txt, moves no last green, feeds no shard times and opens no issue, and the full run's plan per shard is unchanged against 3fd054ea0; the hosted selected run 49846530791 ran its 101 tests once each in 6:51 of build per shard, but 14 rcfd_runner tests failed because the narrowed build does not make rcfd-cli's rcfd.exe, which they start; 11 of 11 mutations caught.

> Gap: Missing: the selector script and its replay over main's history, push_main's use of it, and a selected run whose narrowed build also makes the binaries tests start at run time (14 rcfd_runner tests failed in run 49846530791 for want of rcfd.exe, ADR 1134 H4).

> Follow-up: "A selected gate run builds the workspace's binaries beside the selected tests", deps F-1186; acceptance: Every limit not stated here is registered in the ADR before the run. gate_test.py --only-file also builds the normal executables of the workspace's bins; a dispatched selected run of rcfd-core/rcfd_core, rcfd-core/tabular, rcfd-runner/rcfd_runner and rcfd-project/edit_lock_f755 runs the base run's 101 tests with no failure that run 49646095945 does not have, the executable names of the selected binaries equal that run's, and the full run's plan per shard is unchanged.

## Amendment 3: a selected run also builds the binaries its tests start (2026-12-16)

Written after Addendum 1 and before any code or run it covers, on the lead's message of that day, which takes both open
questions at the recommendation (the maintainer's standing instruction of 2026-11-26): 1 (a) the dispatcher chooses a
selected run's shards, default 1; 2 (a) a selected run also builds the workspace's binaries. H4 stays recorded as the
miss it was.

**The remedy, from cargo's rule.** The Cargo Book, `cargo test`, section "Target Selection" (read in this conversation,
https://doc.rust-lang.org/cargo/commands/cargo-test.html): "Binary targets are automatically built if there is an
integration test or benchmark being selected to test." In the full gate the normal executables (`rcfd.exe` among them)
exist because `cargo test --workspace` builds every integration test. So D1's build adds, for each workspace package that
has a bin target and at least one integration test, `--test <its first integration test by name>`: cargo then builds
that package's normal executables in the same invocation, with the same package selection and feature resolution as the
selected test harnesses (no separate `cargo build`, whose feature resolution without dev-dependency units could differ).
These extra harnesses are built and not run. At B this adds `--test acoustics` (rcfd-cli, bin `rcfd`), `--test
cancel_held_f262` (rcfd-runner), `--test adopt_f288` (rcfd-workspace and rcfd-mcp, the same name; cargo builds both),
from `meta.json`; a package with a bin and no integration test has its bin built by neither the full gate nor this.
Which bins the selected tests start is not derived from the sources here, so all four are built (the lead's "otherwise
all bins").

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | p1 | `OnlyFile.test_o7_each_package_with_a_bin_adds_one_integration_test_to_the_build`: a fake workspace `alpha` (lib, bin `alpha`, tests `tz`, `ta`), `beta` (lib, test `tb`), `gamma` (lib, bin `gamma-cli`, no test); `--only-file` naming `beta/tb`: the build's target filters are exactly `--test ta --test tb`; the TSV holds rows of `tb` only; `gate_test: selected 1 of 8 test binaries` | exact | this amendment; the Cargo Book, Target Selection | exact | exact | code verification |
| K1 | p1, p7 | the dispatched run below: the base run's non-ignored tests of `rcfd_runner` (37) and `rcfd_mcp` (18), 55 in all, each once in the TSV, all `ok` (none failed in 49646095945); `rcfd_solid_run` has none in either | exact | the lead's message; Addendum 1 H4 | exact | exact | code verification |
| K2 | p3 | `gate_test: selected 5 of 1372 test binaries` (rcfd-runner lib and bin, rcfd-mcp lib and bin, rcfd-workspace's `rcfd-solid-run`) | exact | finding 4; amendment 2 | exact | exact | code verification |
| K3 | p5 | the five executable names equal the base run's: `rcfd_runner-1a3d1b690941e041`, `rcfd_runner-be35b028944d5567`, `rcfd_mcp-475bb3e8d19d7df9`, `rcfd_mcp-52ee843be232a96e`, `rcfd_solid_run-90aa26fc13bb4d6e` (`crates/`, `Cargo.lock` and the manifests unchanged between c7260ba40 and 2434be9fc) | equal | Addendum 1 H6 | equal | exact | code verification |
| K4 | p7 | title `Selected gate`; the job name has `, selected: 3 names from input only`; `issues` skipped; no issue by `github-actions` after the dispatch | all; 0 | brief, p3, p7 | all | exact | code verification |

Observation without a limit: the build time of the shard, beside Addendum 1's 6:51 and the base's 23:46 to 38:25.

Mutation Z1: the extra integration tests are not added; must be caught by C1. C1 is run once by name on the head that adds
it; the committed patch X1 is checked to still apply and fail.

The run, once, on the head that adds C1:
`git push origin HEAD:refs/heads/gate/f1186-gate-selection-input`, then
`gh workflow run gate.yml --ref gate/f1186-gate-selection-input -f os=windows-latest -f shards=1 -f only="rcfd-runner/rcfd_runner rcfd-mcp/rcfd-mcp rcfd-workspace/rcfd-solid-run"`
(`rcfd-mcp/rcfd-mcp` and `rcfd-workspace/rcfd-solid-run` are amendment 2's `crate/target` form with a dash), waited for
in the background, read, and the branch deleted from origin. One shard: answer 1 (a), and sharding was shown by
Addendum 1. The decision stays partial (G9 to G12 and H4 missed); this amendment decides whether the remedy holds.

## Amendment 4: G1's expected build under amendment 3 (2026-12-16)

Written after amendment 3's code (7fbd46975) and before any run of it. G1 (`OnlyFile.test_o1_…`) fixes the exact build
command for its fake workspace, in which `alpha` has a bin and the integration test `ta`; under amendment 3 the build
also holds `--test ta`, so G1 as written cannot pass by design (it passed in the registered run at 017ae5462, and that
result stands). `test_o1` stays in the file as an ignored record (`@unittest.skip`, reason "ADR 1134 amendment 4"), its
body unchanged; `OnlyFile.test_o1b_the_build_asks_for_the_selected_targets_only` has the same body with the expected
command `cargo test --workspace --release --no-fail-fast --no-run --message-format=json-render-diagnostics --lib --bin
alpha --test ta --test tb`.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| D1b | p1 | `OnlyFile.test_o1b_the_build_asks_for_the_selected_targets_only`: as G1 with the command above; no `--doc` call | equal lists | G1; amendment 3 | equal | exact | code verification |

D1b and C1 are run once, by name, on the head that adds D1b; X3 and X4 (caught by G1 before) are run again against D1b.

## Addendum 2: results of amendments 3 and 4 (2026-12-16)

Commits: amendment 3 ad1b25484, its code 7fbd46975; amendment 4 be02d05d3, its test a8548292b (the head of C1, D1b, the
mutations and run 49856467335).

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1 | exact | passed (a8548292b) | met |
| D1b | equal lists | passed (a8548292b) | met |
| K1 | 55 tests, each once, all ok | 55 of the base's 55 (rcfd_runner 37, rcfd_mcp 18), each once, all ok; 0 failed | met |
| K2 | `selected 5 of 1372` | `gate_test: selected 5 of 1372 test binaries (3 names from …)` | met |
| K3 | equal | the five executable names equal the base's | met |
| K4 | all; 0 | run 49856467335 `Selected gate`; job `full gate, windows-latest, selected: 3 names from input only`, success; `issues` skipped; no issue by `github-actions` | met |

Observation: the build took 0:05:47 for 25 test binaries (the 5 selected, 4 built and not run for the executables, and
the library tests `--lib` brings), against Addendum 1's 0:06:51 and the base's 0:23:46 to 0:38:25. The progress log names
the extra tests: `acoustics adopt_f288 cancel_held_f262 adopt_f288`. The 14 `rcfd_runner` tests of H4 passed, so the
remedy closes H4's defect; H4 stays recorded as missed in Addendum 1. B1's `crate/target` form ran on the hosted runner
with `rcfd-mcp/rcfd-mcp` and `rcfd-workspace/rcfd-solid-run`.

Mutations: Z1 caught by C1; X3 and X4 caught by D1b; the committed X1 still applies at a8548292b and is caught by
`test_o2`. 14 of 14 mutations of this ADR caught in all.

G12's kind is meant to be **code verification** (the process report reads its escaped `\|` as cell borders and names the
kind `all`); the lead leaves the exception list to the maintainer.

Size (actual, replacing Addendum 1's): partial; 4 amendments; 0 heavy runs on the shared machine (two hosted selected
runs); 2 questions (both answered); about 135000 bytes read.

**Decision by the registered rule: partial** (G9 to G12 and H4 missed, four amendments). Every check of the amended
design is met, and the defect H4 found is remedied.

### Answers of the maintainer (2026-12-16)

Given by the lead on the maintainer's standing instruction of 2026-11-26 (take the recommendation): question 1, (a) the
dispatcher chooses a selected run's shards, default 1; question 2, (a) a selected run also builds the workspace's
binaries (carried out by amendment 3).

### For the lead: roadmap entries (replacing Addendum 1's)

> Status: partial.

> Note: ADR 1134, 2026-12-16, partial: gate_test.py --only-file and gate.yml's dispatch inputs only and select_base run a selected set of test binaries (crate/binary or crate/target, separated by spaces, commas or newlines; a selector fault selects everything; one integration test of each package with a bin is built so the executables tests start exist); a selected run is titled and named as selected, carries selected.txt, moves no last green, feeds no shard times and opens no issue, and the full run's plan per shard is unchanged against 3fd054ea0; hosted run 49856467335 ran the base's 55 tests of rcfd_runner and rcfd_mcp once each, all ok, after 5:47 of build, where run 49846530791 had found 14 rcfd_runner failures for want of rcfd.exe; 14 of 14 mutations caught.

> Gap: Missing: the selector script and its replay over main's history, and push_main's use of it (the gate's part, the selected run, is in place by ADR 1134).

## Amendment 5: the selected run and the schedule-only tier of ADR 1138 (2026-12-16)

Written before the merge of main f60a6422d into this branch and before any code or run it covers, on the lead's message
of that day: F-1189 (ADR 1138, merged at 382d635d3) changed `scripts/gate_test.py` (`--schedule-only`, `--scheduled`,
`schedule_default`, `read_schedule_only`, `scheduled_select`, `schedule_filter`) and added
`.github/workflows/gate-weekly.yml`, `scripts/gate_schedule_only.tsv` (a header, no row at f60a6422d),
`scripts/test_gate_schedule_only.py` and its committed patch. Read: those files at f60a6422d, and ADR 1138's section
"Its reading in `gate_test.py`" (lines 72 to 88).

**How the two meet.** ADR 1138 applies the default list "when the selection is the default (`--workspace`, no words
given)". `--only-file` gives no cargo words, but it is a selection: without a change, `schedule_default` would read the
list for a selected run, leave out its listed tests and, through `schedule_filter`, end the run at any row naming a test
outside the selection, so any row added by the maintainer would stop every selected run. The resolution:
- a selected run runs exactly the names it was given: with `--only-file` the default list is not read, and when the
  default file exists a line `gate_test: schedule-only list not applied: --only-file runs exactly its names` goes to
  stdout and stderr; ADR 1138's rule "when no selection is given" counts `--only-file` as a selection;
- `--scheduled` with `--only-file`, and `--schedule-only FILE` with `--only-file`, are refused before any cargo call (two
  selections at once);
- `--resolve-selection` reads no list and starts no cargo: unchanged;
- a run without `--only-file` is exactly ADR 1138's: the function `schedule_default` and the tier's code are not changed;
  only `main()`'s call of it skips the default for `--only-file`.

**Workflow side, from the files (not run).** Main did not change `gate.yml`, and the merge leaves it as this branch has
it; `gate-weekly.yml` is not changed. They do not change each other: `gate.yml`'s `decide` reads only
`actions/workflows/gate.yml/runs`, so a weekly run is never a last green or a shard-times source; the weekly artifacts are
named `gate-weekly-…`, which the pattern `gate-$OS-*` does not match; the concurrency groups differ (`gate-…`,
`gate-weekly-…`); the weekly run passes `--scheduled` and no `--only-file`, and has no `only` or `select_base` input. A
full run of `gate.yml` still reads the default list (no `--only-file`); a selected run does not, so a selected binary's
schedule-only tests run in it. No workflow file changes, so no hosted run is made for this amendment.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| E1 | p1 | `OnlyFile.test_o8_a_selected_run_does_not_apply_the_schedule_only_list`: from a folder holding `scripts/gate_schedule_only.tsv` with a row naming `tb::t1` and a row naming a test of no binary, `--only-file` naming `alpha/alpha`, `beta/tb`: exit 0, the TSV holds `tb t1`, the line above is printed, no `schedule-only …: N rows` line | all | the lead's message; ADR 1138 lines 74 to 75 | all | exact | code verification |
| E2 | p1 | `OnlyFile.test_o9_two_selections_at_once_are_refused`: `--scheduled` with `--only-file`, and `--schedule-only FILE` with `--only-file`: SystemExit, no cargo call | both | the lead's message | both | exact | code verification |
| E3 | p2, p4 | `OnlyFile.test_o10_resolve_and_the_plain_run_keep_their_behaviour`: from the same folder, `--resolve-selection` with neither input prints `mode=`, `only=`, `selection=` and calls nothing; a run without `--only-file` leaves `tb::t1` out and prints ADR 1138's line `gate_test: schedule-only scripts/gate_schedule_only.tsv: 1 rows, 1 tests left out of this run; …`, with the row of no binary removed from the file for that run | all | ADR 1138 (its rule for a plain run) | all | exact | unchanged default output |
| R1 | p4 | on the merged head, once, default mode: `python -m unittest scripts/test_gate_schedule_only.py scripts/test_gate_selection_f1186.py scripts/test_gate_test.py scripts/test_gate_hooks_f761.py scripts/test_gate_limits_f849.py scripts/test_gate_shards.py scripts/test_gate_attribute.py` | 0 failures, 0 errors | the lead's message; brief | 0 | exact | unchanged default output |
| R2 | p4 | each committed patch (`test_gate_schedule_only.mutation.patch`, `test_gate_selection_f1186.mutation.patch`) applied to a scratch copy of the merged head: its `expect-fail` command fails | both fail | rule 16 | both | exact | code verification |

Mutations: W1, the default list read also with `--only-file`, must be caught by E1; W2, the refusals removed, by E2.
E1 to E3 are run once by name on the merged head, then R1 and R2. Then `python scripts/roadmap_proposals.py check --start
1204` and `python scripts/process_report.py --check`.

## Addendum 3: results of amendment 5 (2026-12-16)

Commits: amendment 5 5081b7a71; the merge of main f60a6422d with the resolution and E1 to E3, 2189ae566. The only
conflict was `scripts/gate_test.py` (its docstring and `main()`'s arguments and selection); both docstring blocks are
kept, and `main()` parses both sets of arguments, refuses two selections at once, skips the default list for
`--only-file` with its line, and keeps each feature's block otherwise as it was. No workflow file changed in the merge, so
no hosted run was made.

| Id | Limit | Measured | Met |
|---|---|---|---|
| E1 | all | passed (2189ae566) | met |
| E2 | both | passed | met |
| E3 | all | passed | met |
| R1 | 0 failures, 0 errors | 100 run, 0 failures, 10 skipped (the 5 existing `GATE_TEST_E2E` tests, this ADR's 3 `GATE_TEST_E2E` tests and its 2 records `test_o1`, `test_d1`) | met |
| R2 | both fail | `test_gate_schedule_only.mutation.patch`: fails at `test_a_row_that_names_no_test_ends_the_run`; `test_gate_selection_f1186.mutation.patch`: fails at `test_o2` | met |

Mutations: W1 caught by E1, W2 by E2; 16 of 16 mutations of this ADR caught in all.

The workflow side is as amendment 5 states, from the files: `gate.yml` and `gate-weekly.yml` do not read each other's
runs, artifacts or inputs, and their concurrency groups differ.

F-1198 (merged in the lead's next batch) reads escaped pipes in a table as text, so row G12 needs nothing further.

Size (actual, replacing Addendum 2's): partial; 5 amendments; 0 heavy runs on the shared machine (two hosted selected
runs); 2 questions (answered); about 150000 bytes read.

**Decision by the registered rule: partial** (G9 to G12 and H4 missed, five amendments); every check of the amended design
is met. The proposal file and the roadmap entries of Addendum 2 stand.

### For the lead: roadmap entries (replacing Addendum 2's gap, 2026-12-16)

Main's F-1186 entry at f60a6422d is already partial from ADR 1133 (the selector), so the proposal file is re-based on
f60a6422d; its status and note are Addendum 2's, and its gap is:

> Gap: Missing: a selected run made with both parts together (a dispatch with select_base, the selector of ADR 1133 choosing the set; ADR 1134's runs used only). Open: a merge that selects everything plans all 1295 binaries against push_main's 30 minute budget (ADR 1133 Q2); 693 of 1807 commits still select more than 10.1 % of the seconds, the commit at the 90 % quantile 77 % (F-1188).
