# ADR 1322: F-1235 and F-1236 registration: a mutation patch selects no Rust binary, and a test file the binaries it is compiled into

Status: **REGISTERED 2026-12-22, written before any code of F-1235 and F-1236 and before any run of their checks.** Before this text: the reading below and searches with `git grep` for who includes, declares or reads a `.rs` file. No selection
was run, at the base or with any candidate rule. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers [the brief](briefs/scripts-1222c.md) `docs/adr/briefs/scripts-1222c.md` (the lead's message of 2026-12-22, filed by the agent) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `scripts-1222c`, base d1659c0e4 (origin/main). Scratch folder `E:/projects/cfd/w49i-work/scripts-1222c-scratch` (S).

Size (agent): done; 0; 0; 0; 300000

## What was read

AGENTS.md and the rules, whole; the items in `docs/roadmap.json`; `scripts/select_tests.py`, `scripts/select_tests_replay.py`, `scripts/finer_selection.py`, `scripts/test_select_tests.py` and `scripts/test_select_tests_f1219.py`, whole;
[ADR 1236](1236-f1219-registration-a-data-file-under-a-crate-selects-its-readers-and-a-pin-only-workflow-change-selects-no-rust-test.md), its design, checks and results; the gate rows of `docs/process/ledger.tsv`.

A file reaches a test binary by being compiled into it or by being read when it runs (ADR 1236, sources). These selections decide what the selected gate and the pull-request check run, so the risk of this work is **a test that is silently left
out**. What the crate rule covers today, and nothing else does, was therefore looked for:

1. **A test that reads every Rust file, by a path the scan cannot see.** `crates/rcfd-gpu/tests/policy.rs` walks `CARGO_MANIFEST_DIR`'s parent, so every crate's `tests/` too, and fails on `unsafe`. No literal names a folder. It is selected today only when the changed file's crate
   is `rcfd-gpu` or one it depends on. The acceptance's wording alone would leave it out.
2. Eight test sources outside a comment hold the literal `"rs"`, the extension a walk of sources asks for: `case_schema_page` (a word list, no walk), `errors_catalogue_adr0730`, `rules_w19c`, `w48v_adaptive_correctors` (rcfd-api), `policy` (rcfd-gpu),
   `native_start_w48i`, `no_window_scan`, `start_f997` (rcfd-runner). None is under a `src/`.
3. **Files compiled in by a path.** 15 `#[path = "..."]` and two `include!("....rs")` stand in test roots. Four reach another crate's `tests/` (`rcfd-cli` that of `rcfd-api`, `rcfd-mcp` that of `rcfd-cli`, three roots of `rcfd-reactor` that of `rcfd-io`), and several name a folder that no root
   declares as a module of that name (`hdf5_support/chunked.rs`, `pred_common/mod.rs`, `f703/r_body.rs`). "The roots that declare that module" alone would miss them.
4. No manifest has a `[[test]]` section, no crate has a `build.rs`, and no root is `tests/<name>/main.rs`. 37 `.rs` files lie under a `tests/<folder>/`.
5. push_main's plan has a crate rule of its own (ADR 1236, finding 7) and is not narrowed. The full gate and the daily run select nothing.

## Design

**D1. Mutation patches (F-1235).** A changed file under a crate whose name ends in `.mutation.patch` does not bring in rule 2. The readers that the two scans find (ADR 1133 D3, ADR 1236 D2) stay selected. It is placed, so rule 6 does not make it `ALL`. `--explain` names it as no Rust binary.
Its own check is `push_main.verify_patch` and the job `mutations` of the pull-request check.

**D2. Test files (F-1236).** A changed `.rs` file F under `<C>/tests/` selects the binaries it is compiled into, in place of rule 2. *Compiled into* is the transitive closure of these edges from a source S to a file G, over all Rust sources of the commit:

- `mod g;` in S, G being `g.rs` or `g/mod.rs` in the folder of S or in the folder named after S, or in a folder below these whose further parts are all names of modules S writes inline (`mod outer { mod g; }`);
- `path = "p"` in S (`#[path]`, also in a `cfg_attr`), G being p from the folder of S; and, if S has an inline module, any G that ends with p;
- `include!`, `include_str!`, `include_bytes!` of G, relative to S.

These are read from the text, comments included: an edge too many only selects more. The binaries are those of the test roots that reach F, F's own if it is one, and those of the roots of C that declare `mod <folder>;` for F under `tests/<folder>/` (the acceptance's words).

**D3. Where the crate rule stays.** Rule 2 applies to F as today when any of these holds: F is not among the sources of the commit (deleted, or not readable); C has a `build.rs`; no test root is found that reaches F; a source under a `src/` reaches F (that crate and its dependents are added too); a root that reaches F
is not `<crate>/tests/<target name>.rs` (a `[[test]]` path, or `tests/<name>/main.rs`). Files under `src/`, `benches/` and `examples/` are not touched by this work.

**D4. Readers of a test file.** Beside ADR 1133's scan, for a file narrowed by D2: the reads from a crate's folder (ADR 1236 D2), which until now were not asked for `.rs` files because the crate rule covered them, a test that lists its crate's `tests/` included; and **every source that holds the literal `"rs"` or `".rs"`**
(findings 1 and 2), of any crate. This selects `policy` for a test file of every crate, more than today's rule does.

**D5. Faults.** The new code runs inside `select`, so every exception still ends in `ALL` in the command line and in `plan_group`. Nothing in it catches one.

**D6. No existing test is edited.** The rows of `test_select_tests.py` and `test_select_tests_f1219.py` that expect the crate rule for `crates/a/tests/at1.rs` give a tree without that file; by D3 the crate rule stays there.

## Checks

`B` is the base's `scripts/select_tests.py`. New tests in `scripts/test_select_tests_f1235.py`. The replays run as one process at low priority; the machine is shared.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| T1 | a changed patch selects nothing; a reader of its folder is selected; beside a source the source's rule holds; it is not `ALL` | passes | acceptance F-1235 | passes | exact | code verification |
| T2 | a root selects its binary only; a module file the roots that declare it; `#[path]` within a crate, from another crate, with `cfg_attr`; `include!`; a module of a module; an inline module | passes | acceptance F-1236; D2 | passes | exact | code verification |
| T3 | the five cases of D3 each keep the crate rule; `src/`, `benches/`, `examples/` too | passes | acceptance F-1236; D3 | passes | exact | code verification |
| T4 | the readers of D4: a walk that names only `"rs"`, in a crate that the changed one does not depend on; a test that lists its `tests/`; a direct read | passes | D4 | passes | exact | code verification |
| T5 | an exception in the new code gives `ALL`, exit 0, in the command line, and every unit in `plan_group` | passes | the lead's message; D5 | passes | exact | code verification |
| U1 | the script tests, as in ADR 1321 | no test fails that passes at the base | rule 7 | 0 new | exact | unchanged default output |
| R1 | `select_tests_replay.py` at the code commit, over every first-parent commit since 2026-11-12: its R1 | 14 of 14 tests selected | acceptance | 14 | exact | code verification |
| R2 | the same run: V1, R3, the median share | V1 equal; R3 met; at most 10.1 % | ADR 1133, unchanged | met; below 0.64 % | 16 | code verification |
| C1 | the comparison (below) over the same commits: every binary that B selects and the head does not is explained | 0 unexplained | the lead's message; `/goal` | 0 | exact | code verification |
| C2 | binaries selected by the head and not by B | listed by reason; each by D4 or by a cross-crate edge of D2 | D2, D4 | as stated | exact | code verification |
| C3 | every failure the ledger records with a test's name, and those of the gate runs kept from F-1186 (below) | none that B would have selected is left out | `/goal` | 0 | exact | code verification |
| C4 | the edges of D2 against the compiler: every `*.d` file of a test binary in the target folders on this machine; each pair (root under `tests/`, `.rs` file under a `tests/`) whose two files are in the head's tree and whose root's text, or the text of the file, still holds the line that joins them | every pair is an edge of D2's closure | rustc's own dependency files | 0 missing | exact | code verification |
| E1 | `finer_selection.py compare` with ADR 1236's inputs (its E0 command): at B, with D1 alone, at the head | reported beside 37.1 % and 44.7 %, and 36.4 % and 41.0 % for the symbol graph; the fourteen tests selected by both | acceptance | B equal to ADR 1236 | none (reported) | solution verification |
| L | `git apply --check` of every tracked `*.mutation.patch`; the proposals; `process_report.py --check` | as at the base | rules 7, 9, 16 | as stated | exact | code verification |

**The comparison (C1, C2).** For each commit both selectors get the same files, model and sources. `ALL` in B and `ALL` at the head is no difference. For each binary X that is dropped, and each changed file F of the commit that B's rule 2 used and the head's does not, the claim "X does not take F in"
is asked of a second reading that shares no code with D2 and is cruder, on the sources of that commit:

- *compiled*: from X's root, follow every `.rs` file below a `tests/` that is no root and whose file name without extension, or one of whose folder names below `tests/`, occurs as a word on a line with `mod`, `path` or `include` in a file already reached; another crate's file only if that text also holds the crate's folder name. X is
  a suspect if F is reached. A test root F is reached only through its own name on such a line.
- *read*: X is a suspect if a file so reached holds `"rs"`, `".rs"`, or F's file name in a string; for a patch if it holds `patch"`.

A dropped library or binary target of a crate takes in no file under a `tests/` unless a file of its `src/` names one so; the same two questions are asked of that `src/`. Every suspect is listed and looked at; it counts as unexplained unless the reason it is none is given in the results, name by name. S/compare.tsv has one line per commit: the numbers selected
by both, the dropped by crate, the files that caused it, the suspects.

**The failures (C3).** From the ledger every `fails=` and `escaped=`, and from `f1186-test-selector-scratch/gates` every test with the status `FAILED` or `TIMEOUT`. An `escaped` entry names its commit: there the two selections are compared directly. Else the window is the commits after the previous gate's commit up to the
failing one. For each failing binary: the commits of the window at which B selects it and the head does not. If the head still selects it at another commit of the window that B selects, that is stated; if at none, it is a loss and C3 is missed, unless the known cause (ADR 1133's culprits) lies elsewhere, which is stated.

### Mutations

On a scratch copy, one run of the new test file each: M1 patches keep the crate rule (T1); M2 `#[path]` edges dropped (T2), committed as `scripts/test_select_tests_f1235.mutation.patch`; M3 no closure, one level only (T2); M4 the fallback for a file that nothing reaches dropped (T3); M5 the `"rs"` readers dropped (T4); M6 the new
code's exception caught and an empty set returned (T5).

## Decision rule

F-1235 is **done** if T1, T5, U1, R1, R2, C1 to C3 for patches, E1 and L are met and M1 is caught. F-1236 is **done** if every row is met and M2 to M6 are caught. A loss found by C1 or C3 is not explained away: the rule is corrected by an amendment before a second run and the first run stays recorded, or the item is partial.

## Not covered

A test that reads another test's source by a path the scan cannot see and without the literal `"rs"`. A module declared by a macro. A file that a test writes and compiles. Doc-tests. The full gate, which selects nothing, stays the backstop.

## Addendum 1: results (2026-12-22)

Code: e7b48500b (with `scripts/test_select_tests_f1235.py`); the committed mutation: 039e4a77a. The replays read 1981 first-parent commits, one process at low priority, about 14 minutes for the comparison.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| T1 to T5 | pass | 5 of 5, first run; `test_select_tests.py` (9) and `test_select_tests_f1219.py` (7) pass unedited | yes |
| U1 | no test fails that passes at the base | base: 525 run, 2 errors; head: 533 run, the same 2 errors and 1 failure, from the brief | no in the one run; corrected |
| R1 | 14 of 14 tests | 14 of 14 (13 of 13 binaries) | yes |
| R2 | V1 equal; R3 met; median at most 10.1 % | equal (19 crates, 1515 targets); met (leaf 100, root 1505, data 18 of 1513); 0.631 % | yes |
| C1 | 0 unexplained | 216 commits select fewer binaries; 4435 suspects, all explained (below) | yes |
| C2 | each by D4 or a cross-crate edge | all by D4 (below) | yes |
| C3 | no recorded failure left out | 170 failures of 38 tests in 43 gate folders and 20 `escaped` entries: no loss; two cases stated below | yes |
| C4 | 0 pairs missing | 59407 `.d` files of 297 target folders, all 1493 test roots of the head: 237 joins, 0 missing | yes |
| E1 | reported; the fourteen tests selected | table below; 14 of 14 in all three, by both selectors | yes |
| L | as at the base | all 398 patches apply; proposals valid; `process_report.py --check`: only `docs/adr/index.md` not current | yes |

Share of the test time selected:

| | base | patches only (D1) | head |
| --- | --- | --- | --- |
| 1981 commits, median; mean | 0.637 %; 22.14 % | not run | 0.631 %; 17.83 % |
| commits above 10.1 % | 767 | not run | 571 |
| ADR 1157's 40 merges, this selector, median; mean | 37.1 %; 44.7 % | 37.1 %; 44.7 % | 36.4 %; 37.9 % |
| the same, symbol graph, median; mean | 36.4 %; 41.0 % | 36.4 %; 28.3 % | 36.4 %; 28.3 % |

**C1, why nothing is lost.** The cruder reading marks 4435 (commit, binary, file) entries, of 114 binaries. Each class was looked at:

- 4275 "patch literal", 77 binaries: the pattern `patch"` met a string that ends in the word patch, a boundary patch of a case or report (`reports.lid_drag.patch`). `mutation.patch` stands in no string of any Rust source in the history; one comment holds it. By crate: rcfd-api `analysis_setup_f1123`, `bc_catalogue`,
  `case_schema_page`, `cosim_case_f444`, `cosim_case_f481`, `dispersion_f255`, `droplet_feedback_f326`, `exp_rot_pc`, `feature_registry_f1140`, `heat_exchanger`, `inflate_report`, `lumped`, `mesh_interfaces_f1030`, `mixing_plane_run`, `mixture_cavitation_tree`, `mode_wall_f1051`, `mode_wall_f1194`,
  `naca0012_sst_f043`, `native_mesh_f1087`, `particle_run`, `particles_case`, `particles_two_way`, `periodic_pairs_f1029`, `physics_schema`, `postprocessing`, `sgs_tree`, `sliding_named_interface_f1031`, `sst_schema`, `tables`, `vof_wiring_tree`, `w26c_reports`, `wall_interaction_f254`; rcfd-cli `cosim_serve_f444`,
  `formats`, `particle_run`, `rcfd`, `wiring`; rcfd-fem `rcfd_fem`, `sa_beam_warping_hb_f850`, `sa_corot_shell`, `sa_shell_follower`, `sa_thin_plate_sequence`, `sb_convert`, `si_cyclic`, `si_eas_hg`, `si_eas_hg13`, `si_eas_hg2`, `si_eas_hg3`, `si_fbar`; rcfd-fv `acoustic_wave_f333`, `cht`,
  `consistent_correctors_f301`, `consistent_extensions_f322`, `consistent_periodic_defaults_f367`, `consistent_periodic_f367`, `mrf_cyclic_seams_w44c`, `piso_thin_gap_f299`, `rcfd_fv`, `sixdof_flow_f244`; rcfd-io `f1022_region_role_eval`, `gmsh_periodic_geometric_f1060`, `rcfd_io`; rcfd-mcp `define_region_f1027`,
  `inspect_mesh_f1023`, `inspect_mesh_families_f1158`, `inspect_mesh_recipe_f1089`, `rcfd_mcp`, `validate_case_corrected_f1032`, `validate_case_f1032`, `validate_case_feature_rules_f1116`; rcfd-post `rcfd_post`, `si_fsi_piston`; rcfd-workspace `calculix_import_f1037`, `exodus_import_f1036`, `import_units_f1024`,
  `rcfd_solid_run`, `rcfd_workspace`.
- 88 "rs literal", all rcfd-mcp `adopt_f288`: a comment holds the word `rs` in back quotes; the test walks no sources.
- 53 "names it": a comment names another test file. rcfd-api `exp_rot_pc`, `mrf_cyclic_seams_w44c`, `rotating_foundation`, `validation_bfs_step`, `w36b_limiter`; rcfd-fem `sa_beam_opt_ins_default_f672`, `sa_estimate`, `sa_fatigue`, `sa_ortho`, `sa_whirl_stability_wheel_sector_f975`, `si_eas_hg16`; rcfd-fv `fractional_step`;
  rcfd-mcp `case_facts_adr0737`, `create_project_f835`, `golden_every_tool_f1001`, `inspect_mesh_f1023`, `inspect_mesh_list_f1023`, `run_records_adr0734`, `runner_config_adr0733`, `start_run_golden_f1002`, `start_run_store_description_f862`, `tool_list_adr0730`, `tool_list_f275`, `trash_adr0736`. In rcfd-mcp `tutorials` it is
  the `mod.rs` of a path attribute that leads to rcfd-cli's `tutorial/mod.rs`, not to the changed `mod.rs`.
- 19 "compiled": a stem met as a word on a line with mod, path or include that joins no test file (`d.path == ...`, the text of an ignore, a `pub mod` of the crate's own `src/`, a doc comment). rcfd-api `actuator_disk`, `adapt_case_f342`, `coupled_cht`, `droplet_feedback_f326`, `mrf_cyclic_seams_w44c`, `registry_setups_w39a`,
  `revolved_sector_w45b`, `transient_energy`; rcfd-fv `adapt_cavity_f102`, `adapt_criteria_f343`, `adapt_directional_coarsen_f441`, `adapt_directional_f348`, `rcfd_fv`, `sliding_interface_f250`, `step_consistent_paths_f443`; rcfd-io `rcfd_io`; rcfd-post `rcfd_post`; rcfd-reactor `rcfd_reactor`.

One line per commit, with what is dropped by crate and the files that cause it: S/compare.tsv; the suspects: S/compare_suspects.json.

**C2, selected now and not before**, in commits: the readers with the literal `"rs"`: `policy` 530, `native_start_w48i` 539, `no_window_scan` 539, `start_f997` 122, `case_schema_page` 23, `errors_catalogue_adr0730` 1; a read of the changed file: rcfd-fem `si_shell` 1, rcfd-linalg `si_buckling_eigen` 1.

**C3, the cases stated.** (a) `monitors_filtered_f456::f456_i2` failed in run 44801883205. The window holds one commit, 6cc7127c9, which changes a test file of rcfd-fv and a patch; the base would have selected this rcfd-post test, the head does not. The test was red at the gate before (46cea4f857, run 44756958425) with no change
between that touches it, and ADR 1133 lists it as timing, a wall-clock limit missed under load. The commit did not cause it, so by the registered exception it is no loss; it is a recorded failure that the selection at that commit would not have shown. (b) Ten `escaped` entries are `sa_beam_opt_ins_default_f672_bits` at commits
after the one that broke it; the head no longer selects it there, and still selects it at the culprit 33fbf2c9d. One failing run (43919555816, 2 failures) has no first-parent commit and could not be compared; ADR 1133 classes both as environment and flaky.

**Mutations.** M1 caught by T1, M2 (committed) by T2 and T3, M3 by T2, M4 by T3, M5 by T4, M6 by T5.

**Found on the way, not corrected here.** `policy` of rcfd-gpu, the scan for unsafe code, reads the sources of every crate. A change under `src/` of a crate that rcfd-gpu does not depend on does not select it, at the base or now. The full gate still runs it. Proposed as a follow-up.

Not covered, beside the list above: `rcfd-gpu/tests/common/mod.rs` and `bench.rs` are in no `.d` file on this machine; D2 reaches both, from the text only.

Deviations: none in the rule or the limits. U1: the corrected brief and one more run of the file that failed are told in ADR 1321. For the maintainer: nothing in this ADR.

Size (actual): done; 0; 0; 0; 300000

Decision by the registered rule: F-1235 **done**, F-1236 **done**.

### For the lead: roadmap entries

F-1235:

> status: done

> ADR 1322, 2026-12-22, done: a changed *.mutation.patch under a crate selects no Rust binary beside the readers the scan finds; over the 1981 first-parent commits since 2026-11-12 the fourteen tests of ADR 1133 are still selected and every binary no longer selected is explained; over ADR 1157's 40 merges the patches alone leave median and mean at 37.1 % and 44.7 % (ADR 1236: 37.1 % and 44.7 %), and for the symbol graph give 36.4 % and 28.3 % (36.4 % and 41.0 %).

F-1236:

> status: done

> ADR 1322, 2026-12-22, done: a changed test file selects the binaries it is compiled into (mod, path attributes and include, followed to the root from any crate) and the tests that walk Rust sources, in place of its crate; the crate rule stays where no root is found, a src/ source reaches the file, or the file is deleted. Every join in the compiler's own dependency files is found (237, 0 missing); fourteen of fourteen tests selected over 1981 commits, no recorded failure lost; with F-1235 the 40 merges of ADR 1157 give median 36.4 % and mean 37.9 % (ADR 1236: 37.1 % and 44.7 %). Six of six mutations of the two items caught.

> Follow-up: "A changed src/ file selects the scan of every crate's Rust files for unsafe code", deps F-1236, acceptance: Every limit not stated here is registered in the ADR before the run. scripts/select_tests.py selects rcfd-gpu's test policy, which reads the .rs files of every crate by a path the scan cannot see, for a changed .rs file under src/ of a crate that rcfd-gpu does not depend on, as ADR 1322 D4 does for a changed test file; the readers that ADR 1322 D4 finds by the literal "rs" are selected with it or left out with a reason stated for each; a replay over every first-parent commit since 2026-11-12 drops no binary and still selects ADR 1133's fourteen tests; the median and mean share are reported beside those of ADR 1322.

The same entries are in `docs/roadmap/proposals/1322-F-1235.json` and `docs/roadmap/proposals/1322-F-1236.json`.

## Addendum 2 (2026-12-23): landing without F-1245, and registration of two more checks

Written before the two checks were judged by any limit; the comparison program had run once over 30 merges to choose the three of S2, and its counts were seen.

**The branch.** `f1235-f1236-select-tests`, base 891dc76d1, takes from `scripts-1222c` the code with its self-test (e7b48500b), the committed mutation (039e4a77a), this ADR and its two proposals. The brief is on the base already. F-1245 (ADR 1321) stays behind until the maintainer has
answered on its patch. ADR 1321 is not on this branch, so its two mentions above are no longer links; no other word above is changed. `scripts/select_tests.py` was the same file on the new base as on the old.

**U1, copied from ADR 1321** (its addenda 1, 3 and 4, on `scripts-1222c`). First run: base 525 tests, 2 errors; head 533 tests, the same 2 errors and 1 failure, because the brief had no `Size (lead)` line. Registered repeat at caf44800e: 533 tests, 9 skipped, 2 errors, no failure. The two errors are the imports of `test_gate_render_order_f1243`
and `test_gate_selection_f1186`: this machine's Python has no `yaml`. On the hosted runner, which has it, the same step passed at 195cd2e06 (ci run 51085136901: 556 tests, 11 skipped).

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| U2 | every `scripts/test_*.py` once at the commit of this addendum, each file in a process of its own, several side by side | no fault but the two imports without `yaml` | U1; the lead's message of 2026-12-23 | as stated | exact | unchanged default output |
| S2 | the base's selector and this one on the three latest merges of the base's first-parent history on which they drop a binary (c5dd9e6f5, 293817b5e, 89c01f7f9), each merge against its first parent | every dropped binary named, with the reason it is right; none doubtful | the lead's message of 2026-12-23 | 0 doubtful | exact | code verification |

If U2 or S2 is missed, the items do not land.

## Addendum 3 (2026-12-23): results of U2 and S2

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| U2 | no fault but the two imports without `yaml` | at 781e53d49, once, 46 files, six at a time: 44 pass (537 tests); `test_gate_render_order_f1243` and `test_gate_selection_f1186` stop at `import yaml`, as registered | yes |
| S2 | every dropped binary has its reason; 0 doubtful | 1841 entries, below; 0 doubtful | yes |

**S2, the choice.** Of the 30 latest merges, five lose a binary: the three of S2, d6a4999c0 (409, all rcfd-fem) and cb990adb6 (925). The others change a file under `src/`, for which the crate rule stays, or select `ALL`, and lose none; two docs merges are equal. Most of the 30 gain up to four readers of D4: `policy`, `native_start_w48i`, `no_window_scan`,
`start_f997`.

| Merge | Changes under `crates/` | Base | Now | Dropped, by crate | Doubtful |
| --- | --- | --- | --- | --- | --- |
| c5dd9e6f5 | F-1084, the test `sprung_flap_f1084` and its patch | 618 | 35 | 587: rcfd-api 415, rcfd-cli 56, rcfd-mcp 88, rcfd-workspace 28 | 0 |
| 293817b5e | F-1283, the tests `keep_flux_partner_f1283` and `sector_keep_flux_partner_f1283` and their patches | 656 | 36 | 624: rcfd-api 409, rcfd-cli 55, rcfd-mcp 85, rcfd-turb 47, rcfd-workspace 28 | 0 |
| 89c01f7f9 | F-1282, the test `sector_order_annulus_f1282` and its patch | 654 | 28 | 630: rcfd-api 414, rcfd-cli 55, rcfd-mcp 87, rcfd-turb 46, rcfd-workspace 28 | 0 |

**Why it is right.** The three merges change new test files, their patches and pages under `docs/`, and nothing that a library, a program or another test is built from. The base selected the dropped binaries by the crate rule alone (S2's reason column names only the crate). For each of them:

- *compiled*: no other Rust source names one of the four files but a comment in `keep_flux_partner_f1283.rs`, a test that stays selected. In 64623 dependency files of the compiler on this machine no other binary holds one of them; this is weak support, since only `keep_flux_partner_f1283` itself still has such files.
- *read by a walk*: every line of the binaries dropped in any of the five merges (1349) that lists a folder was looked at, 219 lines. They list `cases/`, `example-projects/`, `docs/tutorials`, the data and `solid_cases` folders of a crate, or a folder the test has written itself. None lists a `tests/` folder's sources. The tests that walk all of `crates/`
  are all kept.
- *read by a program*: no test starts git or a search program.

The whole list, one line per merge and binary, is `E:/projects/cfd/w49i-work/held-1223-scratch/sel/dropped.tsv`. It is every binary of the crates in the table but the ones that stay selected:

- c5dd9e6f5: rcfd-api `case_hashes_w48u`, `case_schema_page`, `cosim_service_f360`, `erosion_presets_f254`, `errors_catalogue_adr0730`, `feature_registry_f1109`, `feature_registry_f1109_restore`, `feature_registry_f1110`, `feature_registry_f1111`, `feature_registry_f1112`, `feature_registry_f1113`, `rcfd_api`, `rules_w19c`, `si_solid_case_dynamic_default_bits`, `solid_case_advanced_default_bits_f435`, `solid_case_nl_transient_f1142`, `solid_case_nonlinear_default_bits_f973`, `solid_rigid_modes_f1080`, `sprung_flap_f1084`, `w48v_adaptive_correctors`; rcfd-cli `docs_site`, `solid_cli_f405`; rcfd-fv `overset_f445`; rcfd-gpu `policy`; rcfd-mcp `build_mesh_2d_blocks_f1090`, `build_mesh_annulus_pipe_f1091`, `build_mesh_f1088`, `build_mesh_same_transform_f1088`, `f1191_solid_run_text`, `solid_nl_transient_f1144`; rcfd-runner `native_start_w48i`, `no_window_scan`, `start_f997`; rcfd-workspace `build_mesh_axial_fan_f1096`, `build_mesh_solid_f1097`
- 293817b5e: rcfd-api `case_hashes_w48u`, `case_schema_page`, `cosim_service_f360`, `erosion_presets_f254`, `errors_catalogue_adr0730`, `feature_registry_f1109`, `feature_registry_f1109_restore`, `feature_registry_f1110`, `feature_registry_f1111`, `feature_registry_f1112`, `feature_registry_f1113`, `keep_flux_partner_f1283`, `rcfd_api`, `rules_w19c`, `si_solid_case_dynamic_default_bits`, `solid_case_advanced_default_bits_f435`, `solid_case_nl_transient_f1142`, `solid_case_nonlinear_default_bits_f973`, `solid_rigid_modes_f1080`, `w48v_adaptive_correctors`; rcfd-cli `docs_site`, `solid_cli_f405`; rcfd-fv `overset_f445`; rcfd-gpu `policy`; rcfd-mcp `build_mesh_2d_blocks_f1090`, `build_mesh_annulus_pipe_f1091`, `build_mesh_f1088`, `build_mesh_same_transform_f1088`, `f1191_solid_run_text`, `solid_nl_transient_f1144`; rcfd-runner `native_start_w48i`, `no_window_scan`, `start_f997`; rcfd-turb `sector_keep_flux_partner_f1283`; rcfd-workspace `build_mesh_axial_fan_f1096`, `build_mesh_solid_f1097`
- 89c01f7f9: rcfd-api `case_hashes_w48u`, `case_schema_page`, `cosim_service_f360`, `erosion_presets_f254`, `errors_catalogue_adr0730`, `feature_registry_f1109`, `feature_registry_f1109_restore`, `feature_registry_f1110`, `feature_registry_f1111`, `feature_registry_f1112`, `feature_registry_f1113`, `rcfd_api`, `rules_w19c`, `w48v_adaptive_correctors`; rcfd-cli `docs_site`, `solid_cli_f405`; rcfd-fv `overset_f445`; rcfd-gpu `policy`; rcfd-mcp `build_mesh_2d_blocks_f1090`, `build_mesh_annulus_pipe_f1091`, `build_mesh_f1088`, `build_mesh_same_transform_f1088`; rcfd-runner `native_start_w48i`, `no_window_scan`, `start_f997`; rcfd-turb `sector_order_annulus_f1282`; rcfd-workspace `build_mesh_axial_fan_f1096`, `build_mesh_solid_f1097`

Decision unchanged: F-1235 **done**, F-1236 **done**.
