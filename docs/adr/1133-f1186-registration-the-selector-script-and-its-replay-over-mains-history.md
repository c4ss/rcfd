# ADR 1133: F-1186 registration: the selector script, its replay over main's history and its one call in push_main's plan

Status: **REGISTERED 2026-12-16, written before any code of F-1186 and before any run of its checks.** What was done
before this text: reading (below) and an exploration in the scratch folder, not a check: `cargo metadata --no-deps`
saved as `meta.json`; the test index of the base (`idx.json`); the file lists of main's first-parent commits; the
artifacts of main's gate runs, downloaded with `gh run download` (read only); and four scripts (`explore1.py` to
`explore4.py`) that count, read outcomes and call the base script's own `literal_paths` and `page_read`. No selector
exists yet, so no selection was computed for any commit, and no check of this registration was run. Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Fable 5.2 (`claude-fable-5-2`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1186-test-selector.md` ([the brief](briefs/f1186-test-selector.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1186-test-selector`, at the
brief's commit 3fd054ea0 (`3fd054ea0c9e701f9f96ef1d109206b975c76546`, main with the brief), the base B of every comparison below; never `origin/main`.
Scratch folder `E:/projects/cfd/w49i-work/f1186-test-selector-scratch` (named S below).

Size (agent): partial; 0; 0; 1; 300000

## The item and this part

The acceptance of F-1186 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. One script names, for a range of commits, the test binaries to run: those of every touched crate and of its dependents, those whose sources name a changed file outside src/ in a literal (ADR 1072's scan, extended to cases/, validation-data/, example-projects/ and meshes/; a test that lists a folder reads every file in it), and every binary when a file of a registered select-everything list changes or a changed file is read by no test found. push_main uses it for its plan and gate.yml takes it as a dispatch input; with no input the gate runs everything and the scheduled gate is unchanged. A replay over every first-parent commit of main since 2026-11-12 selects every test that the next full gate showed newly failing for a cause in code, with no miss; the median share of recorded test seconds selected per commit is at most a registered limit; planted failures in a leaf crate, a root crate and a test-data folder are each selected.

Clauses, and what of each is this part (the brief gives the rest to three other agents):

- **c1** one script names, for a range of commits, the binaries of every touched crate and of its dependents. This part.
- **c2** it names the binaries whose sources name a changed file in a literal; a test that lists a folder reads every
  file in it. This part.
- **c3** it names every binary for a file of a registered select-everything list and for a changed file that no test
  found reads. This part.
- **c4** push_main uses it for its plan. This part: the one call in `make_plan`. `gate.yml` and `scripts/gate_test.py`
  are the brief `f1186-gate-selection-input`; not this part.
- **c5** the replay selects every test newly failing for a cause in code, with no miss. This part.
- **c6** the median share of recorded test seconds selected per commit is at most a registered limit. This part.
- **c7** planted failures in a leaf crate, a root crate and a test-data folder are each selected. This part.

The interface the brief fixes: `python scripts/select_tests.py --base REV [--head REV]` prints one `crate/binary` per
line, or the single line `ALL`, and exits 0; `--explain` adds the reason per line.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work. The scoping record
[ADR 1132](1132-running-only-the-tests-a-change-affects-scoping-record.md) in full.
[ADR 1101](1101-f1163-registration-push-main-runs-the-crate-and-dependents-of-a-named-page.md) in full (the built
group, and the form of a registration). Of
[ADR 1072](1072-f1156-registration-push-main-runs-the-tests-that-read-an-edited-docs-page.md) the design (D1, D2) and
"Not covered"; of
[ADR 0776](0776-f860-registration-push-main-left-out-commits-and-the-budget.md) the design. Of `scripts/push_main.py`
the docstring and lines 1 to 346, 636 to 1010 and `main`; of `scripts/adr_test_index.py` its head, `metadata` and the
start of `build`; of `scripts/gate_attribute.py` its docstring and the lines of its `direct` and `dependency`
relations; of `scripts/gate_test.py` `main` to the listing of the binaries; of `.github/workflows/gate.yml` its first
120 lines; of `scripts/test_push_main.py`, `test_push_main_docs.py` and `test_push_main_src_docs.py` the fixtures and
the lines that call `make_plan`; the hunk heads of the eight committed patches of push_main's tests; the brief
`docs/adr/briefs/gate-red-four-test-fixes.md` (the lead's diagnosis of the gate at c7260ba40); the lines of ADRs 0669
and 0748 that name the tests below; `crates/rcfd-api/tests/feature_registry_f1112.rs` lines 610 to 645. The recorded
outcomes (`times*.tsv`) and logs (`test*.log`) of 43 gate runs. Bytes read: about 300 000. No published source is
needed: the item is a rule of a script, from first principles.

What the reading and the exploration show, before any code:

1. **The history.** `git rev-list --first-parent --since=2026-11-12T00:00:00+00:00 3fd054ea0` gives 1807 commits, the
   oldest 24446a3f3 (2026-11-12T00:20Z); 771 are merges. 676 of them change a file under a crate, 1140 a file under
   `docs/adr/`, 196 `CHANGELOG.md`, 339 `scripts/roadmap_progress.py`, 76 a file under `apps/`, 15 one under `wiki/`,
   18 `Cargo.lock`, 15 a workflow. The gate has run on no commit of main after c7260ba40 (its first run there is of
   2026-12-06); the commits after it have no gate to be checked against and count in R2 only.
2. **The recorded gates.** `gh run list --workflow gate.yml` names 44 completed runs on main from 2026-11-12 on (success
   or failure). Their `gate-windows-latest-*` artifacts were downloaded to `S/gates/r<run>`; run 43696435968 has none,
   and runs 44060003415 and 44711018197 hold only the 7 tests of the hooks step. The other 41 hold 7502 to 8776 test
   outcomes each. Only the outcomes `ok`, `ignored` and `FAILED` occur.
3. **The tests that went wrong.** A test is a candidate when a run records it `FAILED` and its newest earlier recorded
   outcome that is not `ignored` is `ok`, or it has none. The 26 candidates are the two lists of "The replay" below.
4. **The crate graph.** 19 crates. `rcfd-mcp` has no dependent; `rcfd-core` has 17 (all but `rcfd-reactor`). At B every
   test target of `cargo metadata` is found by auto-discovery: 1350 integration tests at `<crate>/tests/<name>.rs`, 18
   libraries at `src/lib.rs`, 4 binaries at `src/main.rs` or `src/bin/<name>.rs`; none has `test = false`.
5. **The recorded seconds.** The four `times.tsv` of run 49646095945 (at c7260ba40; the brief's base run) sum to
   38 166 s (10.6 h) over 1315 binaries: `rcfd-fv` 55.7 %, `rcfd-api` 21.8 %, `rcfd-fem` 10.1 %.
6. **What ADR 1072's scan finds at B** (base functions, 2129 sources, 244 668 chains): `docs/adr/<a page>` is read by
   12 binaries (262 s, 0.69 % of the seconds; all by a folder); `cases/cavity/cavity.toml` by 72 (2.98 %);
   `example-projects/manifest.json` by 22 (1.14 %); `crates/rcfd-mcp/tests/validate_case_feature_rules_f1116/s11.toml`
   by sources of `rcfd-api` among others (they list `crates`); `wiki/index.md` and a workflow by none; `CHANGELOG.md`
   by no test (only `scripts/process_report.py`); `scripts/roadmap_progress.py` by a Studio spec (a folder).
7. **A reader the chains miss.** `feature_registry_f1112.rs` line 633 has `for d in ["bench", "cases",
   "example-projects"]`: by ADR 1072 the three literals are one chain, `bench/cases/example-projects`, so the test is
   not found as a lister of `cases/`. D3 below adds the names of such a list.
8. **push_main's tests.** Their fixtures call `make_plan` in folders that are no repository, with a commit git does not
   know, and with an index that has `crates` and `tests` only. The patches `test_push_main_docs.mutation.patch` and
   `test_push_main_src_docs.mutation.patch` hold lines 913 to 943 of `push_main.py` as context; the call of D6 is below
   them.

## Design

From first principles; no published method is used. A file reaches a Rust test binary in two ways only: it is compiled
into it (the crate's own files, the files of the crates it links, the manifests, the lock file, the toolchain), or the
test reads it when it runs. The crate graph answers the first; for the second there is no record, only the literals
of the sources, which is a heuristic, so a file with no reader found selects everything.

**D1. The model.** `crates`: name to `dir` and `deps` (the workspace crates it depends on, any kind of dependency), as
`adr_test_index` builds them. `targets`: one per test binary cargo builds: crate, kind (`lib`, `bin`, `test`), the
target's name, its `binary` (the name with `-` as `_`, the `binary` column of `gate_test.py --tsv`) and its root file.
The command line builds it from `cargo metadata --no-deps` (or `--metadata FILE`); `make_plan` from its index.

**D2. The changed files.** `git diff --name-only --no-renames <base> <head>` (a rename gives both names); `--head`
defaults to `HEAD`. Added, modified and deleted files count alike. The sources of D3 are read from the tree of `<head>`.

**D3. The readers (ADR 1072's scan, extended).** The literals, the chains and the two kinds of read (direct, folder)
are those of ADR 1072 D1, by `push_main.LITERAL` and `CHAIN_SEP`; the selector's own fast functions must give what
`push_main.literal_paths` and `page_read` give (check T8). Extensions: (i) the changed file may be any file of the
repository, not only one under `docs/` (so `cases/`, `validation-data/`, `example-projects/`, `meshes/`, the data
folders under a `tests/` folder, and a source file another crate's test lists); (ii) the sources are every `.rs` file
under a crate of the model, `scripts/test_*.py` and the `.ts`/`.tsx` files under `apps/studio-web/tests/`, without the
filter on the word `docs`; (iii) **names in a list**: when a chain has two literals or more and each separator between
them holds a `,`, each of its literals is also taken alone as a folder name (finding 7); it can give a folder read,
never a direct one. What a reading source selects:

- a `.rs` root file directly under `<crate>/tests/`: its integration-test binary;
- a `.rs` file under `<crate>/tests/<folder>/`: the binary of each root file of that `tests/` that declares
  `mod <folder>;` (ADR 1072 D1);
- a `.rs` file under `<crate>/src/`: the `lib` and `bin` binaries of the crate; and when the read is direct, every
  binary of the crate and of the crates that depend on it (ADR 1101 D1, for any file);
- `scripts/test_*.py` and a Studio spec: no Rust binary; the file counts as read by a test (D4), and `--explain`
  says so on standard error.

**D4. The rules, for each changed file F, in this order.**

1. **Select everything.** F matches the registered list: `Cargo.lock`; a file named `Cargo.toml` anywhere;
   `rust-toolchain` and `rust-toolchain.toml`; a file under `.cargo/`; a file under `.github/`; and the gate's and the
   selector's scripts `scripts/gate_test.py`, `scripts/gate_attribute.py`, `scripts/gate_limits.tsv`,
   `scripts/gate_limit_check.py`, `scripts/gate_shards_check.py`, `scripts/select_tests.py`, `scripts/push_main.py`,
   `scripts/adr_test_index.py`. The answer is `ALL`.
2. **The crate rule.** F lies under a crate's `dir` (the longest prefix, as `touched_crates`): every binary of that
   crate and of every crate that depends on it, directly or not (`dependents`).
3. **The readers** of F by D3, for every F, also one placed by rule 2.
4. **docs.** F under `docs/`: `rcfd-cli/docs_site` when the model has it (push_main's rule).
5. **Placed without a Rust binary.** F under `scripts/` (its tests are `scripts/test_*.py`, which push_main and CI's
   scripts job run all together, as now) or under `apps/studio-web/` (its tests are the Studio's `npm test`, all
   together, as now). This is what the Studio web tests and the script tests need: they stay all-or-nothing; the
   selector names Rust binaries only.
6. **Read by no test found.** F is placed by none of rules 2, 4 and 5 and D3 finds no reading source of any kind: `ALL`.

The answer is `ALL`, or the union of the binaries of rules 2 to 4, sorted, as `crate/binary`; it may be empty (no
line). A fault inside the selector (git cannot answer, the metadata cannot be read, an exception) gives `ALL` and exit 0,
with the fault on standard error. A parameter `unread` (a tuple of path prefixes, empty by default and in every
registered use) names files for which rule 6 gives no binary; it exists only so that the replay can report the figure
question 1 asks for.

**D5. The command line.** `python scripts/select_tests.py --base REV [--head REV] [--explain] [--root DIR]
[--metadata FILE]`. Standard output: `ALL`, or one `crate/binary` per line; with `--explain` each line is followed by a
tab and the first reason found (`ALL` by its rule and file). Exit 0 always, but for a wrong command line (argparse).
Doc-tests are no binary and are not named.

**D6. The one call in `make_plan`.** After the two groups of the crate rule (touched, dependents) a third group is
formed by one call, `select_tests.plan_group(...)`: the integration-test binaries (push_main's units: kind `test`, with
a test that is not ignored) that the selector names for the merge's files and that are in neither group, in the order
of `order_group`; on `ALL`, and on any fault, all of them. `cut` takes the three groups in order, so the budget cuts
the third last. The plan gains the key `selector_added` (its commands) only when the group is not empty; a merge for
which it is empty plans exactly as before, every key. The always group, the built group, `print_plan` and `do_run` are
not changed. The sources are read from the merge commit's tree, and from the working tree when git cannot answer (as
`docs_sources`).

**D7. The replay** (`scripts/select_tests_replay.py`, in the background). For each commit C of finding 1, oldest first:
the files of `git diff --name-only --no-renames C^ C` (the first parent); the model of C's tree: the crates are the
folders with a `Cargo.toml` under `crates/`, their dependencies the workspace crates named at the start of a line in a
section of that manifest whose name ends in `dependencies` (blobs read with `git cat-file --batch`; check V1 holds this
reading against `cargo metadata` at B), the targets by auto-discovery (finding 4), with the names B's metadata gives a
root file where it has one; the sources of C's tree, cached by blob. The selection is D4's, with the same function the
command line calls. The share of C is the recorded seconds (finding 5, summed by `binary`) of the binaries selected,
over 38 166 s; `ALL` is 1. Two binaries of the same name in two crates are counted together (the table has no crate
column). The replay writes one line per commit to `S/replay.tsv` and a summary; it also reports, with no limit, the
median with `unread = ("CHANGELOG.md", "wiki/")`.

### The replay's two lists (registered before the replay is run)

A test newly failing **for a cause in code**, each with the gate run that showed it, the record that names the cause,
and the first-parent commit K that brought it in (found by `git merge-base --is-ancestor` over the first-parent
commits between the two gates, or by the file's first appearance). The registered check R1: for each row the test's
binary is in the selection of `K^..K`, or that selection is `ALL`.

| Tests (crate, binary) | Gate run, commit | Cause, and where it is recorded | K |
|---|---|---|---|
| `rcfd-fv`: `overset_f335_records` (r2_prime, r2b), `overset_f338` (r2e), `overset_f368` (d1), `overset_f450` (b1), `overset_f472` (d1b), `overset_f479` (a6), `overset_f487` (d1c), `overset_motion_f442` (f0); `rcfd-workspace`: `shipped_store_f834` (d1). Ten tests, ok at 10ba1a34e | 44599067147, 252c9279e | fingerprints moved by the new default of the coarsest LU (F-471); ADR 0748, rows S0 and R4 | 075d8fc8f |
| `rcfd-fem`: `sa_beam_opt_ins_default_f672_bits` (b_m_the_record_of_main), ok at e2943556d, failed in every run since | 46713851695, 094bc854e | f622503c5 (F-1038) added a field whose Debug text the test hashes; the brief `gate-red-four-test-fixes`, 1 | 33fbf2c9d |
| `rcfd-api`: `feature_registry_f1112` and `feature_registry_f1113` (z3c_solid_files_accepted_and_no_violation), ok at ed53264a3, failed in every run since | 47634447379, c7260ba40 | both sweep every `crates/*/tests`; 5574d364c (F-1116) put three invalid cases under `crates/rcfd-mcp/tests/`; the same brief, 3 and 4 | 9af50ef23 |
| `rcfd-runner`: `sites_adr0739` (s1_s2_results_on_the_site_equal_local_ones_and_a_mesh_goes_once), failed in its first recorded run, ok from 39269587d on | 44276505780, 205889bfb | the library wrote `site.json` after the terminal status; corrected in code by 39269587d (its subject) | 65c78c476 (adds the test file) |

Fourteen tests, four commits.

**Set aside** as timing, flaky or environment, each with its reason; no selection can catch these, and R1 does not
count them:

| Test | Runs | Class and reason |
|---|---|---|
| `f699_fidelity` p4_table_errors_name_row_and_column_never_a_value | 43919555816 | environment: the leak search matched `198` in the runner's temp path (ADR 0669) |
| `edit_lock_w48f` two_writers_with_base_hashes_lose_no_update | 43919555816 | flaky: a race of the two writers, failed once in its 41 recorded runs, and in the first run of the record, so no gate before it shows it ok (ADR 0669) |
| `monitors_filtered_f456` f456_i2_storing_an_increment_of_100_samples_at_1e5 | 44756958425, 44801883205 | timing: `median 2.0807 ms above 2 ms` (ADRs 0749, 0750) |
| `vof_dambreak_amg` a4_dam_break_with_amg | 44756958425 | timing: `A4 wall time`, ok in the run before and in every run after |
| `edit_lock_f751` f2_a_cooperating_writers_renames_never_refuse_or_fail_another_writers_path | 44828624630, 44952361621 | flaky: failed in 2 of its 40 recorded runs, ok between and after them (ADR 0751) |
| `listing_budget` l1_listing_hundreds_of_runs_within_budget | 44942062298 | timing: the control of a wall-clock budget (ADR 0759) |
| `write_new_f998` n3_negative_control_a_shared_plain_write_is_read_partially | 46403583992 and 8 later | flaky: failed in 9 of its 18 recorded runs, and fails and passes on the same commit c7260ba40 (the brief `gate-red-four-test-fixes`, 5) |
| `analysis_setup_f1123` t1, t2, t3, t8 | 47634447379 | environment: failed in the first run at c7260ba40 (t1: `os error 32`, the file in use by another process) and all four ok in the ten later runs of the same commit |
| `rcfd_workspace` view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn | 47634447379 and every later | environment: the test's folder under the runner's temp directory is not canonical; red since it arrived, never ok (the same brief, 2) |

Twelve tests. ADR 1132 counts nine tests and four with a cause in code, from its scouts; the lists above are this
registration's own count from the recorded outcomes and differ from it (26 candidates, 14 with a cause in code).

## Checks (rule 14)

The new script test is `scripts/test_select_tests.py` (run as `python scripts/test_select_tests.py`): on a model of
crates `a` (no dependency), `b` (depends on `a`), `c` (depends on `b`), `m` (depends on `a`; no dependent) and `z`
(none), with sources given as texts, and for T5 and T7 in temporary repositories; no cargo is started by it.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | c1 | `Crates.test_c1_a_touched_crate_gives_its_binaries_and_those_of_its_dependents`: a file under `a` gives every binary (`lib`, `bin`, `test`) of `a`, `b`, `c`, `m` and none of `z`; under `m` those of `m` only; a file under `crates/a/x/` belongs to the crate with the longer prefix | passes | F-1186 acceptance; D4 rule 2 | passes | exact | code verification |
| T2 | c2 | `Readers.test_r1_direct_folder_module_and_src_readers`: a root test naming the file; one naming a folder that holds it; a file under `tests/<folder>/` and the roots that declare the module; a `src/` source naming it directly (crate and dependents) and by a folder (`lib` and `bin` of the crate); a name without quotes and a longer name read nothing | passes | F-1186 acceptance; D3 | passes | exact | code verification |
| T3 | c2 | `Readers.test_r2_the_names_of_a_list_are_folders`: `["bench", "cases"]` reads `cases/x.toml` by a folder; `"cases", "x.toml"` gives no direct read of `x.toml` alone and `join("cases").join("sub")` no read of `cases/x.toml` | passes | D3 (iii) | passes | exact | code verification |
| T4 | c3 | `Everything.test_e1_the_registered_list_and_a_file_no_test_reads`: each entry of D4 rule 1 gives `ALL`; `wiki/x.md` and `CHANGELOG.md` with no reader give `ALL`; with a reader (a Rust test, a script test or a Studio spec) not; `scripts/x.py`, `apps/studio-web/src/x.ts` and `docs/x.md` give no `ALL`, the last `rcfd-cli/docs_site`; with `unread` the unread file gives nothing | passes | F-1186 acceptance; D4 rules 1, 4, 5, 6 | passes | exact | code verification |
| T5 | c1 | `Cli.test_k1_lines_explain_all_and_a_fault`: in a temporary repository with `--metadata`: the lines `crate/binary`, sorted, exit 0; `--explain` adds a tab and the reason; the single line `ALL`; an unknown `--base` gives `ALL`, exit 0 | passes | the brief's interface (i); D4, D5 | passes | exact | code verification |
| T6 | c7 | `Planted.test_p1_a_leaf_crate_a_root_crate_and_a_test_data_folder`: a change in `m` (leaf) selects `m`'s binaries; in `a` (root) those of `a`, `b`, `c`, `m`; a new file under `crates/m/tests/data/` selects the binary of crate `z` that lists that folder, which the crate rule alone does not (asserted) | passes | F-1186 acceptance | passes | exact | code verification |
| T7 | c4 | `Plan.test_m1_make_plan_adds_what_the_selector_names_after_the_dependents` and `Plan.test_m2_a_merge_the_crate_rule_covers_plans_as_before`: a merge that changes a data file has its reader's command in `selected` after the two groups and in `selector_added`; with a budget of 0 it is in `left`; `ALL` and a fault of the selector give every unit; a merge of crate files only equals, every key, the plan with the call answering nothing, and has no key `selector_added` | passes | F-1186 acceptance ("push_main uses it for its plan"); D6 | passes | exact | unchanged default output |
| T8 | c2 | `Readers.test_r3_the_scan_is_push_mains`: for the text of every `scripts/*.py` of the repository and the fixture's sources, the selector's chains equal `push_main.literal_paths`, and for a list of files (under `docs/`, `cases/`, `crates/`, a root file) its direct and folder reads without the names of D3 (iii) equal `push_main.page_read` | equal for every text and file | ADR 1072 D1 ("extend, not replace": the brief) | equal | exact | code verification |
| V1 | c5 | the replay script at B: the model read from B's tree (D7) against the model of `S/meta.json` (`cargo metadata` at B) | the crates, their folders and dependencies, and the set of (crate, kind, binary, root file) are equal | D7; finding 4 | equal | exact | code verification |
| R1 | c5 | the replay: the fourteen tests of the first list, each at its K | 14 of 14 selected (0 misses) | F-1186 acceptance ("with no miss") | 14 of 14 | exact | code verification |
| R2 | c6 | the replay: the median over the 1807 commits of the share of D7 | at most 10.1 % | F-1186 acceptance (the limit is registered here); the number is ADR 1132's ("a commit that touches a crate selects a median of 10.1 % of test seconds" by the crate graph alone): the selector over all commits is to do no worse | 0.7 % if fewer than half of the commits select more than a docs-only commit does (finding 6); by the counts of finding 1 about 850 of 1807 commits (47 %) select more than 10 % (most of the 676 with a crate file, the 196 with `CHANGELOG.md`, `ALL` by rule 6, and the lists of rule 1), so the median is near the step and the estimate is uncertain | 14 | solution verification |
| R3 | c7 | the replay script, three planted file lists on B's tree and model: (leaf) `crates/rcfd-mcp/src/lib.rs`; (root) `crates/rcfd-core/src/lib.rs`; (test data) a new file `crates/rcfd-mcp/tests/validate_case_feature_rules_f1116/planted.toml` | (leaf) every binary of `rcfd-mcp`, not `ALL`, fewer than half of the binaries; (root) every binary of `rcfd-core` and of its 17 dependents; (test data) `rcfd-api/feature_registry_f1112` and `rcfd-api/feature_registry_f1113`, while `rcfd-api` is neither `rcfd-mcp` nor a dependent of it | F-1186 acceptance | holds | exact | code verification |
| U1 | c4 | scratch `u1.py`: the 40 newest first-parent merges at B (from 30291c870 to the newest), each with its own file list, planned by the base script (`push_main.py` of B from a `git archive` copy) and by the head script, with the index `S/idx.json` (built at B), the ledger rows at B, the recorded seconds of finding 5, budget 30, default 60 | 40 of 40 are the same or explained: every key equal; or the head has `selector_added`, the always group and every key but `selected`, `left`, `selected_minutes`, `left_minutes` and `selector_added` are equal, and the base's `selected` and `left` are the head's without the commands of `selector_added`, in order. The number of each kind and the commands added are recorded | the brief ("each the same or explained") | 40 of 40 | exact | unchanged default output |
| L1 | - | `python scripts/test_push_main.py`, `python scripts/test_push_main_docs.py` and `python scripts/test_push_main_src_docs.py` at the code commit | all pass; `git diff --name-only` B to the head names none of them nor any existing patch | rule 2; the brief | all pass | exact | unchanged default output |
| L2 | - | `git apply --check` of each of the eight existing patches of push_main's tests (`test_push_main.{items,joint,leftout,measures,resume,retries}.mutation.patch`, `test_push_main_docs.mutation.patch`, `test_push_main_src_docs.mutation.patch`) at the code commit | exit 0 each | rules 2, 16 | exit 0 | exact | unchanged default output |
| L3 | - | `git diff --name-only` B to the head | only `scripts/select_tests.py`, `scripts/select_tests_replay.py`, `scripts/test_select_tests.py`, `scripts/test_select_tests.mutation.patch`, `scripts/push_main.py`, this ADR and `docs/roadmap/proposals/1133-F-1186.json` | the brief's owned files; rule 3 | as stated | exact | unchanged default output |
| L4 | - | `python scripts/test_select_tests.py` (the run of T1 to T8); `git apply --check` of the committed patch; `python scripts/roadmap_proposals.py check --start 1191 docs/roadmap/proposals/1133-F-1186.json` | exit 0 each | rules 7, 9, 16; the brief | pass | exact | code verification |
| P | - | `python scripts/process_report.py --check` | 0 failures, except a generated file that is only not current (rule 7) | rule 7 | as stated | exact | code verification |

No row is of kind validation: the item claims no agreement with a measured case. No row needs an ignored test or a
timing.

**The registered run** is the script tests and the replay, each command once, in this order: on the code commit, T1 to
T8 (one run of the new file, the first command of L4), L1, L2; V1, R3, R1 and R2 (one run of the replay script, in the
background); U1; the mutations; then the results commit (addendum 1 and the proposal); then, at the head, L3, the rest
of L4 and P.

**A full gate run is registered as not needed**, and none is dispatched: this part changes two scripts and adds two,
no Rust file and no workflow, so every binary a gate would build is built from the same sources as at B; the brief
says so for this part ("its registered run is the script tests ... not a full gate"), and the runners are saturated.
No crate is touched (L3), so `cargo fmt`, `cargo clippy`, `--lib` of a crate and `baseline_hashes` are not run. The
lead's instruction for this work is to run no cargo build or test beyond `cargo metadata` on the shared machine, so
`docs_site` (rule 7, for a change under `docs/`) is not run by me either: the links of this ADR are checked by a
scratch script against the files they name, and `docs_site` runs in the lead's push and in the gate. No golden, hash
table or `baseline_hashes.rs` is touched; nothing asks for the selector unless it is called, and `make_plan`'s plan of
a merge the crate rule covers is the same (T7, U1).

### Negative controls and mutations (rule 16)

Controls inside the rows: T1's crate `z`, T2's names that read nothing, T3's chains that are no list, T4's files with a
reader, T6's assertion that the crate rule alone misses the data folder, T7's merge that plans as before, R3's leaf
that is not `ALL`. Mutations, each on a `git archive` copy of the code commit's `scripts/` in `S/mut`, applied by the
scratch script `mutate.py` with a guard that the replaced text occurs exactly once, then `python
scripts/test_select_tests.py` in the copy, which must fail in the named test; the copy restored after each; each run
once:

| Id | Mutation | Must be caught by |
|---|---|---|
| M1 | the crate rule does not add the dependents | T1 (`test_c1_a_touched_crate_gives_its_binaries_and_those_of_its_dependents`) |
| M2 | a folder read is not a read | T2 (`test_r1_direct_folder_module_and_src_readers`) |
| M3 | the names of a list are not taken | T3 (`test_r2_the_names_of_a_list_are_folders`) |
| M4 | a file no test reads selects nothing | T4 (`test_e1_the_registered_list_and_a_file_no_test_reads`) |
| M5 | `Cargo.lock` is taken out of the select-everything list | T4 (`test_e1_the_registered_list_and_a_file_no_test_reads`) |
| M6 | a fault of the selector prints no line | T5 (`test_k1_lines_explain_all_and_a_fault`) |
| M7 | `make_plan` drops the selector's group | T7 (`test_m1_make_plan_adds_what_the_selector_names_after_the_dependents`) |

M1 is committed as `scripts/test_select_tests.mutation.patch`, made with `git diff`, first line `# expect-fail: python
scripts/test_select_tests.py`, the form of the patches of push_main's tests.

## Decision rule

**done** for this part of F-1186 if T1 to T8, V1, R1 to R3 and U1 are met in their registered run with no amendment,
L1 to L4 and P pass, the defaults are bit-identical (T7, U1, L1 to L3) and each of M1 to M7 is caught by its registered
check; **partial** otherwise, naming the check that missed or was not run. A clause whose run was not made is not met.
A missed limit is recorded with its number (rule 2). F-1186 itself is done only when its whole acceptance is met, which
needs the other parts; the proposal file says what it still lacks.

## Not covered

- A read the literals do not show: a path built from parts that are not literals, a file reached through a program or
  a child process, a folder named only by a variable; a file with one reader found and another not found selects the
  first only. The scheduled full gate stays the check of these (ADR 1132).
- A crate-relative name: a test of crate X that names `tests/data/x.json` under its own folder is not found by the
  scan; the crate rule selects it, because the file lies under X. A test of another crate that reaches the file by a
  path relative to X is not found.
- Doc-tests, benches and examples are no test binary of the model and are never named.
- The replay's model of an old commit takes the names of binaries from B where the root file still exists, and the
  recorded seconds of one gate run (at c7260ba40) for every commit; a binary without a record counts 0 s.
- The replay checks the selection, not the budget: a binary selected and then cut by push_main's budget is F-1187's.
- `gate.yml`, `scripts/gate_test.py`, the budget's cut and the ledger: other briefs. `docs/test-process.md` 7.4 and
  `docs/process/lead-process.md` are not changed to name the selector (not files this brief gives me).
- Whether the Studio web tests and the script tests could be selected by file: left all-or-nothing, as now (D4 rule 5).

## Open questions for the maintainer

- **Q1. A file no test reads (scope).** By the acceptance such a file selects everything: `CHANGELOG.md` (196 of the
  1807 commits), a page under `wiki/`. (a) as registered: `ALL`; (b) a registered list of prose paths (`CHANGELOG.md`,
  `wiki/`) that select nothing when the scan finds no reader. Recommendation: (b), with the figure the replay reports
  for it; it narrows the acceptance, so it is not taken here (rule 6).

## Addendum 1: results (2026-12-16)

Written after the runs; nothing above is changed. Written by Claude Fable 5.2 (`claude-fable-5-2`). Commits: da743e8b5
(this registration, alone), 6454659e8 (the code C: `scripts/select_tests.py`, `scripts/select_tests_replay.py`,
`scripts/test_select_tests.py` and the call in `scripts/push_main.py`), aa748ee63 (the committed mutation M1), then this
addendum with the proposal. Each check was run once, in the registered order, at aa748ee63 (the code of C). No cargo
was started but the `cargo metadata` of the exploration. Scratch scripts and logs in S: `replay.log`, `replay.tsv`,
`replay.json`, `u1.py`, `u1.log`, `mutate.py`, `mutate.log`.

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| T1 | `test_c1` passes | passed (one run of the new file: 9 tests, OK) | yes |
| T2 | `test_r1` passes | passed | yes |
| T3 | `test_r2` passes | passed | yes |
| T4 | `test_e1` passes | passed | yes |
| T5 | `test_k1` passes | passed | yes |
| T6 | `test_p1` passes | passed | yes |
| T7 | `test_m1`, `test_m2` pass | passed | yes |
| T8 | `test_r3`: equal for every text and file | passed (the texts of the 64 `scripts/*.py` and of the fixture, 9 files each) | yes |
| V1 | the tree's model at B equals the metadata's | equal: 19 crates, 1372 targets, no difference in a folder, a dependency or a target | yes |
| R1 | 14 of 14 tests selected at their K | 14 of 14 (13 binaries: `overset_f335_records` holds two of the tests). 075d8fc8f selects 1071 binaries: the nine of `rcfd-fv` and `rcfd-workspace` by the crate rule (`rcfd-fv` touched; `rcfd-workspace` depends on it). 33fbf2c9d selects 894: `rcfd-fem` touched. 9af50ef23 selects 485: `rcfd-api` touched. 65c78c476 selects `ALL`: it changed `Cargo.lock` | yes |
| R2 | median share at most 10.1 % | 0.63 % (0.0063) over 1807 commits, the oldest 24446a3f3; the quartile at 25 % is the same 0.63 %, at 75 % 35.3 %, at 90 % 77.4 %; the mean is 21.3 %; 693 commits select more than 10.1 %; 72 select `ALL` | yes |
| R3 | the three planted changes | (leaf) 86 of the 1370 binaries, every one of `rcfd-mcp` among them, not `ALL`; (root) 1364 of 1370, every one of `rcfd-core` and its 17 dependents; (test data) 84 binaries, `rcfd-api/feature_registry_f1112` and `_f1113` among them, each because its own source lists `crates` (a folder read), and `rcfd-api` is no dependent of `rcfd-mcp` | yes |
| U1 | 40 of 40 the same or explained | 40 of 40: 13 the same in every key, 27 explained (the head has `selector_added`, every other key but the four of the selection is equal, and the base's `selected` and `left` are the head's without the added commands). None not explained | yes |
| L1 | the three files pass, unedited | `test_push_main.py` 91 tests OK; `test_push_main_docs.py` 11 tests OK; `test_push_main_src_docs.py` 7 tests OK | yes |
| L2 | eight patches apply | `git apply --check` exit 0 for each of the eight | yes |

L3, the rest of L4 and P run on this addendum's commit; their output is in the report to the lead.

**R2 in detail.** The 72 commits that select `ALL`: `Cargo.lock` 17, a select-everything script 17, a file under
`.github/` 15, a `Cargo.toml` of a crate 2 (rule 1: 51); a page under `wiki/` 14, a file under `bench/` 3,
`AGENTS.md`, `THIRD_PARTY_LICENSES.md`, a file under `.claude/` and one under `showcase/` 1 each (rule 6: 21). With
`unread = ("CHANGELOG.md", "wiki/")` (question 1; reported, no limit): the median is the same 0.63 %, the mean 20.5 %,
`ALL` for 58 commits. The median commit is a docs-only commit: it selects the binaries that list `docs/`.

**U1 in detail.** Of the 27 merges with `selector_added`: 18 add one binary, 15 of them `rcfd-fv`'s `overset_f445`
(it lists `crates`, and its crate is neither touched nor a dependent) and 3 `rcfd-mcp`'s `export_view_f980` (it lists
a folder of `apps/studio-web/`); 4 add six or seven binaries of `rcfd-api` (`feature_registry_*`, which list `crates`)
to a merge of `rcfd-mcp`; 3 merges of `apps/` and `docs/` add 135 to 137 binaries (`crates/rcfd-workspace/src/view.rs`
names the changed `apps/studio-web/src/renderer/canvas/canvas.css` directly, so the binaries of `rcfd-workspace` and of
its dependents are added, as ADR 1101 does for a docs page; asked of the selector with `--explain`); 2 merges that change a select-everything script (3cb492701, 6d849e68a) add all 1295
units, of which the budget takes 755 and 767 and leaves out 540 and 528. In 7 merges the one added binary is left out
by the budget, because the base's selection had already used it up.

### Mutations

Each run once on a fresh `git archive` copy of 6454659e8's `scripts/` (`mutate.py`, the replaced text found once):

| Id | Caught by |
|---|---|
| M1 (committed) | `test_c1` (with `test_p1`) |
| M2 | `test_r1` (with `test_e1`, `test_p1`, `test_r2`, `test_r3`) |
| M3 | `test_r2` |
| M4 | `test_e1` (with `test_m1`, `test_r2`) |
| M5 | `test_e1` (with `test_k1`) |
| M6 | `test_k1` |
| M7 | `test_m1` |

### Deviations and things to know

- **Development runs.** The new test file was run twice while it was written, before the code commit: the first run
  failed in `test_r2`, by a defect of the fixture (below), and the test was corrected; `select_tests.py` was not
  changed for it. The registered run is the one at aa748ee63. The replay script was not run before its registered run
  (only compiled, and its manifest reader tried on a made-up text).
- **T3's fixture.** The registration words T3 with the list `["bench", "cases"]`; the test uses `["cases", "bench"]`.
  With `cases` last, ADR 1072's rule alone already reads the folder (the chain `bench/cases` ends in `/cases`), so the
  registered wording would not have shown D3 (iii). Finding 7's real case (`cases` in the middle of three) is the same
  as the test's.
- **The fixture has a sixth crate**, `a-x` at `crates/a/x`, for T1's longer prefix; the registration names five.
- **Finding 6 was wrong about `CHANGELOG.md`:** `scripts/test_process_report.py` names it, so a test reads it and
  rule 6 does not apply (no Rust binary is selected for it). The count in R2's estimate was therefore too high: 693
  commits select more than 10.1 %, not about 850.
- **The seconds** are those of `S/gates/r49646095945`, the artifacts of run 49646095945 as downloaded (the four
  `times.tsv` and `times_hooks.tsv`): 38 165.5 s over 1315 binaries. The replay's head is B.
- **Time.** The replay took about 9 minutes; a plan of `make_plan` on this repository reads the sources of the merge
  commit's tree (about 2100 files) and takes a few seconds more than before.
- **What U1 shows of cost:** a merge that changes a select-everything file now has every integration-test binary in
  its plan, cut by the budget of 30 minutes like the rest (question 2).

Not run: a full gate (registered as not needed); `docs_site`, `cargo fmt`, `clippy`, `--lib`, `baseline_hashes` and
`npm test` (no crate, Studio file or solver file touched; no cargo build on the shared machine, as registered). No
golden, `baseline_hashes.rs`, existing test, existing patch, ledger or `docs/roadmap.json` changed.

Actual size: done; 0; 0; 2; 340000 (the part; the item stays partial. Heavy runs: none; the replay is one process of
about 9 minutes.)

Decision by the registered rule: **done for this part**: T1 to T8, V1, R1 to R3 and U1 met in their registered run
with no amendment, L1 and L2 pass, M1 to M7 each caught by its registered check; subject to L3, the rest of L4 and P
at this addendum's commit, reported to the lead. **F-1186 stays partial**: `gate.yml` and `gate_test.py` do not take
the selection in this part (the brief `f1186-gate-selection-input`), and the questions below are open.

### Open questions for the maintainer

- **Q1** stands, with its figure: (b) would spare 14 of the 1807 commits (the pages under `wiki/`; `CHANGELOG.md` is
  read by a script test and never selected everything). Recommendation after the replay: (a), keep the acceptance as
  it is; the list is not worth a second rule.
- **Q2. A merge that selects everything, in push_main (cost).** With the call of D6 such a merge (a workflow, the lock
  file, a gate script: 51 of 1807 commits by rule 1, 21 by rule 6) plans all 1295 integration-test binaries, and the
  budget of 30 minutes runs about 760 and leaves 530 out. (a) as built; (b) on `ALL` push_main runs its always group
  and names a dispatched gate run for the rest (ADR 1132, question 1 (a)), once `gate.yml` takes `select_base`.
  Recommendation: (b), as the follow-up below; it changes what a merge runs, so it is not taken here.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1133, 2026-12-16, partial: scripts/select_tests.py names the test binaries a range of commits affects (the crate and its dependents, the readers of a changed file by ADR 1072's scan extended to any file and to the names of a list, ALL for a select-everything list and for a file no test reads) and push_main's plan adds its binaries after the dependents; 9 new and 109 existing script tests pass, the replay over 1807 first-parent commits selects all 14 tests the gates showed newly failing for a cause in code, the median share of recorded seconds is 0.63 % (limit 10.1 %), the three planted changes are selected, 40 of 40 recent merges plan the same or as explained, 7 of 7 mutations caught.

> Gap: Missing: gate.yml and gate_test.py take the selection as a dispatch input, with the scheduled gate unchanged (the brief f1186-gate-selection-input), and a selected run made with both parts together. Open: a merge that selects everything plans all 1295 binaries against push_main's 30 minute budget (ADR 1133 Q2); 693 of 1807 commits still select more than 10.1 % of the seconds, the commit at the 90 % quantile 77 % (F-1188).

> Follow-up: push_main hands the binaries of a select-everything merge to a dispatched gate run. Deps: F-1186, F-1187. Acceptance: Every limit not stated here is registered in the ADR before the run. When scripts/select_tests.py answers ALL for a merge, push_main runs its always group and the binaries of the crate rule within the budget and names one dispatched gate run (gate.yml's select_base input) for the rest instead of charging them to the local budget; the ledger line names that run; a merge for which the selector does not answer ALL plans exactly as at the base; of the 40 merges of ADR 1133's U1, the two that change a select-everything script plan no binary beyond the crate rule locally.

The same entries are `docs/roadmap/proposals/1133-F-1186.json`.
