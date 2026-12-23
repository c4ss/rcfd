# ADR 1408: F-1335 registration: the pre-run pressure-lag estimate stops when its question is settled

Status: **REGISTERED 2026-12-23, written before any code of F-1335 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1335-lag-estimate-stops.md` ([the brief](briefs/f1335-lag-estimate-stops.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1335-lag-estimate-stops` on ccc79032e ("the base", `lead-batch19-1223`), without F-1281 and F-1303. Scratch folder `E:/projects/cfd/w49i-work/f1335-scratch`.

Size (agent): done; 0; 2; 0; 250000

## The acceptance, by clause

- **a.** In a check of a transient case of 1.5 million cells the estimate takes at most a third of the time it takes today, measured in pairs on the same machine.
- **b.** The decision whether SV301 is given does not change on any tracked case, the set-ups of ADR 0154, ADR 0160 and ADR 1384 A10b included.
- **c.** Where SV301 is given, its number differs by at most 5 %; if it differs, the text says "about".
- **d.** The adaptive corrector control and the in-step check keep their bits, no bit of a flow result changes, and `baseline_hashes` passes unedited.

## What is there

SV301 (ADR 0156 D7) is given when `rho >= 1.3`. `rho` comes from 60 power iterations `e_k = M e_(k-1) / g_k`, `g_k = ||M e_(k-1)||`, of the linearised lag map `M` of one trial step. It is the geometric mean of `g_31` to `g_60`. The norm is `||e||^2 = sum v_c e_c^2` with the cell volumes `v_c`.

**Who uses this estimate** (read in the source):

| User | Uses it for | Here |
|---|---|---|
| `SimFacts::of` (`check`, `run`, the service's run start, the study map, the design evaluation) | the message SV301, and whether the run-time watch starts | gets the early stop |
| `LagWatch` (`lag_estimate_next_step`, ADR 0172 D1) | the message SV301 during the run | unchanged, 60 iterations |
| the adaptive control (`pick_correctors`) | the corrector count, so the flow | unchanged |
| the in-step check (`pressure_lag_check` `warn` and `raise`, with ADR 1316's follow-up) | a message, or the end of the run | unchanged |
| `lag_onset_refusal` (ADR 0471) | the end of the run | unchanged |
| `lag_preflight`, `lag_trial`, `lag_trial_mode`, `lag_preflight_moving`, `Simulation::pressure_lag_preflight` | diagnostics and tests that read the number | unchanged |

## Design

**D1. The bound.** Let `L = 1.3` and let `lambda` be an eigenvalue of `M` with `|lambda| >= L` and left eigenvector `w`, `||w|| = 1`: `<w, M x> = lambda <w, x>` in the norm's inner product. Then `<w, M^k e_0> = lambda^k <w, e_0>`, and by Cauchy and Schwarz

`|<w, e_0>| <= ||M^k e_0|| / |lambda|^k <= G_k / L^k`, with `G_k = g_1 g_2 ... g_k`. (1)

This is exact for every matrix, symmetric or not, and for complex `lambda`. After `k` iterations it says how small the part of the start vector along any dangerous mode must have been for that mode not to have been seen. It does not look at whether `g_k` has settled, so an iteration that stands still on a smaller mode does not satisfy it early.

**D2. How small that part can be.** The start vector is a product of cosines plus `0.1 r_c`, with `r_c` from a fixed pseudo-random sequence, uniform on [-0.5, 0.5], so with standard deviation `s = 0.1/sqrt(12)`. It is divided by its norm `n_0`. For independent `r_c` the part along a unit `w` has the standard deviation `s sqrt(sum v_c^2 w_c^2) / n_0`, which is at least

`a = s sqrt(v_min) / n_0`. (2)

A sum of many such terms is close to normally distributed, whatever its mean, so its size is below `eta a` with a probability of at most `sqrt(2/pi) eta`. With **`eta = 1e-4`** that is at most 8e-5 for one mode. This is the registered part of the bound: the sequence is fixed, so "probability" means over the matrices, not over runs. `a` underestimates the part by `sqrt(v_c/v_min)` for a mode in large cells, which errs to the safe side.

**D3. The rule.** After iteration `k` the estimate stops if all three hold:

1. `ln G_k - k ln L <= ln(eta a)`;
2. `g_k < L`;
3. the estimate from the `k` iterations made so far, formed as today over their second half, is below `L`.

Else it goes on, up to the 60 of today. A stopped estimate gives no SV301, and its number is not printed anywhere. An estimate that is not stopped is today's, bit for bit. So near the threshold, and for every case that warns, all 60 iterations are made, and the text and number of SV301 do not change at all: "about" is not needed.

Rule 1 can be met within 60 iterations only while the mean growth is below about `L exp(-ln(1/(eta a))/60)`, that is 0.9 to 0.95 for usual meshes, or 1.0 where the first iteration has thrown away most of the start vector.

**What the bound does not cover.** `rho` of today is a growth over 30 iterations, not an eigenvalue. For a matrix far from normal it could reach 1.3 with every eigenvalue below; after a stop that would need a growth by `1.3^30 = 2620` that nothing before has shown. I cannot exclude it by proof. A2 and A3 test the decision against today's on every tracked case. The pressure solves of the map have a relative tolerance of 1e-7, so (1) holds for the map as solved up to that error.

**D4. Where it lives.** A private setting of the trial copy in `pimple.rs`, set only by a new `lag_preflight_below(dt, iterations, nu_face, level)`; `Simulation::pressure_lag_settled()` calls it, and only `SimFacts::of` calls that. `LagPreflight` gets the number of iterations made. With an immersed body whose cells are left out of the norm (`lag_fluid`) the norm is not one of the whole vector, (1) does not hold, and there is no early stop.

**Not taken.** A looser tolerance of the map's pressure solves (a third off, ADR 1384) would change the number of the cases that warn. A stop on a small change between two iterations has no bound behind it.

## Arithmetic before the code

Today's code in a scratch copy, with every `g_k` printed: 78 set-ups. They are every tracked TOML file and TOML literal of a test to which SV301 applies (as ADR 0156 B2a collects them, and also `bench`, `docs` and the test folders; 1061 texts are skipped as templates, steady or not applicable), 21 cylinder set-ups of ADR 0154, 0160 and 1384 A10b, and four cavities. For each, the iteration at which the rule would stop follows from its printed `g_k`.

**The tracked cases by their distance to 1.3** (as a ratio; `eta = 1e-4`):

| Set-up | rho | Stop at |
|---|---|---|
| cylinder 256 x 256, dt 1/256 (ADR 0154 G256s, a clean run) | 1.1656 | never |
| cylinder 64 x 256, 1/256 | 1.4595 | never |
| cylinder 64 x 192, 1/128 | 1.4816 | never |
| `overset_case_f312.rs#0` (two files; `g_1 = 6e13`, then 1.0000) | 1.0000 | never |
| cylinder 192 x 192, 1/64 | 1.6918 | never |
| cylinder 64 x 256, 1/384 | 0.9899 | 40 |
| `registry_setups_w39a.rs#9`, `statistics.rs#62` | 0.9892 | 43 |
| cylinder 64 x 256, 1/192 | 1.8882 | never |
| cylinder 64 x 192, 1/256 | 0.7889 | 22 |
| `bench/large/l2_cylinder512_piso.toml` | 2.1735 | never |
| cylinder 128 x 96, 1/32 | 0.7456 | 21 |
| cylinder 64 x 256, 1/512 | 0.7359 | 20 |
| cylinder 256 x 256, 1/64 (the user's mesh) | 2.4184 | never |
| `transient_energy.rs#0` | 0.6952 | 18 |
| 8 more cylinders with fine wall layers | 2.49 to 9.82 | never |
| `cylinder-re100.toml` | 0.3578 | 10 |
| cavity 640 x 640 | 0.2992 | 10 |
| the other set-ups | below 0.34 | 1 to 9 |

No set-up at or above 1.3 would stop, and none above 0.99. With `eta = 1e-2` the clean run at 1.1656 would stop at iteration 56; that is why `eta` is smaller.

**Time.** The cavity's rho is 0.045, 0.099, 0.186 and 0.299 at 80, 160, 320 and 640 cells a side; I expect 0.42 to 0.45 at 1225. With `a = 4.5e-5` and `g_1` near 0.01, (1) then stops at iteration 14 or 15 of 60. The trial step is 3 % of the estimate at 640 (1.5 of 46.2 s). Estimate: 0.27 to 0.28 of today's time.

## Checks

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | a | 1225 x 1225 cavity of ADR 1384, 2 threads, one program: the estimate of today and the settled one, one after the other, two pairs with the order changed | settled over today at most 1/3 in each pair | the acceptance | 0.28 | 1.2 | code verification |
| A2 | b, c | every tracked TOML file and the 21 cylinder set-ups: SV301 from both estimates | same decision everywhere; where given, the same bits of rho, cell and position; at least 10 set-ups that warn and 10 that stop early | clause b; clause c, made stricter by D3 | equal | exact | unchanged default output |
| A3 | b, c | the TOML literals of the tests and documents, by the scratch census of ADR 0156 B2a run on the branch | as A2, without the minimum numbers | as A2 | equal | exact | unchanged default output |
| A4 | a, b | fast test: `cylinder-re100.toml` stops within 20 iterations; ADR 0154 K1 (64 x 256, 1/64) makes 60 and warns with today's bits | as stated | D3; twice the arithmetic's 10 | 10; 60 | 2; exact | code verification |
| A5 | b | unit test of the rule on a diagonal map: 0.3 for all entries but one of 2.0, whose part of the start vector is 0.01 `a`. The growth stands still within 1 % for at least 3 iterations | no stop in 60 iterations; with that entry also 0.3, a stop within 20 | D1, D2 | met | exact | code verification |
| A6 | c, d | replies of `check_case_headless`, base against branch: the 24 files of `cases/` and `example-projects/`, the five cavities of ADR 1384 A6, the nine cylinders of its A10b | equal bytes | clauses c, d | equal | exact | unchanged default output |
| A7 | d | `rcfd run` of 20 steps, base against branch: `cylinder-re100.toml`, K1 with 2 fixed correctors, K1 with `corrector_control = "adaptive"`, the 64 x 64 `piso` cavity: the restart file | equal bytes | the lead's message | equal | exact | unchanged default output |
| A8 | d | unedited: `baseline_hashes`, `case_hashes_w48u`, `w48v_adaptive_correctors`, `setup_warnings_w49j`, `sv301_service_w48z`, `w35b_lag_check`, `w36b_lag_known`, `lag_follow_f1273`, `sliding_lag_f1269`, `sliding_large_step_f1272`, `f885_kept_gradient_lag` (rcfd-api); `w48v_corrector_control` (rcfd-fv); `sv301_mcp_w48z` (rcfd-mcp); `w49j_warnings`, `w48v_coupling_warning`, `check_only_rules_f1320`, `point_rules_f1329` (rcfd-cli); lib tests of rcfd-fv and rcfd-api | pass | rule 3 | pass | exact | unchanged default output |
| Q1 | rule 7 | fmt, clippy `-D warnings` of rcfd-fv and rcfd-api, `docs_site`, every tracked mutation patch applies, the proposal check, `process_report.py --check` | as stated | rule 7 | met | exact | code verification |

A1 and A2 are ignored records, each run once. Heavy runs: A1 (about 8 minutes) and A2 with A3 (about 3 minutes each).

**Mutations.** V1: rule 1 replaced by "the growth has changed by less than 1 % since the last iteration" (A5 must fail). V2: rule 1 left out (A4 must fail: K1 starts with `g_1 = 0.003`). V3: no early stop at all (A4 must fail). V2 is committed as `lag_stop_f1335.mutation.patch`.

**Decision rule.** Done if A1 to A8 and Q1 hold on one commit and all three mutations are caught; else partial.

**Not covered.** The time of an estimate that warns or lies near the threshold: it is today's. The run-time watch, which could use the same rule. Device solves.

## Amendment 1 (2026-12-23, before any registered run)

- The arithmetic above counts 78 set-ups. The logs hold 73: 4 cavities, 21 cylinders and 48 census texts. The table and the conclusions come from these 73.
- A2 also walks the folders the census leaves out, so it takes every TOML file of the checkout outside `target`, `node_modules`, `.git` and `.claude`.

## Addendum 1: results (2026-12-23)

All registered runs were made once, on 666dbaf48, in the release build with 2 threads, on a shared machine that was 84 to 100 % loaded where noted.

| Check | Limit | Measured | Met |
|---|---|---|---|
| A1 time at 1225 x 1225 | settled over today at most 0.333 in each pair | 0.232 (59.4 s against 255.9 s) and 0.251 (63.3 s against 252.7 s, order changed); 13 iterations of 60; rho 0.4144 | yes |
| A2 tracked files and cylinders | same decision; same bits where given; at least 10 warn, 10 stop | 32 set-ups, 0 disagree; 14 warn with today's bits, 17 stop early | yes |
| A3 literals of tests and documents | the same | 41 set-ups, 0 disagree; none warns, 39 stop early | yes |
| A4 fast test | committed cylinder within 20; K1 makes 60 with today's bits | 10; 60, rho 4.3587 | yes |
| A5 unit test of the rule | hidden mode: 60; none hidden: at most 20 | stands still for 5 iterations, makes 60; 12 | yes |
| A6 check replies against the base | equal bytes | 38 of 38, 9 with SV301 | yes |
| A7 restart files of 20 steps against the base | equal bytes | 4 of 4 | yes |
| A8 unedited tests | pass | all; 296 lib tests, `baseline_hashes` 3 of 3 | yes |
| Q1 | as registered | fmt, clippy and `docs_site` clean; every tracked mutation patch applies; `process_report.py --check` names only `docs/adr/index.md` (the lead's) | yes, but for the proposal check |

The proposal check answers `unknown-item`, because F-1335 is not in the roadmap of this base.

**The case nearest to the level**, 256 x 256 at 1/256 with rho 1.1656, makes all 60 iterations. The highest rho that stops early is 0.9899, at iteration 40. The full list by distance is printed by A2 and agrees with the registration's table.

**Mutations.**

| Mutation | Caught by | How |
|---|---|---|
| V1, stop on a change below 1 % between two iterations | A5 | stops at iteration 2 with 0.300 while a growth of 2 is hidden |
| V2, no bound (committed) | A4 (and A5) | K1 stops at iteration 1 with 0.0029, so its SV301 is lost |
| V3, no early stop | A4 (and A5) | 60 iterations on the committed cylinder |

V1 passes A4: on the two cylinders a stop on a small change happens to decide correctly. Only the unit test shows its flaw.

**Deviations:** amendment 1. A2 finds 2 files more than the arithmetic, the copies in `example-projects-linux`, and A3 is the census as ADR 0156 collects it, without the folders added for the arithmetic, which A2 walks.

**Not run:** the ignored records of the existing test files.

**Decision by the rule: done.**

**Conflicts with the held branch** `f1303-cancel-in-lag-estimate` (F-1281 and F-1303), found with `git merge-tree`:

1. `crates/rcfd-api/src/sim.rs`, in `lag_preflight_until`: keep that branch's `cancel::point();` and this one's `match level`. This is the only textual conflict this item adds; those in `lib.rs`, `service.rs` and `validate_case.rs` exist with the base alone.
2. The test A4 of ADR 1384 (`cancel_inside_lag_f1303.rs`) takes a quarter of the full estimate as its limit. With the early stop a check makes 5 of 60 iterations on that case, so its committed mutation Y1 would probably pass the test. When both are merged, that test must take its limit from `pressure_lag_settled()`, or use a case that makes all 60 iterations. I have not run the merged tree.

**Size, actual:** done; 0; 3 heavy runs (A1, A2, A3; 2 were registered); 0; bytes read not counted.

## Open questions for the maintainer

None.

## For the lead: roadmap entries

> F-1335: done.

> Note: ADR 1408, 2026-12-23, done: the pre-run pressure-lag estimate of SV301 stops as soon as a bound says that the warning is out of the question. At 1.5 million cells it takes 0.23 and 0.25 of its former time (59 and 63 s against 256 and 253 s, two pairs; limit one third). A case that warns or lies near the level of 1.3 makes all 60 iterations as before, so the text and number of SV301 keep their bits. The decision is the same on all 73 set-ups compared (32 case files and cylinders, 41 test texts), 38 of 38 check replies and 4 of 4 restart files have the bytes of the base, and baseline_hashes passes unedited.
