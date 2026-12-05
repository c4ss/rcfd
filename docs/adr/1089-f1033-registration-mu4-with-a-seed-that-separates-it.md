# ADR 1089: F-1033 registration: ADR 1083's mutation MU4 with a seed that separates it

Status: **REGISTERED 2026-12-05, written before any change under this record and before any run of its checks.** Before
this text nothing of this record was written in the repository and nothing of it was compiled or run. The one candidate
seed was run with `rcfd validate` from the scratch target's release build of a256ead4d, ADR 1083's code commit, whose
code is the code at the base below. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. A follow-up of a miss under rule 13. It
adds no acceptance clause and makes no change to the rule file, the code or any limit. It answers the brief
`docs/adr/briefs/f1033-rotor-plausibility-rules.md` ([the brief](briefs/f1033-rotor-plausibility-rules.md)), with the
lead's instruction of 2026-12-05 for this record. It follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6, and continues
[ADR 1083](1083-f1033-registration-rotor-plausibility-rules.md). Branch `f1033-rotor-plausibility-rules`, fixed base
fdaf9a50cad7c527a122427fdc05b2ebf5966a4f (fdaf9a50c, ADR 1083's results commit; never `origin/main`). Scratch folder,
`CARGO_TARGET_DIR`, `CARGO_BUILD_JOBS=8` and `TMP`/`TEMP` as ADR 1083.

The lead's instruction (2026-12-05) is taken on the maintainer's standing instruction of 2026-11-26 (go with the
recommended option always). F-1033 is partial under ADR 1083, and its question 1 stays (a). Under rule 13 this record
adds one seed to ADR 1083's new test, which is not on main: a rate written with a unit that falls in RP103's firing range
only when the unit is read. It names one catcher for MU4. It runs R1 to R6, E1 to E3, `--lib`, `baseline_hashes` and N1
once, and MU4 once.

Size (agent): done; 0; 0; 0; 40000

## What was read

AGENTS.md, the rules (version 6) and the brief, read in full earlier in this work and not summarised since. ADR 1083 in
full, its Addendum 1 included. `crates/rcfd-api/src/rotor_rules.rs` as committed in a256ead4d (`rotor`, the facts
`omega_plain`, `tip_rad` and `tip_rpm`). `crates/rcfd-api/rules/rotor_rules.json` (RP103). The test file
`crates/rcfd-mcp/tests/rotor_rules_f1033.rs` and seed T2. The scratch log `mutations1083.log`. No published source is
needed.

## The miss carried in

ADR 1083's MU4 sets `"omega_plain": raw_omega.is_some()` in place of `is_some_and(Value::is_number)`. Under MU4, a rate
written with its unit counts as a plain number. ADR 1083 expected T2 (`"3000 rpm"`) to fire under MU4. But T2 resolves
to 314.159 rad/s, which on R = 0.1 m gives 31.42 m/s read as rad/s and 3.290 m/s read as rpm. RP103 fires only for
`tip_rpm` in [5, 102] m/s and `tip_rad` above 102 m/s (ADR 1083 D4). T2 lies outside that range whatever `omega_plain`
is, so it cannot separate the mutation.

## The new seed

T4 is T2 with `angular_velocity = "3000 rad/s"`. It is the new file `crates/rcfd-mcp/tests/rotor_rules_f1033/t4.toml`,
whose first comment line names this ADR. It was run with `rcfd validate` before this registration, which gave
"cases/t4.toml: ok", exit 0. So the unit string reads.

Expected values from the rule, before the run. The resolved omega is 3000 rad/s and R is 0.1 m (the zone `rotor` of
rotor_stator_360, ADR 1083 "Arithmetic beforehand"):

- `tip_rad` = 3000 x 0.1 = 300 m/s.
- `tip_rpm` = 3000 x 0.1047198 x 0.1 = 31.42 m/s.

Both lie in the firing range. The file writes the rate with its unit, so `omega_plain` is false.

- Correct code: T4 gives **no RP103**.
- Under MU4: `omega_plain` is true, so T4 gives **RP103 at `sources.spin.angular_velocity`**.

T2 gives no RP103 both with and without MU4.

## Checks

A new test function, `r3b_a_rate_written_with_its_unit_is_not_read_as_rpm`, is added to
`crates/rcfd-mcp/tests/rotor_rules_f1033.rs`. `t4` joins the list of seeds the shared run calls. No other function of
the file changes. R1 to R6 read only their named seeds, so T4 changes none of their results.

| Id | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1 to R6 | ADR 1083's rows R1 to R6, the same tests and limits: `cargo test -p rcfd-mcp --release --test rotor_rules_f1033 -- --test-threads=1 --nocapture` | as ADR 1083 | the acceptance of F-1033 (clauses c2 to c7 of ADR 1083) | as ADR 1083 | 1 | code verification |
| R3b | T4 gives no RP103 (correct code); T1 fires RP103 as a warning at `sources.spin.angular_velocity` in the same run (`r3b_a_rate_written_with_its_unit_is_not_read_as_rpm`) | T4 0 RP103; T1 1 of 1 | the acceptance (c4); ADR 1083 D4 | 0; 1 of 1 | 1 | code verification |
| E1 | `cargo test -p rcfd-mcp --release --test validate_case_corrected_f1032 -- --test-threads=1` | 0 failed | rule 2; rule 7 | 0 failed | 1 | unchanged default output |
| E2 | `cargo test -p rcfd-mcp --release --test validate_case_f1032 -- --test-threads=1` | 0 failed; 4 ignored | rule 2; rule 7 | 0 failed | 1 | unchanged default output |
| E3 | `cargo test -p rcfd-mcp --release --test golden_every_tool_f1001` | 0 failed | rule 3 | 0 failed | 1 | unchanged default output |
| DE | `cargo test --release --lib -p rcfd-api -p rcfd-mcp` | 0 failed | rule 3; rule 7 | 0 failed | 1 | unchanged default output |
| B1 | `cargo test -p rcfd-api --release --test baseline_hashes` | 0 failed | rule 3 | 0 failed | 1 | unchanged default output |
| N1 | at the head H: `git diff --name-only fdaf9a50c H` names only the owned files below; `git diff fdaf9a50c H -- crates/rcfd-api` is empty; `git diff fdaf9a50c H -- crates/rcfd-mcp/tests/rotor_rules_f1033.rs` adds lines and removes none but the one line of the seed list | as stated | rule 2; rule 3; the lead's instruction | as stated | 1 | unchanged default output |

**Owned files, and no other:**
- this ADR;
- `crates/rcfd-mcp/tests/rotor_rules_f1033.rs` (the seed list and the new function);
- `crates/rcfd-mcp/tests/rotor_rules_f1033/t4.toml` (new);
- `docs/roadmap/proposals/1089-F-1033.json`.

**The registered run**, each command once, on the change commit C, after `python scripts/fmt_check.py rcfd-mcp` and
`cargo clippy -p rcfd-api -p rcfd-mcp --all-targets -- -D warnings`:

1. `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`, then the test file (R1 to R6, R3b).
2. DE, E1, E2, E3, B1.
3. MU4.
4. After the results commit: N1; `cargo test -p rcfd-cli --release --test docs_site`;
   `python scripts/roadmap_proposals.py check --start 1162 docs/roadmap/proposals/1089-F-1033.json`;
   `python scripts/process_report.py --check`; `git apply --check` of every committed `*.mutation.patch`.

## Mutation

MU4, as ADR 1083 defines it, runs once on a fresh `git archive` copy of C in the scratch folder (`copy1089/MU4`), with
`--target-dir target/mutation`. The original text is guarded as found once and the mutated text as present. It is
compiled first (`--no-run`), then R3b alone runs.

| Id | Mutation | Caught by |
|---|---|---|
| MU4 | `"omega_plain": raw_omega.is_some()` in place of `is_some_and(Value::is_number)` | R3b (T4 fires) |

MU1 to MU3 and MU5 to MU8 are not run again. The change adds a seed and a test function and touches neither the code
those mutations change nor the seeds their catchers (R1, R2, R3, R4, R5) read. ADR 1083's committed patch (MU7) is
unchanged.

## Decision rule

Done for F-1033 if every check of this record (R1 to R6, R3b, E1 to E3, DE, B1, N1) is met in its registered run with no
amendment of this ADR, and MU4 is caught by R3b, so that with ADR 1083's results each of MU1 to MU8 is caught by its
named catcher. Partial otherwise. A mutation that does not compile, or a run not made, is not a run.

## Not covered

As ADR 1083.

## Addendum 1: results (2026-12-05)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Nothing above this addendum is changed. Commits, in order: d33c2b911 this
registration, alone; ef913c22f the seed T4 and the test function R3b (pure additions to the test file: T4 copied and
called in the shared run, and the new function; no existing line changed); then the results commit (this addendum and the
proposal file). Before ef913c22f: `python scripts/fmt_check.py rcfd-mcp` clean and
`cargo clippy -p rcfd-api -p rcfd-mcp --all-targets -- -D warnings` clean. Steps 1 and 2 ran on ef913c22f after
`cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`, each command once (logs `r1089-*.log`, `r1089.out` and
`mutation1089.log` in the scratch folder).

| Id | Limit | Measured | Met |
|---|---|---|---|
| R1 to R6 | as ADR 1083 | R1 2 of 2, 0 of 3; R2 3 of 3, 0 of 2; R3 1 of 1, 0 of 3; R4 2 of 2 at their path, 0 of 1; R5 1 of 1, 0 of 1; R6 13 cases, 0 RP errors | met |
| R3b | T4 0 RP103; T1 1 of 1 | T4 0 RP103; T1 fires at `sources.spin.angular_velocity` | met |
| E1 | 0 failed | 11 passed, 0 failed | met |
| E2 | 0 failed; 4 ignored | 6 passed, 0 failed, 4 ignored | met |
| E3 | 0 failed | 1 passed, 0 failed | met |
| DE | 0 failed | `rcfd-api` lib 161 passed, 5 ignored; `rcfd-mcp` lib 18 passed, 1 ignored | met |
| B1 | 0 failed | 3 passed, 0 failed, 1 ignored | met |

N1, `docs_site`, the proposal check, `process_report --check` and the patch check run on the results commit, as step 4
registers; their output is in the report to the lead.

MU4, once, on a fresh `git archive` copy of ef913c22f (`copy1089/MU4`) with `--target-dir target/mutation`: the original
text found once and the mutated text present; compiled (`--no-run`, exit 0); R3b alone: T4 gives RP103 (1), T1 fires,
R3b missed, exit 101: **caught by R3b**. With ADR 1083's results, each of MU1 to MU8 is caught by its named catcher (MU4
by R3b of this record). MU1 to MU3 and MU5 to MU8 were not run again, as registered.

Deviations: none. Not run: nothing registered was left out.

Size (actual): done; 0; 0; 0; 45000.

Decision by the registered rule: **done** for F-1033. Every check of this record was met in its registered run with no
amendment, and MU4 was caught by R3b, so with ADR 1083 every mutation MU1 to MU8 is caught by its named catcher.

### Open questions for the maintainer

None. ADR 1083's question 1 stays (a), as the lead's message of 2026-12-05 says.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1089, 2026-12-05, done: under rule 13 ADR 1083's missed mutation MU4 is caught: seed T4 ("3000 rad/s", 300 and 31.4 m/s, in RP103's range only if the written unit is ignored) gives no RP103 and fires under MU4 (check R3b); R1 to R6 met again, validate_case tests, lib tests and baseline_hashes 0 failed, no library change; with ADR 1083 8 of 8 mutations caught.
