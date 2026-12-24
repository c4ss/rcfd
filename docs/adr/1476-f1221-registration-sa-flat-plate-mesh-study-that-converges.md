# ADR 1476: F-1221 registration: a mesh study of the SA flat plate that converges on every grid

Status: **REGISTERED 2026-12-24, written before any code of F-1221 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1221-sa-flat-plate.md` ([the brief](briefs/f1221-sa-flat-plate.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1221-sa-flat-plate` on 2b3a0ca24 ("the base", `lead-batch20-1223`), scratch folder `E:/projects/cfd/w49i-work/f1221-scratch`.

Size (agent): done; 0; 1; 1; 230000

## The question

[ADR 1167](1167-f041-registration-sa-flat-plate-mesh-study-and-deviations.md) ran the Spalart-Allmaras flat plate on the nested grids of the NASA Turbulence Modeling Resource (TMR) with 816, 3264 and 13056 cells. The two finer grids converged; the 816-cell grid ended in a limit cycle. The item asks for three nested grids that all converge, a monotone sequence with a Richardson value within 5 % of its references, and a diagnosis of the cycle.

**The dependency F-041 is partial.** Of its open points, the mesh study is this item. The restated wording of its acceptance (the power law and the TMR value count, White's correlation is reported; the maintainer's answer of 2026-12-16 in ADR 1167) is the reading here too. Its other validation cases (step, aerofoil) do not touch this item. No earlier work on F-1221 was found (`git log --all --grep F-1221`, the branches, the ADRs).

## What is known beforehand

- **The numbers of ADR 1167** (gate run 49899680203) were read before this text. With linear-upwind convection of nuTilde the grids of 3264 and 13056 cells converged in 1013 and 2631 iterations. From its table: at x = 1.0 the finest value is +3.332 % on the power law, the order 1.079 and the Richardson value 2.71754e-3; from these follow, by the formulas below, about 2.7218e-3 (13056 cells) and 2.7266e-3 (3264 cells). With first-order convection, as the TMR codes use, the sequence is 2.735235, 2.732871, 2.734063e-3 at x = 0.970084: flat, not monotone.
- **The TMR codes on the grid of 52224 cells**: CFL3D 2.70673749e-3, FUN3D 2.70448475e-3 at x = 0.970084 (`docs/reference-data.d/1167-F-041.part`).
- **The wall switch at y+ 5 is not at work in the settled flow of the coarse grid.** From the axes file and the power law, the first cell centre of the 816-cell grid lies at y+ 1.22 in the first plate cell and at 0.75 at x = 1. It may act in the transient.
- **A cycle has been seen before**: with `relax_nut` 1.0 the aerofoil of ADR 1027 fell into a cycle of period 2 of the eddy viscosity in one near-wall cell, which the default 0.5 removed. Here 0.5 is in force.

## Design

### The mesh study

The grids are the TMR grids of 3264, 13056 and 52224 cells (every 8th, 4th and 2nd node of the vendored 545 x 385 axes, so exactly nested with ratio 2), that is ADR 1167's sequence moved one grid up. The runner, the boundary conditions, the run-up over [-1/3, 0], the settings and the interpolation of Cf are those of ADR 1167, P4: SIMPLEC, linear-upwind momentum, `alpha_u` 0.8, `relax_turb` 0.6, `relax_nut` 0.5, nuTilde 3 nu upstream and at the start, `component_diag_correction` on, SA defaults, **linear-upwind nuTilde**. A run stops when the largest velocity change is below 1e-9 and the nuTilde change below 1e-6 after iteration 200, at most 30000 iterations.

Linear-upwind nuTilde is chosen because P4 showed an order near 1.1 at both stations on the coarser grids, and because one scheme for momentum and nuTilde leaves one leading error. It is a choice made after seeing the values of ADR 1167. The first-order form, which the TMR codes used, is run on the same grids and reported.

With f3, f2, f1 the values on the coarse, medium and fine grid, `e32 = f2 - f3` and `e21 = f1 - f2`: monotone means `e32 e21 > 0` and `|e21| < |e32|`; the order is `p = ln(e32/e21)/ln 2`; the Richardson value is `f1 + e21/(2^p - 1)`. This is the Taylor expansion of the error on nested grids. (ADR 1167 writes the same with the other sign.)

### The diagnosis of the cycle

All on the 816-cell grid. The run C is ADR 1167's P3 (first-order nuTilde), 14000 iterations. In its last 1000 iterations the test records, at every iteration, the largest velocity change and the largest nuTilde change and the cell of each, the number of wall cells above y+ 5, of cells with negative nuTilde and of faces whose flux changed sign, and Cf(0.97). The period is the shift up to 400 at which the normalised autocorrelation of the largest velocity change has its first maximum above 0.9.

Each control changes one thing:

| Id | Change | It asks |
|---|---|---|
| K1 | eddy viscosity frozen at C's last state, momentum and pressure go on | does the flow alone cycle? |
| K2 | flow frozen at C's last state, nuTilde goes on | does the model alone cycle? |
| K3 | first-order momentum convection | the unlimited second-order momentum scheme |
| K4 | wall mode `Resolved` | the wall law and its switch |
| K5 | limiter `Min03` in place of `Allmaras` | the switch in S~ |
| K6 | no run-up: the plate part of the grid only | the jump from symmetry to wall at x = 0 |
| K7 | linear solvers to a relative 1e-8 | incomplete linear solutions |
| K8 | `alpha_u` 0.5 | the relaxation of momentum |
| K9 | `relax_turb` 0.3 | the relaxation of nuTilde |
| K10 | `relax_nut` 0.2 | the relaxation of the eddy viscosity |
| K11 | 69 x 25 nodes (finer along the plate only) | the streamwise size |
| K12 | 35 x 49 nodes (finer across only) | the wall-normal size |

K3 to K12 start from the uniform state and stop as C does. K8 to K10 and K7 change the way to the solution and not the discrete equations. If one of them converges, its state is a solution of C's equations, and a run R goes on from it with C's settings for 14000 iterations.

**Reading, fixed now.**

1. *Where*: the cell that holds the largest velocity change most often in the window, its place, and the same for nuTilde.
2. *Which equation*: K1 converges and K2 does not: the model alone cycles. K2 converges and K1 does not: the flow alone. Both converge: the coupling of the two. Neither: both.
3. *Which ingredient*: every control among K3 to K7, K11 and K12 that converges names an ingredient without which there is no cycle.
4. *Is there a solution at all*: if a run among K7 to K10 converges, yes. Then R says whether the iteration with C's settings stays at it (the cycle is a second attractor) or leaves it (the solution is unstable under C's iteration).

The cycle counts as **diagnosed** if 1 gives one cell with a share of at least one half and at least one control of 3 or of K7 to K10 converges. If not, the item is partial, and what was found is written down.

If one of K7 to K10 converges, the first of them in the order K10, K9, K8, K7 is also run on the grids of 3264 and 13056 cells, and the sequence of 816, 3264, 13056 cells is reported (E1).

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| M1 | converges | each of the three grids | velocity change below 1e-9 and nuTilde change below 1e-6, within 30000 iterations | acceptance | about 1000, 2600, 7000 iterations | 4 | solution verification |
| M2 | monotone | Cf at x = 0.97 and x = 1.0 | monotone as defined above | acceptance | differences -4.8e-6, then -2.3e-6 at x = 1.0 | 2 | solution verification |
| M3 | power law | Richardson value at x = 1.0 against 0.0576 Re_x^-0.2 | 5 % | acceptance | 3.2 % | 1.6 | validation |
| M4 | TMR value | Richardson value at x = 0.97 against 2.70565e-3 | 5 % | acceptance | 0.9 % | 5 | validation |
| M5 | gate run | M1 to M4 in one test in a hosted gate of `windows-latest` with `-f only` | passes | acceptance | passes | exact | solution verification |
| G1 | diagnosed | the reading above | one cell with a share of 0.5 or more; one control converges | acceptance | met | 1 | code verification |
| F1 | a fast test on the same path | 3264 and 13056 cells: both converge; Cf of 13056 cells: +1.034 % on 2.70565e-3 at 0.97, +3.332 % on the power law at 1.0 | 0.001 percentage points each | ADR 1167, S2-P4 and S13-P4; tolerances.md, "Agreement with a published value" (the published digits) | 0 | exact | unchanged default output |
| F2 | the arithmetic | the Richardson formula on f = 1 + h and on f = 1 + h^2, h = 4, 2, 1 | value 1 and order 1 and 2 to 1e-12 | tolerances.md, "Same discrete problem by two routes" | 1e-15 | 1000 | code verification |
| N1 | negative control | the formula on ADR 1167's first-order values 2.735235, 2.732871, 2.734063 | no value | ADR 1167, S2-P3 | none | exact | code verification |
| E1 | report | the sequence of 816, 3264 and 13056 cells with the cure, if there is one | reported | the section above | - | none (reported) | solution verification |
| E2 | report | the study with first-order nuTilde: convergence, sequence, Richardson value; each grid of both studies against CFL3D and FUN3D on the same grid | reported | the TMR set-up | flat, perhaps not monotone | none (reported) | solution verification |
| D1 | defaults | diff of `crates/*/src` and of every existing test, golden and mutation patch against the base | empty | rule 3 | empty | exact | unchanged default output |
| Q1 | rule 7 | fmt and clippy `-D warnings` of `rcfd-turb`, `docs_site`, every mutation patch applies, `process_report.py --check` | pass, but for a generated file that is not current | rule 7 | met | exact | code verification |

**Where the runs are made.** The new file is `crates/rcfd-turb/tests/flat_plate_sa_f1221_mesh_study.rs`. The study of M1 to M4 takes far more than two minutes, so by rule 7 it is an ignored heavy record, with F1 and F2 as the fast tests that every gate runs. For M5 the hosted branch carries one commit more, which takes the `#[ignore]` off this test and off that of E2 and gives both a time limit of 10800 s in `scripts/gate_limits.tsv`; that commit is not merged. The runs of the diagnosis take seconds to a few minutes and are made on this machine, once.

**Mutations.** V1: `cw1` times 1.01 in `sa.rs`; F1 must fail. Committed as `crates/rcfd-turb/tests/flat_plate_sa_f1221_mesh_study.mutation.patch`. V2: the nuTilde convection forced to first order in `sa.rs`; F1 must fail. V3: the test of monotone convergence left out of the formula; N1 must fail.

**Decision rule.** Done if M1 to M5, G1, F1, F2, N1, D1 and Q1 hold and the mutations are caught. Partial otherwise. A limit that is missed stays, with the test as a known miss.

**Not covered.** The finest TMR grid (208896 cells). A cure of the cycle as a new default or a new key: if the diagnosis finds a defect of the product, it is proposed as an item. The compressibility of the TMR runs (Mach 0.2). White's correlation, which is printed only.

## Open questions for the maintainer

1. **How often the heavy study runs.** (a) Never in a gate after this item: an ignored record beside the fast tests. (b) Weekly, by a row in `scripts/gate_schedule_only.tsv`, which needs the maintainer's word. Recommendation: (a), since F1 holds the values of the two coarser grids in every gate.

## Addendum 1 (2026-12-24): results

M1 to M5 and E2 come from the hosted run 51530179717 (`windows-latest`, selected, `-f only`) at 06853727276d, that is 92b0e37a8 with the gate-only commit named above, which also wrote the numbers to files. The gate branch is deleted. The other rows were run on this machine. Each row was run once.

| Id | Limit | Measured | Met |
|---|---|---|---|
| M1 | converged within 30000 | 1013, 2631, 11163 iterations; velocity change 9.6e-10, 1.0e-9 (9.96e-10), 9.3e-10; nuTilde change 0 | yes |
| M2 | monotone | x = 0.97: 2.728964, 2.733625, 2.735048e-3, order 1.712; x = 1.0: 2.717048, 2.721857, 2.723293e-3, order 1.743 | yes |
| M3 | 5 % | Richardson value 2.723905e-3 at x = 1.0: **+3.41 %** on the power law (2.634077e-3) | yes |
| M4 | 5 % | Richardson value 2.735673e-3 at x = 0.97: **+1.11 %** on 2.70565e-3 | yes |
| M5 | passes | passed, 2289 s | yes |
| G1 | share of 0.5; one control converges | velocity: one cell, share 1.000; nuTilde: one cell, share 0.500; K9 and K12 converge | yes |
| F1 | 0.001 points | +1.034 % and +3.332 % | yes |
| F2, N1 | 1e-12; no value | met; no value | yes |
| E1, E2 | reported | below | - |
| D1 | empty | empty | yes |
| Q1 | pass | fmt and clippy clean, `docs_site` 2 passed, 595 mutation patches apply; the process report names only `docs/adr/index.md`, which is the lead's | yes |

**Decision by the rule: done.**

**Against the TMR codes on the same grid**, Cf at x = 0.970084071, linear-upwind (first-order) nuTilde:

| Cells | rcfd, 1e-3 | on CFL3D | on FUN3D |
|---|---|---|---|
| 3264 | 2.728930 (2.732871) | +0.02 % (+0.17 %) | +1.26 % (+1.41 %) |
| 13056 | 2.733591 (2.734063) | +0.83 % (+0.85 %) | +1.16 % (+1.18 %) |
| 52224 | 2.735014 (2.734827) | +1.05 % (+1.04 %) | +1.13 % (+1.12 %) |

The values of rcfd rise with refinement and those of CFL3D fall, so the distance to CFL3D grows. The fine grids do not bring the codes together: a difference of about 1.1 % remains. Its cause was not looked for.

**E2, first-order nuTilde.** All three grids converge (1206, 2669, 12139 iterations). The sequence is monotone here, with orders 0.64 (x = 0.97) and 0.77 (x = 1.0); Richardson values 2.736219e-3 (+1.13 % on 2.70565e-3) and 2.724199e-3 (+3.42 % on the power law). The two schemes agree in the Richardson value to 0.02 %. ADR 1167's sequence was not monotone because its coarsest grid is the one that cycles.

**E1, the cure K9 (`relax_turb` 0.3), first-order nuTilde.** The grids of 816, 3264 and 13056 cells all converge (1512, 2946, 5429 iterations). x = 0.97: 2.736222, 2.732905, 2.734099e-3; x = 1.0: 2.724586, 2.721128, 2.722402e-3. Not monotone even when converged: the 816-cell grid is too coarse for this sequence.

### The cycle of the 816-cell grid

1. *Where.* The largest velocity change (6.84e-4, constant) is always in cell 84 (x 0.218, y 2.6e-5). The largest nuTilde change (0.031) is in cell 122 (x 0.357, y 4.5e-5) in half of the iterations. The nuTilde change has period 2; the velocity change has a constant size, so the autocorrelation gives no period for it. No wall cell above y+ 5, no negative nuTilde, no flux that changes sign.
2. *Which equation.* K1 (eddy viscosity frozen) converges in 166 iterations, K2 (flow frozen) does not: **the model alone cycles.**
3. *Which ingredient.* Of K3 to K7, K11 and K12 only K12 (twice as many cells across) converges, in 1958 iterations. The momentum scheme, the wall law, the limiter of S~, the start of the plate, the linear solvers and the streamwise size are not needed for the cycle.
4. *Is there a solution.* Yes. K9 converges in 1512 iterations; K8 and K10 do not converge. From K9's state the run R stays converged for 14000 iterations with C's settings: **the cycle is a second attractor beside a stable solution.**

**Mechanism, from a probe outside the registration** (`docs/investigations/f1221-sa-cycle/probe.patch`): the flow is frozen, the iteration starts in the cycle, and one term of the model is held at its converged value. Holding `fw` alone ends the cycle in 83 sweeps. Holding S~, the `cb2` term or the diffusivity alone does not, nor does holding all three. In the column at x = 0.357, `fw` alternates between 0.67 and 1.45 at y 2.6e-5. The matrix takes the destruction as `cw1 fw nuTilde/d^2` on the diagonal with `fw` from the sweep before. `fw` is steep in r: g = r + cw2 (r^6 - r) has the slope 1 + 5 cw2 = 2.5 at r = 1. So a sweep that starts with too much nuTilde gets too much destruction and overshoots, and the next one the reverse. This explanation fits all the runs, but no run with a changed linearisation has tested it. Whether the aerofoil cycle of ADR 1027 has the same cause is a guess.

A user who meets such a cycle can set `relax_turb` lower or refine the grid across the layer.

**Mutations.** All caught. V1 (committed): F1 fails, +0.833 % in place of +1.034 %. V2: F1 fails, +1.051 %. V3: N1 fails, NaN values in place of none.

**Deviations.**

- The estimates of M2 to M4 have the wrong sign in part. They were derived from ADR 1167's Richardson value 2.71754e-3, and that value is wrong (next section). The 3264-cell value at x = 1.0 is 2.71705e-3, not 2.7266e-3, and the sequence rises. The limits were not touched, and no choice of the design rests on the sign.
- The probe was added after G1.

### An error in the record of ADR 1167

The text of ADR 1167 has the right formula, `f1 - e21/(2^p - 1)` with `e21 = f2 - f1`. Its test `crates/rcfd-turb/tests/flat_plate_sa_f041_mesh_study.rs`, function `richardson`, defines `e21` as fine minus medium and still subtracts. So its value lies on the wrong side of the finest grid. With the right sign, P4 of ADR 1167 gives 2.72618e-3 at x = 1.0, +3.50 % on the power law in place of +3.17 %; its limit of 5 % holds either way. The note of F-041 repeats +3.17 %.

**Not proven.** The orders 1.7 (linear-upwind) and 0.6 to 0.8 (first-order) are not the design orders 2 and 1, so the grids are not shown to be in the asymptotic range, and the Richardson values carry that doubt. The finest TMR grid was not run. The mechanism of the cycle is not tested by a repair. The heavy tests ran on Windows only.

Size (agent), actual: done; 0; 1; 2; 230000 (the bytes were not counted again)

### Open questions, continued

2. **The sign in the test of ADR 1167.** An existing test, so not edited here. Old: `Some((p, f[2] - e21 / (2f64.powf(p) - 1.0)))`. New: `Some((p, f[2] + e21 / (2f64.powf(p) - 1.0)))`. (a) Make this edit and add a dated correction to ADR 1167. (b) Leave the test and add the correction only. Recommendation: (a). No limit changes.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1476, 2026-12-24, done: with linear-upwind nuTilde the nested TMR grids of 3264, 13056 and 52224 cells all converge (1013, 2631, 11163 iterations) and monotonically at x = 0.97 and 1.0 (orders 1.71 and 1.74); the Richardson value is 2.72390e-3 at x = 1.0 (+3.41 % on 0.0576 Re_x^-0.2) and 2.73567e-3 at x = 0.97 (+1.11 % on 2.70565e-3); hosted gate run 51530179717 (windows-latest, selected). The 816-cell cycle is diagnosed: the turbulence equation alone alternates with period 2 in near-wall cells, beside a stable solution; relax_turb 0.3 or twice as many cells across the plate remove it. A probe outside the registration points to the destruction term, whose fw is lagged by one sweep. No product code changed. The distance to CFL3D on the same grid grows with refinement (0.02, 0.83, 1.05 %).

> Follow-up: SA: a linearisation of the destruction term that includes the derivative of fw. Deps: F-1221. Acceptance: An opt-in setting of the Spalart-Allmaras model linearises the destruction term with the derivative of fw with respect to nuTilde, in a form that keeps the matrix diagonal positive; the default keeps its bits. With it, the 816-cell TMR grid of ADR 1476 (run C, relax_turb 0.6) converges to a velocity change below 1e-9 and a nuTilde change below 1e-6, and its Cf at x = 0.97 equals that of control K9 of ADR 1476 within a registered tolerance. The grids of 3264 and 13056 cells converge to the values of the default within the same tolerance, and their iteration counts are reported. The aerofoil cases of ADR 1027 are run with it and reported. Every limit not stated here is registered in the ADR before the run.
