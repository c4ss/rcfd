# ADR 0960: F-1109 registration: a cleared switch restores the file's own value, and ADR 0956's checks run again with the round trip and its controls in that form

Status: **REGISTERED 2026-11-30, written before any code of F-1109 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the estimates below are ADR 0956's measured numbers from its Addendum 1, not measured again. Results go in
the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1109-switch-restore.md` ([the brief](briefs/f1109-switch-restore.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1109-switch-restore`, at the
brief's commit 475d98d0 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1109-switch-restore-scratch`. This is a further registration of roadmap item F-1109 under
rule 13; its parent is [ADR 0956](0956-f1109-registration-flow-model-requirements-and-conflicts-from-the-checks.md), whose
checks it runs again.

Size (agent): done; 0; 0; 0; 140000

## The item and the lead's decision

The acceptance of F-1109 (read from `docs/roadmap.json` by a script at 475d98d0), unchanged and equal to the text ADR 0956
quotes:

> Every limit not stated here is registered in the ADR before the run. Each feature of the group is in the registry with its switch, attachment, requirements and conflicts, taken from the checks the code makes today (cited by file and function); for each feature, on at least two seeded cases per requirement and per conflict, the registry's rule fires exactly where the existing check refuses; every case file of the inventory that has the feature at its default gives the same bits; turning the feature on and off through the registry's switch leaves a case text byte-equal to the original. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

ADR 0956's clauses are kept: **c1** each feature of the group in the registry with its switch, attachment, requirements
and conflicts, cited by file and function; **c2** at least two seeded cases per requirement and per conflict, the rule
firing exactly where the check refuses; **c3** every inventory case file with the feature at its default gives the same
bits; **c4** turning the feature on and off through the registry's switch leaves the case text byte-equal; **c5** defaults
keep their bits, `baseline_hashes.rs` and the case and mesh hash tables pass unedited.

Its gap on main: the round trip (c4) returned 398 of 400 case texts, the compressible switch over `solver.algorithm =
"piso"` being turned off to the registry's `simplec`; and negative control (e) stopped at the clear edit before the
toggle comparison it names.

The lead's decision of 2026-11-30 (in the brief, answering ADR 0956's question 3 with option (a)): a registration under
F-1109 in which the clear of a switch restores the value the text held before the set (or leaves the key absent when it
was absent), control (e) is built so that the toggle comparison comes before the off edit, and ADR 0956's checks are
registered again with G4 and N1 in that form and the mutations M1 to M5 as registered, each reached by a check that runs;
ADR 0956's known-miss records stay ignored and unedited, limits unchanged and no amendment, as ADRs 0855, 0856 and 0874
did for F-683, F-633 and F-528, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option
always). Scope ADR 0956 names as not covered is not this work's.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full. ADR 0956 in full. At 475d98d0: `crates/rcfd-api/src/features.rs`
lines 1 to 135, 205 to 262 and 580 to 873 (the types, `merge_conditions`, `is_on`, `violations`, the TOML line helpers,
`switch_set` and `switch_clear`); `crates/rcfd-api/src/case_text.rs` lines 85 to 206 (`value_span`, `toml_set`: a held
key gets only its value span replaced, so the rest of the line stays); `crates/rcfd-api/tests/feature_registry_f1109.rs`
lines 1 to 100, 660 to 695 and 930 to 1326 (helpers, the radiation seeds, G1 to G3a, the round trip, the two known-miss
records); `feature_registry_f1109.mutation.patch` and `feature_registry_f1108.mutation.patch`; the switch lines of
`crates/rcfd-api/rules/feature_registry.json` (line 172: `compressible_density_based` switches `solver.algorithm`, off
`simplec`, on `compressible`); `example-projects/wind-tunnel/cases/cylinder-re100.toml` line 33 (`algorithm = "piso"`);
ADR 0955's registration as the form of a re-run; `scripts/process_report.py` lines 360 to 575 (the checks of a
registration); the row "Bit-identity of default output" of the [tolerance table](../process/tolerances.md).

**Arithmetic beforehand.** ADR 0956's G4 made 400 round trips on 25 TOML flow case files (398 byte-equal, 2 failed); the
two failures are the only ones whose off edit wrote a value other than the file's. With the restoring clear, the off edit
of a held key puts back the original line and the off edit of an absent key removes the line as before, so the estimate is
400 byte-equal and 0 failures. No published source is needed: the check compares the code's text edit with the original
text. No vendor document was read or used (rule 4).

## Design

**D1. The restoring clear.** `switch_clear(text, feature)` cannot know the value the text held before the set: it has
only the edited text. The existing test file `feature_registry_f1109.rs` calls it with that signature and stays unedited,
compiling and passing (the brief). So the restoring clear is a new pure function beside it in `features.rs`, appended
after line 873, and `switch_clear` is unchanged: `switch_restore(text, original, feature)`, TOML only:

- a switch off at a value: when `original` holds a line of the switch key in its table (found as `switch_clear` finds it:
  the table of each line by its headers, the key of a `key = value` line), the line of that key in `text` is replaced by
  the original's line, byte for byte; when `original` holds no such line, the result is `switch_clear(text, feature)` (the
  key absent again, its table header with it when no key is left);
- an `empty` switch: the entries the original has under the switch path (the first segment after the path in its table
  headers) are kept; every table under the path whose entry the original does not have is removed, each with one blank
  line before its header; when the original has none, the result is `switch_clear(text, feature)`; `None` when nothing is
  removed;
- an `absent` switch: `None`; `None` too when the text holds no line of a key the original holds.

So the value restored is the file's own (`piso` in the two failing files), and a key the original did not hold is cleared
as ADR 0956 D4 cleared it. This reading of "switch_clear restores" (a new function beside `switch_clear`, rather than a
changed signature that would break the unedited test file) is taken on the maintainer's standing instruction of
2026-11-11 (take the recommendation). The brief's task 2 says "no library change"; its decision names this change in
`features.rs` and the item's gap needs it, so the only library change is this function, in no flow-solver file, taken on
the same instruction.

**D2. The round trip in the lead's form.** For each TOML case file of the inventory that parses as a flow case and each of
the 16 group features: off in the original, `switch_set` with the on value of ADR 0956 G4 (the switch's `on`, or `true`,
or the first allowed value other than off; an `empty` switch an entry `f1109_probe` with `diffusivity = 0.001`); on in
the original with a switch off at a value held in the file, `switch_set` with the off value; then the middle text must
parse and have the feature in the other state (the toggle comparison, made before the off edit); then
`switch_restore(middle, original, feature)`; the last text must equal the original byte for byte. Any other case (on in
the original by an `empty` switch, or by a value the file does not hold) is not applicable, as in ADR 0956. The test
counts the restores of a held key and the clears of an absent key, so each mutated line below is shown to be reached.

**D3. Tests.** A new file `crates/rcfd-api/tests/feature_registry_f1109_restore.rs` (header `ADR 0960`, `F-1109`) holds
G4r and N1r; the helpers it needs from `feature_registry_f1109.rs` (the inventory, the flow-case reader, the on value,
the settings of a text, the `ra_energy` seed and the seed comparison of one condition) are copied, since a test file
cannot import another's and including it as a module would run G1 to G3a twice. N1r holds ADR 0956's six controls: (a)
`ra_energy` with its kind turned to `conflicts`, G2's comparison disagrees on both its seeds; (b) a `conditions` entry
naming the feature `turbulance`, a parse error naming it; (c) an entry of kind `needs`, a parse error naming the kind; (d)
a duplicate id, a parse error naming it; (e) the round trip given an on edit that changes nothing, reported as not
toggled (the comparison now comes before the off edit); (f) given an off edit that leaves the added line, reported as not
byte-equal. ADR 0956's `g4_on_and_off_returns_the_case_text_known_miss` and `n1_wrong_inputs_are_refused_known_miss` stay
ignored and unedited.

## Checks

The registered run, once each, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-api --release --test feature_registry_f1109 -- --test-threads=1 --nocapture` (G1, G2, G3a; the two
   known-miss records stay ignored);
2. `cargo test -p rcfd-api --release --test feature_registry_f1109_restore -- --test-threads=1 --nocapture` (G4r, N1r);
3. `cargo test -p rcfd-api --release --test feature_registry_f1108 -- --test-threads=1` (DE1);
4. `cargo test -p rcfd-api --release --lib` (DE2);
5. `cargo test -p rcfd-api --release --test case_hashes_w48u --test w48v_case_hashes --test case_schema_page` (G3b, DE3);
6. `cargo test -p rcfd-api --release --test baseline_hashes` (B1).

| Id | Clause | Check (test, file and line at 475d98d0; model it runs on) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| G1 | c1 | the 16 group features with a switch, attachments and `checked_by` (all but `energy`), exactly the 118 condition ids of ADR 0956 D2 each with `enforced_by`, 0 schema and reference problems (`g1_group_entries_and_conditions`, `feature_registry_f1109.rs` line 1002, assertion line 1046; the built-in registry) | 16 features, 118 conditions, 0 problems | ADR 0956 G1: the acceptance (c1) | 16, 118, 0 | 1 | code verification |
| G2 | c2 | two seeds per condition, the registry's rule against the enforcing function (`g2_registry_fires_exactly_where_the_check_refuses`, line 1050, assertion line 1066; 236 seeded flow cases) | 236 of 236 seeds agree, at least 2 per condition | ADR 0956 G2: the acceptance (c2) | 236 of 236 | 1 | code verification |
| G3a | c3 | each group feature at its default by `is_on` in the inventory's flow case files (`g3_features_at_their_default_in_the_inventory`, line 1127, assertion line 1147; 25 flow case files) | at least 1 file for each of the 16 features | ADR 0956 G3a: the acceptance (c3) | 16 of 16 | 1 | unchanged default output |
| G3b | c3, c5 | `case_hashes_w48u` and `w48v_case_hashes`, unedited (run 5) | pass | ADR 0956 G3b: the acceptance (c3, c5); rule 3 | pass | 1 | unchanged default output |
| G4r | c4 | the round trip of D2 with `switch_set` and `switch_restore` on every TOML flow case file of the inventory and every group feature (new `g4_on_and_off_restores_the_case_text`, `feature_registry_f1109_restore.rs`; 25 TOML flow case files) | 0 failures, at least 1 round trip per feature | ADR 0956 G4: the acceptance (c4) | 0 failures, 400 round trips | 1 | code verification |
| N1r | c1, c2, c4 | the six controls (a) to (f) of D3 (new `n1_wrong_inputs_are_refused`, same file; the built-in registry edited, the `ra_energy` seeds, a 4 by 4 cavity text) | 6 of 6 refused as stated | ADR 0956 N1: rule 16 | 6 of 6 | 1 | code verification |
| DE1 | c1, c5 | `feature_registry_f1108` unedited: A1, A2, A3b, A4, A5, N1 pass (A3 its ignored record) (run 3) | 6 passed, 0 failed | ADR 0956 DE1: ADR 0955's limits | 6 passed | 1 | code verification |
| DE2 | c5 | `rcfd-api --lib` (run 4) | 0 failed | ADR 0956 DE2: rule 7 | 0 failed (160 passed) | 1 | unchanged default output |
| DE3 | c5 | `case_schema_page` unedited (run 5) | pass | ADR 0956 DE3: rule 3 | pass | 1 | unchanged default output |
| B1 | c5 | `baseline_hashes` unedited (run 6) | pass | ADR 0956 B1: rule 3; the acceptance (c5); the tolerance table, row "Bit-identity of default output" | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. Every limit is exact, so the margins are 1.

Beside these, by rule 7: before the registered run `python scripts/fmt_check.py rcfd-api` and
`cargo clippy -p rcfd-api --all-targets -- -D warnings`; after it `cargo test -p rcfd-cli --release --test docs_site`,
`git apply --check` of the three committed patches of `feature_registry_f1108`, `feature_registry_f1109` and
`feature_registry_f1109_restore`, `python scripts/roadmap_proposals.py check --start 1140
docs/roadmap/proposals/0960-F-1109.json` and `python scripts/process_report.py --check`. Each is made once.

**Defaults (rule 3).** No golden, schema, CLI help, tools list, case hash table, data file or `baseline_hashes.rs` is
touched; no additive golden edit is needed. No solver file is changed. The one edited existing file is `features.rs`
(lines appended after 873, none changed); nothing outside the tests calls the text edits, so no case, mesh or call
changes. G3b, DE2, DE3 and B1 check it.

## Negative controls and mutations (rule 16)

N1r holds the negative controls. Mutations, each run once on a `git archive` copy of the code commit in the scratch folder
made a git repository of its own, with `--target-dir target/mutation`, `git diff --stat` checked before each (one file
changed), runs 1 and 2 (the two F-1109 test files) made for each; the copy is deleted after the runs:

| Id | Mutation (file, line at 475d98d0) | Expected to be caught by |
|---|---|---|
| M1 | the data file: `ra_energy` requires `energy.enabled` equal to `false` instead of `true` (`feature_registry.json` line 83), applied as the committed patch `feature_registry_f1109.mutation.patch` | G2 (both `ra_energy` seeds) |
| M2 | `merge_conditions` appends nothing: `f.requires.push(cond)` and `f.conflicts.push(cond)` to `drop(cond)` (`features.rs` lines 254, 255) | G1, G2 |
| M3 | `switch_clear` returns the text unchanged: `Some(text.to_string())` returned at the start of its body (`features.rs` line 820) | G4r (every clear of an absent key) |
| M4 | `switch_set` writes the given value as a string of its JSON text: `toml_set(text, path, value)` to `toml_set(text, path, &Value::String(value.to_string()))` (`features.rs` line 801) | G4r, N1r (f) |
| M5 | the data file: `pc_solids` counts with `ge 0` instead of `gt 0` (`feature_registry.json` line 34) | G2 (its holding seed) |
| M6 | `switch_restore` returns the text unchanged (the new function) | G4r |
| M7 | `switch_restore` never finds the original's line of a held key, so it clears it (the new function) | G4r (every restore of a held key) |

M3 is committed as `crates/rcfd-api/tests/feature_registry_f1109_restore.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-api --release --test feature_registry_f1109_restore -- g4_on_and_off_restores_the_case_text`,
a test that exists and runs (not ignored); M1's committed patch stays as ADR 0956 left it. So mutations of the data file,
the merge and both text edits are each caught by a test that runs in the tip.

## Decision rule

Done for F-1109 if every clause holds in its registered run with no amendment (G1, G2, G3a, G3b, G4r, N1r, DE1 to DE3 and
B1 all met), the defaults are bit-identical (G3b, DE2, DE3, B1, no golden or table touched) and each mutation M1 to M7 is
caught by a registered check that runs; partial otherwise. A mutation that does not compile is not a run and makes the
item partial.

## Not covered

Everything ADR 0956 lists under "Not covered" (per-patch refusals, refusals that need the mesh or a loaded file,
`physics.rho` and `physics.cp` at or below 0, refusals while a feature is off, run-time refusals, JSON case files in the
round trip, per-region turbulence, the rheology switch's coverage of a shift on a newtonian model). A restore of an
`empty` switch whose original entries were removed from the text (the restore removes added entries; it does not add
removed ones), which no round trip of D2 makes.

## Open questions for the maintainer

None. ADR 0956's questions 1 and 2 are answered; no question of scope arose in writing this.

## Addendum 1: results (2026-11-30)

Commits: registration 425f2092; `switch_restore` and the new test file cedc03b2; the committed mutation patch and this
addendum with the proposal file in the commit after. Each registered run was made once, on cedc03b2, in the worktree,
with `CARGO_TARGET_DIR` the scratch folder's `target` and `CARGO_BUILD_JOBS=8`.

Before the run, by rule 7: `python scripts/fmt_check.py rcfd-api` found formatting differences in the two new pieces of
code only (the test file and the appended function); they were formatted with `rustfmt` before the code commit and the
check then passed (exit 0). `cargo clippy -p rcfd-api --all-targets -- -D warnings`: clean (exit 0).

| Id | Limit | Measured | Met |
|---|---|---|---|
| G1 | 16 features, 118 conditions, 0 problems | 16, 118, 0 | met |
| G2 | 236 of 236 seeds agree | 236 of 236 over 118 conditions | met |
| G3a | at least 1 file for each of 16 features | 16 of 16 (25 flow case files) | met |
| G3b | pass | `case_hashes_w48u` 1 passed; `w48v_case_hashes` 0 passed, its one test ignored before this work; 0 failed | met |
| G4r | 0 failures, at least 1 round trip per feature | 25 TOML flow case files, 400 round trips byte-equal (33 with the key held, restored; 367 with the key absent, cleared), 0 not applicable, 0 failures; 25 round trips for each of the 16 features, `compressible_density_based` among them | met |
| N1r | 6 of 6 refused as stated | 6 of 6: (a) both `ra_energy` seeds differ; (b), (c), (d) parse errors naming `turbulance`, `needs`, `duplicate id tu_energy`; (e) "not toggled"; (f) "not byte-equal" | met |
| DE1 | 6 passed, 0 failed | 6 passed, 0 failed (A3 its ignored record) | met |
| DE2 | 0 failed | 160 passed, 0 failed (4 ignored before this work) | met |
| DE3 | pass | `case_schema_page` 2 passed | met |
| B1 | pass | `baseline_hashes` 3 passed, 0 failed (1 ignored before this work) | met |

Run 1 also showed ADR 0956's two known-miss records ignored, as they were left.

**Mutations**, on a `git archive` copy of cedc03b2 made a git repository of its own, `--target-dir target/mutation`,
runs 1 and 2 made for each; `git diff --stat` showed one file changed before each (M1 and M5 the data file, the others
`features.rs`), each compiled, the copy was clean after each and was deleted after the runs. G4r's counts show each text
edit's mutated line reached: 367 round trips go through `switch_clear` (M3 failed all 367), 33 through the restore of a
held line (M7 failed all 33), all 400 through `switch_set` and `switch_restore`.

| Id | Caught by |
|---|---|
| M1 | G2 (234 of 236) and N1r (5 of 6: control (a) no longer differs) |
| M2 | G1 (0 conditions, 119 problems) and G2 (0 of 236) |
| M3 | G4r (367 failures) |
| M4 | G4r (350 failures) and N1r (5 of 6: control (f) stops at the middle text) |
| M5 | G2 (235 of 236) |
| M6 | G4r (400 failures) |
| M7 | G4r (33 failures) |

Seven of seven caught, each by a test that runs in the tip; M1 by N1r besides the expected G2. M3 is committed as
`crates/rcfd-api/tests/feature_registry_f1109_restore.mutation.patch` (its `# expect-fail:` line names
`g4_on_and_off_restores_the_case_text`, which runs). `git apply --check` passes for it and for the patches of
`feature_registry_f1108` and `feature_registry_f1109`.

**Deviations.** None from the registered checks, limits or runs. No test, data file, golden or table was edited; ADR
0956's known-miss records stay ignored and unedited.

**Not run.** Nothing registered was left out.

**Size (actual):** done; 0; 0; 0; 150000.

**Decision by the registered rule: done.** Every clause holds in its registered run with no amendment (G1, G2, G3a, G3b,
G4r, N1r, DE1 to DE3, B1 all met), the defaults are bit-identical (G3b, DE2, DE3, B1; no golden or table touched) and
M1 to M7 were each caught by a registered check that runs.

### Open questions for the maintainer

None.

### For the lead: roadmap entries

> Status of F-1109: done.

> ADR 0960, 2026-11-30, done: switch_restore puts back the original line of a switch key (or clears a key the file did not hold), and ADR 0956's checks ran again with the round trip and its controls in that form: 400 of 400 on-and-off round trips byte-equal on 25 TOML flow case files (the compressible switch over piso among them), 6 of 6 negative controls, 236 of 236 seeds, hash tables and baseline_hashes unchanged, 7 of 7 mutations caught by tests that run.

## Answers of the maintainer (2026-11-30), written by the lead

No open questions. The two choices recorded in D1 (switch_restore beside switch_clear; the library change the brief asked for in its decision despite its line "no library change", the lead's error) are accepted. Merged at 258a7295; F-1109 recorded done.
