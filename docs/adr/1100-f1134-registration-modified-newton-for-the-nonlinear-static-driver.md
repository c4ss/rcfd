# ADR 1100: F-1134 registration: modified Newton for the nonlinear static driver, opt-in

Status: **REGISTERED 2026-12-16, written before any code of F-1134 and before any run of its checks.** Before this text
nothing of the work was written, compiled or run: the files and sources under "What was read" were read and nothing else
was done. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
[`docs/adr/briefs/f1134-modified-newton-structural.md`](briefs/f1134-modified-newton-structural.md) and follows
[`docs/process/agent-rules.md`](../process/agent-rules.md), version 6. Branch `f1134-modified-newton-structural`, base
2b3dff120f7bd3f5b51092c941a99e1c56836205 (the commit of the brief), worktree
`E:/projects/cfd/rcfd/.claude/worktrees/f1134-modified-newton-structural`, scratch folder
`E:/projects/cfd/w49i-work/f1134-modified-newton-structural-scratch`, every cargo target directory in that folder.

## The item

F-1134, "Modified Newton for nonlinear structural solves, opt-in", a follow-up (F5) of ADR 0943. Its acceptance, read from
`docs/roadmap.json` with a script: "Every limit not stated here is registered in the ADR before the run. S4 of ADR 0943 at
most 0.6 of the head's 1-thread CPU time, displacements within 1e-8 relative of the default; the default stays
bit-identical." Its clauses:

- **a1** S4 of ADR 0943 with the opt-in at most 0.6 of the head's 1-thread CPU time;
- **a2** S4's displacements with the opt-in within 1e-8 relative of the default's;
- **a3** the default stays bit-identical;
- **a0** every other limit registered here before its run.

"The head" is read as the head of ADR 0943, whose default path is that of the base of this work: S4 is timed at the base
2b3dff120 (the default) and at the head of this work (the opt-in), back to back.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0943 (in full: S4 is
`crates/rcfd-api/tests/solid_cases_si/nonlinear_block16.toml`, run by `run_solid_case_any`; its measures: the example
`crates/rcfd-api/examples/speed_bench.rs` run by `scripts/speed_bench.py` five times per build at `RAYON_NUM_THREADS=1`,
the median of the process CPU time; its profile of S4 at one thread: the supernodal Cholesky 48.0 %, the element loops and
scatter 25.9 %, pool and kernel 12.8 %, allocation and copies 9.9 %; S4 1-thread CPU 52.797 s [52.641, 55.438] at its
head); the tolerance table `docs/process/tolerances.md` (its rows); the S4 case file and `nonlinear_block8.toml` (the same
punch block on 8^3); `crates/rcfd-fem/src/nonlinear.rs` lines 940 to 1475 (the force and tangent assembly,
`NewtonOptions` and its `check`, `LoadStep`), 1500 to 1520 (`Attempt`), 1840 to 2770 (`Problem::iterate`, the line search
and predictor options, `factor_solve`, `factor_solve_indefinite`, the retry, `negative_pivots`), 2855 to 2875 (`solve`)
and 2990 to 3040 (the commit of an increment); `crates/rcfd-fem/src/constraint.rs` lines 373 to 413 (`reduce`);
`crates/rcfd-fem/src/assemble.rs` lines 88 to 148 (`assemble_with`); `crates/rcfd-api/src/solid_case.rs` lines 2318 to
2385 (`run_solid_case_any`), 2979 to 3030 (`NonlinearSetup`), 3136 to 3200 (`nonlinear_setup`, `run_nonlinear`) and 3268 to
3295 (`write_nonlinear`); the example `speed_bench.rs` and the driver `scripts/speed_bench.py` (in full); the heads of the
existing tests `crates/rcfd-fem/tests/sa_newton_f618_default_bits.rs`, `sa_newton_f624_bits.rs`, `sa_newton_reuse_f624.rs`,
`sa_newton_supernodal_f618.rs` and `crates/rcfd-api/tests/solid_case_nonlinear_f973.rs` (lines 825 to 843, `h_block16_heavy`).

What the code does on S4 (`factor = "supernodal"`, `indefinite_tangent = true`, `formulation = "incompatible"`, 10 load
steps, `max_iterations` 20, both tolerances `1e-10`, no contribution, no load-factor control): every iterate `k` of an
attempt assembles the internal force, the tangent and the trial states (`force_and_tangent`), and every correction factors
the reduced tangent afresh by `factor_solve_indefinite` (the supernodal `L D L^T` with non-zero pivots and its own nested
dissection, not cached). An attempt is accepted at an iterate `k >= 1` with relative residual `r_k <= 1e-10` and the energy
of the last correction at most `1e-10` of the first.

Sources, read in this conversation (rule 4); neither is a vendor's:

- **[Bathe-L10]** K.-J. Bathe, MIT 2.092/2.093 Finite Element Analysis of Solids and Fluids I, Fall 2009, lecture 10,
  "Nonlinear Finite Element Analysis of Solids & Structures" (MIT OpenCourseWare, PDF `MIT2_092F09_lec10.pdf`, fetched
  2026-12-16, CC BY-NC-SA, cited only), page 3, eqs. (A), (B), (C): Newton-Raphson
  `K^(i-1) dU^(i) = R - F^(i-1)`, `U^(i) = U^(i-1) + dU^(i)`, started from the state at `t`; page 4: the modified
  Newton-Raphson method, "the K matrix was set up once in the beginning and kept constant during the iteration. Using this
  method, more iterations are needed but we perform fewer calculations per iteration. The K matrix can be 'somewhat
  wrong', but we must calculate F^(i-1) correctly in each iteration"; the stop when the displacement increments or the
  out-of-balance load become small.
- **[Felippa-23]** C. A. Felippa, Nonlinear Finite Element Methods (ASEN 6107 lecture notes, University of Colorado),
  printed chapter 23 "Newton Method: General Control and Variants" (file `NFEM.Ch26.pdf`, read from the Internet Archive
  copy `web.archive.org/web/2019id_/https://www.colorado.edu/engineering/CAS/courses.d/NFEM.d/NFEM.Ch26.d/NFEM.Ch26.pdf`,
  fetched 2026-12-16, cited only), section 23.5 "Chord and Modified Newton Methods", page 23-7 and 23-8: the chord
  iteration (23.17), (23.18) with a stiffness "maintained fixed for several or all iteration steps" while the residual
  changes at each iteration; "If K = K_n, which is the stiffness matrix at the start of the nth increment, which is kept
  fixed thereafter, the modified Newton method (MNM) method results"; the updating versions (UMNM), of which: "1. Periodic
  update: Recompute K every m >= 1 iterations. [...] m = 1 gives back the conventional Newton method. 2. Residual
  monitoring: If the residual norm `||r_k||` does not steadily decreases over a certain 'subperiod' m', K is recomputed.
  Typically m' = 3 or 4, which allows for 'residual spikes' common as K is reset. This strategy is best combined with the
  previous one by choosing m as a multiple of m'." Section 23.7, (23.22): MNM converges while the spectral radius
  `|1 - h mu|` stays below 1, and "MNM works quite well in problems when the structure experiences overall softening".

Arithmetic beforehand, from the profile of ADR 0943 and first principles (an estimate, not a result). Let a default
increment take `N` corrections: `N` factorisations and `N + 1` assemblies of force and tangent. Taking the profile's 48 %
as the factorisations and the remaining 52 % as the assemblies, with `N = 4`, one factorisation costs `F = 0.12` and one
assembly `A = 0.104` of the run. A force-only pass (no element tangent, no scatter into the matrix; the incompatible modes
are still condensed for the force) is put at `0.4 A`. With modified Newton an increment of `C` corrections and `f`
factorisations costs about `f F + f A + C (0.4 A)`. With a chord rate near 0.01 (`C = 5`, `f = 1`) the ratio to the default
is about 0.43; near 0.1 (`C = 8`, `f = 2`) about 0.77. The estimate used below is 0.6, the middle; a1's margin is 1.

## Design

Everything new is opt-in: one field of `rcfd_fem::nonlinear::NewtonOptions`; a run that does not set it takes the same
arithmetic in the same order as at the base.

**D1, the option.** `NewtonOptions::modified_newton: bool`, `false` in `NewtonOptions::new`, set by the builder
`NewtonOptions::modified_newton(on)`. It acts in every attempt of `Problem::iterate` without a load-factor control and
without a contribution (the attempts of `solve` on a plain model, as S4); an attempt with either factors every iteration as
now. `NewtonOptions::check` refuses it (key `"modified_newton"`) with `unsymmetric` (whose factor is not kept),
`line_search`, `predictor_damping` and `predictor_backtracking` (whose step lengths are defined on the Newton correction),
in the way ADR 0719 D1 refuses an option on a path that does not read it.

**D2, the rule of the factor** (fixed here from [Felippa-23] sec. 23.5, not from any run). In an attempt, let `j0` be the
iterate whose tangent was last factored and `r_0, r_1, ...` the attempt's relative residuals.

- At iterate 0 the tangent at the committed state (with the prescribed increment, as now) is factored: the MNM choice
  `K = K_n`, the stiffness at the start of the increment ([Felippa-23] sec. 23.5; [Bathe-L10] p. 4). Each attempt,
  including one after a halving, starts with its own factor.
- At an iterate `k >= 1` the kept factor solves the correction unless one of the two updates of the UMNM applies, in which
  case the tangent at iterate `k` is assembled and factored and `j0 = k`:
  - **periodic update**, `k - j0 >= m` with `m = 6`;
  - **residual monitoring**, `k - j0 >= m'` with `m' = 3` and the residuals `r_{k-m'}, ..., r_k` not strictly decreasing.

  `m' = 3` is the lower of the source's typical values ("typically m' = 3 or 4"); `m = 2 m' = 6` is the smallest multiple
  of `m'` above `m'` (the source: "choosing m as a multiple of m'"; `m = m'` would make the residual test never act alone).
  The constants are `MODIFIED_NEWTON_SUBPERIOD = 3` and `MODIFIED_NEWTON_PERIOD = 6` in `nonlinear.rs`.
- An iterate whose factor is kept assembles the internal force and the trial states only (a new force pass without the
  element tangent, in element order as `force_and_tangent` adds them): [Bathe-L10] p. 4, "fewer calculations per
  iteration", the force computed correctly every iteration. The correction is `K_j0^-1 r_k` on the free equations, the
  right-hand side formed by `reduce` with zero prescribed increments, as now.
- The convergence test, the halvings, the energy and the commit of an increment are unchanged ([Bathe-L10] p. 4: the stop
  by small increments or small out-of-balance load; here the driver's existing residual and energy tests).

**D3, the record.** `LoadStep::factored: Vec<usize>`, the iterates of the accepted attempt whose tangent was factored, with
the option; empty without it (the default's record gains an empty vector and nothing else).

**D4, the factor kept.** `factor_solve` and `factor_solve_indefinite` are split into a function that makes the factor
(with the same pivot tests and texts) and its solve; the default path calls the two in a row, so it makes the same factor
and the same solve as now.

**D5, from `rcfd-api`.** The option reaches a solid case in code without a new line in `rcfd-api`'s library:
`SolidSetup::nonlinear` is public and holds the `NewtonOptions` that `run_nonlinear` passes to the driver. The example
`speed_bench` gains the option `modified_newton` for S4 (build the setup, set the option, `run_nonlinear`, write the
`.vtu` with `nonlinear_vtu_string` and the report as JSON into the output folder). A case key (`nonlinear.modified_newton`)
would be an additive schema golden edit; it is not made here (open question 1).

## Checks

Runs, each once, in release, with `CARGO_TARGET_DIR` in the scratch folder, `CARGO_BUILD_JOBS=3`:

- the new test file `crates/rcfd-api/tests/solid_modified_newton_f1134.rs` (header `ADR 1100`, `F-1134`): the fast tests
  (`v2_block8_displacements_and_rule`, `n1_block8_perturbed_punch_differs`, `rf_refusals`), then the heavy record
  `v1_block16_heavy` (`#[ignore]`d) once with `-- --ignored v1_block16_heavy`;
- `cargo test -p rcfd-fem --release --lib`, `cargo test -p rcfd-api --release --lib`;
- the named existing test files: `cargo test -p rcfd-fem --release --test sa_newton_f618_default_bits --test
  sa_newton_f624_bits --test sa_newton_reuse_f624 --test sa_newton_supernodal_f618` and `cargo test -p rcfd-api --release
  --test solid_case_nonlinear_f973 --test baseline_hashes`;
- `cargo test -p rcfd-cli --release --test docs_site`; `cargo fmt -p rcfd-fem -p rcfd-api --check` (or
  `scripts/fmt_check.py` per crate if the several `-p` fail on Windows as in ADR 0943); `cargo clippy -p rcfd-fem -p
  rcfd-api --all-targets -- -D warnings`; `python scripts/roadmap_proposals.py check --start 1184`; `python
  scripts/process_report.py --check`;
- B2: `speed_bench s4` and `speed_bench s6` once each at `RAYON_NUM_THREADS=1`, untimed, built at the base (from a `git
  archive 2b3dff120` copy in the scratch folder, its own target directory) and at the head;
- T1, the timing run, only when the lead continues this work (the brief): below.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| T1 | a1: S4, the median of five 1-thread CPU times of `speed_bench s4 <out> modified_newton` at the head over the median of five of `speed_bench s4 <out>` built at the base 2b3dff120 | `<= 0.6` | the acceptance of F-1134 | 0.6 | 1.0 | unchanged default output |
| V1 | a2: S4 from its file by `run_nonlinear`, default and with the option: the largest absolute difference of a displacement component over the largest absolute displacement component of the default (heavy record `v1_block16_heavy`) | `<= 1e-8` | the acceptance of F-1134; tolerance table, "Same discrete problem by two routes" | 1e-9 | 10 | code verification |
| V2 | V1's measure on the 8^3 block (`nonlinear_block8.toml`), in the fast test | `<= 1e-8` | as V1 | 1e-9 | 10 | code verification |
| R1 | the rule of D2: on every increment of V2's run with the option, the recorded `factored` iterates equal those that D2 gives on the recorded residuals (replayed in the test with `m = 6`, `m' = 3` written there), and the sum over the increments of the factorisations is less than the sum of the corrections | equal, exact; less | [Felippa-23] sec. 23.5 (the rule); counts are integers | equal; less | 1 | code verification |
| R2 | the default run of V2 records `factored` empty on every increment | empty | D3 | empty | 1 | unchanged default output |
| RF | `rcfd_fem::nonlinear::solve` refuses the option with each of `unsymmetric`, `line_search`, `predictor_damping`, `predictor_backtracking`, with the key `modified_newton` | 4 of 4 | ADR 0719 D1 (an option is refused on a path that does not read it) | 4 | 1 | code verification |
| B1 | a3: `baseline_hashes` passes at the head, and `git diff 2b3dff120 HEAD -- crates/rcfd-api/tests/baseline_hashes.rs` is empty | pass, exact | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B2 | a3: the digests D of ADR 0943 of S4 and S6 at the head equal those at the base (one 1-thread run each) | 0 differing | tolerance table, "Bit-identity of default output" | 0 | 1 | unchanged default output |
| B3 | a3: the named existing test files pass at the head; `git diff --stat 2b3dff120 HEAD -- crates/*/tests` lists only added files; no golden file changed | pass; only added; 0 | rule 3 | pass | 1 | unchanged default output |
| N1 | negative control of V2: the measure of V2 between the default on the 8^3 block and the default with the punch at `value = -0.1000001` (relative change 1e-6) | `> 1e-8` | V2's row (a measure that cannot see a change of 1e-6 is not a check) | about 1e-6 | 100 | code verification |

T1's commands, built beforehand in the scratch folder (`S` below), run when the lead says the machine is quiet, the base
and the head back to back, each once:

1. `python scripts/speed_bench.py --exe S/target-base/release/examples/speed_bench.exe --threads 1 --repeat 5 --work
   S/timing/work-base --out S/timing/base_s4.json s4` (in the base copy `S/base`, so that the case file is the base's);
2. `python scripts/speed_bench.py --exe S/target/release/examples/speed_bench.exe --threads 1 --repeat 5 --work
   S/timing/work-head --option modified_newton --out S/timing/head_s4_mn.json s4` (in the worktree).

Statistic: the median of the five `cpu_s` values of each (ADR 0943's measure), with the minimum and maximum beside it; T1 is
the head's median over the base's. The head's opt-in run writes a report without the `outputs` table of
`write_report_any` and does not call `mass_props::write` (S4 has no mass table); the difference in work is the writing of
small files, against about 50 s of solving.

## Negative controls and planned mutations

N1 above. Mutations, applied one at a time to a `git archive HEAD` copy in the scratch folder by exact text replacement
(each old text checked to occur once), each run once against the fast tests of the new file; MU0, the copy without a
mutation, first and must pass. A mutant that does not compile is not a run and is reported.

| Id | Mutation | Must be caught by |
|---|---|---|
| MU1 (committed, rule 16) | the rule keeps no factor: every iterate is factored (the function of D2 returns "renew" always) | R1 |
| MU2 | the residual monitoring's test reversed (renew when the window is strictly decreasing) | R1 |
| MU3 | the refusal of the option with `line_search` removed | RF |
| MU4 | a kept iterate's correction solved with the right-hand side of the factored iterate `j0` instead of `r_k` | V2 or R1 (the run fails or differs) |

MU1 is committed as `crates/rcfd-api/tests/solid_modified_newton_f1134.mutation.patch`, made with `git diff`, first line
`# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test solid_modified_newton_f1134`.

## Size

Size (agent): partial; 0; 3; 1; 200000

(Expected partial: T1's margin is 1 and V1's accuracy is not known before the run. No further registration expected. Heavy
runs: V1, B2 and T1. One question for the maintainer (the case key). Bytes read: about 200000.)

## Decision rule

The brief's rule, registered: **done** for F-1134 if every clause holds in its registered run with no amendment (T1, V1,
V2, B1, B2, B3 met, and R1, R2, RF, N1 met), the defaults are bit-identical and each mutation MU1 to MU4 is caught by a
registered check; **partial** otherwise. A missed limit is recorded with its number and its diagnosed cause (rule 2); a
default bit changed (B1, B2 or B3 missed) is reverted before the report and the work reported without it.

## What is not covered

- Quasi-Newton (BFGS) updates of the factor ([Felippa-23] sec. 23.6) and the delayed modified Newton (DMNM): not built.
- The option on the arc-length and controlled paths, with contributions, with the unsymmetric tangent and with the step
  length options: refused or not acting (D1).
- The wall time at 16 threads: the force pass of D2 is serial (a shortcut noted in the code); the acceptance measures
  1-thread CPU time.
- A case key for the option (schema golden): proposed, not made.

## Addendum 1: results (2026-12-16)

Model: Claude Opus 5.5 (`claude-opus-5-5`). Rules: `docs/process/agent-rules.md`, version 6. No amendment was written;
every check below ran once, as registered.

### Commits

| Commit | Change |
|---|---|
| 51aadc99 | this registration, alone |
| 663f0b52 | D1 to D4 in `crates/rcfd-fem/src/nonlinear.rs` (the option, its refusals, `LoadStep::factored`, `force_and_states`, the factor split, the rule `renew_factor` with its two constants); D5, the option `modified_newton` of the example `speed_bench`; the test file `crates/rcfd-api/tests/solid_modified_newton_f1134.rs` |
| 908892ab | MU1 as the committed mutation patch (rule 16) |
| f69dc7e5 | rustfmt of the new code (layout only) |
| 87d60b4c | the mutation patch made again against the formatted file |

### Checks

| Id | Measured | Limit | Met |
|---|---|---|---|
| T1 | 1.255: the head with the option 49.391 s [49.141, 50.344] over the base 39.359 s [38.531, 40.594] (medians of five 1-thread CPU times, minimum and maximum) | `<= 0.6` | no |
| V1 | 1.64e-13 (S4) | `<= 1e-8` | yes |
| V2 | 4.09e-16 (8^3 block) | `<= 1e-8` | yes |
| R1 | the replay equals the record on all 10 increments; 21 factorisations for 81 corrections (the default: 45 for 45). On S4 (V1's record): the replay is equal again; 36 factorisations, 120 corrections, 14 increments (the default: 50, 50, 10) | equal; less | yes |
| R2 | every increment of the default records `factored` empty | empty | yes |
| RF | 4 of 4 refused at `modified_newton` | 4 of 4 | yes |
| B1 | `baseline_hashes`: 3 passed, 1 ignored (the existing ignore); the file is unchanged since 2b3dff120 | pass | yes |
| B2 | S4 `cdcb0c7163d64619` and S6 `10c192cbfa292e5a` at both the base and the head (one 1-thread run each, the same output folder) | 0 differing | yes |
| B3 | `sa_newton_f618_default_bits` 1 passed, `sa_newton_f624_bits` 1, `sa_newton_reuse_f624` 2 (1 ignored), `sa_newton_supernodal_f618` 4 (1 ignored), `solid_case_nonlinear_f973` 4 (1 ignored); under `crates/*/tests` two files were added and none changed; no golden file changed | pass; only added; 0 | yes |
| N1 | 1.10e-6 | `> 1e-8` | yes |

Other runs required by rule 7, at the head: `cargo test -p rcfd-fem --release --lib` gave 17 passed, 1 ignored;
`cargo test -p rcfd-api --release --lib` gave 161 passed, 5 ignored. `cargo clippy -p rcfd-fem -p rcfd-api --all-targets
-- -D warnings` passes. fmt passes after f69dc7e5 (see Deviations). The docs_site check, the proposal check and the
process report ran after this addendum; the report gives their results.

**Machine state during T1.** The lead released the run and recorded that no compiler was running, that one other
agent's long single test was running and that the maintainer's own programs were in use. CPU load in percent of 16
cores, five readings 2 s apart, was 53 38 68 53 85 before and 62 25 53 37 63 after. One cargo or rustc process, not
started by this work, was present before and after. The base and the head ran back to back from 14:48 to 14:54, base
first. In each set the five runs lie within 6 % of one another. A ratio of 1.255 against a limit of 0.6 is not a
matter of noise.

### Mutations

MU0 (the copy without a mutation) passes. Each mutant was caught on its first run:

- MU1 (renew the factor at every iterate) was caught by R1. Every iterate was factored, 45 factorisations for 45
  corrections.
- MU2 (the monitoring test reversed) was caught by R1.
- MU3 (the `line_search` refusal removed) was caught by RF, 3 of 4.
- MU4 (the right-hand side of `j0` used at a kept iterate) was caught by V2's test, because the driver's run failed.

### Diagnosis of T1's miss

From the records of V1 and T1, without another run. On S4 the option made 36 factorisations where the default made
50, but it needed 120 corrections against 50. It also needed 14 increments against 10: four attempts failed within the
20-iteration cap and were halved, and the corrections of each failed attempt were wasted. Every kept iterate also ran
the serial force pass of D2. So the saving on factorisations, about 28 %, was outweighed by the extra iterations.

The source predicts this. [Felippa-23] sec. 23.7, (23.22): modified Newton converges at the rate `|1 - h mu|`; it slows
when the structure softens and diverges unless the step is cut when the structure hardens, and "MNM works quite well in
problems when the structure experiences overall softening". The punch block is a near-incompressible neo-Hookean body
(kappa / mu = 49.7) under growing compression, a hardening response. On the 8^3 block, the smaller version of the same
case, the option needed 81 corrections against 45.

The rule's constants (m' = 3, m = 6) were fixed from the source before any run and are not changed after it (rule 2).
The miss is a timing measured by a script, not by a test, so it has no `*_known_miss` test: it is recorded here, as
ADR 0943 recorded its missed timings.

### Deviations

- fmt: the first registered check, `cargo fmt -p rcfd-fem -p rcfd-api --check`, failed with os error 206, the failure
  this registration foresaw. `scripts/fmt_check.py` per crate then reported the layout of `renew_factor` and of three
  statements of the new test file. They were formatted with rustfmt in commit f69dc7e5, which changes no logic, and the
  fmt check then passed. The tests had run on the unformatted code and were not run again.
- The committed patch of 908892ab no longer applied after rustfmt joined two of its context lines. It was made again in
  87d60b4c. `git apply --check` on the formatted file passes, and the mutation is the same as MU1.
- T1's base digest (`0d3db1d7e112ae35`) differs from B2's because T1 wrote into another output folder, and S4's report
  contains that path (ADR 0943 B4 found the same). B2, which ran both builds into one folder, is the bit check.

### Size

Size (actual): partial; 0; 3; 1; 230000

(Heavy runs: V1, B2 and T1. One question for the maintainer.)

### Decision

**partial**, by the registered rule. Every clause except a1 holds in its registered run with no amendment: a2 (V1 and
V2), a3 (B1, B2 and B3, the defaults bit-identical), R1, R2, RF and N1. Each mutation is caught. a1 (T1) is missed at
1.255 against a limit of 0.6, for the cause diagnosed above.

### Open questions for the maintainer

1. Should modified Newton get a case key, `nonlinear.modified_newton` (an additive schema golden edit)? Options:
   (a) add it, off by default; (b) leave the option in the library only. Recommendation: (b). On the one case measured,
   the option is 1.26 times slower, and the source restricts its use to softening structures; a key would invite users
   to use it on the wrong problems.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1100, 2026-12-16, partial: NewtonOptions::modified_newton (opt-in; Felippa NFEM sec. 23.5 MNM with periodic m = 6 and residual monitoring m' = 3) keeps S4's displacements within 1.6e-13 of the default and the defaults bit-identical, but S4 takes 1.255 of the base's 1-thread CPU time (limit 0.6): 120 corrections and 4 halvings against 50, as Felippa sec. 23.7 predicts for a hardening body.

> Gap: Missing: S4 at most 0.6 of the base's 1-thread CPU time. ADR 1100's opt-in modified Newton (Felippa NFEM sec. 23.5, m = 6, m' = 3) measured 1.255 (49.39 s against 39.36 s, medians of 5). On the hardening punch block it needs 120 corrections and 4 halvings against the default's 50, saving only 28 % of the factorisations. Accuracy (1.6e-13) and default bits hold.

> No follow-up proposed.
