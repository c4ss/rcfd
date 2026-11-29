# ADR 0870: F-973 registration: a check that tells the two Newton tolerances of `[nonlinear]` apart (the mutation MU2 of ADR 0867 again)

Status: **REGISTERED 2026-11-29, written before any code of F-973 under this ADR and before any run of its checks.** Before this
text no test code of this registration was written, compiled or run. One observation was made on the unchanged code, as the
brief asks (O1 below): the residuals and energies of the Newton iterates of the model chosen, printed by a scratch program
outside the repository. No check of this registration was run. Results go in the addenda at the end; nothing above them is
changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f973-newton-tolerances-caught.md` ([the brief](briefs/f973-newton-tolerances-caught.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f973-newton-tolerances-caught`, at
the brief's commit aeacc003 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f973-newton-tolerances-caught-scratch`. A further registration under F-973 by rule 13: it adds no
acceptance clause and remedies the one miss of [ADR 0867](0867-f973-registration-solid-case-nonlinear-static-analysis.md),
on the lead's answer to its question 3, option (b).

## The item and the miss

The acceptance of F-973 is unchanged (ADR 0867, "The item"). ADR 0867 met every registered check, but its mutation MU2 (in
`crates/rcfd-api/src/solid_case.rs`, `residual_tolerance` and `energy_tolerance` swapped where the file's `[nonlinear]` is read
into `NewtonOptions`) was not caught: on FB1 (`residual_tolerance = 1e-9`, `energy_tolerance = 1e-12`) Newton's method
converges quadratically and the swapped pair stops at the same iterate. F-973 is partial for that alone. This registration
adds one test that catches MU2 and changes nothing else.

## What was read

AGENTS.md; the rules (version 6); the brief; ADR 0867 in full (D1 to D4, the checks, amendment 1, addendum 1 with the
diagnosis of MU2, the answers); `crates/rcfd-api/tests/solid_case_nonlinear_f973.rs` in full (the case texts, the library side,
`compare`, `bit_row`) and its committed patch; the lines of `crates/rcfd-api/src/solid_case.rs` that read the two tolerances
(2559 to 2563, 2641, 2642, 2671, 2780, 2781, 2874); `crates/rcfd-api/tests/solid_cases_si/nonlinear_block8.toml`;
`crates/rcfd-fem/src/nonlinear.rs` lines 1186 to 1270 (`NewtonOptions`, `NewtonOptions::new`) and 1900 to 2165 (the iteration
of an attempt: the acceptance test and the record of the energies); [the tolerance table](../process/tolerances.md);
`docs/roadmap/proposals/0867-F-973.json` (the form); the checks of the registrations in `scripts/process_report.py` (section r).

### Finding 1: the two stopping tests

An attempt is accepted at iterate `k >= 1` when **both** hold (`nonlinear.rs` line 1994):

- the residual test `residuals[k] <= residual_tolerance`, `residuals[k]` the relative residual of iterate `k`;
- the energy test `energies[k-1] <= energy_tolerance * energies[0]`, the energy of the last correction relative to the first.

So `iterations` of an increment (the length of `energies`) is the first such `k`. At `k = 1` the energy ratio is exactly 1, so an
`energy_tolerance` of 1 makes the energy test pass at every iterate and leaves the residual test alone; a `residual_tolerance`
of 1 does the same for the energy test wherever the residual is below 1. The swap of the two tolerances matters only where the
iterate at which the residual test passes differs from the one at which the energy test passes for the same tolerance. With
quadratic convergence the energy ratio at iterate `k` is about the square of the residual at `k - 1`, so the two tests line up
near the stopping iterate of tight tolerances (ADR 0867's case), and they part where the residual has fallen and the energy
ratio has not yet: at the first corrections.

### O1: the observation on the unchanged code (brief, task 1)

The model: FB1 of ADR 0867 unchanged (neo-Hookean `mu = 1e6`, `kappa = 3e6`, density 1100; Hex8 full, `lengths = [2.0, 0.1,
0.1]`, `divisions = [20, 2, 2]`; `root_x` on `xmin`, the pins `root_n0` and `root_n1` at `z = 0.05`; traction `[0, 0, -100]` on
`xmax`; 4 steps, the envelope factor), read through `SolidCase::parse_toml_in`, `build` and `run_nonlinear` at aeacc003 by a
scratch crate (`observe/` in the scratch folder, log `observe1.log` to `observe3.log`). With `residual_tolerance = 1e-11`,
`energy_tolerance = 1e-24` (log `observe2.log`, both below every value seen, to see each sequence to its end), the first
increment:

| `k` | `residuals[k]` | `energies[k-1] / energies[0]` |
|---|---|---|
| 1 | 9.842e-1 | 1 |
| 2 | 1.253e-3 | 3.048e-1 |
| 3 | 2.792e-10 | 1.489e-8 |
| 4 | 6.313e-13 | 2.602e-19 |
| 5 | 6.070e-13 | 4.571e-27 |

and the other three alike (at `k = 2` the residual 6.3e-4, 4.2e-4, 3.1e-4 and the energy ratio 0.30 in each; the residual
stops falling at about 6e-13, the rounding floor). So for the tolerance `1e-2`, **the residual test passes first at `k = 2` and
the energy test first at `k = 3`**, in every increment; near the floor the two cannot be parted (a `residual_tolerance` below
about 1e-12 is never met: `observe1.log`, "not converged in 40 iterations").

The tolerances chosen: **`residual_tolerance = 1e-2`, `energy_tolerance = 1.0`**. As read, the energy test passes at `k = 1`
and the residual test at `k = 2`: each increment stops at `k = 2`. Swapped (`1.0`, `1e-2`), the residual test passes at `k = 1`
(every residual from `k = 1` on is below 1) and the energy test at `k = 3`: each increment stops at `k = 3`. Run on the
unchanged code (`observe3.log`): as read, 4 increments of 2 iterations, **8** in all, residual at the stop 1.253e-3, 6.259e-4,
4.161e-4, 3.106e-4; swapped, 4 increments of 3, **12** in all, energy ratio at the stop 1.489e-8, 2.576e-8, 5.553e-8,
1.036e-7. The margins of the stopping decisions: the residual at `k = 2` is 8 to 32 times below `1e-2`; the energy ratio at
`k = 2` (0.30) is 30 times above `1e-2`; at `k = 3` it is at least 1e5 times below it. These tolerances are loose on purpose:
the check verifies that each key reaches the test it names, not the accuracy of the solution.

## Design

No library or reader code changes. One new test file and one new case file:

- `crates/rcfd-api/tests/solid_cases_si/nonlinear_tolerances.toml`: the model of O1 with `[nonlinear] steps = 4`,
  `residual_tolerance = 1e-2`, `energy_tolerance = 1.0`, `factor = "envelope"`. (The brief names `tests/solid_cases_si/`;
  the folder is `crates/rcfd-api/tests/solid_cases_si/`, where ADR 0867's case files are.)
- `crates/rcfd-api/tests/solid_case_newton_tolerances_f973.rs`, one test `nt_tolerances_told_apart`: the file read from disk
  (`SolidCase::parse_toml_in`, `build`, `run_nonlinear`), the library model built as FB1's in ADR 0867 D4 (the same `hex_box`,
  node sets by the same boxes in node order, the constraints and the load in ascending order of their names) and solved by
  `rcfd_fem::nonlinear::solve(&model, &[], &[], &options)` with `NewtonOptions::new(4).factor(DirectFactor::Envelope)` and the
  two tolerances, once as read and once swapped. The comparison is that of ADR 0867 (`compare`): the largest `|u_file -
  u_lib|` over the largest `|u_lib|` and the count of components whose bits differ, the same for the reactions, the increments
  (`step`, `halvings`, bit-equal `load_factor`, `residuals`, `energies`) and the report's `increments`. The test prints every
  row with its number and fails at its end if a row missed.
- The committed mutation (rule 16): `crates/rcfd-api/tests/solid_case_newton_tolerances_f973.mutation.patch`, MU2 of ADR 0867:
  lines 2780 and 2781 of `solid_case.rs` read each tolerance from the other's key. First line `# expect-fail: cargo test
  --release -p rcfd-api --target-dir target/mutation --test solid_case_newton_tolerances_f973`.
- This ADR and `docs/roadmap/proposals/0870-F-973.json`.

## Checks

The registered run: `cargo test -p rcfd-api --release --test solid_case_newton_tolerances_f973 -- --nocapture`, once.

| # | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| NT0 | the case file parses and builds with no diagnostic; the report's `solver.residual_tolerance` is 1e-2 and `solver.energy_tolerance` 1.0, bit for bit | as stated | ADR 0867 D1 (the keys map to the fields of `NewtonOptions`) and D2 (the report echoes them) | as stated | 1 | code verification |
| NT1 | the file run against the library run with the tolerances as read: displacements, reactions, increments, report increments; full load | `<= 1e-12`; differing bits recorded (expected 0); increments equal | the brief (limit 1e-12, expected identical); tolerance table, "same discrete problem by two routes" (`<= 1e-12` where only rounding separates them) | 0; 8 iterations in 4 increments (O1) | unbounded | code verification |
| NT2 | the library run with the two tolerances swapped against the file run: the total count of iterations differs, and the count of displacement components whose bits differ is above 0 | counts differ; `> 0` | the brief ("a different count when the two are swapped"); tolerance table, negative controls | 12 against 8 (O1); most components | 1 | code verification (negative control) |
| MU2 | the mutation MU2 of ADR 0867 (committed patch) makes the registered test fail | fails | the brief; rule 16 | NT0, NT1 and NT2 miss | 1 | code verification |
| E1 | ADR 0867's tests, unedited: `cargo test -p rcfd-api --release --test solid_case_nonlinear_f973` (its four tests; `h_block16_heavy` stays ignored as ADR 0867 registered it) and `--test solid_case_nonlinear_default_bits_f973`; `cargo test -p rcfd-api --release --lib` | all pass | the brief (every existing test passes unedited); rule 3 | pass | 1 | unchanged default output |
| FM1 | `cargo fmt -p rcfd-api --check` (or `rustfmt --check` of the new file on os error 206); `cargo clippy -p rcfd-api --all-targets -- -D warnings` | clean | rule 7 | clean | 1 | code verification |
| MP | every committed `*.mutation.patch` of the repository applies (`git apply --check`) | all | the lead's note at the launch | all | 1 | code verification |
| DOC | `cargo test -p rcfd-cli --release --test docs_site` (the links of this ADR); `python scripts/roadmap_proposals.py check` on the proposal file; `python scripts/process_report.py --check` | pass; only a generated file not current may fail | rules 7 and 9; the brief | pass | 1 | code verification |

No row is of kind validation: the item claims no agreement with a measured case.

### Negative controls and mutations

NT2 is the negative control of NT1: the comparison sees the swap. MU2 is run once on a scratch copy of the tree (`git archive`
of the branch head, the patch applied, its own target folder), the new test file run once; the committed patch is also checked
to apply. No other mutation: the reader is not changed, and ADR 0867's mutations MU1 and MU3 to MU8 were caught.

## Size

Size (agent): done; 0; 0; 0; 140000

(Expected done: O1 shows the two tests stop at different iterates on this model. No further registration; no heavy run (the
new test runs in about a second); no question for the maintainer.)

## Decision rule

- **done** for F-973: NT0, NT1 and NT2 met on the code, MU2 caught, E1 passes (every existing test unedited), FM1, MP and DOC
  clean.
- **partial**: otherwise, a miss recorded by rule 2 as a `*_known_miss` record with its limit, or MU2 not caught.
- **todo**: the test could not be built without a change of library or reader code (the brief: stop at the registration).

## What is not covered

- Tight tolerances near the rounding floor: there the two tests cannot be parted on a quadratically convergent model (finding
  1, O1), and no other model is tried.
- The other keys of `[nonlinear]` (ADR 0867's mutations cover them) and everything ADR 0867 lists as not covered.

## Open questions for the maintainer

None of scope arose: the model and tolerances are within the brief.

## Addendum 1: results (2026-11-29)

Commits: the registration e1859a3b; the test and its case file f893134f; the committed mutation patch and the rustfmt of the
new test (whitespace only, after the registered run) 23733be0; this addendum and the proposal after them. Registered run: the
new test once at f893134f (`run.log`); E1 `e1.log`; MU2 on a scratch copy (`tree`, `git archive` of f893134f with
the patch applied by `patch -p1`, target `tree/target/mutation`, log `MU2.log`); clippy `clippy.log`; the observation O1
`observe1.log` to `observe3.log`. Logs in the scratch folder. Run in release (clippy in its dev profile), Claude Opus 5.5.

### Measured

| # | Limit | Measured | Met |
|---|---|---|---|
| NT0 | as stated | accepted with no diagnostic; the report's `residual_tolerance` 0.01, `energy_tolerance` 1.0, bit for bit | met |
| NT1 | `<= 1e-12`; bits recorded; increments equal | displacement 0, reactions 0; 0 of 567 displacement and 0 reaction components differ; iterations per increment 2, 2, 2, 2 from the file and from the library, the increments and the report's `increments` equal; full load | met |
| NT2 | counts differ; `> 0` | 8 iterations (2, 2, 2, 2) from the file against 12 (3, 3, 3, 3) from the library with the two swapped; 555 of 567 displacement components differ | met |
| MU2 | fails | fails (exit 101): NT0 (the report echoes 1.0 and 0.01), NT1 (displacement 6.58e-5, reactions 4.94e-5, 3 iterations per increment against 2) and NT2 (12 against 12, 0 of 567 differ) missed | met |
| E1 | all pass | `solid_case_nonlinear_f973` 4 passed (1 ignored, `h_block16_heavy`, as registered by ADR 0867); `solid_case_nonlinear_default_bits_f973` 2 passed; `--lib` 160 passed (4 ignored); unedited | met |
| FM1 | clean | `cargo fmt -p rcfd-api --check` cannot start (os error 206); `rustfmt --check` of the new file: clean after the rustfmt commit (the registered run's file had two calls wrapped differently); clippy `-D warnings`: clean | met |
| MP | all | 121 patches, the new one among them: all apply (`git apply --check`) | met |
| DOC | pass; only a generated file not current may fail | docs_site 2 passed (before the registration's commit and after this addendum, see the report); `roadmap_proposals.py check` of `0870-F-973.json`: "F-973: partial -> done; gap removed"; `process_report.py --check`: only `docs/adr/index.md` not current (the lead's) | met |

O1 predicted the counts (8 and 12, 2 and 3 per increment) and the run gave them.

### Deviations

- The new test file was formatted by rustfmt after the registered run (two calls joined onto one line each); no token changed.
- The mutation was applied to the scratch copy with `patch -p1`, because the patch was not yet committed in the archive
  copied; the committed patch applies with `git apply --check` (MP).
- The brief names the folder `tests/solid_cases_si/`; the case file is in `crates/rcfd-api/tests/solid_cases_si/`, beside ADR
  0867's.

### Not run, not done

The whole workspace suite and whole-crate integration runs (rule 7: the lead's); `baseline_hashes` (no shared solver file
touched); ADR 0867's heavy `h_block16_heavy` (no code it runs changed). No source file, golden or digest constant changed.

### Size

Size (agent): done; 0; 0; 0; about 150000

### Decision

**done** for F-973 by the registered rule: NT0, NT1 and NT2 met, MU2 caught, E1 passes with every existing test unedited, FM1,
MP and DOC clean. With ADR 0867 every registered check of F-973 is met and each of its mutations is caught.

## Open questions for the maintainer (from the results)

None.

## For the lead: roadmap entries

> F-973 status done.

> ADR 0870, 2026-11-29, done: a further registration under F-973 catches the swap of the two Newton tolerances that ADR 0867 missed; on FB1's cantilever with residual_tolerance = 1e-2 and energy_tolerance = 1.0 the file run equals the library run in bits (0 of 567 components differ, 2 iterations in each of 4 increments), the swapped pair takes 12 iterations instead of 8, and the mutation MU2 fails the test; every existing test passes unedited.

The same entries are in `docs/roadmap/proposals/0870-F-973.json`.
