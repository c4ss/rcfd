# ADR 1378: F-1216 registration: rcfd_py gives check, the reports and monitors of a run, and the settings by attribute

Status: **REGISTERED 2026-12-23, written before any code of F-1216 and before any run of its checks.** Results go in addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, for the brief
[f1216-rcfd-py](briefs/f1216-rcfd-py.md), by [the rules](../process/agent-rules.md), version 7. Branch `f1216-rcfd-py`, base
ee62a9bc5 (B). Scratch folder `E:/projects/cfd/w49i-work/f1216-scratch` (S).

Size (agent): done; 0; 0; 0; 180000

## The acceptance (F-1216, `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run. rcfd_py gives check diagnostics equal to `rcfd check --json` for the case files of example-projects/quick-start/cases, the report values and monitors of a run equal bit for bit to the CLI's monitors.json of the same case, and attribute access to every settings section of the schema whose values equal Case.get of the same dotted path for those cases.

Clauses: (a1) check; (a2) report values and monitors; (a3) attribute access to every section, with the values of `Case.get`. The lead adds: (g1) the
mirror is made from the schema, so that a new key needs no edit; (g2) how a key that is no Python name is reached; (g3) a test that fails when the mirror lacks a key of the schema.

## What was read and tried before this text

The files of the brief; `cmd_check`, `print_settings` and `cmd_schema` of `rcfd-cli`; `check_only`, `drive` and `write_results` of `runctl.rs`; `Simulation::run` and
`step_report_values` of `sim.rs`; `Case` of `case.rs`; the four case files. No code was written and nothing was built. An `rcfd` that an earlier item had left in its scratch folder (built from 8f7187579 or
near it) was used to look at the reference side only:

- The schema has 117 sections, 28 collections of named objects and 1051 keys (1052 at B), no list of objects, no command and no collection of plain values. One name is a Python keyword: `restart.from`.
- `rcfd check --json` gives **no diagnostic and no rule for any of the four cases**. The acceptance's comparison alone would hold for a binding that always answers "nothing", so row A2 adds faulty cases.
- The four cases run in 0.4 to 1.1 s each and give 4 or 6 finite series of 121 to 339 samples.

## Design

**D1. One class for every section.** `case.settings` is an object of the class `Settings`, which holds the case and a dotted path, and nothing of the schema. An attribute is looked up at the moment it is read:
`Case::get` of the path plus the name. An object (a section, or a collection of named objects) gives a `Settings` one level down; anything else is the value. The names of a section
(`list(section)`, `dir(section)`) are `SettingsTree::children`, the schema's own fields, or the entries of a collection. So the source names no key, and a key added to the schema is there with the next build.

**D2. Typed.** The values have the type of the schema: `number` is a `float` (also when the file says `1`, because the tree coerces it), `integer` an `int`, `boolean` a `bool`, `string` a `str`, `array` a `list`.
They cross as JSON text, which `serde_json` and Python's `json` round-trip exactly, as `Case.set` does already (ADR 1171 D2).
Assigning validates by the schema: `case.settings.physics.nu = 0.02` is `case.set("physics.nu", 0.02)`, with its `ValueError`.
There is no class per section and no `.pyi` file: an editor completes the names of a live object, a static type checker sees nothing. A generated stub file would be a second copy that goes stale.

**D3. A name that is no Python name** (g2) is reached by item: `case.settings.restart["from"]`, `case.settings.boundaries["inlet-1"]`; `getattr(section, "from")` works too. The item may be a dotted path,
`case.settings["restart.from"]`. The names of the user's own objects may hold a hyphen or begin with a digit, so this is needed for more than the one keyword. `Settings` has no public method, so no key is hidden by one.

**D4. Errors.** An unknown name raises `AttributeError` (so `hasattr` works), an unknown item `KeyError`; both give the message of `Case::get`. A new named object is made by setting a key in it, as `Case.set` does:
`case.settings["boundaries.inlet-1.velocity"] = "fixed"`. A `Settings` is a view: it shows later changes of its case.

**D5. `case.get(path)`** gives the value at a dotted path, a section as a `dict`.

**D6. `rcfd_py.check(case)`** takes a `Case` or the path of a case file and gives the dictionary that `rcfd check --json` prints: `ok`, `exit_code`, `diagnostics`, `rules`, `mesh`. A file that does not load gives its
diagnostics and exit code 3 there, and raises nothing. It is one function and not a method, because a faulty file never becomes a `Case`. The CLI builds the five members in `cmd_check`, not in the library; the binding
does it again in five lines, and row A compares them. The CLI is not changed.

**D7. `sim.monitors()`** is the document of `monitors.json` as a dictionary (`MonitorStore::to_json`). **`sim.reports()`** is `{name: value}` of the last step from `step_report_values`, which reads the same series and evaluates nothing; a report whose evaluation failed at that step is left out.

**D8. The workflow.** `python-wheel.yml` gains two steps, the new test and its committed mutation, and their logs in the summary. Triggers, permissions, actions and package pins stay. No new dependency, so the lock file stays.

Changed files: `python/rcfd-py/src/lib.rs`, a new test and patch beside `test_cavity.py`, the workflow, `docs/python.md`, this ADR, its brief and its proposal. Nothing under `crates/`.

## Checks (rule 14)

The test T is `python/rcfd-py/tests/test_beyond_run.py` (standard `unittest`; without `RCFD_BIN` it fails, it is never skipped). The reference is the release `rcfd` of the same commit, another process, except where a row says otherwise.
"Equal" is: the same types, names and lengths, and every float with the same 64 bits. The four cases are those of `example-projects/quick-start/cases`.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | a1 | `check(path)` and `check(Case.load(path))` of the four cases against `rcfd check <path> --json`, all five members | equal, 4 of 4 | the acceptance (a1) | equal | exact | code verification |
| A2 | a1 | the same for five faulty cases made from them: an unknown key; a report on a patch the mesh does not have; a boundary of another name (two diagnostics); cells of aspect ratio over 1000 (a rule's warning); a file that is not there. The CLI's own answer must hold a diagnostic or a rule in each | equal, 5 of 5; none empty | the acceptance (a1); the finding above | equal | exact | code verification |
| B1 | a2 | `sim.monitors()` after `sim.run()` against the `monitors.json` of `rcfd run` of the same case | equal, 4 of 4 | the acceptance (a2) | equal | exact | code verification |
| B2 | a2 | `sim.reports()` against the last ordinate of the series of that name in the same `monitors.json`; the names are the `[reports.*]` tables of the case file | equal, 4 of 4; no value is 0 | the acceptance (a2) | equal | exact | code verification |
| C1 | a3 | for the four cases, every path of the schema that `rcfd schema` prints and the case holds, reached attribute by attribute, against `case.get` of the path and against `rcfd run <path> --print-settings`: sections give a `Settings` with the schema's names, keys the value and its type (D2) | equal, every path; the printed tree leaves out only keys that hold their default | the acceptance (a3) | equal | exact | code verification |
| C2 | a3, g3 | on a case with one entry named `p` in every collection: the paths found by walking the mirror alone (`list`, then attribute) against those of the schema that `rcfd schema` prints, `p` for the entry's name; and each value against `case.get` with its type | the two sets equal; every value equal | the acceptance (a3: "every settings section of the schema"); the lead's words (g3) | equal, 1052 keys | exact | code verification |
| C3 | g2 | every name of the schema that is a keyword or no identifier, and entries named `inlet-1` and `2nd`: read and set by item, by dotted item and by `getattr` | all; at least `restart.from` is found | the lead's words (g2); D3 | 1 name | exact | code verification |
| C4 | D2, D4 | assigning `physics.nu`, then `rcfd run --print-settings --set` of the same value; a value of the wrong type; an unknown name by attribute, `hasattr`, item and assignment | equal; `ValueError`; `AttributeError`, `False`, `KeyError`, `ValueError`; the case unchanged by a refused one | D2, D4 | as stated | exact | code verification |
| S1 | g1 | string literals of `src/lib.rs` that are a name in the schema of `rcfd schema` | none | the lead's words (g1) | none | exact | code verification |
| W | - | the rows W1 to W3, C1, C2 and M1 of [ADR 1324](1324-f1215-registration-ci-job-for-the-python-wheel.md) in the same run | as registered there | ADR 1324 | hold | exact | unchanged default output |
| M | g3 | the committed mutation (MU1) in the same run | T fails in C2's test | rule 16 | caught | exact | code verification |
| D1 | - | `git diff --stat B..HEAD` | the files of the design; nothing under `crates/`, no lock file, no existing test | rule 3 | as stated | exact | unchanged default output |

**Controls inside T**, by the same comparison as the rows: B1, one value moved to the next float is reported; C2, a schema with one key more reports exactly that key as missing from the mirror, and a mirror with one key more reports exactly
that one; C1, `1` is not equal to `1.0`; S1, the search applied to a line with `"physics"` finds it.

**The registered run** is one dispatched run of `python-wheel.yml` at the commit that holds code, test and patch; every row of T, W and M holds on Windows and on Linux. The branch must be on GitHub for it, which is the lead's step.
Before it, after the build word and in S only: `cargo check` and clippy of the crate with `-D warnings`, 2 jobs; a compile error is mended before the run, and that is not a run. T is not run here before the hosted run.
Beside it: `cargo fmt --check` of the crate's manifest or rustfmt of the file, `docs_site`, `test_wheel_lock_f1277.py`, every `*.mutation.patch` and the two record patches by `git apply --check`, the proposal check, `process_report.py --check`.

## Mutations

Each once against T. MU1 is committed as `python/rcfd-py/tests/test_beyond_run.mutation-record.patch` (the name that the push script does not run, ADR 1171 amendment 2) and runs hosted; the others run here
after the hosted run, on a `git archive` copy in S with a virtual environment there.

| Id | Mutation in `src/lib.rs` | Caught by |
|---|---|---|
| MU1 (committed) | one key of the schema is left out of a section's names | C2 |
| MU2 | a value read by attribute has its number rounded to single precision | C1 |
| MU3 | `check` gives an empty list of rules | A2 |
| MU4 | `check` gives no line of a diagnostic | A2 |
| MU5 | `monitors` gives the document of all samples but the first (`to_json_filtered` with `since` 1) | B1 |
| MU6 | an absent name gives `None` in place of an error | C4 |

## Existing tests

None needs an edit. `test_cavity.py` uses only calls that stay.

## Decision rule

All rows met: `done` is proposed. A missed row stays recorded with its cause, and the item is proposed as `partial`. A defective set-up is corrected by an amendment committed before the corrected run.

## Not covered

- Static type stubs and a class per section (D2). Deleting a named object; adding one without a key.
- `Simulation(case)` does not apply `[restart]`, as before (the CLI does it in `rcfd run`); D7's equality is for cases without it.
- A monitor sample that is not finite is `null` in `monitors.json` and `None` here.
- The other options of `rcfd check` (`--inputs`, `--facts`, `--refine`, `--set`).

## Open questions

None for the maintainer. For the lead: D2 reads "typed" as values typed and checked by the schema, not as static types, because the acceptance asks for attribute access; if stubs are wanted, they are an item of their own.

## Amendment 1 (2026-12-23, before any compilation and any run): S1 reads the mirror's part of the source

S1 forbids every string literal of `src/lib.rs` that is a name in the schema. `mesh` is one, and it is also a member of the document of `check` (D6), where it names no setting. So S1 reads the text from `struct Settings` to
the function `check`, which is the whole mirror, without its comments; the limit stays: none. Its control stays, and it must also find the two marks and at least one literal between them, so that a moved function cannot make the row empty.

## Amendment 2 (2026-12-23, after the registered run and the first run of MU2 to MU6): the scratch copy takes `apps/`

The registered run passed before this text (addendum 1). In the first run of MU2 to MU6 the `git archive` copy held `python/`, `crates/`, `example-projects/`, `cases/`, `docs/` and the root manifests, but not `apps/`, whose style sheets
`rcfd-workspace` builds in by `include_str!`. So the copy's `rcfd` did not compile (exit 101), each test stopped in `setUpModule`, and 0 tests ran: five commands that failed and no mutation caught. That is a defective set-up and is counted as no catch.

Corrected: the copy is the whole tree of 8ee5a6216, the script stops when `rcfd` does not build, and T runs first on the unmutated copy, where its 9 tests must pass. MU2 to MU6 then run once more, unchanged. No check, limit or mutation is changed.

## Addendum 1 (2026-12-23): results

The registered run is [51222564437](https://github.com/c4ss/rcfd/actions/runs/51222564437), started by `workflow_dispatch` at 8ee5a6216 on the branch `gate/f1216-rcfd-py`, which was deleted afterwards. It is the first and only
run of T hosted, and the first run of the binding at all. Before it `cargo check` and clippy with `-D warnings` were clean at the first attempt. Both jobs are green.

| Id | Limit | Windows | Linux | Met |
|---|---|---|---|---|
| A1 | equal, 4 of 4 | 4 of 4 | 4 of 4 | yes |
| A2 | equal, 5 of 5; none empty | 5 of 5: exit 3, 3, 3, 0, 3; 1, 1, 2, 0 and 1 diagnostics, one rule (SV103) | the same, with the system's own words for the missing file | yes |
| B1 | equal, 4 of 4 | 4 of 4: 4, 4, 6 and 6 series of 121, 158, 339 and 278 samples | the same | yes |
| B2 | equal, 4 of 4; no value is 0 | 4 of 4: `lid_drag` -0.004911 and -0.001609; `nu_hot` 1.11879 and 2.25718 with `q_hot` | the same | yes |
| C1 | equal, every path | 87 sections, 26 collections and 856 keys in each cavity; 91, 26 and 1015 in each heated cavity | the same | yes |
| C2 | the sets equal; every value equal | 1052 keys, 144 sections and collections; none missing, none extra | the same | yes |
| C3 | all; `restart.from` found | `restart.from` alone; `inlet-1` and `2nd` read and set | the same | yes |
| C4 | as stated | as stated | as stated | yes |
| S1 | none | none of 843 names; the mirror's one literal is the path's format | the same | yes |
| W | as ADR 1324 | W1 to W3 hold, C1 bit for bit, C2 0.00316, M1 caught | the same | yes |
| M | C2's test fails | `missing ['physics.thermal_expansion']` | the same | yes |
| D1 | the design's files | `git diff --stat ee62a9bc5..HEAD`: the workflow, this ADR, its brief and proposal, `docs/python.md`, `src/lib.rs`, the test and its patch; nothing under `crates/`, no lock file, no existing test | - | yes |

In C1 the printed tree leaves out 121 or 122 keys of each case; each holds its default.

**Mutations** (MU1 hosted; the others here, in the corrected copy of amendment 2, where the unmutated copy passed 9 of 9 first):

| Id | Caught by | First difference |
|---|---|---|
| MU1 | C2; also C1 and S1 | the key by its name |
| MU2 | C1; also C2 and C4 | `electric_current`: -1.0000000150474662e+30 and -1e+30 |
| MU3 | A2, `long_cells` | rules: lengths 0 and 1 |
| MU4 | A2, `unknown_key` | line: none and 9 |
| MU5 | B1, 4 of 4 | lengths 120 and 121 |
| MU6 | C4 | `AttributeError` not raised |

6 of 6 are caught by the rows named before the run. MU3 and MU4 pass A1: with the four cases of the acceptance alone, a binding that loses every rule and every line number would have passed.

**"Typed"** (the lead's answer of this day to the open question): the values have the type of the schema and an assignment is checked by the schema. There are no `.pyi` stubs, so a static type checker sees nothing.
Stubs are possible as an item of their own; none is proposed here.

**Beside it**: rustfmt clean; `test_wheel_lock_f1277.py` passes; every `*.mutation.patch` and both record patches apply, the two in the order of the workflow; `docs_site` 2 of 2 (in S, on the pages of this branch); the proposal check passes; `process_report.py --check` names only the index of the ADRs, which the lead makes again.

**Deviations.** (1) Before the build word the test's own code was tried in S against a stand-in for the binding written in Python, with an older `rcfd`; it showed no fault of the test and says nothing about the binding.
(2) The new methods stood first between `field` and `cell_centres`, where the patch of `test_cavity.py` has its context, so that it no longer applied; they were moved before the test was committed with its patch. (3) The first run of MU2 to MU6 tested nothing (amendment 2).

**Not run**: `ci.yml` and the full gate, since nothing they build changed; Python other than 3.14.11.

Actual size: done; 0 further registrations; 1 heavy run here (the release `rcfd` for the mutations); 0 questions for the maintainer; the bytes read were not measured.

**Decision by the rule: done.** Every row is met and every mutation is caught. Amendment 1 narrowed S1 before any compilation; amendment 2 corrects the copy of the mutations. `apply_proposals.py check` refuses `done` for an ADR with an amendment, so the lead decides it.

### For the lead: roadmap entries

Proposed status: done.

> ADR 1378, 2026-12-23, done: rcfd_py gives check (what rcfd check --json prints), the monitors and reports of a run, Case.get, and every section of the settings by attribute. The mirror is one class that asks the schema when a name is read, so a new key needs no edit; a name that is no Python name is an item, case.settings.restart["from"]. In the dispatched run 51222564437 of python-wheel.yml, on Windows and Linux, all equal the rcfd of the same commit bit for bit: check for the four quick-start cases, which give no diagnostic, and for five faulty ones; the monitors.json of the four cases; all 1052 keys of the schema. 6 of 6 mutations caught, among them a schema key missing from the mirror. Values are typed and checked by the schema; there are no .pyi stubs.
