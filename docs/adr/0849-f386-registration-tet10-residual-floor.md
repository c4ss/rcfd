# ADR 0849: F-386 registration: the residual floor of the Tet10 file cantilever, measured

Status: **REGISTERED 2026-11-28, written before any code of F-386 under this registration and before any run of its
checks.** Before this text no library or test code of this registration was written and nothing was compiled or run: the
files under "What was read" were read and the arithmetic below was done by hand from numbers recorded in earlier ADRs.
Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f386-tet10-residual-floor.md` ([the brief](briefs/f386-tet10-residual-floor.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 5. Branch `f386-tet10-residual-floor`, at the
brief's commit 1cd51d8a. Scratch folder `E:/projects/cfd/w49i-work/f386-tet10-residual-floor-scratch`. This is a further
registration of roadmap item F-386; its parent is [ADR 0438](0438-f386-registration-solid-case-file.md), whose check A14 it
answers.

## The item

The acceptance of F-386 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A solid case file (TOML of its own: mesh from a generator or a Gmsh file, material, constraints and loads on named sets, static or modal analysis, solver choice, output) is read and run by a library function of rcfd-api that writes the .vtu and a JSON report (displacement and stress extremes, reactions, frequencies, solver statistics): an unknown key, a missing set, a wrong unit or type each give an error with the key and the line; a file run gives the bits of the same model built by library calls (limit 1e-12, expected identical); the cantilever and the bar-frequency checks pass when run from files, and a Gmsh tetrahedral mesh of a box read through rcfd-io gives the uniaxial closed form within 1e-10; no flow case key, CLI help text, MCP tool list, hash table or golden changes (the existing schema, CLI and tool-list tests pass unedited).

Its gap: "On the Tet10 file cantilever every CG preconditioner stops at a true residual of 5.7e-10 to 6.2e-10 of |b|
against the registered 1e-10 (a rounding floor). The acceptance is unmet on that point until the limit is amended or met."
The point is ADR 0438's check A14 (`cantilever_tet10.toml` with each of the six preconditioner keys at tolerance 1e-10:
the report's `relative_residual` at most 1e-10). ADR 0438 amendment 2 called the stall a rounding floor by an estimate and
did not measure it. The lead's decision of 2026-11-28 in the brief: measure the floor; build an opt-in refinement of the
CG result only if the stall is the CG's own (H2 below); no limit of ADR 0438 changed, no case-file key added. The CLI
subcommand and the MCP tool are F-405's.

## What was read

AGENTS.md; the rules (version 5); the brief; ADR 0438 in full (D1 to D7, the checks, amendments 1 and 2, Addendum 1, the
lead note); `crates/rcfd-api/tests/sb_solid_case_iterative.rs` in full (ADR 0443's test: the helpers `run_text`, `cg_text`,
`floor`); ADR 0443 lines 1 to 120 and 170 to 280 (its floor `eps ||K||_inf ||u||_2 / ||b||_2`, P6: 5.31e-9 for the Tet10
file cantilever, `||K||_inf` 1.78e11, `||u||_2` 3.53e-2, `||b||_2` 263.5; the F-381 Hex8 file cantilever: direct residual
6.5e-12, CG 2.3e-11 to 9.6e-11 at tolerance 1e-10); ADR 0397 sections D1, arithmetic 1 and 2, the check table and Addendum
1 (the measures `rho_w`, `rho_x`, `phi_w`, `phi_rep`, `omega` and the twelve cantilevers measured); `docs/process/tolerances.md`;
`crates/rcfd-fem/src/solve.rs` lines 125 to 320 (`SolveReport`, `StaticOptions` with `refinement`, `solve_static_report`)
and 465 to 814 (`preconditioned_cg` with its restarts from the true residual, `check_refinement`, `direct_refined`,
`direct_factor`, `residual_norm`); `crates/rcfd-fem/src/refine.rs` in full (`two_sum`, `two_product`, `dot2`,
`residual_compensated`, `refine_step`, `residual_statistics`, `energy_defect`); `crates/rcfd-fem/src/constraint.rs` lines
330 to 420 (`ReducedSystem`, `reduce`); `crates/rcfd-fem/src/assemble.rs` lines 170 to 215 (`stiffness_with` and the static
path's `stiffness_with_materials`, the same assembly for an isotropic model); the first 80 lines of
`crates/rcfd-fem/tests/si_static_refinement.rs` (how ADR 0397 rebuilt the reduced system); the case file
`crates/rcfd-api/tests/solid_cases/cantilever_tet10.toml`; `scripts/process_report.py` sections r and s; the roadmap entry of
F-386 (by a script).

## The question and the two hypotheses

The report's `relative_residual` is `rho_w = ||b - A u||_2 / ||b||_2` with `A = K_FF`, `b = f_F - K_FP g` the reduced
system and the residual evaluated in double precision (`residual_norm`, `CsrMatrix::residual`). The CG of
`preconditioned_cg` stops when that same `rho_w` is at most the tolerance; it already restarts up to three times from the
true residual (a step of iterative refinement with a CG correction, ADR 0282 amendment 2 as the code's comment records it).

- **H1: the floor is the evaluation of the residual in f64.** Every vector `u` of doubles near the solution gives
  `rho_w(u)` of the order of the evaluation floor `phi_w = eps || |A| |u| ||_2 / ||b||_2` (ADR 0397 arithmetic 1: row `i`
  of `b - A u` carries a rounding error of about `eps (|A| |u|)_i` with random sign; its measured `rho_w / phi_w` for the
  direct solve 0.29 to 0.42, check C1 of its Addendum 1). Below that, the true residual `rho_x` (the residual evaluated as
  if in twice the working precision) of the best double vector sits at the representability floor `phi_rep` (ADR 0397
  arithmetic 2). H1 predicts: the direct solve's `rho_w` is about the CG's stall; one step of refinement with a compensated
  residual lowers `rho_x` to about `phi_rep` but leaves `rho_w` at a fraction of `phi_w`; the one-ulp neighbours of that
  vector are no better; and an exact correction of a CG result (by the direct factor) gives no `rho_w` below 1e-10. Remedy
  of H1: no code; the measurement recorded for the maintainer's question on A14's limit.
- **H2: the CG's recursive residual drifts from the true one and the stall is the CG's.** H2 predicts: a CG result
  corrected by one step of refinement (its true residual in f64 or compensated, the correction solved exactly by the direct
  factor) reaches `rho_w <= 1e-10`, while the direct solve, solved exactly once, also sits below the stall. Remedy of H2: an
  opt-in refinement of the CG's result, default off, defaults bit-identical (outline in D4; its checks registered by an
  amendment before its code).

The arms that decide are F1 to F6 below; the decision of the hypotheses is fixed in D3.

## Arithmetic before this registration (disclosed, by hand)

1. **The stall.** ADR 0438 amendment 2: six preconditioners, 37 to 5063 iterations, all stopped at a true residual of
   1.49e-7 to 1.65e-7 against the target 2.635e-8 = `1e-10 ||b||_2`, `||b||_2` = 263.5: `rho_w` 5.7e-10 to 6.2e-10.
2. **`phi_w` from the stall.** If the stall is the evaluation floor, `rho_w = (0.29 .. 0.42) phi_w` (ADR 0397 C1) gives
   `phi_w` = 6e-10 / 0.42 to 6e-10 / 0.29 = 1.4e-9 to 2.1e-9, central 1.7e-9. Independently, ADR 0397's Tet10 cantilever of
   the same slenderness 20 and the same 2 x 2 section mesh (20 cells along the length instead of 40) had `phi_w` 1.92e-9;
   relative measures do not change with the scale of the model, and twice the cells along the length change `phi_w` by a
   factor of order `sqrt 2` at most. Estimate `phi_w` 1.7e-9, a factor 2 either way.
3. **The other measures** by ADR 0397's Tet10 rows (four slendernesses, Addendum 1): `phi_rep / phi_w` 0.111 to 0.114;
   default `rho_x / rho_w` 0.70 to 0.74; refined `rho_w / phi_w` 0.26 to 0.28; refined `rho_x / phi_rep` 0.67 to 0.72.
   So: `rho_w(u_d)` 6e-10 (the stall); `rho_x(u_d)` 4.3e-10; `phi_rep` 1.9e-10; `rho_w(u_r)` 4.6e-10; `rho_x(u_r)` 1.35e-10
   (6e-11 to 2.7e-10 with the factor 2); the evaluation error `e_w = ||r_w - r_x||_2 / ||b||_2` of `u_d` about
   `sqrt(rho_w^2 - rho_x^2)` = 4.2e-10 if the two parts are independent.
4. **The one-ulp neighbours.** `u_r` is about the nearest double to the solution, its error per component uniform within
   half a unit in the last place, variance `u^2 x^2 / 3` (`u = eps / 2`), the model of `phi_rep`. A move of one ulp
   (`ulp(x)` between `u |x|` and `2 u |x|`) in a random direction adds a variance between `u^2 x^2` and `4 u^2 x^2`, so
   `rho_x` grows by a factor `sqrt(1 + 3)` to `sqrt(1 + 12)`, 2 to 3.6: 2.7e-10 to 4.9e-10. A move of `2^20` ulps in a
   random direction: a factor of about `2^20 sqrt 3` to `2^21 sqrt 3`, 1.8e6 to 3.6e6.
5. **What H1 implies for A14.** Every `rho_w` measured is predicted at 0.26 to 0.42 `phi_w`, at least 3.6e-10 at the central
   `phi_w` and 1.8e-10 at half of it: above 1e-10 on every arm. `rho_x(u_r)` is predicted near 1e-10 (1.35e-10): whether the
   best double's true residual is below A14's limit is not decided by this arithmetic; it is recorded (F2) for the open
   question.
6. **The control model.** The F-381 Hex8 file cantilever `cantilever_f381_hex8.toml` (ADR 0443): direct `rho_w` 6.5e-12,
   its floor 2.2e-11 by ADR 0443's norm: far below 1e-10. The same measures there show that the arms can come out below
   1e-10 (NC1).
7. **The compensated residual's own error.** ADR 0397 D2 records the bound of Dot2 (Ogita, Rump and Oishi, SIAM J. Sci.
   Comput. 26, 2005, page 1955; the paper was not read, the bound is taken as ADR 0397 D2 and the head of `refine.rs`
   record it): per row `u |r_i| + gamma_n^2 (|A| |u|)_i`. With `n` about 100 terms per row, `gamma_n` about 1.1e-14 and
   `gamma_n^2` about 1.3e-28; `|| |A| |u| || / ||b||` = `phi_w / eps` about 7.7e6: the bound is about 1e-21 of `||b||`, the
   first term 1e-25. A second evaluation of the same residual by another error-free method (D2) must agree with
   `residual_compensated` far below the floors.

## Design

### D1. The model and its reduced system

`cantilever_tet10.toml` (Tet10 `40 x 2 x 2`, 6047 free unknowns) run by `run_solid_case_file` with its direct solver, as A1
of ADR 0438 runs it; `u_d` is the free part of its displacement (the reduced index `i` is the full equation
`free()[i]`). The test rebuilds the reduced system from `SolidRun::setup.model` by the calls of the static path:
`nodal_load_vector(model, &[])`, `prescribed_equations(model, &[])`, `stiffness_with(model, None)`, `reduce`. K1 ties the
two: the report's `relative_residual` equals `residual_statistics(A, b, u_d).rho_w` bit for bit.

### D2. The arms (all measures by `rcfd_fem::refine::residual_statistics` unless named)

- **F1** the direct solve `u_d`: `rho_w`, `rho_x`, `phi_w`, `phi_rep`.
- **F2** `u_r`, the direct solve with one step of iterative refinement with the compensated residual, by the library
  (`StaticOptions::with_solver(StaticSolver::Direct).refinement(1)`, `solve_static_report`): `rho_w`, `rho_x`. K4 checks it
  against the test's own step `u_d + L D L^T \ residual_compensated(A, b, u_d)` (bits; the factor `SkylineLdlt::factor(A)`,
  as `direct_factor` builds it).
- **F3** `u_r2`, two steps (`refinement(2)`): `rho_w`, `rho_x`; the number of components that differ from `u_r` and the
  largest difference in units in the last place of `u_r`.
- **F4** neighbours of `u_r`: each component moved to its next double up or down by a seeded random sign (SplitMix64, seed
  `0xF386_0849`), all components moved up (`next_up`), all moved down (`next_down`): `rho_w`, `rho_x` of each.
- **F5** the evaluation error of `u_d` and of `u_r`: `e_w = ||r_w - r_x||_2 / ||b||_2` with `r_w` from
  `CsrMatrix::residual` and `r_x` from `residual_compensated`.
- **F6** the CG results: the file with `method = "cg"`, each of the six keys, `tolerance = 1e-9` (above the stall, so that
  each run returns its vector), run as the file run; `u_c` its free displacement. For each: `rho_w`, `rho_x` of `u_c`; of
  `u_c` after one step with the residual in f64 and the correction solved by the direct factor
  (`u_c + L D L^T \ (b - A u_c)` in f64); of `u_c` after one step with the compensated residual and the same factor
  (`refine::refine_step`).
- **N1** each of the six keys at `tolerance = 1e-10` (A14's set-up): the run returns the error `not converged`, and the
  true residual its message states, divided by `||b||_2`, is recorded beside ADR 0438's number.
- **K2** an independent evaluation of the residual for `u_d` and `u_r`: per row the terms `b_i` and, for each entry,
  the product `a_ij x_j` split exactly into `p + e` (`p = a_ij x_j` rounded, `e` by one fused multiply-add), the terms
  `-p`, `-e`; three sweeps of TwoSum over the row's terms (each sweep replaces the pair of neighbours by their rounded sum
  and its exact error, so the exact sum is unchanged, first principles), then the floating sum. The test has its own
  `two_sum` and product split (not the library's). The measure: `||r_lib - r_test||_2 / ||b||_2`.
- **NC1** the same F1 measures on `cantilever_f381_hex8.toml` with its direct solver.
- **NC2** `u_r` with each component moved by `2^20` ulps in the seeded random direction: `rho_x` against `rho_x(u_r)`.

### D3. The decision of the hypotheses (fixed now)

The threshold is A14's own limit, `1e-10` (ADR 0438 A14). The arms counted are every `rho_w` of F1, F2, F3, F4 and F6 (the
CG results, plain and after either step); NC1 and NC2 are not counted.

- **H1 holds** if every counted `rho_w` is above 1e-10 and C1 is met (the direct solve sits at the evaluation floor).
- **H2 holds** if some F6 result after one step has `rho_w <= 1e-10`.
- Otherwise (a counted `rho_w` at most 1e-10 that is not an F6 refined arm, or C1 missed, with no F6 refined arm at most
  1e-10) the run **does not decide**, and that is recorded.

The `rho_x` values are records: they say whether the true residual of the best double is below 1e-10, which the open
question needs, and do not enter the decision (A14 reads `rho_w`).

### D4. The remedy

- H1: no library code. The measured floor and the arms are recorded; the question of A14's limit goes to the maintainer
  (open question 1 of the addendum).
- H2: an opt-in refinement of the CG result, default off: the existing `StaticOptions::refinement(steps)` (ADR 0397)
  accepted with `StaticSolver::PreconditionedCg` (today refused by `check_refinement`), each step the compensated residual
  of the CG result and a CG correction; default `refinement = 0`, so every default solve and every existing refusal of a
  call with `refinement = 0` is unchanged. Its tests, limits and the defaults rows are registered by an amendment written
  and committed before its code. With H1 or no decision it is not built.

No case-file key is added and no limit of ADR 0438 is changed in either case.

### D5. Files

New: `crates/rcfd-api/tests/sb_solid_case_tet10_floor_adr0849.rs` (header naming ADR 0849 and F-386), its committed
mutation patch `crates/rcfd-api/tests/sb_solid_case_tet10_floor_adr0849.mutation.patch`, this ADR,
`docs/roadmap/proposals/0849-F-386.json`. Under H2 only, `crates/rcfd-fem/src/solve.rs` by the amendment. Nothing else.

## Checks

The registered run is `cargo test -p rcfd-api --release --test sb_solid_case_tet10_floor_adr0849 -- --test-threads=1
--nocapture`, once, with the test file's two tests: `tet10_floor_arms_and_checks` (K1 to K5, C1, N1, F1 to F6, NC2) and
`nc1_f381_hex8_control` (NC1). A failed solve is recorded as a miss of its row, not a panic. Records have no limit of
their own: they are compared with A14's 1e-10 by the decision of D3 only.

| # | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| K1 | the report's `relative_residual` of the direct file run against `rho_w(u_d)` of the rebuilt reduced system; its `unknowns` against the length of `b` | bits equal; equal | tolerance table, "Same discrete problem by two routes" (tighter: the same operations in the same order) | equal | 1 | code verification |
| K2 | the library's compensated residual against the test's three-sweep evaluation, for `u_d` and `u_r`: the 2-norm of the difference over the 2-norm of `b` | `<= 1e-20` each | the Dot2 bound recorded in ADR 0397 D2 (arithmetic 7: about 1e-21) | 1e-21 | 10 | code verification |
| K3 | `rho_x(u_r) / phi_rep` (one step reaches the representability floor) | `<= 2` | ADR 0397 C2 | 0.7 | 2.9 | code verification |
| K4 | the library's `refinement(1)` solve against the test's own step from `u_d` with the same factor (every free value) | bits equal | tolerance table, "Same discrete problem by two routes" (tighter: the same operations) | equal | 1 | code verification |
| K5 | each of the six CG runs at `tolerance = 1e-9` returns a result, and its report's `relative_residual` | `<= 1e-9` each | the tolerance the run asks for (`StaticSolver::PreconditionedCg`, true residual at most `tolerance` times the norm of `b`, ADR 0282) | 6e-10 | 1.7 | code verification |
| C1 | `rho_w(u_d) / phi_w` (the direct solve at the evaluation floor) | `<= 2` | ADR 0397 C1 | 0.35 | 5.7 | code verification |
| N1 | each of the six keys at `tolerance = 1e-10` | returns `not converged`; the stated true residual over the norm of `b` recorded | ADR 0438 amendment 2 (the fact it recorded) | not converged, 5.7e-10 to 6.2e-10 | 1 | code verification (negative control) |
| F1 | `rho_w`, `rho_x`, `phi_w`, `phi_rep` of `u_d` | record; D3 against 1e-10 | ADR 0438 A14 (the threshold of D3) | 6e-10, 4.3e-10, 1.7e-9, 1.9e-10 | 0.17 (expected above the threshold) | code verification |
| F2 | `rho_w`, `rho_x` of `u_r` | record; D3 against 1e-10 | ADR 0438 A14 | 4.6e-10, 1.35e-10 | 0.22 | code verification |
| F3 | `rho_w`, `rho_x` of `u_r2`; components changed from `u_r`, largest change in ulps | record; D3 against 1e-10 | ADR 0438 A14 | as F2; few components, at most 1 ulp | 0.22 | code verification |
| F4 | `rho_w`, `rho_x` of the random, all-up and all-down one-ulp neighbours of `u_r` | record; D3 against 1e-10 | ADR 0438 A14 | `rho_x` 2.7e-10 to 4.9e-10 (random); `rho_w` about 5e-10 | 0.2 | code verification |
| F5 | `e_w` of `u_d` and of `u_r` | record | ADR 0438 A14 (compared in the addendum) | 4.2e-10 | 0.24 | code verification |
| F6 | for each key: `rho_w`, `rho_x` of `u_c`; after the f64 step; after the compensated step | record; D3 against 1e-10 | ADR 0438 A14 | `u_c` 6e-10 to 1e-9; after either step as F1 or F2 | 0.2 | code verification |
| NC1 | `rho_w(u_d)` of `cantilever_f381_hex8.toml` (the arms can come out below the threshold) | `<= 1e-10` | ADR 0438 A14 (the threshold of D3) | 6.5e-12 (ADR 0443) | 15 | code verification (negative control) |
| NC2 | `rho_x` of `u_r` moved by `2^20` ulps in random directions over `rho_x(u_r)` (the compensated residual sees a perturbation) | `>= 1e5` | row K3, the other way round (tolerance table, negative controls) | 1.8e6 to 3.6e6 | 18 | code verification (negative control) |
| B1 | defaults: no file under `crates/*/src` changed (`git diff 1cd51d8a --stat -- crates` lists the new test and its patch only); `cargo test -p rcfd-api --release --lib`; `cargo test -p rcfd-api --release --test baseline_hashes` | as stated; pass; pass | rule 3; tolerance table, "Bit-identity of default output" | as stated; pass; pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Under H1 the remedy has no code, so B1 is the whole of the defaults. Under H2 the amendment adds the opt-in's rows.

### Negative controls and planned mutations

Controls: N1 (A14's set-up still stalls), NC1 (a model whose floor is below the threshold), NC2 (a perturbed vector is
seen). Mutations, each on a scratch copy of the tree (`git archive` of the branch head) with its own target directory, the
new test file run once for each:

| Id | Mutation | Must be caught by |
|---|---|---|
| M1 (committed, rule 16) | `refine::residual_compensated`: `s += q - e` -> `s += q` (the products' errors dropped). Patch `crates/rcfd-api/tests/sb_solid_case_tet10_floor_adr0849.mutation.patch`, first line `# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test sb_solid_case_tet10_floor_adr0849 tet10_floor_` | K2 (the difference becomes of the order of `phi_rep`), and K3 likely |
| M2 | `solve::residual_norm`: the norm of `b` taken as the sum of its absolute values (`v.abs()` summed, no square root) | K1 (the report's residual no longer equals `rho_w`); also K5 and N1's ratios move |
| M3 | `solve::direct_refined`: the refinement loop runs `0..steps.saturating_sub(1)` (one step fewer) | K4 (and K3: `u_r` is then `u_d`) |

## Size

Size (agent): partial; 1; 0; 1; 190000

(Expected partial: arithmetic 5 predicts H1, under which A14's limit is not met by any opt-in. One further registration
expected: the one that applies the maintainer's answer on A14's limit. No heavy run: the test is expected under two minutes
in release. One question for the maintainer.)

## Decision rule

- **done** for F-386: A14's 1e-10 is met on the Tet10 file cantilever for every preconditioner by the opt-in (H2 and its
  amendment), with the defaults bit-identical (B1 and the amendment's rows) and each mutation caught.
- **partial**: otherwise, with the measured floor recorded: in particular when H1 holds or the run does not decide, when a
  K, C or N row is missed (kept by rule 2 as a `*_known_miss` record with its limit), or when a mutation escapes.
- **todo**: the checks could not be run.

## What is not covered

- A14's limit itself: not changed here; under H1 it is the maintainer's question.
- Other models: only the Tet10 file cantilever and the F-381 Hex8 control. The floor's scaling with slenderness and mesh
  is ADR 0397's (twelve cantilevers), not repeated.
- The residual of the full system with its reactions, and the CG's own recursion (its recursive residual is not exposed by
  `rcfd_linalg::cg`): the arms measure vectors, not the iteration.
- A compensated `relative_residual` in the report: not built (it would change a reported number of the CG and direct
  solves); it is one of the options of the open question.
- The CLI subcommand and the MCP tool of the solid case file (F-405).

## Addendum 1: results (2026-11-28)

Commits: registration 21acf32c (alone); the test 8743179a; after the run, rustfmt's layout of the test (no change of a
line's logic), the committed mutation patch, this addendum and the proposal file. No library file changed. The registered
run, made once: `cargo test -p rcfd-api --release --test sb_solid_case_tet10_floor_adr0849 -- --test-threads=1 --nocapture`
(log `f386-tet10-residual-floor-scratch/run1.log`): 2 passed, 0 failed, 6.2 s.

### Measured

The model: 6047 free unknowns, `||b||_2` = 263.5231 (as ADR 0438).

| # | Limit | Measured | Met |
| --- | --- | --- | --- |
| K1 | bits equal; equal | `relative_residual` 6.314506393367737e-10 equal to `rho_w(u_d)` (bits); unknowns 6047 equal | yes |
| K2 | `<= 1e-20` each | 1.46e-25 (`u_d`), 1.87e-25 (`u_r`) | yes |
| K3 | `<= 2` | 0.722 | yes |
| K4 | bits equal | 0 of 6047 values differ | yes |
| K5 | `<= 1e-9` each | block_jacobi 8.33e-10 (2276 iterations, 2 restarts), ic0 8.14e-10 (696, 1), ic_fill 8.83e-10 (308, 1; `cg-ic1, shift 4e-3 after 3 breakdown(s)`), amg 9.06e-10 (54, 2), amg_quadratic 9.13e-10 (41, 2), amg_quadratic_smoothed 9.24e-10 (21, 0) | yes |
| C1 | `<= 2` | 0.396 | yes |
| N1 | not converged | all six not converged after 3 restarts; true residual over the norm of b: block_jacobi 5.80e-10 (5063 iterations), ic0 5.66e-10 (1849), ic_fill 5.99e-10 (803), amg 6.01e-10 (71), amg_quadratic 5.69e-10 (54), amg_quadratic_smoothed 6.24e-10 (37): the iteration counts and residuals of ADR 0438 amendment 2 | as expected |
| NC1 | `<= 1e-10` | 6.53e-12 (`phi_w` 1.28e-11, `phi_rep` 1.37e-12) | yes |
| NC2 | `>= 1e5` | 3.88e6 | yes |
| B1 | as stated | no file under `crates/*/src` changed; the runs of rule 7 in Addendum 2 | see Addendum 2 |

Records (D3 against A14's 1e-10):

| Arm | rho_w | rho_x | Estimate (rho_w, rho_x) |
| --- | --- | --- | --- |
| F1 `u_d` (direct) | 6.31e-10 | 4.87e-10 | 6e-10, 4.3e-10 |
| F1 floors | `phi_w` 1.59e-9 | `phi_rep` 1.78e-10 | 1.7e-9, 1.9e-10 |
| F2 `u_r` (one compensated step; correction 5.0e-11 of `u_d`) | 4.63e-10 | 1.285e-10 | 4.6e-10, 1.35e-10 |
| F3 `u_r2` (two steps) | 4.63e-10 | 1.285e-10 | as F2 |
| F4 one ulp, random | 6.62e-10 | 4.92e-10 (3.83 of `rho_x(u_r)`) | rho_x 2.7e-10 to 4.9e-10 |
| F4 one ulp, all up | 4.55e-10 | 1.287e-10 (1.001) | record |
| F4 one ulp, all down | 4.62e-10 | 1.287e-10 (1.001) | record |
| F5 `e_w` | `u_d` 4.38e-10, `u_r` 4.49e-10 | | 4.2e-10 |
| F6 CG `u_c` at 1e-9, six keys | 8.14e-10 to 9.24e-10 | 7.34e-10 to 8.47e-10 | 6e-10 to 1e-9 |
| F6 `u_c` + f64 step, six keys | 5.75e-10 to 6.32e-10 | 4.02e-10 to 4.90e-10 | as F1 |
| F6 `u_c` + compensated step, six keys | 4.6257e-10 each | 1.2851e-10 each | as F2 |

F3: 172 of 6047 components of `u_r2` differ from `u_r`, the largest by 3 452 418 units in its last place, while `rho_w`
and `rho_x` agree to five figures. The registration's estimate "at most 1 ulp" was wrong. The likely reason is components
of small magnitude, whose ulp is tiny beside the solution's scale. That was not measured.

### Decision of the hypotheses (D3)

24 counted arms; the smallest `rho_w` is 4.55e-10 (F4, all up), 4.6 times A14's 1e-10; none at or below 1e-10; C1 met.
**H1 holds; H2 does not** (no refined CG arm below 5.75e-10). The direct solve sits at 6.3e-10, beside the CG stall of
5.7e-10 to 6.2e-10. An exact correction of a CG result by the direct factor lands where the direct solve and its
refinement land: the compensated step gives the same `rho_w` and `rho_x` to five figures from every key. The evaluation
of the residual in f64 alone carries 4.4e-10 of `||b||`. Further, even evaluated exactly, the best double vector's
residual is 1.285e-10 (`rho_x(u_r)`, 0.72 `phi_rep`, `phi_rep` 1.78e-10): on this model no vector of doubles near the
solution has a true relative residual of 1e-10, whatever the solver and however the residual is evaluated. A14's limit is
below the representability floor of the model. By D4 no opt-in was built.

### Mutations (scratch copy `f386-tet10-residual-floor-scratch/tree`, `git archive` of 8743179a, target `mut-target`, script `mutate.py`, logs `M1.log` to `M3.log`)

| Id | Registered to be caught by | Caught by |
| --- | --- | --- |
| M1 (committed) | K2, and K3 likely | K2 (1.31e-10 and 1.36e-10 against 1e-20); K3 not (1.30, met) |
| M2 | K1 | K1 (1.66e-10 against 6.31e-10) |
| M3 | K4, and K3 | K4 (6047 of 6047 values differ), K3 (2.73 against 2) |

The committed patch `crates/rcfd-api/tests/sb_solid_case_tet10_floor_adr0849.mutation.patch` is M1 made by `git diff`;
`git apply --check` passes on the branch.

### Deviations

- F3's estimate (at most 1 ulp of change in the second step) was wrong for 172 components; a record, no limit.
- The first launch of the mutation script failed in Python before it wrote a file (a keyword argument of `write_text` this
  Python lacks). No cargo command ran. It was corrected, and each mutation was then run once.
- `cargo fmt -p rcfd-api --check` fails on this machine with os error 206 (a command line too long); `rustfmt --check` was
  run on the file touched instead. Its layout changes were applied after the registered run. They do not change the logic.

### Not run, not done

- The opt-in of D4 (H2 does not hold).
- No other model than the two of the registration.

### Size

Size (agent): partial; 1; 0; 1; about 230000

### Decision

**Partial** by the registered rule: H1 holds, so A14's 1e-10 is not met on the Tet10 file cantilever by any opt-in. The
floor is measured and recorded: `rho_w` of every vector tried is at least 4.55e-10, the direct solve 6.31e-10, `phi_w`
1.59e-9, the representability floor `phi_rep` 1.78e-10 with the best double at 1.285e-10. Every K, C, N and NC row was
met and each mutation caught.

## Open questions for the maintainer

1. **A14's limit (ADR 0438) on the Tet10 file cantilever.** The measured fact: no double vector tried reaches a relative
   residual of 1e-10 on this model, even evaluated exactly (best 1.285e-10); in f64 evaluation, the measure A14 reads,
   none is below 4.55e-10. Options: (a) amend A14 to a relative residual of at most 1e-9 at a file tolerance of 1e-9, with
   this ADR's measurement as its source (the direct solve 6.3e-10; the six keys at 1e-9 converged at 8.1e-10 to 9.2e-10,
   K5), the agreement with the direct run at 1e-7 kept; (b) amend A14 to a multiple of the model's own evaluation floor,
   for example `rho_w <= 2 phi_w` (ADR 0397 C1, here 3.2e-9), computed in the test as here; (c) leave A14 as a recorded
   miss and F-386 partial; (d) take the iterative 1e-10 as no part of F-386's acceptance (A14 came from the roadmap's
   note, not from a clause) and decide F-386 on its clauses. Recommendation: (a). It is a fixed number above the measured
   floor, with the set-up the file uses. A further registration of F-386 then runs A14 at 1e-9 for the six keys.

## For the lead: roadmap entries

Proposed status of F-386: **partial**. The same entries are in `docs/roadmap/proposals/0849-F-386.json`.

> ADR 0849, 2026-11-28, partial: the CG stall of the Tet10 file cantilever is the floor of the residual in double precision (H1): the direct solve's relative residual is 6.3e-10 (evaluation floor phi_w 1.59e-9), any exact correction of a CG result by the direct factor gives 4.6e-10 to 6.3e-10, no vector of 24 tried is below 4.55e-10, and even evaluated exactly the best double is at 1.285e-10 (representability floor 1.78e-10), so ADR 0438's A14 limit of 1e-10 is unattainable on this model; no library change, three of three mutations caught.

> Gap: ADR 0438's A14 (relative residual 1e-10 for the six CG keys on the Tet10 file cantilever) is below this model's representability floor (ADR 0849: best double 1.285e-10, f64 evaluation at least 4.55e-10); it stays a recorded miss until the maintainer amends the limit (ADR 0849 open question 1). The CLI subcommand and MCP tool are F-405's.

No follow-up item: the answer on the limit is applied by a further registration of F-386.

## Addendum 2: the checks of rule 7 (2026-11-28)

Run after Addendum 1's commit a40dce22, each once, with the target directory under the scratch folder (logs there):

- `rustfmt --edition 2021 --check crates/rcfd-api/tests/sb_solid_case_tet10_floor_adr0849.rs` (in place of `cargo fmt -p
  rcfd-api --check`, which fails with os error 206 on this machine): clean.
- `cargo clippy -p rcfd-api --all-targets -- -D warnings` (`clippy.log`): one finding in the new test,
  `manual_pattern_char_comparison` in the helper that reads the true residual from a diagnostic. The closure
  `|c: char| c == ',' || c == ')' || c == ' '` was replaced by the array `[',', ')', ' ']`, which matches the same
  characters. Clippy again (`clippy2.log`): clean. No check's logic changed, and the registered run was not made again.
- `cargo test -p rcfd-api --release --lib` (`lib.log`): 160 passed, 0 failed, 4 ignored.
- `cargo test -p rcfd-api --release --test baseline_hashes` (`baseline.log`): 3 passed, 0 failed, 1 ignored (as before).
  No shared solver file was changed; it was run for row B1.
- B1: `git diff 1cd51d8a --stat -- crates` lists only the new test and its mutation patch.
- The 73 committed mutation patches under `crates/*/tests` all pass `git apply --check` on the branch.
- `python scripts/roadmap_proposals.py check docs/roadmap/proposals/0849-F-386.json`: "F-386: partial -> partial; gap set;
  note + 544 characters", exit 0.

B1 is met.

## Answers of the maintainer (2026-11-28), written by the lead

1. A14's limit: option (a), ADR 0438's A14 is amended to a relative residual of 1e-9 at a file tolerance of 1e-9, with this
   ADR's measured floor as its source; taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). K5 has the six CG keys at 8.1e-10 to 9.2e-10, so A14 is met under the amended
   limit, and the lead records F-386 done (the CLI subcommand and MCP tool are F-405's).

Merged at 59b4089e and pushed at d1ab2569.
