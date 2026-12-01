# ADR 0973: F-570 registration: ADR 0514's checks of the energy-momentum conserving step, run again on main as registered with no amendment

Status: **REGISTERED 2026-12-01, written before any code of F-570 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from the Addendum 1 of ADR 0514, not measured again. Results go in the addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f570-energy-momentum-unamended.md`
([the brief](briefs/f570-energy-momentum-unamended.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f570-energy-momentum-unamended`, at the brief's commit
07831470 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f570-energy-momentum-unamended-scratch`. This is a further registration of roadmap item
F-570 under rule 13; its parent is
[ADR 0514](0514-f570-registration-energy-momentum-conserving-step-for-nonlinear-transient-dynamics.md), whose checks it
runs again.

## The item and the lead's decision

The acceptance of F-570 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The spinning bar of ADR 0479 over ten turns, linear momentum within 1e-10, angular momentum within 1e-6, energy within 1e-6 relative.

Its gap: "All three acceptance limits are met. The case-file key step = energy_momentum under a nonlinear transient study
is an open maintainer question, and the refusal check F1e needed a corrected set-up. Done is awaiting the maintainer's
call."

The lead's decision of 2026-11-30 (in the brief): F-570 is partial because MU4 was caught only by L2e, a check added by
amendment 2 of ADR 0514 after the mutation runs, MU8 was caught by no check, and F1e needed a corrected set-up. ADR
0514's checks are run again on main, registered from the start in their corrected form (F1e as F1ec, the set-up of
amendment 1; L2e of amendment 2 as a registered check), the mutations MU1 to MU8 as ADR 0514 registered them, limits
unchanged, with no code change and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the
maintainer's standing instruction of 2026-11-26 (go with the recommended option always). MU8 gets a catcher among the
registered checks, chosen and stated below before any run. The case-file key `step = "energy_momentum"` stays out of
scope. Scope ADR 0514 names as not covered (its "Limits (not covered)") is not this work's.

ADR 0514's clauses are kept: **c1** the spinning bar of ADR 0479 (D5 there: `[10, 2, 2]` Hex8, `L = 1`, `b = 0.02`, `E =
2e9`, `nu = 0.3`, `rho = 7850`, free, steady spin `2 pi rad/s` about `z` through `(L/2, 0, 0)` plus the translation
`(0.5, 0.25, 0.1) m/s`, `dt = 0.01 s`, 1000 steps = ten turns) run with the energy-momentum step; **c2** linear momentum
`max_n abs(P_n - P_0)/abs(P_0) <= 1e-10`; **c3** angular momentum about the origin `max_n abs(J_n - J_0)/abs(J_0) <=
1e-6`; **c4** energy `max_n abs(E_n - E_0)/abs(E_0) <= 1e-6`, `E = T + W`; `n` over every step `1 .. 1000`, every value
required finite before it enters a maximum.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0514 in full (the acceptance and clauses c1 to c4,
the scheme and its derivation, arithmetic 1 to 4, D1 to D8, the checks S0e to B2, the controls and mutations MU1 to MU8,
the decision rule, amendments 1 and 2, Addendum 1 and the roadmap entries); ADR 0971 for the form (the F-607 re-run of
the same day); the test file `crates/rcfd-fem/tests/sa_emc.rs` in full (789 lines); the headers, test lists, ignore
attributes and assertions of `sa_emc_default_bits.rs`, `sa_nl_transient_default_bits.rs`, `sa_nl_transient.rs` and
`sa_dg_default_bits.rs` (the last one in full: lines 1 to 247); the library on main: `crates/rcfd-fem/src/nl_transient/emc.rs`
in full (425 lines), `nl_transient.rs` at `Integrator::new` (lines 600 to 700), `temperature_at` and `damping_at` (lines
885 to 935), `restore` (lines 1105 to 1125) and the dispatch of `substep` (lines 1258 to 1262); the full diff of `emc.rs`
between ADR 0514's last commit 438afe4b and main 07831470 and the log of commits on `emc.rs` and `nl_transient.rs` in that
range; the diff stat of `crates/rcfd-fem` between ADR 0971's run (b7185266) and 07831470; ADR 0514's mutation script and
log in its scratch folder (`w49i-work/f570-scratch/mutate.py`, `mutations.log`), whose replacement strings MU1 to MU8 are
used below unchanged; `verify_patch` of `scripts/push_main.py`; the registration lint of `scripts/process_report.py`
(`checks_table`, `sec_r`, `sec_e`); the F-570 entry of `docs/roadmap.json` (by a script).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0514's measured
number, or for a lower bound the measured number over the limit).

## Main against ADR 0514's run (commit 438afe4b)

The library at the paths of the checks has changed since ADR 0514's runs; recorded here before any run:

1. **F-607 (ADR 0523), F-611 (ADR 0544)**: the stress of a point moved into `algorithmic_stress` (`emc.rs` lines 103 to
   130) with an argument `mode`. For the isotropic material with the default `AlgorithmicStress::Auto` (every model here)
   it runs the same operations as before: `material.stress` at `E_n` and at `E_{n+1}` and the average (lines 123 to
   128). `element_step` and `force_and_tangent` pass `mode` on. The new `internal_force` (lines 257 to 289) is used only
   when `it.hyper` is set (a neo-Hookean model with a stress other than `Auto`); otherwise `substep` takes
   `nonlinear::internal_force_at` as before (line 377). `Integrator::new` (lines 616 to 623) takes its new branch only for
   a stress other than `Auto`.
2. **F-592 (ADR 0526), F-613 (ADR 0534), F-617 (ADR 0539)**: `substep` reads `temperature_at(t_b)` and `damping_at(t_b)`
   in place of the stored temperature and damping (lines 320 to 323); without a temperature history or field (every
   model here) both return the stored values (`nl_transient.rs` lines 887 to 930).
3. **F-631 (ADR 0603), F-681 (ADR 0609)**: an opt-in `ResidualReference::InertiaTerms` (lines 326 to 336 and 358 to 364);
   the default `Driver` (every run here) leaves the reference as before.
4. **F-620 (ADR 0555)** opened the nonlinear driver to the hyperelastic material. F1ec's NeoHookean row was refused at
   ADR 0514's run by `check_supported_nonlinear` (`NotYetSupported`); on main it passes the driver checks and reaches
   `emc::check_model` (`nl_transient.rs` line 659), which refuses it with the key `"nl_transient"` and `ADR 0514`. F1ec
   requires that row refused with any error, so its expectation holds either way; the row's message is recorded.
5. The tests of ADR 0514 on main: `sa_emc.rs` unchanged since 438afe4b, `sa_emc_default_bits.rs` (B0) unchanged since
   439b0264. No library file of `crates/rcfd-fem` changed between b7185266, at which ADR 0971's registered run passed
   `sa_emc` (10 passed, 2 ignored) and `sa_emc_default_bits`, and 07831470 (only other items' test and patch files).
6. The mutation sites of ADR 0514's script each occur exactly once on main: MU1 `emc.rs` line 127, MU2 line 178, MU3 line
   372, MU4 line 317, MU5 line 349, MU7 line 49, MU8 line 212, MU6 `nl_transient.rs` line 1115.

No difference is expected to change a measured number of a row below: B1 and B3 pin the bits of the steady start, the
Method step and the energy-momentum step of the spinning bar to bases that hold ADR 0514's code. The run decides.

## Design

No design of its own. The design is ADR 0514 D1 to D8 with amendments 1 and 2, as the library on main holds it,
unchanged. No new test is written: every clause of the acceptance and every row below has a test on main (the table gives
the assertion of each).

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, after the commit of the mutation patch:

1. `cargo test -p rcfd-fem --release --test sa_emc --test sa_emc_default_bits --test sa_dg_default_bits --test
   sa_nl_transient_default_bits --test sa_nl_transient -- --test-threads=1 --nocapture`
2. `cargo test -p rcfd-fem --release --lib -- --test-threads=1` (S1)
3. `cargo test -p rcfd-api --release --test baseline_hashes` (B2), `git diff 07831470 --stat -- crates` (S3)

Every limit is ADR 0514's, unchanged. Estimates are the measured numbers of ADR 0514's Addendum 1; margins are limit
over estimate, or estimate over limit for a lower bound, and 1 for a check that holds or not. Lines are those of main
07831470 in `crates/rcfd-fem/tests/sa_emc.rs` unless another file is named. `sa_emc.rs` collects its rows in `Checks` and
fails at the end of a test, so every row of a test is measured and printed even when one misses.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S0e | c1 | steady spin solve converges; 1000 steps of the energy-momentum step converge, all measures finite (`s0e_s1e_s2e_s3e_spinning_bar_ten_turns`, lines 308, 314) | `Ok` | ADR 0514 S0e (the set-up of c1) | `Ok`, 1000 of 1000 steps | 1 | code verification |
| S1e | c2 | bar `max_n abs(P_n - P_0)/abs(P_0)` (same test, line 319) | `<= 1e-10` | the acceptance of F-570 (linear momentum within 1e-10) | `1.812e-13` | 552 | code verification |
| S2e | c3 | bar `max_n abs(J_n - J_0)/abs(J_0)` about the origin (line 320) | `<= 1e-6` | the acceptance of F-570 (angular momentum within 1e-6) | `6.623e-13` | 1.5e6 | code verification |
| S3e | c4 | bar `max_n abs(E_n - E_0)/abs(E_0)`, `E = T + W` (line 321) | `<= 1e-6` | the acceptance of F-570 (energy within 1e-6 relative) | `1.584e-13` | 6.3e6 | code verification |
| N1e | negative control | the same bar with the Method step (Newmark, residual `1e-7`), 600 steps, energy (`n1e_n2e_trapezoidal_negative_control`, line 356) | `>= 1e-6` | ADR 0514 N1e | `8.800e-6` | 8.8 | code verification |
| N2e | negative control | the same run, angular momentum (line 357) | `>= 1e-6` | ADR 0514 N2e | `3.897e-6` | 3.9 | code verification |
| L1e | linear limit | bar B, A5 load times `1e-6`, against `transient::Integrator` Newmark average acceleration, undamped and damped, `max abs(du)_inf / max abs(u_lin)_inf` (`l1e_linear_limit_against_f398`, line 675) | `<= 1e-9` each | ADR 0514 L1e | `7.64e-14`; `6.30e-14` | 1.3e4 | code verification |
| L2e | linear limit, load history | bar B with the A5 pattern times `1e-6` on the ramp `(0, 0), (10 T_1, 1)`, undamped, the same ratio (`l2e_ramp_load_against_f398`, line 787) | `<= 1e-9` | ADR 0514 L2e (amendment 2) | `2.40e-14` | 4.2e4 | code verification |
| P1e | pendulum | at least two crossings of `psi = 0` in 400 steps; period against `T = 1.933334854373 s` (`p1e_p2e_pendulum`, lines 577, 584) | `>= 2`; `<= 1e-2` | ADR 0514 P1e | 2; `2.096e-4` | 1; 48 | solution verification |
| P2e | pendulum | `max_n abs(E_n - E_0)/(m g L/2)`, `E = T + W - f . u` (line 585) | `<= 1e-6` | ADR 0514 P2e | `1.23e-14` | 8.1e7 | code verification |
| D1e | damping | the pendulum with `Rayleigh { mass: 0.5, stiffness: 0 }`, `max_n abs(E_n + D_n - E_0)/(m g L/2)` (`d1e_d2e_damped_pendulum`, line 622) | `<= 1e-6` | ADR 0514 D1e | `1.70e-14` | 5.9e7 | code verification |
| D2e | damping (set-up) | the same, `D_400/(m g L/2)` (line 623) | `>= 1e-2` | ADR 0514 D2e | `0.586` | 59 | code verification |
| R1e | state | bar, 60 steps against 30 + bytes + restore + 30: equal state bytes (`r1e_r2e_save_and_restore`, line 379) | exact | ADR 0514 R1e | exact | 1 | code verification |
| R2e | state | bytes round trip; magic `RCFDNLE1`; kind read back; both cross-kind restores refused with `"state"` (same test, lines 384, 389, 390, 397, 401) | exact; all | ADR 0514 R2e | all | 1 | code verification |
| T1e | threads | bar, 50 steps with 1 and 4 threads: equal state bytes (`t1e_threads_bit_identical`, line 414) | exact | ADR 0514 T1e | exact | 1 | code verification |
| H1e | halving | bar with `max_iterations = 1`: `FemError::Solver { solver: "nl_transient" }` with `after 5 halvings`; state bytes unchanged (`h1e_halvings_and_the_error`, lines 434, 437) | holds | ADR 0514 H1e | holds | 1 | code verification |
| F1ec | refusals | with the energy-momentum step: J2 and Prony viscoelastic refused with `"nl_transient"` and `ADR 0514`; NeoHookean and orthotropic refused (any error); BBar Hex8 refused with `"nl_transient"` and `ADR 0514`; `step_with` with one contribution refused with `"nl_transient"` and `ADR 0514`, state unchanged (`f1ec_refusals`, lines 700, 720, 728, 733, 734) | all | ADR 0514 F1e with amendment 1 (F1ec) | all | 1 | code verification |
| B1 | defaults | the four digests of the Method step recorded on d41012db (`sa_emc_default_bits.rs` `b1_method_step_bits_of_the_base`, lines 240 to 243) | exact | ADR 0514 B1 (D8) | exact | 1 | unchanged default output |
| B1n | defaults | `sa_nl_transient_default_bits` and `sa_nl_transient`, unedited: 0 failed, their ignored records not run | pass | ADR 0514 B1 | pass | 1 | unchanged default output |
| B2 | defaults | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | ADR 0514 B2; rule 3 | pass | 1 | unchanged default output |
| B3 | step bits | the three digests of the energy-momentum step recorded on 615ad811: the spinning bar 50 steps, the damped pendulum 30 steps, the split run of the bar (`sa_dg_default_bits.rs` `b1_energy_momentum_step_bits_of_the_base`, line 235) | exact | ADR 0523 B1 (D9) | exact (ADR 0971) | 1 | code verification |
| S1 | defaults | `rcfd-fem --lib`, unedited: 0 failed | 0 failed | rule 7 | 0 failed | 1 | unchanged default output |
| S3 | defaults | `git diff 07831470 --stat -- crates` lists only the committed patch `crates/rcfd-fem/tests/sa_emc.mutation.patch` | as stated | rule 3 (no library change here); the brief | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Deviations from ADR 0514's table, recorded here before any run: F1e is run in its corrected form F1ec and L2e is a
registered row (both as the brief asks); B3 is added as the catcher of MU8 (next section); B1n, S1 and S3 are added. TP
(the tolerance probe) is an ignored heavy record of amendment 1 with no limit and is not run, nor is the ignored record
`f1e_refusals` (rule 2). ADR 0514 ran the whole `rcfd-fem` suite (not a registered run); rule 7 of version 6 forbids a
whole crate's integration tests to an agent, so B1n is the files ADR 0514 named.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), both before the registered run;
`cargo test -p rcfd-cli --release --test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py
check` on `docs/roadmap/proposals/0973-F-570.json` and `python scripts/process_report.py --check`. Each is made once on a
given tree; an output already shown is not made again.

## Negative controls and planned mutations

The controls are N1e and N2e (the trapezoidal Method step on the same bar) and D2e (the dissipation is seen).

The mutations are ADR 0514's eight, with the replacement strings of its script `mutate.py` unchanged, written now
against main (lines of 07831470). "Caught" means at least one of the rows named misses in the mutant's run (its check is
printed MISSED, its assertion fails, or its solve fails so that its test fails at that row).

| Id | Mutation (site) | Must be caught by (at least one) | Why the data of that check reaches the line |
|---|---|---|---|
| MU1 | `S_alg = S(E_{n+1})`: `sa[m] = 0.5 * (s0[m] + s1[m]);` (`emc.rs` line 127) becomes `sa[m] = s1[m] + 0.0 * s0[m];` | S3e, P2e | the isotropic `Auto` path of `algorithmic_stress`, run at every point of every iteration of the bar and the pendulum |
| MU2 | `B_NL` at `F_{n+1}`: `let b = b_nonlinear(grad, &fm);` (line 178) takes `&f1` | S2e, S3e | `element_step`, every iteration of every energy-momentum step |
| MU3 | `v_{n+1} = (u_{n+1} - u_n)/h`: `2.0 * (u1[i] - u[i]) / h - v[i]` (line 372) becomes `(u1[i] - u[i]) / h` | S1e, S3e, L1e | the converged branch of `substep`, every step |
| MU4 (committed, rule 16) | `f_m = f(t_{n+1})`: `0.5 * (f0[i] + f1[i])` (line 317) becomes `f1[i] + 0.0 * f0[i]` | L2e | `substep` line 317, every step; L2e's ramp load has `f(t_n) != f(t_{n+1})` at every step |
| MU5 | the damping term left out of the residual: `*x += y;` (line 349) becomes `*x += 0.0 * y;` | L1e (damped), D1e | the damping branch of `substep`, taken when damping is set (L1e damped, D1e) |
| MU6 | `restore` without the kind test: `if state.kind != self.step {` (`nl_transient.rs` line 1115) becomes `if false && state.kind != self.step {` | R2e | `restore`, called by R2e with a state of the other kind |
| MU7 | the material refusal removed: `if !matches!(material, Material::IsotropicElastic { .. }) {` (line 49) becomes `if false && !matches!(...)` | F1ec | `emc::check_model`, called by `Integrator::new` with the energy-momentum step for F1ec's J2 and viscoelastic models |
| MU8 | the geometric part of the tangent left out: `*v += g;` (line 212) becomes `*v += 0.0 * g;` | B3 | see below |

**MU8 and its catcher (stated before any run).** ADR 0514 registered MU8 as "caught if the bar fails, or none", and its
run found it caught by no check: without the geometric part the symmetric tangent still converges at `0.063 rad` per step,
so the conservation rows and every limit of `sa_emc.rs` hold. The registered check that catches it here is **B3**, the bit
record of the energy-momentum step of ADR 0523 (`sa_dg_default_bits.rs`), for this reason. Line 212 adds `kg`, the
geometric stiffness of `element_geometric_stiffness` with the stress `S_alg/2`, to the element tangent of every iteration
(`want_tangent` is true in `force_and_tangent`). B3's spinning bar starts from the steady spin solution `u_0 != 0` (the
centrifugal stretch), so `S_alg != 0` at every point from the first iteration of step 1, and `kg != 0`; its damped
pendulum has `S_alg != 0` from the second step on. With `kg` dropped the tangent `K` is another matrix, so the first
correction `du = -K^{-1} R` and every later iterate are other numbers, and the converged `u_{n+1}` (a point where the
residual is below `1e-7`, not a unique set of bits) differs in its bits. The state bytes, which carry `u`, `v` and `a`,
enter the FNV-1a 64 digest of each of the three runs, so the digest differs unless two different byte strings collide
(probability about `2^-64` per digest). MU8 is therefore not equivalent (it changes the iterates the step returns), and
B3 is required to catch it. The rows of `sa_emc.rs` are not expected to catch it (ADR 0514's run).

MU4 is committed as `crates/rcfd-fem/tests/sa_emc.mutation.patch` (made with `git diff`), first line `# expect-fail: cargo
test --release -p rcfd-fem --target-dir target/mutation --test sa_emc l2e_ramp_load_against_f398`. That test exists, is
not ignored, and runs L2e, which ADR 0514 measured at `1.25e-2` under MU4 against `1e-9`. No `*.mutation.patch` file of
F-570 exists on main (the one that touches `emc.rs`, `sa_emc_inertia_reference_off_rest.mutation.patch`, is F-691's).

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository so that `git diff --stat` is shown before each mutant run and after
each restore, all built in the copy's `target/mutation`. For each, `cargo test -p rcfd-fem --release --target-dir
target/mutation --test sa_emc --test sa_dg_default_bits --no-fail-fast -- --test-threads=4 --nocapture` is run once; the
rows printed MISSED and the assertions that failed are recorded. MU4 is applied in the copy by `git apply` of the
committed patch, and its first line's command is run there as well. A mutant that does not compile is not a run and is
reported as such. Separately, every committed `*.mutation.patch` file is checked to still apply to the branch head (`git
apply --check`).

## Size

Size (agent): done; 0; 0; 1; 180000

(Expected done: the library at the paths of the checks is that of ADR 0514's runs, which met every row, with the opt-in
additions recorded above, and ADR 0971's run of `sa_emc` passed on the same library. No further registration. No heavy
run: the bar has 297 unknowns; each mutant rebuilds `rcfd-fem` and two test binaries in one copy. One question of scope
expected (B3 as MU8's catcher). Bytes to read: the brief's 51229 plus ADR 0971, the test files, `emc.rs` and its diff,
about 180000.)

## Decision rule

- **done** for F-570: every row S0e to S3e, N1e, N2e, L1e, L2e, P1e, P2e, D1e, D2e, R1e, R2e, T1e, H1e, F1ec, B1, B1n,
  B2, B3, S1 and S3 holds in the one registered run, with no amendment of this registration; the defaults are
  bit-identical (B1, B1n, B2, S1, S3); and each of MU1 to MU8 is caught by a registered check (at least one of the rows it
  must be caught by).
- **partial**: otherwise: a row missed (recorded as a miss with its number and its cause; by rule 2 it would be held as a
  `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met only
  after an amendment, a row not run, or a mutation of MU1 to MU8 not caught by a row it must be caught by.
- **todo**: the test files could not be run, or a default bit changed (B1, B1n, B2).

## What is not covered

- What ADR 0514 lists under "Limits (not covered)": materials other than isotropic St. Venant-Kirchhoff (the
  hyperelastic ones are F-607's and F-611's), F-bar blocks, shells, beams, contributions in this step, one mesh and one
  step size, no convergence study, and the case-file key (out of scope by the brief).
- The ignored records of `sa_emc.rs` (TP, `f1e_refusals`) and of the B1n files are not run (rule 2).
- The sources ADR 0514 names for the scheme (Simo and Tarnow 1992, Gonzalez 1996) are not read here; ADR 0514 says they
  were not read and derives the conservation from first principles, which S1e to S3e check directly.

## Addendum 1: results (2026-12-01)

Commits: the registration 3c1524b3 (alone); the committed mutation MU4, 716c3faf (the patch file only); this addendum
with the proposal file. No library or test file changed, and nothing was amended. Before the run: `python
scripts/fmt_check.py rcfd-fem` (396 target files in 10 batches, exit 0) and `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings` (exit 0). The registered run, made once, at 716c3faf (logs `run1.log`, `run2_lib.log`,
`run3_bh.log`, `run3_diff.log` in the scratch folder): `sa_emc` 10 passed, 2 ignored (TP and `f1e_refusals`, not run);
`sa_emc_default_bits` 1 passed; `sa_dg_default_bits` 1 passed; `sa_nl_transient` 7 passed, 6 ignored;
`sa_nl_transient_default_bits` 1 passed; `rcfd-fem --lib` 17 passed, 1 ignored; `baseline_hashes` 3 passed, 1 ignored;
every command exit 0. Every number equals ADR 0514's Addendum 1 to its printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| S0e | `Ok` | steady solve converged; 1000 of 1000 steps, no halving, largest final residual `9.980e-8` | yes |
| S1e | `<= 1e-10` | `1.812442e-13` | yes |
| S2e | `<= 1e-6` | `6.622693e-13` | yes |
| S3e | `<= 1e-6` | `1.584210e-13` | yes |
| N1e | `>= 1e-6` | `8.800399e-6` | as expected |
| N2e | `>= 1e-6` | `3.896782e-6` | as expected |
| L1e | `<= 1e-9` each | undamped `7.635164e-14`, damped `6.304033e-14` | yes |
| L2e | `<= 1e-9` | `2.402887e-14` | yes |
| P1e | `>= 2`; `<= 1e-2` | 2 crossings, `T_FE = 1.933740159 s`; `2.096400e-4` | yes |
| P2e | `<= 1e-6` | `1.230482e-14` (largest final residual `9.881e-8`) | yes |
| D1e | `<= 1e-6` | `1.695426e-14` | yes |
| D2e | `>= 1e-2` | `0.5855337` | yes |
| R1e | exact | equal state bytes | yes |
| R2e | exact; all | round trip, magic `RCFDNLE1`, kind read back, both cross-kind restores refused (`"state"`, ADR 0514 D5) | yes |
| T1e | exact | equal state bytes | yes |
| H1e | holds | `solver nl_transient`, "after 5 halvings", state unchanged | yes |
| F1ec | all | J2, viscoelastic, BBar and the contribution refused with `"nl_transient"` and `ADR 0514`; NeoHookean refused with `"nl_transient"` and `ADR 0514` (by `emc::check_model`, as point 4 above expected); orthotropic refused (`NotYetSupported`, a follow-up of ADR 0452); state unchanged | yes |
| B1 | exact | the four digests of d41012db (`sa_emc_default_bits` passed) | yes |
| B1n | pass | `sa_nl_transient_default_bits`, `sa_nl_transient` passed, 0 failed | yes |
| B2 | pass | `baseline_hashes`: 3 passed, 1 ignored (its own) | yes |
| B3 | exact | the three digests of 615ad811 (`0x754aa415a2c1ce63`, `0x3afb1c5837e33b4f`, `0xa37f3edee46d8847`) | yes |
| S1 | 0 failed | `rcfd-fem --lib`: 17 passed, 0 failed | yes |
| S3 | as stated | `git diff 07831470 --stat -- crates`: the patch file only (14 lines) | yes |

All 168 committed `*.mutation.patch` files under `crates/*/tests` apply to 716c3faf (`git apply --check`).

**Mutations** (one `git archive` copy of 716c3faf made a git repository, `mutate.py` in the scratch folder, target
`target/mutation` in the copy; `git diff --stat` showed one changed line before each run and nothing after each restore;
every mutant compiled; logs `mut_MU*.log` and `mutations.out`; each run once; the copy deleted afterwards):

| Id | Must be caught by | Caught by (the row that missed, with its number) | As registered |
| --- | --- | --- | --- |
| MU1 `S_alg = S(E_{n+1})` | S3e, P2e | the test of S0e to S3e (step 1 does not converge: 0 steps); the test of P1e, P2e; also L1e `0.194`, L2e `3.42e-2`, D1e, R1e, T1e, B3 | yes |
| MU2 `B_NL` at `F_{n+1}` | S2e, S3e | S2e `0.363`, S3e `0.637`, S0e (stops at step 593); P1e `1.47e-2`, P2e `0.128`, D1e `7.31e-2`; B3 | yes |
| MU3 `v_{n+1} = du/h` | S1e, S3e, L1e | L1e `0.892`, `0.799`; S3e `0.689`, S2e `0.408`, S0e (stops at step 789); L2e `0.170`; P1e, P2e, D1e; B3 | yes (L1e, S3e) |
| MU4 load not averaged (committed) | L2e | L2e `1.247e-2`; the patch's own command exit 101 | yes |
| MU5 damping left out of the residual | L1e (damped), D1e | L1e damped `0.114`, D1e `0.884`; B3 (damped pendulum) | yes |
| MU6 `restore` without the kind test | R2e | R2e both cross-kind restores accepted | yes |
| MU7 material refusal removed | F1ec | F1ec J2, viscoelastic and NeoHookean accepted | yes |
| MU8 geometric part of the tangent left out | B3 | B3 spinning-bar digest `0xe4fd9b1824ccc174` against `0x754aa415a2c1ce63`; every row of `sa_emc` met, as ADR 0514 found | yes |

MU1: the bar's first step does not converge, so the test of S0e to S3e stops at S0e with 0 steps (S0e printed with the
error) and fails; the pendulum test of P1e and P2e fails at its first step's `unwrap`. Both are the tests of the rows
the registration named, failing so that the row fails, which the registration counts as caught.

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. The deviations from ADR
0514's table (F1ec for F1e, L2e registered, B1n, B3, S1, S3) were registered before the run. `cargo test -p rcfd-cli
--release --test docs_site` was run once before the registration's commit (exit 0, 2 passed) to check its links; it,
`python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are run after this addendum is
committed, and their results are in the report to the lead.

What was not run: the ignored records of the named files, as rule 2 holds them (TP and `f1e_refusals` of `sa_emc.rs`
among them).

Size (actual): done; 0; 0; 1; 190000

**Decision by the registered rule: done.** Every row S0e to S3e, L1e, L2e, P1e, P2e, D1e, D2e, R1e, R2e, T1e, H1e,
F1ec, B1, B1n, B2, B3, S1 and S3 holds in the one registered run with no amendment, N1e and N2e came out as
registered, the defaults are bit-identical (B1, B1n, B2, S1, S3), and each of MU1 to MU8 is caught by a registered check
it had to be caught by (MU4 by L2e and MU8 by B3, both registered before any run).

### Open questions for the maintainer

1. **MU8 is caught by B3, a bit record of ADR 0523 (F-607), not by a check of ADR 0514.** Options: (a) count it (B3 is
   a registered row of this registration, named as MU8's catcher with its reason before any run, and it records the
   bits of exactly the F-570 step); (b) hold F-570 partial until a conservation or iteration-count check of its own
   catches MU8. Recommendation (a), taken on the maintainer's standing instruction of 2026-11-11 (take the
   recommendation) in the registration; a question of scope that changes no result.
2. **ADR 0514's sources** (Simo and Tarnow 1992, Gonzalez 1996) are still unread; ADR 0514 derives the conservation
   itself and S1e to S3e check it. Options: (a) leave it; (b) a short follow-up that reads them and adds a "Sources
   read" addendum to ADR 0514, as F-1141 does for ADR 0523. Recommendation (b), folded into F-1141 where the sources
   overlap; it does not bear on this verdict.
3. **The case-file key** `step = "energy_momentum"` stays out of scope (the brief). Options: (a) the follow-up ADR 0514
   proposed, under a nonlinear transient study; (b) leave it unscheduled. Recommendation (a), when the lead schedules it.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0973, 2026-12-01, done: ADR 0514's checks run again on main as registered, with no amendment and no change of library or test, F1e in its corrected form F1ec and L2e registered from the start; spinning bar over ten turns: linear momentum 1.8e-13 (1e-10), angular momentum 6.6e-13 (1e-6), energy 1.6e-13 (1e-6); trapezoidal control drifts 8.8e-6 in energy; linear limit 7.6e-14 and ramp load 2.4e-14 (1e-9); pendulum energy 1.2e-14, damped balance 1.7e-14 (1e-6); default bits (B1, baseline_hashes) and the step's own bits (B3) unchanged; MU1 to MU8 caught by registered checks (MU4 by L2e, committed as a patch; MU8 by the bit record B3).

## Answers of the maintainer (2026-12-01), written by the lead

Question 1: option (a), MU8 counts as caught by B3, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Question 2: ADR 0514's sources are read under F-1141, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Question 3: the case-file key is the follow-up F-1142, as ADR 0514 proposed, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always); its schema golden needs the maintainer's word at merge. Merged at 0291d6e9; F-607 recorded done.
