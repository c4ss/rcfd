# ADR 0874: F-528 registration: ADR 0543's checks of the direct harmonic solve on the transformation path and with a pre-stress, run as registered with no amendment

Status: **REGISTERED 2026-11-29, written before any code of F-528 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0543's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f528-direct-harmonic-transformation-unamended.md`
([the brief](briefs/f528-direct-harmonic-transformation-unamended.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6 (the brief's header line says "Rules version: 5"; its text and the
lead's notes name version 6, which is the version in the repository, and that is the one followed). Branch
`f528-direct-harmonic-transformation-unamended`, at the brief's commit e2b749c0 (equal to `origin/main` when this was
written). Scratch folder `E:/projects/cfd/w49i-work/f528-direct-harmonic-transformation-unamended-scratch`. This is a
further registration of roadmap item F-528; its parent is
[ADR 0543](0543-f528-registration-direct-harmonic-solve-on-the-transformation-path-and-with-pre-stress.md), whose checks
it runs again.

## The item and the lead's decision

The acceptance of F-528 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The direct harmonic solve of ADR 0448 takes linear constraints, rigid sets and elastic supports through the transformation u = T q (complex right-hand side T^T F, response T q) and a pre-stress as the added stiffness K_sigma: a bar on a nodal spring at the tip equals the 1-D chain with that spring within 1e-8; a model with a rigid set equals the same model with the set's nodes merged within 1e-8; with a pre-stress the undamped direct solve equals the F-399 mode superposition with the pre-stressed basis and all modes within 1e-8; defaults bit-identical.

Its gap: "No measured clause is missing. Mutation M2 (T^T F replaced) was not caught by the registered checks and was
caught only by RY2 added by amendment 1; there is no case-file key for direct harmonic analysis. The maintainer decides
done."

The lead's decision of 2026-11-29 (in the brief): ADR 0543's checks are run again on main, with RY2 registered from the
start and no amendment, as ADRs 0855 and 0856 did for F-683 and F-633, on the maintainer's standing instruction of
2026-11-26 (go with the recommended option always). ADR 0543's clauses are kept: **c0** every limit registered; **c1**
linear constraints, rigid sets and elastic supports through `u = T q`, right-hand side `T^T F`, response `T q`; **c2** a
pre-stress as the added `K_sigma`; **c3** the bar on a tip spring against the 1-D chain within `1e-8`; **c4** a rigid set
against the model with the set's nodes merged within `1e-8`; **c5** the pre-stressed undamped direct solve against F-399
with the pre-stressed basis and all modes within `1e-8`; **c6** defaults bit-identical. A case-file key for this path is not
this work's (the brief; the solid case file's direct harmonic table is F-435, ADR 0869).

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0543 in full (the acceptance and its clauses c0 to c6,
D1 to D7, the arithmetic, the checks, the controls N1 to N3, the mutations M1 to M10, the decision rule, amendment 1 with
RY2, Addendum 1 with its diagnosis of M2, its remaining questions and roadmap entries); the test file on main
`crates/rcfd-fem/tests/sa_harmonic_direct_tp.rs` in full (886 lines); the default-bits record
`crates/rcfd-fem/tests/sa_harmonic_direct_tp_default_bits.rs` (228 lines; its head and the test body, lines 1 to 30 and
125 to 228); the head of `crates/rcfd-fem/tests/sa_harmonic_direct_bm_default_bits.rs` (F-619's B0 of ADR 0565, which
records the bits of ADR 0543's transformation path) and the names and `#[ignore]` lines of
`crates/rcfd-fem/tests/sa_harmonic_direct.rs`; `crates/rcfd-fem/src/harmonic_direct.rs` at the sites of the mutations
(`dynamic_entry`, lines 437 to 458; the pre-stress in `DirectHarmonic::new`, lines 789 to 803; `value`, lines 1150 to
1173; `transformed`, lines 1432 to 1554; `solve_transformed_full`, lines 1605 to 1723) and the signatures of
`Transformation::{independent, expand, transpose_times}` in `crates/rcfd-fem/src/mpc.rs`;
[ADR 0565](0565-f619-registration-direct-harmonic-base-motion-and-reference-response-on-the-transformation-path.md)
(F-619) at its rows that touch ADR 0543 (its D4 keeps `response_with_base` and its refusal on the transformation path, so
RT1 is still the code on main); [ADR 0855](0855-f683-registration-adr-0611-checks-run-unamended.md) for the form;
[the tolerance table](../process/tolerances.md); `verify_patch` of `scripts/push_main.py`; the list of committed
`*.mutation.patch` files under `crates/rcfd-fem/tests/` (none for this test file); the roadmap entry of F-528 (by a
script).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0543's measured number,
or for a lower bound the measured number over the limit).

## Design

No design of its own. The design is ADR 0543 D1 to D7 (the operator on the transformation path, how each term transforms,
the extended pattern, the refusals, the pre-stress, the opt-in, the default bits); the code is the library on main and the
test files on main, none changed. No new test is written: every clause of the acceptance has a test on main (the table
below gives the assertion of each), and RY2, which ADR 0543 added by amendment, is on main as
`ry2_load_on_a_dependent_unknown` (line 859) and is registered here from the start.

### The models (named before the run)

As the test file builds them, the models of ADR 0543's "Checks" section: the bar `bar_on(bar_mesh())` (line 152; 80 Hex8,
`nu = 0`, `y, z` held on `all`, `x` held on `xmin`), the sprung bar `sprung_bar()` (line 163; `NodalSpring("xmax", 0,
EA/(4L))`), the foundation bar (line 431; `Foundation("xmax", E/L)`), the split bar (line 464; cut at `x = 0.5`, rigid set
`junction`); the cantilever `cantilever()` (line 244), the merged model `merged()` (line 249; rigid set on the 9 junction
nodes at `x = 0.3`, `NodalSpring("xmax", 2, 1e6)`), the split cantilever `split_cantilever()` (line 258; 18 junction
nodes); the loads `bar_tip_load` (line 169) and `c_load` (line 277, with the load on the dependent junction node `J` when
its second argument is `true`); the references `chain` (line 180, complex Thomas algorithm) and `all_modes` (line 315,
every eigenpair of the dense reduced pencil) with `modal` (line 339, `HarmonicSolver` without static correction).

### The tests of the run

All tests of `sa_harmonic_direct_tp.rs` (none is ignored):

- T-K `k1_fd1_n2_spring_and_foundation_against_the_chain` (line 394): K1a to K1g, FD1, N2.
- T-RS1 `rs1_rigid_set_bar_against_the_merged_bar` (line 461): RS1a to RS1c.
- T-RS2 `rs2_n3_ry1_rigid_set_cantilever_and_rayleigh` (line 486): RS2a to RS2c, N3, RY1a to RY1d.
- T-P1 `p1_p3_z1_n1_prestress` (line 540): P1a to P1c, N1a to N1c, P3a, P3b, Z1.
- T-P2 `p2_prestress_on_the_transformation_path` (line 603): P2a to P2c.
- T-T1 `t1_threads_give_the_same_bits` (line 627): T1 on K1b, RS2b, P2b.
- T-RT `rt1_to_rt5_refusals_of_the_transformation_path` (line 676): RT1 to RT5.
- T-R `r1_to_r11_refusals_f528` (line 735): R1 to R11 with R9'.
- T-RY2 `ry2_load_on_a_dependent_unknown` (line 859): RY2a, RY2b.

and `b0_default_bits_of_the_base` of `sa_harmonic_direct_tp_default_bits.rs` (line 131): B0. Each row prints its number
and `met` or `MISSED` (`Checks::at_most`, `at_least`, `holds`, lines 38 to 63) before the test's one assertion
(`Checks::finish`, line 65), so a miss of one row does not hide the others of its test. Every aggregated error is tested
finite before its limit (`value.is_finite() && ...`, lines 39 and 49): row F1.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

`cargo test -p rcfd-fem --release --test sa_harmonic_direct_tp --test sa_harmonic_direct_tp_default_bits --test sa_harmonic_direct --test sa_harmonic_direct_bm_default_bits -- --test-threads=1 --nocapture`

(the last two files are row B2), then once each `cargo test -p rcfd-fem --release --lib` (B2) and `cargo test -p rcfd-api
--release --test baseline_hashes` (B1).

Every limit is ADR 0543's, unchanged. Estimates are ADR 0543's measured numbers of its registered run (largest over the
rows of the check; for a lower bound the smallest); margins are limit over estimate, or estimate over limit for a lower
bound. The line is that of the call that records the row in the test file.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| B0 | c6 | the 9 digests of 498b5417 of the plain path (bar constant loss, bar table, two-material bar, cantilever Rayleigh and dashpots, its stress, bar base motion, viscoelastic bar, supernodal factor, refusal message): `sa_harmonic_direct_tp_default_bits.rs`, assertion line 226 | 0 digests differ | the acceptance of F-528 (defaults bit-identical); tolerance table, "Bit-identity of default output" | 0 | 1 | unchanged default output |
| K1a..c | c1, c3 | sprung bar, loss 0.02, 0.5, 1.0, 1.5 `w1`, every axial unknown against the 1-D chain with the tip spring `3.2e8` (T-K, line 408) | `<= 1e-8` | the acceptance of F-528 | `3.37e-13` | 3.0e4 | code verification |
| K1d..f | c1, c3 | the same undamped, 0.5, 1.5, 2.5 `w1` (T-K, line 419) | `<= 1e-8` | the acceptance of F-528 | `1.57e-13` | 6.4e4 | code verification |
| K1g | c1, c3 | the same undamped with the tip dashpot `0.1 A sqrt(E rho)`, 1.0 `w1`, against the chain with spring and dashpot (T-K, line 429) | `<= 1e-8` | the acceptance of F-528 | `3.89e-13` | 2.6e4 | code verification |
| FD1 | c1 | foundation bar, loss 0.02, 1.0 `w1`, against the chain of K1b (T-K, line 441) | `<= 1e-8` | ADR 0543 FD1; tolerance table, "Same discrete problem by two routes" | `3.32e-13` | 3.0e4 | code verification |
| RS1a..c | c1, c4 | split bar with the rigid set against the merged bar (plain path), loss 0.02, 0.5, 1.0, 1.5 `w1` (T-RS1, line 476) | `<= 1e-8` | the acceptance of F-528 | `1.10e-12` | 9.1e3 | code verification |
| RS2a..c | c1, c4 | split cantilever against the merged model, both with the rigid set, spring, loss, Rayleigh, dashpot on `J`, load on `J`; 0.5, 1.7, 2.5 `w_1` (T-RS2, line 500) | `<= 1e-8` | the acceptance of F-528 | `2.44e-14` | 4.1e5 | code verification |
| RY1a..d | c1 | merged model, Rayleigh, tip load, 0.5, 1.0, 1.7, 2.5 `w_1`: direct against F-399 with all 141 modes (T-RS2, line 534) | `<= 1e-8` | ADR 0543 RY1; tolerance table, "Same discrete problem by two routes" | `9.09e-11` | 110 | code verification |
| RY2a..b | c1 | RY1 with the load of RS2 (tip load plus the load on the dependent node `J`), 0.5 and 1.7 `w_1` (T-RY2, line 879) | `<= 1e-8` | ADR 0543 amendment 1 RY2; tolerance table, "Same discrete problem by two routes" | `4.08e-12` | 2.5e3 | code verification |
| P1a..c | c2, c5 | cantilever with `Prestress::uniform([2e8, 0, ...])`, undamped, 0.5, 1.7, 2.5 `w_1`: direct against F-399 with all 162 pre-stressed modes (T-P1, line 555) | `<= 1e-8` | the acceptance of F-528 | `8.21e-12` | 1.2e3 | code verification |
| P2a..c | c1, c2, c5 | the merged model with the pre-stress, undamped, against all 141 modes of `T^T (K + K_s + K_sigma) T, T^T M T` (T-P2, line 617) | `<= 1e-8` | the acceptance of F-528 | `5.85e-12` | 1.7e3 | code verification |
| P3a..b | c2 | P1 with Rayleigh, `beta` on `K + K_sigma`, 1.0 and 2.5 `w_1` (T-P1, line 584) | `<= 1e-8` | ADR 0543 P3; tolerance table, "Same discrete problem by two routes" | `1.41e-10` | 71 | code verification |
| Z1 | c2 | P1a with a zero pre-stress against none (T-P1, line 594) | `<= 1e-14` | ADR 0543 Z1 (exact zeros added; tighter than the table's `1e-12` where only rounding separates) | 0 | unbounded | code verification |
| T1 | c1 (D3) | K1b, RS2b, P2b with 1 and 8 assembly threads (T-T1, lines 641, 655, 671) | 0 values differ | ADR 0543 T1; tolerance table, "Bit-identity of default output" | 0 | 1 | code verification |
| F1 | c0 | every aggregated error above finite (lines 39, 49) | finite | ADR 0543 F1 (the brief of ADR 0543) | finite | 1 | code verification |
| RT1 | c1 (D4) | merged model, `response_with_base`: key `"base motion"`, "transformation path" (T-RT, line 682) | as stated | ADR 0543 RT1 | as stated | 1 | code verification |
| RT2 | c1 (D4) | merged model, supernodal factor: key `"solver"`, "transformation path" (T-RT, line 689) | as stated | ADR 0543 RT2 | as stated | 1 | code verification |
| RT3 | c1 (D4) | cyclic constraint: key `"constraint"`, "Cyclic" (T-RT, line 702) | as stated | ADR 0543 RT3 | as stated | 1 | code verification |
| RT4 | c1 (D4) | `Linear` value `1e-3`: key `"constraint"`, "takes zero values only" (T-RT, line 713) | as stated | ADR 0543 RT4 | as stated | 1 | code verification |
| RT5 | c2 (D5) | a pre-stress of another model refused (T-RT, line 722) | refused | ADR 0543 RT5 | refused | 1 | code verification |
| R1..R11' | c6 (D7) | the refusals of ADR 0448 amendment 2, R9' the sprung bar accepted and finite (T-R, lines 739 to 853) | as stated | ADR 0543 R1..R11'; ADR 0448 amendment 2 | as stated | 1 | unchanged default output |
| B1 | c6 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B2 | c6 | the existing tests unedited and passing: `sa_harmonic_direct` (ADR 0448; its three ignored records not run), `sa_harmonic_direct_bm_default_bits` (ADR 0565 B0, the bits of ADR 0543's transformation path), `rcfd-fem --lib` | pass | rule 3; ADR 0543 (no library change here) | pass | 1 | unchanged default output |
| B3 | c6 | `git diff e2b749c0 --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/sa_harmonic_direct_tp.mutation.patch` | as stated | rule 3 | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` (the batched `cargo fmt -p rcfd-fem --check`; if it stops
with os error 206, `rustfmt --check` on the files) and `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`
(the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release --test
docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and
`python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls, ADR 0543's, each must show a difference so that the equality checks are not vacuous:

| Id | Set-up (test, line) | Limit | Source | Estimate | Margin |
|---|---|---|---|---|---|
| N1a..c | P1a..c against the same solve without the pre-stress (T-P1, line 561) | `>= 1e-2` each | ADR 0543 N1 | `1.59e-2` | 1.6 |
| N2 | K1a against the bar without the spring (T-K, line 456) | `>= 1e-2` | ADR 0543 N2 | `1.27` | 127 |
| N3 | RS2b split model with the rigid set against the merged model without it (T-RS2, line 512) | `>= 1e-5` | ADR 0543 N3 | `3.73e-3` | 373 |

The mutations are ADR 0543's ten, written now against `crates/rcfd-fem/src/harmonic_direct.rs` on main (line numbers of
e2b749c0). The catchers are the registered rows that must fail; ADR 0543 Addendum 1 diagnosed that RS2 compares two solves
of the same path and cannot catch a mutation of it, so RS2 is not named as a catcher, and RY2 is named for M2 (and M1, M7,
M9) from the start.

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| M1 | response not expanded: in `solve_transformed_full` (lines 1710, 1711) `x = expand(q)` replaced by a zero vector with `x[independent[r]] = q[r]` | RS1, RY1, RY2, P2 |
| M2 (committed, rule 16) | right-hand side `F` at the independent unknowns instead of `T^T F`: the `None` branch (lines 1640 to 1643) gives `b[r] = F[independent[r]]` for a mesh unknown, `0` for a reference unknown | RY2 |
| M3 | supports not added: in `transformed` the loop that puts the support triplets into `ks` (lines 1480 to 1482) removed | K1, FD1, RY1, RY2, P2 |
| M4 | supports times the coefficient of the first stiffness part: in `dynamic_entry` (line 454) `v += C64::from_real(extra[p])` -> `v += coef[0].scale(extra[p])` | K1a..c, FD1 |
| M5 | `K_sigma` omitted on the plain path: in `value` (line 1161) `v += C64::from_real(g[p]);` removed | P1, P3, N1 |
| M6 | `K_sigma` with the opposite sign: in `new` (line 800) `Some(kg.val)` -> the negated values | P1, P3, P2 |
| M7 | `beta` on `K_0` only: in `value` (line 1162) `self.k_total[p] + g[p]` -> `self.k_total[p]`, and in `transformed` the loop that adds `extra` to `beta` (lines 1494 to 1496) removed | RY1, RY2, P3 |
| M8 | dashpots dropped on the transformation path: in `transformed` the loop that puts `cd` into `c_d` (lines 1484 to 1486) removed | K1g |
| M9 | the imaginary part of the right-hand side dropped on the transformation path: line 1642 `t.tr.transpose_times(&extend(load.im()))` -> a zero vector | RY1, RY2, P2 |
| M10 | `K_sigma` omitted on the transformation path: in `transformed` the `if let Some(g) = geometric` block (lines 1488 to 1492) removed | P2 |

M2 is committed as `crates/rcfd-fem/tests/sa_harmonic_direct_tp.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_harmonic_direct_tp
ry2_load_on_a_dependent_unknown`. It is the mutation that ADR 0543's registered checks missed; committing it keeps the push
script watching that RY2 still sees it.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next, all built in the copy's `target/mutation` (separate
from the worktree's target, so no mutant binary meets an unpatched run). For each, `sa_harmonic_direct_tp` is run once
with `--no-fail-fast -- --test-threads=1 --nocapture`, and the rows that print `MISSED` are recorded. M2 is applied in the
copy by `git apply` of the committed patch and its first line's command run there as well. Separately, every committed
`crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`), as the lead asked.

## Size

Size (agent): done; 0; 0; 0; 130000

(Expected done: the library and the test files are those of ADR 0543's run with RY2, which met every row; no amendment is
expected. No further registration. No heavy run: the test files are ordinary release tests with dense eigensolutions of
order 162 at most; the mutation builds rebuild `rcfd-fem` in one copy. No question for the maintainer expected. Bytes to
read: the brief's 49321 plus the test file (about 37000), the sites of `harmonic_direct.rs`, ADR 0855 and the tolerance
table.)

## Decision rule

- **done** for F-528: every clause (c0 to c6: every row B0 to B3 and every control N1 to N3) holds in its registered run,
  with no amendment of this registration; the defaults are bit-identical (B0, R1..R11', B1 to B3); and each of M1 to M10 is
  caught by at least one of the rows it must be caught by.
- **partial**: otherwise: a row or control missed (recorded as a miss with its number and its cause; by rule 2 it would be
  held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met
  only after an amendment, a row not run, or a mutation not caught by a row it must be caught by.
- **todo**: the test files could not be run.

## What is not covered

- What ADR 0543 lists under "Limits (not covered)", less what F-619 (ADR 0565) has since added: cyclic constraints,
  non-zero constraint values and the supernodal factor on the transformation path stay refused; supports are undamped; a
  pre-stress beyond the buckling load is not detected; beams and shells as the direct solve's model check has them.
- A case-file key for the direct harmonic solve on this path (the brief: not this work's).
- ADR 0448's ignored records in `sa_harmonic_direct.rs` (lines 297, 537, 660) are not run, as rule 2 holds them.

## Addendum 1: results (2026-11-29)

Commits: the registration 1aa02d2f (alone); the committed mutation M2, 98fefb58 (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered run, made once, at 98fefb58
(log `f528-direct-harmonic-transformation-unamended-scratch/run1.log`): `sa_harmonic_direct_tp` 9 passed, 0 failed, 0
ignored; `sa_harmonic_direct_tp_default_bits` 1 passed; `sa_harmonic_direct` 8 passed, 3 ignored (ADR 0448's records, not
run); `sa_harmonic_direct_bm_default_bits` 1 passed. Every number below is the one that run printed; each equals ADR
0543's Addendum 1 to its printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| B0 | 0 digests differ | 0 of 9 differ | yes |
| K1a..c | `<= 1e-8` | `1.40e-13`, `3.37e-13`, `2.60e-13` | yes |
| K1d..f | `<= 1e-8` | `1.57e-13`, `8.73e-14`, `1.45e-13` | yes |
| K1g | `<= 1e-8` | `3.89e-13` | yes |
| FD1 | `<= 1e-8` | `3.32e-13` | yes |
| RS1a..c | `<= 1e-8` | `8.32e-16`, `1.10e-12`, `6.56e-15` | yes |
| RS2a..c | `<= 1e-8` | `2.44e-14`, `1.19e-14`, `1.31e-14` (`w_1 = 1700.84` rad/s) | yes |
| RY1a..d | `<= 1e-8` | `3.90e-12`, `9.09e-11`, `1.26e-12`, `6.38e-13` (141 modes) | yes |
| RY2a..b | `<= 1e-8` | `4.08e-12`, `1.32e-12` | yes |
| P1a..c | `<= 1e-8` | `8.21e-12`, `3.42e-12`, `1.62e-12` (162 modes, `w_1 = 1784.24` rad/s) | yes |
| P2a..c | `<= 1e-8` | `5.85e-12`, `2.63e-12`, `8.91e-13` (141 modes, `w_1 = 1791.52` rad/s) | yes |
| P3a..b | `<= 1e-8` | `1.41e-10`, `1.69e-12` | yes |
| Z1 | `<= 1e-14` | 0 | yes |
| T1 | 0 values differ | 0, 0, 0 (K1b, RS2b, P2b) | yes |
| F1 | finite | finite in every row | yes |
| RT1..RT4 | as stated | keys `base motion`, `solver`, `constraint` ("Cyclic"), `constraint` ("takes zero values only") with the stated texts | yes |
| RT5 | refused | refused, key `prestress` (length 11, expected 25) | yes |
| R1..R11' | as stated | every row as stated; R9' accepted and finite | yes |
| N1a..c | `>= 1e-2` | `0.163`, `4.43e-2`, `1.59e-2` | yes |
| N2 | `>= 1e-2` | `1.27` | yes |
| N3 | `>= 1e-5` | `3.73e-3` | yes |
| B1 | pass | `baseline_hashes`: 3 passed, 1 ignored (its own, unchanged) | yes |
| B2 | pass | `sa_harmonic_direct` 8 passed (3 ignored records), `sa_harmonic_direct_bm_default_bits` 1 passed, `rcfd-fem --lib` 17 passed, 1 ignored (its own) | yes |
| B3 | as stated | `git diff e2b749c0 --stat -- crates`: the patch file only (21 lines) | yes |

`python scripts/fmt_check.py rcfd-fem`: 385 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: clean. All 94 committed `crates/*/tests/*.mutation.patch` files apply to 98fefb58 (`git
apply --check`).

**Mutations** (one `git archive` copy of 98fefb58, `mutate.py`, target `target/mutation` in the copy, one `Compiling
rcfd-fem` per mutation in each log; `mut_M*.log` in the scratch folder; each run once with `--no-fail-fast`):

| Id | Must be caught by | Caught by (rows that printed `MISSED`) | As registered |
| --- | --- | --- | --- |
| M1 response not expanded | RS1, RY1, RY2, P2 | RS1a..c (0.54 to 0.92), RY1a..d, RY2a..b, P2a..c | yes |
| M2 `F` at the independent unknowns | RY2 | RY2a..b (`9.88e-2`, `0.199`), alone; also by the committed patch's own command in the copy (exit 101) | yes |
| M3 supports not added | K1, FD1, RY1, RY2, P2 | K1a..g, FD1, RY1, RY2, P2, and the control N2 (0) | yes |
| M4 supports times the first part's coefficient | K1a..c, FD1 | K1a..c (`1.1e-2` to `2.0e-2`), FD1 | yes |
| M5 `K_sigma` omitted, plain path | P1, P3, N1 | P1a..c, P3a..b, N1a..c (0) | yes |
| M6 `K_sigma` sign flipped | P1, P3, P2 | P1a..c, P3a..b, P2a..c | yes |
| M7 `beta` on `K_0` only | RY1, RY2, P3 | RY1a..d, RY2a..b, P3a..b | yes |
| M8 dashpots dropped, transformation path | K1g | K1g (`0.157`) | yes |
| M9 imaginary right-hand side dropped | RY1, RY2, P2 | RY1a..d, RY2a..b, P2a..c (about `0.196`) | yes |
| M10 `K_sigma` omitted, transformation path | P2 | P2a..c | yes |

RS2 caught none of them, as ADR 0543's diagnosis said it could not, and it was not named as a catcher.

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. `cargo test -p rcfd-cli
--release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are
run after this addendum is committed, and their results are in the report to the lead (an ADR is not edited after its
commit).

What was not run: ADR 0448's three ignored records in `sa_harmonic_direct.rs` (rule 2, as registered).

Size (actual): done; 0; 0; 0; 135000

**Decision by the registered rule: done.** Every row B0 to B3 and every control N1 to N3 holds in the one registered run,
with no amendment of this registration; the defaults are bit-identical (B0, R1..R11', B1 to B3); each of M1 to M10 is
caught by a row it had to be caught by, M2 by RY2, which this time was registered before the run. F-528's acceptance is
met clause by clause: the bar on a tip spring equals the 1-D chain within `3.89e-13` (limit `1e-8`), the models with a
rigid set equal the merged ones within `1.10e-12` (limit `1e-8`), the pre-stressed undamped direct solve equals F-399 with
all modes within `8.21e-12` (limit `1e-8`), and the defaults are bit-identical.

### Open questions for the maintainer

None. No question of scope came up: base motion on the transformation path is F-619's (ADR 0565), and a case-file key for
this path is not this work's (the brief).

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0874, 2026-11-29, done: ADR 0543's checks run again on main as registered, with RY2 registered from the start, no amendment and no change of library or test; the bar on a tip spring equals the 1-D chain within 3.89e-13 (limit 1e-8), the split models with a rigid set equal the merged ones within 1.10e-12, the pre-stressed undamped direct solve equals F-399 with all modes within 8.21e-12 (5.85e-12 with rigid set and spring), the load on a dependent node (RY2) within 4.08e-12, the defaults bit-identical (B0 9 digests, baseline_hashes pass), ten of ten mutations caught (M2 by RY2, committed as a patch).
