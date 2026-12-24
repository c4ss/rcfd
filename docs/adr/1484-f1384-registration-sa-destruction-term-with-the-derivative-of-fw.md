# ADR 1484: F-1384 registration: an opt-in linearisation of the SA destruction term with the derivative of fw

Status: **REGISTERED 2026-12-24, written before any code of F-1384 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1384-sa-fw-derivative.md` ([the brief](briefs/f1384-sa-fw-derivative.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1384-sa-fw-derivative` on 70e44bef4 ("the base"), scratch folder `E:/projects/cfd/w49i-work/f1384-scratch`.

Size (agent): done; 0; 2; 1; 190000

## The problem

[ADR 1476](1476-f1221-registration-sa-flat-plate-mesh-study-that-converges.md) found that the Spalart-Allmaras (SA) sweep cycles with period 2 on the 816-cell flat plate, beside a stable solution, and that holding `fw` ends the cycle. The sweep puts the destruction D = cw1 fw x^2/d^2 (x = nuTilde) on the diagonal as (D/x) with `fw` of the sweep before. The explanation was not tested by a changed linearisation. This item does that.

## Design

**D1, the term.** With K = d ln fw/d ln x the exact derivative is D' = (D/x)(2 + K). For x >= 0 the new form adds to the lagged one

- on the diagonal: e = max(0, D' - D/x) = max(0, (D/x)(1 + K)),
- on the right side: e x_old.

**D2, the derivative.** D'= cw1/d^2 (2 x fw + x^2 fw_r r_x), with

- fw_r = (dfw/dg) (1 + cw2 (6 r^5 - 1)) and dfw/dg = ((1 + c)/(g^6 + c))^(1/6) c/(g^6 + c), c = cw3^6;
- r = x/(S~ kappa^2 d^2): r_x = (S~ - x S~_x)/(S~^2 kappa^2 d^2), and 0 where r is capped at 10 or S~ <= 0;
- S~_x = q Sbar_x, where q is the derivative of the limiter in Sbar: 1, or 0 where `min_0p3` or `positive` holds S~, or for `allmaras` below -c2 Omega: Omega [c3 (c3 - 2 c2) Omega + c2^2 Omega]/((c3 - 2 c2) Omega - Sbar)^2;
- Sbar_x = (fv2 + chi fv2')/(kappa^2 d^2), fv2' = -(1 - chi^2 fv1')/(1 + chi fv1)^2, fv1' = 3 chi^2 cv1^3/(chi^3 + cv1^3)^2.

These are derivatives of the functions in `sa.rs`, made by hand from the model's published form.

**D3, what stays.** The production and the cb2 term stay explicit; a negative nuTilde keeps its form; wall cells with a fixed value keep it. The vorticity and the DES length are held in the derivative.

**The solution is unchanged.** At x_new = x_old the added terms cancel: e x - e x = 0. So both forms have the same converged discrete equations, whatever e is.

**The diagonal stays positive.** D/x >= 0 for x >= 0, since fw >= 0 for r >= 0. The addition e is >= 0 by the max. So the diagonal is at least that of today's form, and the off-diagonals are the same. The right side gains e x_old >= 0, so the new form creates no negative nuTilde that the old one would not.

**Why it should end the cycle: a local estimate, made beforehand.** Take one cell of the constant-stress layer without transport: S~ = u_tau/(kappa d), r = 1, chi = kappa y+. One sweep with relaxation a multiplies an error by m = 1 - a (2 + K - P')/(1 + E), with P' the scaled derivative of the production, E = 0 (lagged) or 1 + K (new).

| chi | K | lagged, a = 0.6 | lagged, a = 0.3 | new, a = 0.6 | new, a = 1 |
|---|---|---|---|---|---|
| 2 | 8.66 | **-5.6** | -2.3 | +0.38 | -0.04 |
| 5 | 0.97 | -0.54 | +0.23 | +0.48 | +0.13 |
| 7 | 0.16 | 0.00 | +0.50 | +0.53 | +0.22 |
| 20 | 2.27 | -1.40 | -0.20 | +0.44 | +0.06 |
| 200 | 2.46 | -1.53 | -0.26 | +0.43 | +0.06 |

Diffusion damps this, more so on a fine wall-normal grid. The cycling cell of ADR 1476 has chi of 2.0 to 2.2. K is so large there because S~ falls with nuTilde at this chi, so the derivative of S~ inside r is kept.

**Literature.** R. Dwight, "Efficiency improvements of RANS-based analysis and optimization using implicit and adjoint methods on unstructured grids", thesis, 2006 (elib.dlr.de/50794, read), section 3.2, eqs. (3.33) to (3.36), PDF page 54: common practice keeps only the source Jacobian of the helpful sign; the thesis approximates dD/dx by 2 cw1 fw x/d^2, without fw', and warns that production and destruction Jacobians that nearly cancel make convergence very poor when only one is kept. In the layer above P' is only about 0.25 (1 + dlnS~/dlnx) against 2 + K, so the warning should not bite here; row C3 measures it. NASA/TM of the improved SA-neg numerics (ntrs.nasa.gov 20200000068, read), section 5: a larger diagonal helps convergence and robustness. ICCFD7-1902 could not be fetched (the server refused); the SA-neg form is the one already in the code.

**D4, the switch.** `turbulence.sa.destruction` = `lagged` (default) | `newton`, left out of the hash and of the written text at its default. It goes to the model through `set_option("destruction", ..)`, since the model context is built by struct literals in existing tests. With another turbulence model the value `newton` is refused, as the other SA options are. It works for steady runs, `pimple` and DES alike; the last is not tested.

## Set-ups

**Plate**: `Plate` of ADR 1476, P3 (first-order nuTilde) and P4 (linear-upwind), `relax_turb` 0.6, `relax_nut` 0.5, stop at a velocity change below 1e-9 and a nuTilde change below 1e-6 after iteration 200, at most 14000 iterations.

**Comparison of converged values.** At that stop the values still carry an iteration error of about 1e-6 (first-order runs of 3264 and 13056 cells in ADR 1476: 3e-7 and 1e-6 relative between K9 and the default). So after the stop is recorded, both runs of a pair go on with the absolute tolerance of the nuTilde solver at 1e-24 in place of 1e-14, until the velocity change is below 1e-13 and the nuTilde change below 1e-11, at most 40000 more iterations. Cf at x = 0.4, 0.6, 0.97 and 1.0 is then compared.

**Aerofoil**: ADR 1027's set-ups on the mesh M1w-far500: SA-a13 and SA-a16 (`relax_nut` 0.5, converged in 777 and 2008 iterations) and RN-a13 and RN-a16 (`relax_nut` 1.0, stalled in a period-2 cycle), each with `newton`, at most 8000 iterations, by the release `rcfd-cli`, one thread each, two at a time. The lagged SA runs are repeated on this build.

**Transient**: a channel of 8 by 12 cells with a fixed parallel flow; one step of `begin_time_step` (Euler), 60 sweeps, both forms.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | the 816-cell grid | P3 with `newton`, and P4 with `newton` | both converge | acceptance | about 1200 iterations | 10 | solution verification |
| C2 | the same solution | P3, 816 cells, `newton` at 0.6 against `lagged` at 0.3 (K9): Cf, continued | 1e-8 relative | tolerances.md, "Same discrete problem by two routes" | 1e-10 | 100 | code verification |
| C3 | not slower | 3264 and 13056 cells, P3 and P4: iterations of `newton` over `lagged` at the first stop | 1.5 | acceptance ("a registered factor"); the known cure K9 costs 2.4 and 2.0 | 1.1 | 1.4 | solution verification |
| C4 | the same values | the same four pairs, Cf continued | 1e-8 relative | as C2 | 1e-10 | 100 | code verification |
| C5 | positive diagonal | the function of D1 over chi 1e-3 to 1e4, Omega d^2/nu 0 to 1e6, three limiters | addition >= 0, finite; diagonal >= the lagged one | first principles (Design) | met | exact | code verification |
| C6 | the derivative | D' of D2 against the central difference of the model's own `cw1 fw x^2/d^2`, away from the kinks | 1e-6 relative | tolerances.md, "Same discrete problem by two routes", weakened by the difference formula: error h^2 and 1e-16/h at h = 1e-5 | 1e-9 | 1000 | code verification |
| C7 | another SA case | SA-a13 and SA-a16: both converge; cl_eff against the lagged run; iterations | 1e-4 in cl_eff; factor 1.5 | acceptance ("a registered small difference", "a registered factor") | 1e-5; 1.1 | 10; 1.4 | solution verification |
| C8 | report | RN-a13 and RN-a16 with `newton`: does the cycle of ADR 1027 end? | reported | acceptance | ends | none (reported) | solution verification |
| C9 | transient | one time step, both forms, nuTilde of every cell | 1e-8 relative | as C2 | 1e-12 | 1e4 | code verification |
| N1 | negative control | P3, 816 cells, `lagged`, 3000 iterations | does not converge | ADR 1476, run C | cycles | exact | code verification |
| K1 | the key | default and `lagged`: same hash, same text without the key, same fields bit for bit; `newton` reaches the model (other iterates, same solution); refused with `k_epsilon` | as said | the acceptance of an opt-in; rule 3 | met | exact | unchanged default output |
| D1 | default bits | `baseline_hashes`; F1 of ADR 1476; diff of existing tests, goldens and patches | pass; pass; empty | rule 3 | met | exact | unchanged default output |
| Q1 | rule 7 | fmt, clippy `-D warnings` and `--lib` of `rcfd-turb` and `rcfd-api`, `docs_site`, `case_schema_page`, `physics_schema`, every mutation patch applies, `process_report.py --check` | pass, but for a generated file that is not current or a pure additive golden | rule 7 | met | exact | code verification |

**Tests.** `crates/rcfd-turb/tests/sa_destruction_newton_f1384.rs`: fast: C5, C6, C9, N1, C1 and C3 on 816 and 3264 cells; ignored heavy: C1 to C4 in full. `crates/rcfd-api/tests/sa_destruction_key_f1384.rs`: K1. The aerofoil runs are records in `docs/investigations/f1384-sa-destruction/`.

**Mutations.** V1 (committed): the right side e x_old left out; the fast comparison of 3264 cells must fail. V2: the max of D1 left out; C5 must fail. V3: the derivative of S~ left out of r_x; C6 must fail. V4: the key is not passed to the model; K1 must fail.

**Decision rule.** Done if C1 to C7, C9, N1, K1, D1 and Q1 hold and the mutations are caught. Partial otherwise. A missed limit stays, as a known miss.

**The default.** It is not changed here. If `newton` converges wherever `lagged` does, in at most the same number of iterations on every pair of C3 and C7, and also on the cases that cycle, a change of the default is put to the maintainer with the recorded results it would move. If it is slower somewhere, it stays an opt-in and the numbers are given.

**Not covered.** DES, three dimensions, the wall mode `auto_sa_law`, parallel runs beyond the ones named, the linearisation of the production term.

## Amendment 1 (2026-12-24, before the corrected runs)

The first run of the fast tests was made at 62dd179e1. All its rows met their limits, but the test of C5 failed on an assertion of its own that is not in the table: that the max of D1 acts somewhere in the sweep. It never does with the model's default coefficients. By the closed form, evaluated outside the test after that run, the addition is there at least 0.517 D/x on the swept points, so without the max the diagonal would still be larger than the lagged one. For other coefficients that the schema allows this need not hold (`cw3` = 5: 0.007 D/x).

1. **C5** gets a second set of coefficients, `cw3` = 10 (the top of its schema range) and the others at their defaults. For both sets the limits of the table hold unchanged. The max must act at one point at least of the second set; the number of points where it acts is printed for both. Mutation V2 is judged on this test.
2. **The continuation of C2 and C4.** The stop at 1e-13 and 1e-11 cannot be reached: the velocity change stays near 2e-10 to 7e-10 (the momentum solver's own tolerance), so both runs went on to the cap of 40000. Cf agreed to 7e-13 (816 cells) and 2e-13 (3264 cells, first order), and these results stand. The heavy tests keep the cap. The two fast tests get a cap of 5000 to save time in every gate; limits unchanged.

## Amendment 2 (2026-12-24, before the corrected run of K1)

The first run of K1's tests failed twice, both times in the set-up of the test.

1. The refusal with `k_epsilon` came as registered, but already from the parser, where the test did not expect it. The channel text also lacked a turbulence length for that model. The test now reads the parser's errors.
2. The channel asked for residual targets of 1e-11, which neither form reached in 4000 iterations, so the assertion "both converged" failed, for `lagged` too. nuTilda of the two forms agreed to 1.6e-9 of its largest value. In its place the test asks that `lagged` has settled: its change from iteration 3000 to 4000 is at most the limit of the comparison. That limit, 1e-6 of the largest nuTilda, was in the test from the start but not in the table; it is written down here.

## Addendum 1 (2026-12-24): results

All runs were made on this Windows machine, release profile. The aerofoil runs used `rcfd` built from the code of 62dd179e1 (the library code has not changed since). Numbers of every aerofoil run: `docs/investigations/f1384-sa-destruction/results.json`.

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1 | converge | 816 cells: first order **540** iterations, linear-upwind 466 | yes |
| C2 | 1e-8 | Cf against `lagged` at relaxation 0.3 (1512 iterations): 7e-13 | yes |
| C3 | 1.5 | table below: 0.95 to 1.10 | yes |
| C4 | 1e-8 | 2e-13 to 8e-13 | yes |
| C5 | addition >= 0 | holds for both coefficient sets; the max acts at 0 points with the defaults, at 18 with `cw3` = 10 | yes |
| C6 | 1e-6 | 2.7e-8 at 76986 points | yes |
| C7, 13 degrees | converge; 1e-4; 1.5 | 795 on 777 iterations; cl_eff 1.342885671 on 1.342885864 | yes |
| C7, 16 degrees | converge; 1e-4; 1.5 | **`newton` does not converge in 8000 iterations**: cl_eff swings from 0.3 to 1.8, at the end 1.483 with cd_eff 0.119. `lagged`: 2011 iterations, 1.543577, 0.0329 | **no** |
| C8 | reported | `relax_nut` 1.0: both cycles of ADR 1027 end, 13 degrees in 797, 16 degrees in 1627 iterations, cl_eff 1.342886 and 1.543576 | - |
| C9 | 1e-8 | 3.7e-11 after 60 sweeps (1.5e-5 after one) | yes |
| N1 | does not converge | velocity change 6.84e-4, nuTilde change 0.031 after 3000 iterations | yes |
| K1 | as said | holds; `newton` differs by 9.7e-3 after 5 iterations and by 1.6e-9 after 4000 | yes |
| D1 | pass; pass; empty | `baseline_hashes` 3 passed; F1 of ADR 1476 passed; no existing test, golden or patch edited but the generated inventory (below) | yes |
| Q1 | pass | fmt, clippy clean; `--lib` 25 and 180 passed; `docs_site`, `case_schema_page`, `physics_schema`, `case_hashes_w48u`, `des_tree`, `sa_wall_w49e`, `turb_models`, `feature_registry_f1109`, `f294_transient_keps_sa` and the two inventory tests passed; 599 mutation patches apply; the process report names only `docs/adr/index.md` | yes |

**Iterations to the stop of ADR 1476** (C3):

| Cells | nuTilde convection | `newton` | `lagged` | Factor |
|---|---|---|---|---|
| 816 | first order | 540 | cycles | - |
| 3264 | first order | 1142 | 1206 | 0.95 |
| 3264 | linear-upwind | 1104 | 1013 | 1.09 |
| 13056 | first order | 2934 | 2669 | 1.10 |
| 13056 | linear-upwind | 2682 | 2631 | 1.02 |

**Decision by the rule: partial**, because of C7 at 16 degrees. The limit stays; the row is the ignored test `c7_aerofoil_at_16_degrees_known_miss`. That test itself was not run: the same case was run once by the command line.

### The miss at 16 degrees

Outside the registration, the same case was run with other values of `turbulence.relax` (default 0.70), at most 8000 iterations:

| `relax` | `newton` | `lagged` |
|---|---|---|
| 0.60 | converged, 5936 | converged, 3298 |
| 0.65 | converged, 2632 | not converged, separated |
| 0.70 | **not converged, separated** | converged, 2011 |
| 0.75 | converged, 1489 | not converged: attached, small cycle |
| 0.80 | converged, 1126 | not converged: attached, small cycle |

Every converged run has cl_eff 1.54357 to 1.54358. From the uniform start both forms pass through separated states with a lift between 0.3 and 1.9 for hundreds to thousands of iterations, one degree below the angle at which steady SA has no steady state on this mesh (ADR 0760). When a run reaches the attached solution depends on the path. `newton` converges at four of five values, `lagged` at two of five. This makes chance on the path the likely cause. Five values are few, and it is not a proof.

**14 and 15 degrees**, also outside the registration, `relax` 0.70. The records of ADR 0760 show that `lagged` did not meet its targets at either angle in 8000 iterations. `newton` converges at 14 degrees in 993 iterations (cl_eff 1.423470, as in the record). At 15 degrees it does not: the lift stands still at 1.493204, as in the record, with residuals of momentum and pressure near 1e-10, so the target that is not met is that of nuTilde. So `newton` does not end every stall. The cause at 15 degrees was not looked for; it is proposed as an item.

### What this says about ADR 1476 and ADR 1027

The explanation of ADR 1476 has passed its test: only the linearisation was changed, and the 816-cell cycle is gone, with the same solution. The guess that the cycles of ADR 1027 have the same cause is supported by C8.

**The default.** By the registered condition it is not put to the maintainer: `newton` is slower by 2 to 10 % on three of the four fine-grid pairs and on SA-a13, and it misses 16 degrees. It stays an opt-in.

**Mutations.** All caught. V1 (committed): the comparison on 3264 cells fails, Cf off by 26 %. V2: C5 fails. V3: C6 fails, 2.96. V4: K1 fails, no difference between the forms.

**Generated file.** `npm run capabilities` added one row and its counts to the Studio's `inventory.json` and the counts in `docs/studio-coverage.md`. Nothing was removed or changed. This is under the maintainer's standing yes of 2026-12-17 for additive inventory rows.

**Deviations.**

- Amendments 1 and 2 corrected set-ups of tests, not limits.
- The mesh M1w-far500, built by the script with this build, has the sha256 `58edaa75...`, not the recorded `59e707a8...`. `lagged` gives 777 and 2011 iterations on it, the records 777 and 2008, and cl_eff differs by 3e-10 and 1.4e-7. Both forms were run on the same mesh, so the comparisons stand. Why the mesh differs was not looked for.

**Not proven.** That the miss at 16 degrees is chance. DES, three dimensions, `auto_sa_law`, a transient run of a whole case (one time step with a fixed flow was tested), and any system but Windows.

Size (agent), actual: partial; 0; 9; 1; 190000 (heavy runs: three grid pairs and six registered aerofoil runs; ten more for the diagnosis; the bytes were not counted again)

## Open questions for the maintainer

1. **Does C7 have to hold at 16 degrees?** The acceptance asks that the aerofoil cases are run and reported, and that another SA case is run; the limit on them is my own registration. (a) The item is done, with the known miss on record. (b) It stays partial until a run from the uniform start converges at 16 degrees and `relax` 0.70. Recommendation: (a), since the outcome near stall changes with `relax` for both forms.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1484, 2026-12-24, partial: the opt-in turbulence.sa.destruction = "newton" puts the derivative of the SA destruction term, that of fw included, on the matrix diagonal, never less than today's form, and keeps the converged solution. The 816-cell TMR grid that cycles converges at the default relaxation in 540 iterations to the solution that relax_turb 0.3 finds (Cf equal to 7e-13). On 3264 and 13056 cells Cf agrees to 8e-13 and the iterations are 0.95 to 1.10 times those of the default. NACA 0012, relax_nut 1.0: the cycles of ADR 1027 at 13 and 16 degrees end (797 and 1627 iterations). relax_nut 0.5: 13 degrees converges to the same lift (795 on 777 iterations), but 16 degrees is still separated after 8000 iterations, where the default converges in 2011. The default is unchanged.

> Gap: Row C7 of ADR 1484 is missed at 16 degrees: with newton at relax 0.70 and relax_nut 0.5 the NACA 0012 run stays in separated states for 8000 iterations, while the default converges in 2011. With relax 0.60, 0.65, 0.75 and 0.80 newton converges and the default does so only at 0.60, so the miss looks like chance on the path near stall; that is not proven. Question 1 of the ADR asks whether this row has to hold.

> Follow-up: SA: the nuTilde residual that stalls at 15 degrees with the exact destruction derivative. Deps: F-1384. Acceptance: The NACA 0012 case SA-a15 of ADR 0760 with turbulence.sa.destruction = "newton", which ends after 8000 iterations at a steady lift (1.4932) with momentum and pressure residuals near 1e-10 and an unmet nuTilde target (ADR 1484), is diagnosed: the cell and the term that keep the nuTilde change up are named by runs that hold one term at a time, as in ADR 1476. Every limit not stated here is registered in the ADR before the run.
