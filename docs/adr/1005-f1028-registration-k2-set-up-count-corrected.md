# ADR 1005: F-1028 registration: K2'' run once with its set-up count corrected to 16 insertions in 7 files

Status: **REGISTERED 2026-12-05, written before any code of F-1028 under this registration and before any run of its
checks.** Before this text nothing of this registration was written or run; the branch was at f2449b188 and `df -h /e`
gave 478 GB free on E:. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the lead's answer of
2026-12-05 to open question 1 of [ADR 1001](1001-f1028-registration-adr-0949-checks-run-again-unamended.md) (option (a),
taken on the maintainer's standing instruction of 2026-11-26, go with the recommended option always), within the brief
`docs/adr/briefs/f1028-node-sets-unamended.md` ([the brief](briefs/f1028-node-sets-unamended.md)), and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1028-node-sets-unamended`,
at f2449b188. Scratch folder `E:/projects/cfd/w49i-work/f1028-node-sets-unamended-scratch`, `CARGO_TARGET_DIR` its
`target`, `CARGO_BUILD_JOBS=8`. A further registration of F-1028 under rule 13; parents ADR 1001 and
[ADR 0949](0949-f1028-registration-solid-node-sets-by-cylinder-radius-band-and-surface.md).

Size (agent): done; 0; 0; 0; 40000

## Checks

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K2c | c1, c5 | K2'' of ADR 1001 in full, comparison and set-up, with the set-up count 16: `k2c_box_by_default_without_line_numbers` of the new file `crates/rcfd-api/tests/solid_node_set_box_default_count_f1028.rs` (header `ADR 1005`, `F-1028`) | 9 of 9 files equal in (a), (b) and (c); set-up 16 insertions in 7 files, `by = "box"` read in every inserted set | the acceptance (c1, "default, today's selection"; c5); the tolerance table, row "Bit-identity of default output" (exact); the count from the files (4 in `box_exact_bounds`, 2 in each of six files: 4 + 6 x 2 = 16) | 9 of 9; 16 in 7 | 1 | unchanged default output |
| N1 | c5, c7 | `git diff --stat f2449b188 <head>` after the proposal commit names only this ADR, the new test file and `docs/roadmap/proposals/1005-F-1028.json` | none else | rule 2; rule 3; rule 9 | none else | 1 | unchanged default output |

K2c is K2'' of ADR 1001 word for word: for each of the nine files of `crates/rcfd-api/tests/solid_cases/` in name order,
the text O and the text W with one line `by = "box"` after each line that starts with `[node_sets.`; `shift(L)` is `L`
plus the number of those header lines of O before line `L`; (a) the node sets of the two built models equal by name and
members and not empty; (b) equal reports (JSON, `outputs` removed), or equal lists of diagnostic `(path, message)`; (c)
each diagnostic line of W equal to `shift` of O's at the same place. No line number of any source file enters the check.
The test's code is that of ADR 1001's test with the count 14 replaced by 16 and the names changed; nothing else.

ADR 1001's other rows are cited with their measured values and are not run again: K1', B1, B2, G1, S1, S2, E1, P1, A1,
G2, DE and BH met (ADR 1001 addendum 1), N1 of ADR 1001 met (its addendum 2); its mutations 8 of 8 caught. The library is
unchanged since 8424be61. The record `k2b_box_by_default_without_line_numbers_known_miss` stays ignored and unedited.

**The registered run**, each once, on the commit that adds the new test file:

0. `python scripts/fmt_check.py rcfd-api` and `cargo clippy -p rcfd-api --all-targets -- -D warnings`;
1. `cargo test -p rcfd-api --release --test solid_node_set_box_default_count_f1028 -- --nocapture` (K2c);
2. after the proposal commit: N1; `cargo test -p rcfd-cli --release --test docs_site`; `python
   scripts/roadmap_proposals.py check --start 1144 docs/roadmap/proposals/1005-F-1028.json`; `python
   scripts/process_report.py --check`.

## Negative controls and mutations (rule 16)

K2c's set-up conditions are the negative control. ADR 1001's M8 (in `build` of `crates/rcfd-api/src/solid_case.rs`,
`if str_at(v, "by") != "box" {` becomes `if self.given(&format!("node_sets.{name}.by")) {`), once, on a `git archive`
copy of the commit that adds the new test file, made a git repository with `git diff --stat` shown (one file, one line),
`--target-dir target/mutation`, running `cargo test -p rcfd-api --release --target-dir target/mutation --test
solid_node_set_box_default_count_f1028 -- --nocapture`. Reach: the 16 sets of W, which then take the selector path.
Catcher: K2c's comparison. The committed patch of F-1028 (ADR 0949's M2) is on main; none is added.

## Decision rule

Done for F-1028 if K2c is met in its one registered run with no amendment and ADR 1001's other rows stand (met as cited
above, the library unchanged), and M8 is caught by K2c; partial otherwise. A miss is recorded with its cause and not run
again.

## Not covered

As ADR 0949 and ADR 1001.

## Addendum 1: results (2026-12-05)

Commits: registration 1e085574a; the K2c test 383f51ab9; this addendum with the proposal file; addendum 2 after it. Each
run once, `CARGO_TARGET_DIR` the scratch folder's `target`, `CARGO_BUILD_JOBS=8`. Step 0: `python scripts/fmt_check.py
rcfd-api` clean (330 target files); `cargo clippy -p rcfd-api --all-targets -- -D warnings` clean.

| Id | Limit | Measured | Met |
|---|---|---|---|
| K2c | 9 of 9 equal in (a), (b), (c); set-up 16 in 7, `by` read in every inserted set | 9 of 9 equal; 16 insertions in 7 files, `by = "box"` read in every inserted set; `cantilever_tet10_amg` refused with equal path and message at line 46 in O and 48 in W (`shift(46) = 48`), the other eight equal reports and node sets | met |

ADR 1001's other rows stand as cited (the library unchanged since 8424be61: `git diff --stat 8424be61 383f51ab9 --
crates/rcfd-api/src` is empty, as N1 of ADR 1001 and of this ADR show).

**Mutation.** M8 on a `git archive` copy of 383f51ab9, `git diff --stat` one file, one line, `--target-dir
target/mutation`: K2c failed, comparison 2 of 9 equal (set-up met). Caught by K2c.

**Deviations.** None. **Not run.** Nothing registered was left out; step 2 is in addendum 2.

**Size (actual):** done; 0; 0; 0; 40000.

**Decision by the registered rule: done.** K2c met in its one registered run with no amendment, ADR 1001's other rows
stand, and M8 was caught by K2c.

### For the lead: roadmap entries

> Status of F-1028: done.

> ADR 1005, 2026-12-05, done: K2'' of ADR 1001 run once with its set-up count corrected to 16 insertions in 7 files: by = "box" gives the same node sets, reports and diagnostics (path, message, shifted line) as no by in 9 of 9 solid case files, without any source line number; ADR 1001's other rows stand and the mutation aimed at it was caught.

## Addendum 2: N1 and the checks after the proposal commit (2026-12-05)

Each once, on 53a85b2c1 (addendum 1 and the proposal file).

| Check | Limit | Measured | Met |
|---|---|---|---|
| N1 | only this ADR, the new test file and the proposal file | `git diff --stat f2449b188 HEAD`: those three files, 259 insertions | met |
| `cargo test -p rcfd-cli --release --test docs_site` | pass | 2 passed | met |
| `python scripts/roadmap_proposals.py check --start 1144 docs/roadmap/proposals/1005-F-1028.json` | pass | "F-1028: partial -> done; gap removed; note + 344 characters" | met |
| `python scripts/process_report.py --check` | only a generated file not current | 1 failure: `docs/adr/index.md` not current (the lead's, rule 9) | met |

This addendum changes nothing above it; F-1028 is done by addendum 1.
