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
| U1 | the script tests, as in [ADR 1321](1321-f1245-registration-lowercase-item-names-of-any-length.md) | no test fails that passes at the base | rule 7 | 0 new | exact | unchanged default output |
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
