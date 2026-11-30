# ADR 0890: F-529 registration: ADR 0503's checks of nested dissection and the supernodal L D L^T, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-529 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0503's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f529-supernodal-ldlt-unamended.md` ([the brief](briefs/f529-supernodal-ldlt-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f529-supernodal-ldlt-unamended`, at the brief's commit 58e66d1c (equal to `origin/main` when this was written). Scratch
folder `E:/projects/cfd/w49i-work/f529-supernodal-ldlt-unamended-scratch`. This is a further registration of roadmap item
F-529; its parent is [ADR 0503](0503-f529-registration-nested-dissection-and-supernodal-ldlt.md), whose checks it runs
again. The form follows [ADR 0877](0877-f622-registration-adr-0557-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-529 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A nested-dissection ordering and a supernodal numeric factorisation in rcfd_linalg::sparse_chol: on the 7-point 30^3 grid the factor entries at most 0.6 of minimum degree's (both recorded) and the residual below 1e-12 relative; the clamped Hex8 cube of 304 842 unknowns is solved with the relative residual below 1e-10 in less than 8 GB, time and memory recorded; a refusal names an equation whose elimination position differs from its index; the static solve reports which factor it built; factor and solution bit-identical for 1 and 8 threads; the default solver's results keep their bits.

Its gap: "Every acceptance check is met. Mutation M11 (the single-child supernode condition) survived and is diagnosed as
equivalent. Only the maintainer's acceptance of M11 and of the item as done remains."

The lead's decision of 2026-11-29 (in the brief): ADR 0503's checks are run again on main, with M11 declared equivalent
before any run with its reason, outside the decision rule (as ADR 0877 did for MU1 and MU2), unless a registered check
tells it apart; the heavy record stays as ADR 0503 left it, with no amendment, as ADRs 0855, 0856 and 0874 did for F-683,
F-633 and F-528, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Scope
that ADR 0503 names as not covered is not this work's.

ADR 0503's clauses are kept: **c1** limits registered before the run (here: ADR 0503's, unchanged); **c2** a
nested-dissection ordering in `rcfd_linalg::sparse_chol`; **c3** a supernodal numeric factorisation there; **c4** 7-point
30^3: nested dissection's factor entries at most 0.6 of minimum degree's, both recorded; **c5** 7-point 30^3: relative
residual below 1e-12; **c6** the clamped Hex8 cube of 304 842 unknowns solved with relative residual below 1e-10; **c7** in
less than 8 GB; **c8** its time and memory recorded; **c9** a refusal names an equation whose elimination position differs
from its index; **c10** the static solve reports which factor it built; **c11** factor and solution bit-identical for 1 and
8 threads; **c12** the default solver's results keep their bits.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0503 in full (the clauses, the findings, the arithmetic,
D1 to D6, the checks T1 to T10, F1 to F3, H1 and B, the controls N1 to N4, the mutations M1 to M12, the decision rule,
Addendum 1 with its numbers, its diagnosis of M11, its remaining questions and roadmap entries); ADR 0877 in full for the
form; the test files on main in full: `crates/rcfd-linalg/tests/sa_supernodal.rs` (459 lines, unchanged since 93f3f582 of
ADR 0503's work), `crates/rcfd-fem/tests/sa_supernodal_solve.rs` (202 lines; one change since 93f3f582, by 7f36dcb5 of
[ADR 0509](0509-f594-registration-supernodal-ldlt-in-modal-buckling-harmonic-and-transformation.md): `f3_refusals` is an
ignored record, F3a superseded because ADR 0509 takes the supernodal factor on the transformation path, F3b and F3c
repeated as E8 in `sa_supernodal_modes.rs`), `crates/rcfd-fem/tests/sa_nd_bits.rs` (221 lines, unchanged since d46f5891 of
ADR 0503's work); `e8_refusals_of_adr_0503_f3b_f3c_repeated` of `crates/rcfd-fem/tests/sa_supernodal_modes.rs` (lines 337
to 378) and the head of that file; the head and test name of `crates/rcfd-fem/tests/sa_sparse_bits.rs`; the mutation sites
on main (line numbers of 58e66d1c): `crates/rcfd-linalg/src/sparse_chol.rs` `order_of` (line 443),
`split_levels` (lines 739 to 791, the cost at 774), `nested_dissection_order` (line 920), `NB` and `partial_factor`
(lines 937, 1071 to 1144, the panel bound at 1085, the later-column update at 1129), `analyse` (lines 1185 to 1215, the
fundamental-supernode test at 1197), the assembly of `numeric` (lines 1295 to 1330, the extend-add loop at 1310), the
generic `solve_into` (lines 1373 to 1406, the backward loop at 1393), `SupernodalLdlt::factor_with` (lines 1494 to 1520, the
refusal at 1513) and `inertia` (line 1583); `crates/rcfd-fem/src/solve.rs` the static solver arms (lines 264 to 286, the
`SupernodalDirect` arm at 281 to 286) and `check_refinement` (lines 632 to 646); `git log` and `git diff --stat 93f3f582
58e66d1c` of `sparse_chol.rs`, `solve.rs` and `mpc.rs` (the supernodal code has since been made generic over real and
complex values by ADR 0509, given a cached analysis by
[ADR 0566](0566-f624-registration-cached-dissection-order-and-symbolic-analysis-of-the-newton-supernodal-factor.md), and
used in the eigensolvers by ADR 0509 and
[ADR 0531](0531-f595-registration-coordinate-nested-dissection-in-the-eigensolvers.md)); `verify_patch` of
`scripts/push_main.py`; the check of registrations in `scripts/process_report.py` (`sec_r`); the classes of
[the tolerance table](../process/tolerances.md); the list of committed `*.mutation.patch` files under `crates/*/tests/`
(none for `sa_supernodal.rs`, `sa_supernodal_solve.rs` or `sa_nd_bits.rs`); the roadmap entry of F-529 (by a script).

ADR 0503 lists its literature under "What was read" item 4, marked unverified there, and states that none of it is a
premise of a check: the checks are residuals, exact counts from the pattern, closed-form spectra, bit comparisons and the
existing solvers. That holds here; this registration cites no further source.

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0503's measured number,
or for a lower bound the measured number over the limit).

## Design

No design of its own. The design is ADR 0503 D1 to D5; the code is the library on main and the test files on main, none
changed. No new test is written: every clause has a test on main (the table gives the assertion of each), with c6 to c8
held by ADR 0503's heavy record (below).

### The tests of the run

- `sa_supernodal.rs` (rcfd-linalg), all ten tests, none ignored: `t1_nested_dissection_fill_against_minimum_degree_and_n1`
  (line 161; T1, N1), `t1r_records` (line 179; T1r), `t2_t3_supernodal_30_cubed_residual_counts_against_up_looking_and_n2`
  (line 200; T2, T3, N2), `t4_supernodal_5_point_100` (line 248), `t5_refusal_names_the_moved_equation_and_n3` (line 258;
  T5, N3), `t6_inertia_of_the_shifted_tridiagonal` (line 321), `t7_bit_identical_for_1_and_8_threads` (line 344),
  `t8_refusals` (line 375), `t9_orderings_and_solves_on_odd_graphs` (line 405), `t10_solve_many_equals_solves` (line 443).
- `sa_supernodal_solve.rs` (rcfd-fem): `f1_the_static_solve_reports_the_factor_it_built_and_n4` (line 42; F1, N4),
  `f2_bit_identical_for_1_and_8_threads` (line 94). Its two ignored tests are not run: `f3_refusals` (line 113) is the
  ignored record of ADR 0503's F3, held as rule 2 holds records; `h1_heavy_clamped_cube_solved_by_the_supernodal_factor`
  (line 164) is the heavy record, which stays as ADR 0503 left it (the lead's decision).
- `sa_supernodal_modes.rs` (rcfd-fem), by name: `e8_refusals_of_adr_0503_f3b_f3c_repeated` (line 338), the repetition on
  main of F3b and F3c.
- `sa_nd_bits.rs` (rcfd-fem): `b_default_and_existing_sparse_paths_keep_their_bits` (line 207; B, cases D1 to D5);
  `sa_sparse_bits.rs` (rcfd-fem): `b1_to_b6_default_paths_keep_their_bits` (line 142; B1 to B6 of ADR 0447).

## Checks

The registered run is, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

1. `cargo test -p rcfd-linalg --release --test sa_supernodal -- --test-threads=1 --nocapture`
2. `cargo test -p rcfd-fem --release --test sa_supernodal_solve --test sa_nd_bits --test sa_sparse_bits -- --test-threads=1 --nocapture`
3. `cargo test -p rcfd-fem --release --test sa_supernodal_modes e8_refusals_of_adr_0503_f3b_f3c_repeated -- --nocapture`
4. `cargo test -p rcfd-linalg --release --lib` and `cargo test -p rcfd-fem --release --lib` (B2)
5. `cargo test -p rcfd-api --release --test baseline_hashes` (B1)

Every limit is ADR 0503's, unchanged. Estimates are ADR 0503's measured numbers of its registered run at 93f3f582;
margins are limit over estimate (a value above 3 is reported by the process report, not a failure). The line is that of
the assertion.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | c2, c4 | 7-point 30^3: `factor_count` of `nested_dissection_order` over that of `minimum_degree_order`, both printed (`t1_...`, line 175) | `<= 0.6` | the acceptance of F-529 | `0.5939` (3 360 870 / 5 659 458) | 1.01 | code verification |
| T2 | c3, c5 | 7-point 30^3, `SupernodalLdlt::factor`: relative residual (`t2_t3_...`, line 217) | `< 1e-12` | the acceptance of F-529 | `1.185e-15` | 844 | code verification |
| T3 | c3 | 30^3: `factor_entries()` equals `factor_count` and the up-looking factor's count (lines 232, 233); `max abs(x_s - x_u) / max abs(x_u)` against the up-looking solve with the same order (line 234) | equal, equal; `<= 1e-11` | ADR 0503 T3; tolerance table, "Same discrete problem by two routes" | equal; `1.048e-14` | 954 | code verification |
| T4 | c3 | 5-point 100 x 100: relative residual (`t4_...`, line 254) | `< 1e-12` | ADR 0503 T4 (c5's limit on a second grid) | `2.761e-15` | 362 | code verification |
| T5 | c9 | 5-point 20 x 20 with `a_137,137 = -1`: (a) `Pivot { row: 137, position: p }`, `p` the position of 137 in the ND order, `p != 137`, pivot `< 0`, message names both (lines 271 to 279); (b) reversed `Given`: (137, 262) (line 288); (c) up-looking with the ND order: (137, `p`) (line 296) | as stated | the acceptance of F-529; ADR 0503 T5 | as stated (`p` = 270) | 1 | code verification |
| T6 | c3 | tridiagonal (2, -1), n = 200, `NonZero`, ND: negative pivots at the three shifts (line 339) | 10, 95, 190 | ADR 0503 T6 (Sylvester, closed form `4 sin^2`) | 10, 95, 190 | 1 | code verification |
| T7 | c11 | 7-point 20^3 in pools of 1 and 8 threads: order, every `column(j)`, `D`, `x` (lines 357 to 365); `split_fronts() > 0` (line 371) | bit for bit; `> 0` | the acceptance of F-529; tolerance table, "Bit-identity of default output" | equal; 13 | 1 | code verification |
| T8 | c3 | refusals: `NotSquare`, `NonFinite (3, 4)`, `Unsymmetric (1, 2)`, `BadOrdering` (lines 386, 392, 398, 401) | as stated | ADR 0503 T8 | as stated | 1 | code verification |
| T9 | c2, c3 | five odd graphs, three orderings each: permutations (line 433), relative residual (line 437) | permutations; `< 1e-12` | ADR 0503 T9 | 15 cases; largest `8.4e-14` | 12 | code verification |
| T10 | c3 | `solve_many` of three right-hand sides equals three `solve`s (line 456) | bit for bit | ADR 0503 T10 | equal | 1 | code verification |
| F1 | c10 | S with `SupernodalDirect`: `factor == Some(SupernodalNestedDissection)` (line 74), name `"sparse-ldlt-supernodal"` (line 79); `Direct` `Some(Envelope)`, `SparseDirect` `Some(SparseMinimumDegree)`, CG `None` (lines 80 to 82); `max abs(u_s - u_e) / max abs(u_e)` (line 83); residual (line 84) | as stated; `<= 1e-10`; `<= 1e-12` | the acceptance of F-529; ADR 0503 F1 | as stated; `7.147e-15`; `1.168e-13` | 1; 1.4e4; 8.6 | code verification |
| F2 | c11 | S with `SupernodalDirect`, `threads(1)` in a pool of 1 and `threads(8)` in a pool of 8: displacements, reactions (lines 102 to 107) | bit for bit | the acceptance of F-529 | equal | 1 | code verification |
| E8 | D5 (ADR 0503 F3b, F3c) | `SupernodalDirect` with `refinement(1)` refused, `FemError::Solver` (`sa_supernodal_modes.rs` line 341); the hinge mechanism `FemError::SingularStiffness` (line 375) | as stated | ADR 0503 F3 | as stated (node 13 component 0) | 1 | code verification |
| H1 | c6, c7, c8 | ADR 0503's heavy record, not run again (the lead's decision): cube(46), 304 842 unknowns, `SupernodalDirect` | residual `<= 1e-10`; peak working set `< 8.0e9` B; time and memory recorded | the acceptance of F-529 | ADR 0503: `2.224e-12`; `5.044e9` B; 80.8 s | 45; 1.6 | code verification |
| B0 | c12 | `sa_nd_bits.rs` D1 to D5: 17 digests equal to base 98e767f5 (line 220) | equal | rule 3; tolerance table, "Bit-identity of default output" | equal | 1 | unchanged default output |
| B0' | c12 | `sa_sparse_bits.rs` B1 to B6 of ADR 0447 pass unedited | pass | rule 3; ADR 0447 | pass | 1 | unchanged default output |
| B1 | c12 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B2 | c12 | `--lib` of rcfd-linalg and rcfd-fem, unedited and passing | pass | rule 3 (no library change) | pass | 1 | unchanged default output |
| B3 | c12 | `git diff 58e66d1c --stat -- crates` lists only the committed mutation patch `crates/rcfd-linalg/tests/sa_supernodal.mutation.patch` | as stated | rule 3 (no library or test line changes) | as stated | 1 | unchanged default output |

Reported, no limit, outside the decision rule (ADR 0503): T1r (the geometric 30^3 count and the 5-point 100 x 100 counts),
the times, the supernode count, the largest front, the split fronts and the byte counts that T2 prints.

No row is of kind validation: the item claims no agreement with a measured case.

**H1.** By the lead's decision the heavy record stays as ADR 0503 left it: c6, c7 and c8 are held by the registered run of
H1 in ADR 0503's Addendum 1 at 93f3f582 (residual `2.224e-12`, peak working set `5.044e9` B, 80.8 s), all met, and the
test is not run again here. The code of that path has changed since (the generic supernodal kernel of ADR 0509 and the
analysis of ADR 0566): the fast tests on the same path are T2, T7, F1 and F2, run here. Whether H1 should be run again on
main is put to the maintainer below as a question of scope.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-linalg` and `cargo clippy -p rcfd-linalg --release
--all-targets -- -D warnings` (the crate whose `tests/` gets the patch file; no source of it changes),
`cargo test -p rcfd-cli --release --test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py
check` on the proposal file, and `python scripts/process_report.py --check`. Each is made once; an output already shown is
not made again.

## Negative controls and planned mutations

Controls, ADR 0503's, in the tests above: **N1** T1's ratio with the natural order `> 0.6` (line 174); **N2** at least one
supernodal value of `L` on 30^3 differs in its bits from the up-looking factor's (line 244); **N3** T5's matrix with the
natural order refuses with `row = position = 137` (line 308); **N4** F1's supernodal displacements are not the envelope's
bits (line 86). Each must hold.

The mutations are ADR 0503's, written against main (line numbers of 58e66d1c), each applied by exact text replacement of
the named line:

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| M1 | `nested_dissection_order` (line 920) returns `minimum_degree_order(a)` | T1 |
| M2 | the separator cost is `abs(L_l)` alone: line 774 `(cnt[l] * bb * ba, bs * below * above)` -> `(cnt[l], bs)` | T1 |
| M3 (committed, rule 16) | the later-column update adds: line 1129 `*x -= dot4(` -> `*x += dot4(` | T2 |
| M4 | the extend-add skipped: line 1310 `for &ch in &children[s] {` -> `for &ch in children[s].iter().take(0) {` | T2 |
| M5 | the supernodal refusal reports the position as `row`: line 1513 `row: order[k],` -> `row: k,` | T5 |
| M6 | the panel width depends on the pool: line 1085 `(p0 + NB)` -> `(p0 + 16 * rayon::current_num_threads())` | T7 |
| M7 | the `SupernodalDirect` arm calls the up-looking factor: line 283 `supernodal_direct(&sys.matrix, &sys.rhs, sys.free(), &dofs, nodes)?` -> `sparse_direct(&sys.matrix, &sys.rhs, sys.free(), &dofs)?` | F1 |
| M8' | the refusal of `SupernodalDirect` with refinement removed: `solve.rs` line 633 `if options.solver != StaticSolver::Direct {` -> `if options.solver != StaticSolver::Direct && options.solver != StaticSolver::SupernodalDirect {` | E8 |
| M9 | `order_of` maps `MinimumDegree` to nested dissection: line 443 `minimum_degree_order(a)` -> `nested_dissection_order(a)` | B0 (D2 or D3) |
| M10 | the supernodal `inertia` counts `d > 0`: line 1583 `v < 0.0` -> `v > 0.0` | T6 |
| M12 | the supernodal backward substitution skipped: line 1393 `for s in (0..nsn).rev() {` -> `for s in (0..nsn).rev().take(0) {` | T2 |

Declared now, before any run, and outside the decision rule:

- **M11** (the fundamental-supernode test drops the single-child condition: line 1197, `&& nchild[j + 1] == 1` removed) is
  declared **equivalent for the registered checks**, by ADR 0503's diagnosis: when `parent(j) = j + 1` and `count(j) =
  count(j + 1) + 1`, the structure of column `j` is `{j + 1}` plus that of `j + 1`, so merging `j` into the supernode of
  `j + 1` stores no extra entry, and the other children's update matrices have rows `>= j + 1` only, so the extend-add never
  reaches column `j`. The partition into supernodes changes (and with it the order of some floating-point updates), but no
  registered check compares the supernode count or the factor's bits against a recorded value: T3 and F1 compare against
  other factors within a tolerance, T7 and F2 compare two runs of the same code, and B0 covers only the default and
  up-looking paths. None of the checks above tells the two partitions apart, so the brief's exception does not apply. M11 is
  run once as a record (expected: not caught).
- **M8** of ADR 0503 (the transformation-path refusal of `SupernodalDirect` removed) has no site on main: ADR 0509 replaced
  the refusal by the supernodal solve on that path, and F3a is the ignored record that says so. It is **not run**; M8' is
  the mutation of the refusal of F3 that is still on main (F3b, repeated as E8).

M3 is committed as `crates/rcfd-linalg/tests/sa_supernodal.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-linalg --target-dir target/mutation --test sa_supernodal
t2_t3_supernodal_30_cubed_residual_counts_against_up_looking_and_n2` (the test of T2, which must fail under it).

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next, all built in the copy's `target/mutation` (separate
from the worktree's target, so no mutant binary meets an unpatched run). Before each run `git diff --stat` in the copy (a
`git init` of the copy at its unpatched state) shows the one changed file. For M1, M2, M3, M4, M5, M6, M10, M11 and M12
`sa_supernodal` is run; for M9 `sa_nd_bits` and `sa_supernodal`; for M7 `sa_supernodal_solve`; for M8' `sa_supernodal_modes
e8_refusals_of_adr_0503_f3b_f3c_repeated`; each once with `--no-fail-fast -- --test-threads=1 --nocapture`, and the failed
tests and their assertion messages are recorded. A mutation is caught if an assertion of a row it must be caught by fails
(a panic inside that test counts). A mutant that does not compile is not a run and is reported as such. M3 is applied in the
copy by `git apply` of the committed patch, and its first line's command is run there as well. Separately, every committed
`crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 0; 120000

(Expected done: the library and the test files are those that met every row in ADR 0503's run, apart from the later
changes of ADRs 0509, 0531 and 0566 whose own checks passed on main; M11 and M8 are declared before the run. No further
registration. No heavy run: H1 is not run; the mutation builds rebuild `rcfd-linalg` and, for M7, M8' and M9, `rcfd-fem`
in one copy. No question for the maintainer expected beyond the scope question of H1. Bytes to read: the brief's reading
list 56864, the test files about 30000, the sites and ADR 0877.)

## Decision rule

- **done** for F-529: every row T1 to T10, F1, F2, E8 holds in its single registered run with no amendment of this
  registration, H1 holds as ADR 0503's record; N1 to N4 hold; the defaults are bit-identical (B0, B0', B1 to B3); and each of
  M1 to M7, M8', M9, M10 and M12 is caught by at least one of the rows it must be caught by.
- **partial**: otherwise, where every row of c2 to c5 and c9 to c12 held: a row missed (recorded as a miss with its number
  and cause, held as a `*_known_miss` record by rule 2 through an amendment), a row met only after an amendment, a row not
  run, a control that fails, or a mutation in the rule not caught by a row it must be caught by.
- **todo**: a row of c2 to c5 or c9 to c11 missed, a B row fails, or a test file could not be run.

T1r, the printed records, and the declared M11 and M8 do not enter the rule.

## What is not covered

- What ADR 0503 lists under "Limits (not covered)": no relaxed amalgamation, width cap or tree-level parallelism; the
  graph-only ordering is level-structure dissection, not a multilevel partitioner; the factor in the other solves (since
  done by ADR 0509, not this work's); symmetric matrices only; H1's memory polled once a second.
- ADR 0503's open questions (the case-file key, the default above a size) are not this work's.
- The ignored records `f3_refusals` and `h1_heavy_clamped_cube_solved_by_the_supernodal_factor` are not run (rule 2 and the
  lead's decision).

## Addendum 1: results (2026-11-30)

Commits: the registration 37bc4691 (alone); the committed mutation M3, f297f2fc (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered run, made once, at f297f2fc
(logs in the scratch folder: `run1_linalg.log`, `run2_fem.log`, `run3_e8.log`, `run4_linalg_lib.log`, `run4_fem_lib.log`,
`run5_baseline.log`): `sa_supernodal` 10 passed, 0 failed; `sa_supernodal_solve` 2 passed, 2 ignored (the records
`f3_refusals` and H1, as registered); `sa_nd_bits` 1 passed; `sa_sparse_bits` 1 passed; E8 1 passed. Every number below is
the one that run printed; each equals ADR 0503's Addendum 1 to its printed digits, apart from the times.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| T1 (c2, c4) | `<= 0.6` | nnz(L) nested dissection 3 360 870, minimum degree 5 659 458: 0.5939; ordering 0.062 s | yes |
| T2 (c3, c5) | `< 1e-12` | 1.185e-15; factor 2.154 s, 18 629 supernodes, largest front 1 059, 51 fronts split | yes |
| T3 | equal, equal; `<= 1e-11` | 3 360 870 = 3 360 870 = 3 360 870; 1.048e-14 | yes |
| T4 | `< 1e-12` | 2.761e-15 | yes |
| T5 (c9) | as stated | (a) row 137 at elimination position 270, pivot -2.313, message "row 137 (elimination position 270)"; (b) 137, 262; (c) 137, 270 | yes |
| T6 | 10, 95, 190 | 10, 95, 190 | yes |
| T7 (c11) | bit for bit; `> 0` | order, L (591 826 values), D, x equal; 13 fronts split | yes |
| T8 | as stated | NotSquare (2, 3), NonFinite (3, 4), Unsymmetric (1, 2), BadOrdering (7 repeated) | yes |
| T9 | permutations; `< 1e-12` | 15 cases; largest 8.401e-14 (tridiagonal 500, levels) | yes |
| T10 | bit for bit | equal | yes |
| F1 (c10) | as stated; `<= 1e-10`; `<= 1e-12` | Supernodal / Envelope / SparseMinimumDegree / None, name "sparse-ldlt-supernodal"; 7.147e-15; 1.168e-13 (supernodal 0.137 s, envelope 0.231 s) | yes |
| F2 (c11) | bit for bit | displacements and reactions equal | yes |
| E8 | as stated | refinement refused (`Solver`, "applies to the direct solve only"); hinge `SingularStiffness` at node 13 component 0 | yes |
| H1 (c6, c7, c8) | residual `<= 1e-10`; `< 8.0e9` B | not run (the lead's decision); ADR 0503's record: 2.224e-12, 5.044e9 B, 80.8 s | yes (record) |
| B0 (c12) | equal | 17 of 17 digests equal to base | yes |
| B0' (c12) | pass | B1 to B6 of ADR 0447 pass | yes |
| B1 (c12) | pass | `baseline_hashes`: 3 passed, 1 ignored (its own, unchanged) | yes |
| B2 (c12) | pass | `rcfd-linalg --lib` 20 passed, 1 ignored; `rcfd-fem --lib` 17 passed, 1 ignored (their own) | yes |
| B3 (c12) | as stated | `git diff 58e66d1c --stat -- crates`: the patch file only (14 lines) | yes |
| N1 | `> 0.6` | 23 516 129 / 5 659 458 = 4.1552 | holds |
| N2 | some differ | 3 224 040 of 3 360 870 values differ | holds |
| N3 | row = position = 137 | 137, 137 | holds |
| N4 | not bit-equal | not equal (the test's `assert_ne` passed) | holds |

Reported (no limit): T1r 30^3 geometric 6 180 043; 5-point 100 x 100 level-structure 172 416, geometric 257 050, minimum
degree 185 035; T2 peak front bytes 10 664 760, storage bytes 30 947 800.

`python scripts/fmt_check.py rcfd-linalg`: 26 target files in 1 batch, exit 0. `cargo clippy -p rcfd-linalg --release
--all-targets -- -D warnings`: clean. All 104 committed `crates/*/tests/*.mutation.patch` files apply to the branch head
(`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of f297f2fc in `mut/tree`, `mutate.py`, target `target/mutation` in the copy; one
file changed by `git diff --stat` before each run and none after its restore; every mutant compiled; `mut_*.log` in the
scratch folder; each run once with `--no-fail-fast`):

| Id | Must be caught by | Caught by (failed assertions) | As registered |
| --- | --- | --- | --- |
| M1 | T1 | T1 (ratio 1, line 175), T5a (position equals row, line 273) | yes |
| M2 | T1 | T1 (ratio 2.362, line 175), T7 (no front split, line 371) | yes |
| M3 (committed) | T2 | T2 (line 217), T4, T5, T6, T9; and the patch's own command in the copy (exit 101, T2) | yes |
| M4 | T2 | T2 (line 217), T4, T6, T9 | yes |
| M5 | T5 | T5a row (line 271) | yes |
| M6 | T7 | T7 values of a column (line 362) | yes |
| M7 | F1 | F1 `factor` (line 74) | yes |
| M8' | E8 | E8 F3b: the refinement solve returned `Ok` (line 342) | yes |
| M9 | B0 (D2 or D3) | B0: D2 (3 digests) and D3 (6 digests) differ (line 220); `sa_supernodal` passes | yes |
| M10 | T6 | T6 (line 339) | yes |
| M12 | T2 | T2 (line 217), T4, T9 | yes |
| M11 (record, declared equivalent) | none | none: 10 passed | as declared |
| M8 (ADR 0503) | none | not run (no site on main) | as declared |

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. `cargo test -p rcfd-cli
--release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are
run after this addendum is committed, and their results are in the report to the lead (an ADR is not edited after its
commit).

What was not run: H1 and `f3_refusals`, as registered.

Size (actual): done; 0; 0; 0; 130000

**Decision by the registered rule: done.** Every row T1 to T10, F1, F2 and E8 held in its single registered run with no
amendment, H1 holds as ADR 0503's record, N1 to N4 hold, the defaults are bit-identical (B0, B0', B1 to B3), and each of
M1 to M7, M8', M9, M10 and M12 was caught by a row it had to be caught by. M11 survived as declared before the run.

### Open questions for the maintainer

1. **H1 on main** (scope). c6 to c8 rest on ADR 0503's run of H1 at 93f3f582; the supernodal kernel has since been made
   generic (ADR 0509) and given a cached analysis (ADR 0566), and the fast tests on that path (T2, T7, F1, F2) give the same
   numbers as in ADR 0503. Options: (a) accept ADR 0503's record for c6 to c8, as the lead decided; (b) a further
   registration that runs H1 once on main (about 5 GB and 90 s on the shared machine). Recommendation: (a); F-529 stays done
   by this ADR either way, and (b) is a separate heavy run if the maintainer wants the 3e5 record on the current code.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0890, 2026-11-30, done: ADR 0503's checks run again on main as registered, with M11 declared equivalent before the run and no amendment, no change of library or test; 7-point 30^3 nnz(L) 3 360 870 against minimum degree's 5 659 458 (0.594, limit 0.6), residual 1.2e-15 (limit 1e-12); a refusal names equation 137 at elimination position 270; the static report names the factor built; factor and solution bit-identical for 1 and 8 threads; 17 of 17 digests equal and baseline_hashes pass; the heavy cube of 304 842 unknowns held by ADR 0503's record (2.2e-12, 5.04 GB, 81 s); eleven of eleven mutations caught (M3 committed as a patch).

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): the question of scope: option (a). Clauses c6 to c8 rest on ADR 0503's H1 record; H1 is not run again.

Merged at 13182d39.
