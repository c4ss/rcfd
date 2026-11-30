# ADR 0928: F-519 registration: ADR 0428's checks of the sparse whirl state solver, run as registered with no amendment and with Q1 of the cube under ADR 0442's opt-in refinement

Status: **REGISTERED 2026-11-30, written before any code of F-519 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from the Addendum 1 of ADR 0428 and of ADR 0442, not measured again. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f519-sparse-whirl-unamended.md` ([the brief](briefs/f519-sparse-whirl-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f519-sparse-whirl-unamended`,
at the brief's commit f6abff3f (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f519-sparse-whirl-unamended-scratch`. This is a further registration of roadmap item F-519;
its parent is [ADR 0428](0428-f519-registration-sparse-whirl-state.md), whose checks it runs again, and the refinement it
registers from the start for Q1 of the cube is that of [ADR 0442](0442-f520-registration-far-mode-vectors.md) (F-520,
done).

## The item and the lead's decision

The acceptance of F-519 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. Above the loss of stiffness, the whirl state of a part above the dense cap by a shift-invert Arnoldi process on the state matrix of ADR 0416 with a sparse factor of K_eff - sigma M at a registered shift; on the cube of ADR 0416 and the disc sector of ADR 0420 the eigenvalues equal the dense state solver's within 1e-9 relative and the stability flags agree.

Its gap: "Check Q1 of the cube missed: 8.5e-8 against 1e-8 on far elastic mode vectors (diagnosed). Eigenvalue and flag
clauses are met. The far-mode vectors are refined by the opt-in option of F-520 (ADR 0442); the note gives no number for
the result."

The lead's decision of 2026-11-29 (in the brief): ADR 0428's checks are run again on main, with Q1 of the cube registered
from the start with F-520's opt-in refinement on and its limit unchanged at `1e-8`, and ADR 0428's other rows as it
registered them; the default path's bits stay as they are and there is no amendment, as ADRs 0855, 0856 and 0874 did for
F-683, F-633 and F-528, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).
ADR 0428's clauses are kept: **c1** every limit registered before the run; **c2** above the loss of stiffness, the whirl
state of a part above the dense cap (more than 1500 reduced unknowns) by a shift-invert Arnoldi process on the state
matrix of ADR 0416; **c3** with a sparse factor whose diagonal blocks are `K_eff - sigma M` at a registered shift; **c4**
on the cube of ADR 0416 the eigenvalues equal the dense state solver's within `1e-9` relative and the flags agree; **c5**
the same on the disc sector of ADR 0420; and the brief's additions to ADR 0428 (c6 to c8: the derivation, the indefinite
factor and its refusal, defaults bit-identical). ADR 0428's readings of "the eigenvalues", "the flags agree", "above the
loss of stiffness" and "a part above the dense cap" (its section "Readings") are kept unchanged. Scope ADR 0428 names as
not covered (its "Limits") is not this work's.

"ADR 0428's rows as it registered them" is read as the rows as they stood before ADR 0428's first run, that is with its
amendment 1 (written before any run: U1 replaced by U1b, the flag part conditional): those are the rows its registered
run measured. Amendment 2 of ADR 0428 was written after its run 1 (the Q1 miss); it is not taken here: Q1 of the cube is
registered from the start, with the limit of ADR 0428 (`1e-8`), on the refined modes (`SparseStateOptions::refine(true)`
of ADR 0442), which the active test `q1r_e1r_f1r_b1_k1_w1r_n1r_n2r_cube` of `si_rotating_whirl_state_refine.rs` asserts.
The other rows of the cube (E1, F1, L1, W1, I1, N2, N3) are asserted on the default path by the active test
`e1_f1_l1_w1_i1_n2_n3_cube_amended` of `si_rotating_whirl_state_sparse.rs`, whose rows are ADR 0428's as registered (the
test only leaves Q1 out, printing it). ADR 0428's record `e1_f1_l1_w1_q1_i1_n2_n3_cube_known_miss` is held by rule 2 and
is not run: its Q1 measures the default (unrefined) path, which this decision leaves bit for bit as it is, and its other
rows are the amended test's.

Q1 of the other set-ups (point masses and random problems, the disc sector and its full rotor, the ring MP) is run as ADR
0428 registered it, on the default path: those rows were met in ADR 0428's run and are asserted by the tests on main. The
refined residuals of the point masses and random problems (ADR 0442's Q2) and of the cube without Coriolis (its K3) are
also run, as rows of the same refine test file.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0428 in full (the acceptance and its clauses, the
readings, D1 to D5, the set-ups, the arithmetic, the checks A1 to R2, the controls N1 to N3, the mutations 1 to 8, the
decision rule, the limits, amendments 1 and 2, Addendum 1 and its remaining questions); ADR 0442 in full (D1 to D4, the
checks Q1R to R2, the controls, the mutations, Addendum 1, the remaining question on the default); ADR 0924 for the form;
`crates/rcfd-fem/tests/si_rotating_whirl_state_sparse.rs` (lines 1 to 60 and 245 to 898: `Checks`, the five tests);
`crates/rcfd-fem/tests/si_rotating_whirl_state_refine.rs` (lines 340 to 549: its three tests); the library on main at the
sites of the mutations, `crates/rcfd-fem/src/rotating/whirl/state/arnoldi.rs` (lines 170 to 580: `Op::apply`, `Op::form`,
`ritz`, `arnoldi`, `solve`; the constant `TOLERANCE` at line 26); the existing patch
`crates/rcfd-fem/tests/si_rotating_whirl_state.mutation.patch` (ADR 0416's file, none beside the two files of this work)
and `verify_patch` of `scripts/push_main.py`; the registration lint of `scripts/process_report.py` (`checks_table`,
`sec_r`); the roadmap entries of F-519 and F-520 (by a script); the test lists of `si_rotating_whirl.rs`,
`si_rotating_whirl_sparse.rs`, `si_rotating_whirl_state.rs` and `si_rotating_whirl_sector_state.rs`.

No arithmetic was done for this registration beyond the margins of the check table (limit over the measured number of the
parent's run, or for a lower bound the measured number over the limit).

## Design

No design of its own. The design is ADR 0428 D1 to D5 (the real operator `(C^2 + sigma I)^-1`, its one solve with the real
symmetric `R` whose diagonal blocks are `K_eff - sigma M`, the isotropic Arnoldi process, the unpivoted skyline factor and
its refusal, the interfaces) and, for the cube's mode vectors, ADR 0442 D1 to D4 (inverse iteration at each mode's own
eigenvalue with a complex band LU, opt-in). The code is the library on main and the test files on main, none changed. No
new test is written: every clause has a test on main (the table gives the assertion of each). Every row of a test prints
its number and `met`, `MISSED`, `as expected`, `NOT AS EXPECTED`, `holds` or `FAILS` (`Checks::le`, `gt`, `holds`, lines
29 to 54 of each file) before the test's one assertion (`Checks::finish`), so the miss of a row does not hide the others.

### The tests of the run

In `si_rotating_whirl_state_sparse.rs` (ADR 0428; 4 active, 1 ignored record not run):

- T-AL `p1_u1b_q1_i1_r1_n1_algebraic` (line 246): P1, U1b, Q1 (PM, RND), I1, R1, N1.
- T-CB `e1_f1_l1_w1_i1_n2_n3_cube_amended` (line 539): E1, F1, L1, W1, I1, N2, N3 on the cube.
- T-DS `e2_f2_e3_w1_q1_i1_r1_disc_sector` (line 744): E2, F2, L1 (DS), W1, E3, Q1 (DS, full), I1, R1.
- T-MP `a2_m1_m2_q1_i1_medium_ring` (line 841): A2, M1, M2, Q1 (MP), I1.

In `si_rotating_whirl_state_refine.rs` (ADR 0442; 3 active):

- T-QR `q1r_e1r_f1r_b1_k1_w1r_n1r_n2r_cube` (line 347): Q1 of the cube on the refined modes (its row `Q1R`, line 420),
  with ADR 0442's rows E1R, F1R, B1, K1, W1R, N1R, N2R in the same test.
- T-K3 `k3_b1_cluster_cube_without_coriolis` (line 451) and T-Q2 `q2_b1_algebraic` (line 503): ADR 0442's K3, Q2, B1.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-fem --release --test si_rotating_whirl_state_sparse --test si_rotating_whirl_state_refine --test
   si_rotating_whirl_state --test si_rotating_whirl_sector_state --test si_rotating_whirl_sparse --test si_rotating_whirl
   -- --test-threads=1 --nocapture` (every row below but S and B1; R2's files),
2. `cargo test -p rcfd-fem --release --lib` (R2), `cargo check -p rcfd-post --tests` (R2), `cargo test -p rcfd-api
   --release --test baseline_hashes` (B1), `git diff f6abff3f --stat -- crates` (S3), and the review of A2 by `grep` for
   `check_size` and `dense_of` in `arnoldi.rs` and `arnoldi/refine.rs`.

Every limit is ADR 0428's (amendment 1 for U1b), unchanged; the rows of T-QR, T-K3 and T-Q2 other than Q1 are ADR 0442's,
unchanged. Estimates are the measured numbers of ADR 0428's registered run (its Addendum 1), and for Q1 of the cube and
the rows of ADR 0442 that of ADR 0442's run (its Addendum 1); margins are limit over estimate, or estimate over limit for a
lower bound, and 1 for a check that holds or not. A bar written `abs(...)` below is the absolute value. The line is that
of the call that records the row.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | c1 | this registration committed alone, first, before any run | holds | rule 1; ADR 0428 A1 | holds | 1 | code verification |
| A2 | c2, c3 | MP: dense `whirl_state` refused `"unknowns"`, sparse more than 1500 unknowns, at least 20 eigenvalues, `loss` Some (T-MP, line 855); review: no `check_size` or `dense_of` in `arnoldi.rs` or `arnoldi/refine.rs`, `R` assembled with `-sigma M` diagonal blocks and factored by `SkylineLdlt::factor_with` (`arnoldi.rs` lines 488 to 520) | each | the acceptance of F-519; ADR 0428 A2 | 2112 unknowns, 20 eigenvalues, `Some(2)` | 1 | code verification |
| E1 | c4 | cube, CBI and CBA at 7 speeds, both shifts, count 6: returned eigenvalues against the dense state solver by ADR 0428's reading, boundary valid (T-CB, lines 578, 579) | `<= 1e-9` | the acceptance of F-519 | `1.59e-10` | 6.3 | code verification |
| F1 | c4 | the same 14 solves: sparse flag equals dense flag; Stable at CBI 1.2, 1.5, 2.0 and CBA 1.3, Unstable at CBA 1.05, 1.1, 1.18 (T-CB, lines 580, 585) | equal, each | the acceptance of F-519; ADR 0428 F1 | equal | 1 | code verification |
| L1 | c2 | cube `loss` equal to the dense `whirl_state`'s and Some (T-CB, line 590); DS some index lost at `Omega_T` (T-DS, line 794) | equal; each | ADR 0428 L1 | holds | 1 | code verification |
| W1 | c4, c5 | whirl numbers of matched modes with gap above `1e-3` against the dense ones: cube (T-CB, line 592), DS (T-DS, line 796) | `<= 1e-6` | ADR 0428 W1 | `1.6e-11`; `6.0e-12` | 6.2e4 | code verification |
| Q1c | c4 | cube, the 14 solves of E1 with `refine(true)`: the stored residual of every returned mode (T-QR, line 420) | `<= 1e-8` | ADR 0428 Q1 (limit unchanged); the brief (the refinement of ADR 0442 on) | `2.24e-10` (ADR 0442 Q1R) | 45 | code verification |
| Q1p | c4 | point masses and random problems, default path (T-AL, line 359) | `<= 1e-8` | ADR 0428 Q1 | `9.9e-14` | 1.0e5 | code verification |
| Q1d | c5 | DS and its full rotor, default path (T-DS, line 820) | `<= 1e-8` | ADR 0428 Q1 | `4.9e-11` | 204 | code verification |
| Q1m | c2 | MP, default path (T-MP, line 895) | `<= 1e-8` | ADR 0428 Q1 | `2.5e-11` | 400 | code verification |
| I1 | c2 | isotropy of every solve: PM and RND (T-AL, line 360), cube (T-CB, line 594), DS (T-DS, line 821), MP (T-MP, line 896) | `<= 1e-10` | ADR 0428 I1 | `1.5e-16` largest | 6.7e5 | code verification |
| E2 | c5 | DS at `Omega_T`, `k = 0 .. 3`, both shifts: against each index's dense `whirl_state`, boundary valid (T-DS, lines 782, 783) | `<= 1e-9` | the acceptance of F-519 | `4.35e-12` | 230 | code verification |
| F2 | c5 | the same 8 solves: index flags equal; combined sparse flags equal combined dense flags (T-DS, lines 784, 789) | equal | the acceptance of F-519; ADR 0428 F2 | equal | 1 | code verification |
| E3 | c5 | full rotor of DS (252 unknowns), both shifts: against the dense `whirl_state`, boundary valid, flags equal (T-DS, lines 817 to 819) | `<= 1e-9`; equal | ADR 0428 E3 | `1.28e-13`; equal | 7.8e3 | code verification |
| M1 | c2 | MP at `Omega_T,mp`: against the union of the dense sector state solutions, boundary valid (T-MP, lines 883, 884) | `<= 1e-8` | ADR 0428 M1 | `3.3e-13` | 3.0e4 | code verification |
| M2 | c2 | MP: sparse flag equals `Stability::combined` of the nine dense index flags where exercised (T-MP, line 891) | equal | ADR 0428 M2 | equal, exercised | 1 | code verification |
| P1 | c6 | PMI frequencies and PMA growth and frequency against the closed forms, relative to each; flags Stable and Unstable (T-AL, lines 270, 271, 301, 302) | `<= 1e-9`; each | ADR 0428 P1 | `4.9e-15` | 2.0e5 | code verification |
| U1b | c6 | RND: boundary valid, eigenvalues against `gyroscopic_state_eigen_dense`, flags equal where exercised (T-AL, lines 355, 356, 358) | `<= 1e-9`; equal where exercised | ADR 0428 U1b (amendment 1, before any run) | `6.7e-15`; 0 of 4 exercised | 1.5e5 | code verification |
| R1 | c7 | refusals: shift 0, -1, NaN; count 0 and n + 1; wrong size; `M = -I`; tolerance 0; zero pivot (T-AL, lines 369 to 406); harmonic 4, speed -1 (T-DS, lines 825, 830) | each its key | ADR 0428 R1 | each its key | 1 | code verification |
| N1 | c6 | `K = M = I_20`, `sigma = 0.25`: count 2 refused `"sparse_state_whirl"`; count 1 gives `+/- i` (T-AL, lines 412, 424) | refused; `<= 1e-12` | ADR 0428 N1 | refused; 0 | 1 | code verification |
| N2 | c4 | CBA 1.1, `sigma_a`: sparse without Coriolis against dense with it (T-CB, line 605) | `> 1e-2` | ADR 0428 N2 | `3.60` | 360 | code verification |
| N3 | c4 | CBI 1.5 without Coriolis: Unstable, growth against `sqrt(Omega^2 - omega_0^2)` and above `1e3` (T-CB, lines 616, 621) | `<= 1e-8`; `> 1e3` | ADR 0428 N3 | `9.7e-14`; `1118.034` | 1.0e5; 1.1 | code verification |
| RQ | c4, c8 | the other rows of T-QR (E1R `<= 1e-9`, F1R equal, B1 bitwise, K1 `<= 1e-8` with 3 far per solve, W1R `<= 1e-6`, N1R `> 1e-8`, N2R `> 1e-3`, lines 421 to 446), T-K3 (lines 486 to 498) and T-Q2 (lines 542, 543) | as ADR 0442 | ADR 0442 (its checks, unchanged) | ADR 0442's Addendum 1, all met | 1 | code verification |
| R2 | c8 | unedited and passing: the six whirl test files of run 1 (their ignored records not run) and `rcfd-fem --lib`; `cargo check -p rcfd-post --tests` | 0 failed; builds | ADR 0428 R2; rule 3 | 0 failed | 1 | unchanged default output |
| S3 | c8 | `git diff f6abff3f --stat -- crates` lists only the committed patch `crates/rcfd-fem/tests/si_rotating_whirl_state_sparse.mutation.patch` | as stated | rule 3; the brief (no library change) | as stated | 1 | unchanged default output |
| B1h | c8 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; the brief (the defaults' bits) | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

R2 differs from ADR 0428's R2 in scope, not in limit: ADR 0428 ran every test of `rcfd-fem`; rule 7 of version 6 forbids
a whole crate's integration tests to an agent, so R2 is the test files ADR 0428 named (`si_rotating_whirl_state`,
`si_rotating_whirl_sector_state`, `si_rotating_whirl_sparse`, `si_rotating_whirl`), its own file, ADR 0442's file and
`--lib`. B1h is added (the brief); ADR 0428 did not run it. Q1c measures the refined modes where ADR 0428's Q1 of the cube
measured the default ones; that is the lead's decision, recorded, not hidden. The default-path Q1 of the cube is printed by
T-CB as information (line 593) and recorded in the addendum; it is not a row.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), both before the registered run;
`cargo test -p rcfd-cli --release --test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check
docs/roadmap/proposals/0928-F-519.json` and `python scripts/process_report.py --check`. Each is made once; an output already
shown is not made again.

## Negative controls and planned mutations

The controls are N1 to N3 of the table (ADR 0428's), and ADR 0442's N1R and N2R inside RQ.

The mutations are ADR 0428's eight, written now against main (line numbers of f6abff3f in
`crates/rcfd-fem/src/rotating/whirl/state/arnoldi.rs`). "Caught" means at least one of the rows named fails in the mutant's
run (prints `MISSED`, `NOT AS EXPECTED` or `FAILS`, or its solve panics so that its test fails at that row).

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| Mu1 | `R` without `-sigma M`: the triplet at line 496 pushed with the value `0.0` | E1, E2, U1b, P1 |
| Mu2 | the right-hand side term `-G f~ / c` dropped: line 190 `-a - b / self.c` made `-a` | E1, P1, U1b |
| Mu3 (committed, rule 16) | `s^2 = 1/nu + sigma`: line 528 `inv[0] - sigma` made `inv[0] + sigma` | E1, P1, U1b |
| Mu4 | only `rho` returned: line 530 (`eigenvalues.push([-rho[0], -rho[1]])`) removed | E1, U1b |
| Mu5 | the sign of the `G / c` block of `Omega^` reversed: line 201 `p / self.c + q` made `-p / self.c + q` | E1, U1b |
| Mu6 | the mode of `-rho`: lines 547, 548 `u[k] + v[k]` made `u[k] - v[k]` | Q1 (any of Q1c, Q1p, Q1d, Q1m), W1 |
| Mu7 | `TOL = 1e-2`: line 26 `TOLERANCE` made `1e-2` | E2, M1 |
| Mu8 | the flag tolerance `0.1`: line 565 `STABILITY_TOLERANCE` made `0.1` | F1 |

The site of Mu3 is the eigenvalue of the returned mode (line 528); the convergence test in `ritz` (line 281) is not
mutated. Mu6 under `refine(true)` starts the refinement from the wrong vector, which inverse iteration at `rho` may correct;
that is why Mu6 must be caught by any row of Q1 or W1 (W1 runs on the default path), as ADR 0428 planned.

Mu3 is committed as `crates/rcfd-fem/tests/si_rotating_whirl_state_sparse.mutation.patch` (made with `git diff`), first
line `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test si_rotating_whirl_state_sparse
p1_u1b_q1_i1_r1_n1_algebraic`. That test exists, is not ignored, and runs P1, whose frequencies `Omega -/+ omega_0` change
by the shift's sign.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository so that `git diff --stat` is shown before each mutant run, the source
restored before the next, all built in the copy's `target/mutation`. For each, `si_rotating_whirl_state_sparse` and
`si_rotating_whirl_state_refine` are run once with `--no-fail-fast -- --test-threads=1 --nocapture`; the rows that print
`MISSED`, `NOT AS EXPECTED` or `FAILS` and the panics are recorded. Mu3 is applied in the copy by `git apply` of the
committed patch and its first line's command run there as well. A mutant that does not compile is not a run and is
reported as such. Separately, every committed `*.mutation.patch` file is checked to still apply to the branch head (`git
apply --check`).

## Size

Size (agent): done; 0; 0; 0; 190000

(Expected done: the library and the test files are those of ADR 0428's run and ADR 0442's, which met every row now
registered; Q1 of the cube on the refined modes measured 2.24e-10 in ADR 0442. No further registration. No heavy run: the
ring MP solve took under 1 s and its dense union under 2 s in ADR 0428; the mutation builds rebuild `rcfd-fem` in one copy.
No question for the maintainer expected beyond scope. Bytes to read: the brief's 65692 plus ADR 0442, ADR 0924 and the
test files, about 190000.)

## Decision rule

- **done** for F-519: every clause (c1 to c8: every row A1, A2, E1, F1, L1, W1, Q1c, Q1p, Q1d, Q1m, I1, E2, F2, E3, M1,
  M2, P1, U1b, R1, RQ, R2, S3, B1h, and every control N1 to N3 as expected) holds in its registered run, with no amendment
  of this registration; the defaults are bit-identical (R2, S3, B1h); and each of Mu1 to Mu8 is caught by at least one of
  the rows it must be caught by.
- **partial**: otherwise: a row or control missed (recorded as a miss with its number and its cause; by rule 2 it would be
  held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met
  only after an amendment, a row not run, or a mutation not caught by a row it must be caught by.
- **todo**: the test files could not be run.

## What is not covered

- What ADR 0428 lists under "Limits": the sparse flag certifies only the returned set; doubles beyond `+/- s` found only
  by rounding; no implicit restart; no pivoting in the indefinite factor; no real shifts; no wave sense, table over speeds,
  case-file or CLI switch; `WhirlSolver::Auto` not routed to the new solver.
- What ADR 0442 lists under its limits: the refinement is opt-in; the disc sector, its full rotor and the ring MP are not
  run with `refine(true)`; the band LU on the ring not measured.
- The default-path mode vectors of the cube's far elastic modes: their residual (8.466e-8 in ADR 0428's run 1) is not a
  row here; ADR 0428's record `e1_f1_l1_w1_q1_i1_n2_n3_cube_known_miss`, ADR 0427's record and heavy record in
  `si_rotating_whirl_sparse.rs` and ADR 0416's record in `si_rotating_whirl_state.rs` are not run (rule 2).

## Addendum 1: results (2026-11-30)

Commits: the registration 390c90cc (alone); the committed mutation Mu3, 01c29df7 (the patch file only); this addendum
with the proposal file. No library or test file changed, and nothing was amended. Before the run: `python
scripts/fmt_check.py rcfd-fem` (392 target files in 10 batches, exit 0) and `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings` (clean, exit 0). The registered run 1, made once, at 01c29df7 (log
`f519-sparse-whirl-unamended-scratch/run1.log`, exit 0): `si_rotating_whirl` 7 passed; `si_rotating_whirl_sector_state` 3
passed; `si_rotating_whirl_sparse` 4 passed, 2 ignored (ADR 0427's record and heavy record, not run);
`si_rotating_whirl_state` 7 passed, 1 ignored (ADR 0416's record, not run); `si_rotating_whirl_state_refine` 3 passed;
`si_rotating_whirl_state_sparse` 4 passed, 1 ignored (ADR 0428's record, not run). Run 2 (`run2.log`): `rcfd-fem --lib`
17 passed, 1 ignored (its own); `cargo check -p rcfd-post --tests` exit 0; `baseline_hashes` 3 passed, 1 ignored (its
own); `git diff f6abff3f --stat -- crates`: the patch file only (14 lines). The review of A2: `grep` finds no
`check_size` or `dense_of` in `arnoldi.rs` or `arnoldi/refine.rs` (exit 1). Every number below is the one run 1 printed;
each equals ADR 0428's Addendum 1 (and, for Q1c and RQ, ADR 0442's) to its printed digits. Derived speeds as ADR 0428:
DS `Omega_T = 2.784375417335e4` rad/s; MP `omega_mp = 1.552223654e3`, `Omega_T,mp = 2.718075855930e4` rad/s.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1 | holds | 390c90cc alone, first | yes |
| A2 | each | 2112 unknowns, dense refused `"unknowns"`, 20 eigenvalues, loss `Some(2)`; review holds; sparse solve 1.11 s, dense union 3.49 s | yes |
| E1 | `<= 1e-9` | `1.592e-10`, every boundary valid | yes |
| F1 | equal, each | equal; as expected at every speed | yes |
| L1 | equal; each | cube equal and Some; DS an index lost | yes |
| W1 | `<= 1e-6` | cube `1.599e-11` (84 modes); DS `5.955e-12` (64 modes) | yes |
| Q1c | `<= 1e-8` | `2.236e-10` (refined, 14 solves) | yes |
| Q1p | `<= 1e-8` | `9.862e-14` | yes |
| Q1d | `<= 1e-8` | `4.935e-11` | yes |
| Q1m | `<= 1e-8` | `2.530e-11` | yes |
| I1 | `<= 1e-10` | PM and RND `1.495e-16`, cube `1.212e-16`, DS `7.925e-17`, MP `3.503e-17` | yes |
| E2 | `<= 1e-9` | `4.354e-12`, every boundary valid | yes |
| F2 | equal | index and rotor flags equal | yes |
| E3 | `<= 1e-9`; equal | `1.279e-13`; flags equal | yes |
| M1 | `<= 1e-8` | `3.325e-13`, boundary valid | yes |
| M2 | equal | equal (sparse Stable, union Stable; exercised) | yes |
| P1 | `<= 1e-9`; each | PMI `4.885e-15` Stable; PMA `3.553e-15` Unstable | yes |
| U1b | `<= 1e-9`; equal where exercised | `6.659e-15`, boundaries valid; flags exercised on 0 of 4 (as ADR 0428) | yes |
| R1 | each its key | every key as registered | yes |
| N1 | refused; `<= 1e-12` | refused (`"2 Ritz values not converged in 1 Arnoldi steps (breakdown)"`); 0 | as expected |
| N2 | `> 1e-2` | `3.601` | as expected |
| N3 | `<= 1e-8`; `> 1e3` | Unstable; `9.726e-14`; `1118.034` | as expected |
| RQ | as ADR 0442 | E1R `1.592e-10`, F1R equal, B1 bitwise (cube, N3C, PM and RND), K1 `3.331e-16` (84 modes, 3 far each), W1R `1.502e-12`, N1R `8.466e-8` as expected, N2R 6 pairs `1.0` as expected, K3 `6.470e-13` with 4 clusters and cosine `4.1e-17`, Q2 `1.796e-15` | yes |
| R2 | 0 failed; builds | the six files 28 passed, 0 failed (4 records not run); `--lib` 17 passed; `rcfd-post` builds | yes |
| S3 | as stated | the patch file only | yes |
| B1h | pass | 3 passed, 1 ignored | yes |

Information, not a row: T-CB printed the default-path Q1 of the cube as `8.466e-8` (line 593), the number of ADR 0428's
miss, unchanged, as the lead's decision leaves the default bits as they are.

All 172 committed `*.mutation.patch` files apply to 01c29df7 (`git apply --check`).

**Mutations** (one `git archive` copy of 01c29df7 made a git repository, `mutate.py`, target `target/mutation` in the
copy; `git diff --stat` shown before each run and empty after each restore, one `Compiling rcfd-fem` per mutant, every
mutant compiled; logs `mut_Mu*.log` in the scratch folder; each run once):

| Id | Must be caught by | Caught by (rows that printed `MISSED`, `NOT AS EXPECTED` or `FAILS`) | As registered |
| --- | --- | --- | --- |
| Mu1 `R` without `-sigma M` | E1, E2, U1b, P1 | E1 `68.6`, E2 `0.39`, E3, U1b `0.62`, P1, F1, M1, Q1c, Q1d, Q1m, Q1p, N3, RQ; T-AL then panics at R1 (the zero pivot no longer refused) | yes |
| Mu2 `-G f~ / c` dropped | E1, P1, U1b | E1 `13.0`, P1 `1.0` and PMI flag, U1b `0.30`, F1, E2, F2, E3, M1, M2, Q1c, Q1d, Q1m, Q1p, RQ | yes |
| Mu3 `s^2 = 1/nu + sigma` (committed) | E1, P1, U1b | E1 `50.2`, P1 `0.29`, U1b `2.0`, F1, E2, F2, E3, M1, M2, N1, N3, Q1c, Q1d, Q1m, Q1p, RQ; the patch's own command in the copy: exit 101 | yes |
| Mu4 only `rho` returned | E1, U1b | E1 `1795`, U1b (boundary and `1.9`), A2 (10 eigenvalues), E2, E3, M1, N1, RQ (E1R) | yes |
| Mu5 sign of `G / c` in `Omega^` | E1, U1b | E1 `22.4`, U1b `0.45`, F1, E2, F2, E3, M1, P1, Q1c, Q1d, Q1m, Q1p, RQ | yes |
| Mu6 mode of `-rho` | Q1 (any), W1 | W1 cube `2.0`, W1 DS `2.0`, Q1p `1.0`, Q1d `1.0`, Q1m `1.0`; not Q1c and not RQ (the refinement at `rho` corrects the vector, as registered) | yes |
| Mu7 `TOL = 1e-2` | E2, M1 | E2 `2.1e-3`, M1 `4.6e-6`, E1, E3, U1b, Q1c, Q1d, Q1m, Q1p, RQ | yes |
| Mu8 flag tolerance 0.1 | F1 | F1, N3 (flag), P1 (PMA flag), RQ (F1R) | yes |

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. `cargo test -p rcfd-cli
--release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are
run after this addendum is committed, and their results are in the report to the lead (an ADR is not edited after its
commit).

What was not run: the four ignored tests of the six files (ADR 0428's record, ADR 0427's record and heavy record, ADR
0416's record), as rule 2 holds them.

Size (actual): done; 0; 0; 0; 195000

**Decision by the registered rule: done.** Every row A1, A2, E1, F1, L1, W1, Q1c, Q1p, Q1d, Q1m, I1, E2, F2, E3, M1, M2,
P1, U1b, R1, RQ, R2, S3 and B1h holds in the one registered run, with no amendment of this registration, and the controls
N1 to N3 came out as expected; the defaults are bit-identical (R2, S3, B1h); each of Mu1 to Mu8 is caught by a row it had
to be caught by. F-519's acceptance is met clause by clause: the 2112-unknown ring above the dense cap and above its loss
of stiffness is solved by the shift-invert Arnoldi process with one skyline factor whose diagonal blocks are `K_eff -
sigma M`, and matches the dense sector union within `3.3e-13`; the eigenvalues equal the dense state solver's within
`1.6e-10` on the cube and `4.4e-12` on the disc sector, with the flags equal; and every stored mode residual is within
`1e-8`, the cube's on the refined modes (`2.2e-10`).

### Open questions for the maintainer

1. **The default of the refinement.** The cube's mode residual meets `1e-8` only with `SparseStateOptions::refine(true)`;
   the default path still gives `8.466e-8` on its far elastic modes. Options: (a) keep the refinement opt-in, as the lead's
   decision registered it; (b) a new item that makes it the default, which changes the default mode vectors of the sparse
   state solver (no hash table or golden reads them). Recommendation (a) for F-519; (b) is ADR 0442's remaining question 1
   and changes a default result, so by rule 6 it is not taken here and stays the maintainer's.
2. **Scope of the refined check.** The disc sector, its full rotor and the ring are not run with `refine(true)` (their
   default residuals are already within `5e-11`). Options: (a) leave it; (b) a follow-up running them refined.
   Recommendation (a): no clause of F-519 needs it.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0928, 2026-11-30, done: ADR 0428's checks run again on main as registered, with Q1 of the cube registered from the start on the modes refined by ADR 0442's opt-in, no amendment and no change of library or test; the 2112-unknown ring above the dense cap and the loss of stiffness matches the dense sector union within 3.3e-13; eigenvalues equal the dense state solver's within 1.6e-10 on the cube and 4.4e-12 on the disc sector (limit 1e-9), flags equal; every stored mode residual within 1e-8 (cube refined 2.2e-10; the default-path cube vectors stay at 8.5e-8); defaults bit-identical (baseline_hashes pass), eight of eight mutations caught (s^2 = 1/nu + sigma committed as a patch).

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1: the refinement stays opt-in; making it the default changes a default result and is the maintainer's. Question 2: no, no clause needs the other models refined.

Merged at e5eecb7e.
