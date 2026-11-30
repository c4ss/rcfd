# ADR 0923: F-1014 registration: ADR 0922's checks run again with `activation` and `temperature` read from the raw file outside `intermediate_schema()`

Status: **REGISTERED 2026-11-30, written before any code of F-1014 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1014-arrhenius-creep-key.md` ([the brief](briefs/f1014-arrhenius-creep-key.md)) with the lead's message
of 2026-11-30 after ADR 0922, and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version
6. Branch `f1014-arrhenius-creep-key`, at fcbdf39f (ADR 0922 with its Addendum 1). Scratch folder
`E:/projects/cfd/w49i-work/f1014-arrhenius-creep-key-scratch`. It is a further registration of F-1014 under rule 13; its
parent is [ADR 0922](0922-f1014-registration-arrhenius-creep-case-key.md).

## Why

ADR 0922 added `creep_materials.<name>.activation` and `time_stepping.temperature` as fields of
`intermediate_schema()`. That changed the second S0 digest of `crates/rcfd-api/tests/solid_case_nonlinear_default_bits_f973.rs`,
and the lead does not merge a re-record of that golden without the maintainer's word. F-1016
(ADR 0920, branch `f1016-split-campbell-key`) avoided the same
change by reading its key `rotating.campbell` from the raw file and taking it out of the tables before the schema sees
them (`without_campbell`, called in `parse_toml_in` after `split_intermediate`). The lead asked for the same here.

ADR 0922's open question 1 is answered (a) on the maintainer's standing instruction of 2026-11-26 (go with the recommended
option always), with this condition: the key is `activation` on `[creep_materials.<name>]` and `temperature` on
`[time_stepping]`, read outside the schema.

## What was read

ADR 0922 in full (it is this work's own text); the lead's message; the diff of `f1016-split-campbell-key` against
`origin/main` in `crates/rcfd-api/src/solid_case.rs` (`without_campbell`, its call in `parse_toml_in`, `split_campbell`,
`campbell_errors`); in `solid_case.rs` at fcbdf39f `parse_toml_in` (lines 713 to 780), the two schema fields of ADR 0922
D1 (lines 4796 to 4843), `rate_materials` (lines 5100 to 5170), `part2_errors` (lines 5172 to 5262) and
`time_stepping_setup` (lines 5425 to 5450).

## Design

D1' (replaces ADR 0922 D1): the two schema fields are removed, so `intermediate_schema()` is that of 024216e7 again. A new
function `without_creep_temperature` returns the taken-out tables without `activation` of every `[creep_materials.<name>]`
and without `time_stepping.temperature`; a file without those keys is returned as it is. It is called in `parse_toml_in`
on the taken-out tables before `collect_errors`, two lines below where F-1016 calls `without_campbell` (an unchanged line
between the two, so the two edits merge). The two keys are then read only from the raw file, by a method `raw_number`
(the number at a dotted path of the raw file, `None` where the path is absent or not a number).

D2 to D4 of ADR 0922 are kept, with the value read by `raw_number` in place of `f64_at` of the schema tree: D2 builds
`Material::creep_arrhenius` with `raw_number(".activation")`, a value that is not a number (`inf` and `nan` reach the
reader as no number) given as NaN, which the library refuses with the key `"activation"`, routed to the path
`creep_materials.<name>.activation`; D3 (i) unchanged; D3 (ii) checks `raw_number("time_stepping.temperature")`, not a
number taken as NaN, positive and finite; D4 passes it to `TimeSteppingOptions::temperature`. The message of a refusal of
`inf` or `nan` changes (it was the schema's "expected number"); the registered limits name the path only.

The page section of ADR 0922 in `docs/solid-case-file.md` stays as written (it documents the keys, not the schema).

## Checks

ADR 0922's rows, limits, sources, estimates and kinds unchanged (its table, section "Checks"), with row D3 replaced:

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| D3' | c4 | RUN2: `s0_schemas_unchanged` of `solid_case_nonlinear_default_bits_f973.rs`: both digests equal to the recorded `[0xa82e677d48228c0a, 0xa2522fa6b9efe42a]` | both equal; the test passes | rule 3; ADR 0867 S0; the lead's condition | equal | 1 | unchanged default output |

The rows kept: K0, K1, K1m, K2, N1, R0, R1, R2, R3, D1, D2, D4, D5, by ADR 0922's test file
`crates/rcfd-api/tests/solid_case_arrhenius_creep_f1014.rs`, unchanged, and the commands RUN1 to RUN4 of ADR 0922, each
run once on the changed code. RUN2 now has no expected failure: any failure is a miss. Beside them, by rule 7, as in ADR
0922: `python scripts/fmt_check.py rcfd-api`, clippy before RUN1, `docs_site`, `roadmap_proposals.py check` on
`docs/roadmap/proposals/0923-F-1014.json`, `process_report.py --check`.

## Mutations

ADR 0922's MU1 to MU5, on the same sites in the changed code, with the same catching checks, and one more on D1':

| Id | Mutation | Must be caught by |
|---|---|---|
| MU1 (committed) | D2: the activation not read (the creep arm always `Material::creep`) | K0 or K1 |
| MU2 | D4: the temperature not passed | K1 |
| MU3 | D2: the routing to `.activation` removed | R1 |
| MU4 | D3 (i) removed | R2 |
| MU5 | D3 (ii) removed | R3 |
| MU6 | D1': `time_stepping.temperature` not taken out of the tables (the schema then refuses it as unknown) | R0 or K1 |

The committed patch `crates/rcfd-api/tests/solid_case_arrhenius_creep_f1014.mutation.patch` is made again with `git diff`
against the changed code (the same one-line change of MU1, the same first line
`# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test solid_case_arrhenius_creep_f1014 k0_k1_the_file_reproduces_the_library_run_of_a1e`).
The procedure is ADR 0922's: one `git archive` copy of the branch head after the patch commit, `target/mutation`, MU0
first, `git diff --stat` before each mutant, a mutant that does not compile reported, each run once, MU1 by its patch and
expect-fail command; every committed `*.mutation.patch` checked with `git apply --check`.

## Size

Size (agent): done; 0; 1; 0; 30000

(Expected done: the reading changes, the values and code paths do not. One heavy run, `baseline_hashes`. No question.)

## Decision rule

- **done** for F-1014: every row (K0 to D5 of ADR 0922 with D3') holds in its single registered run with no amendment,
  both S0 digests are equal, and each of MU1 to MU6 is caught by a check it must be caught by.
- **partial**: otherwise, with the test file built and the default bits unchanged.
- **todo**: the test file does not build or a default bit (D1, D2, D3', D4, D5) changes.

## What is not covered

As ADR 0922. The keys are not in `intermediate_schema()`, so a tool that lists the file's keys from that schema does not
list them; the page lists them.
