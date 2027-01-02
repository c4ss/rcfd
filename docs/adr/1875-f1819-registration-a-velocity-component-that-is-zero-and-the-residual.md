# ADR 1875: F-1819 registration: a velocity component that is zero, and what the run says about its residual

- Status: registered 2027-01-01, before any code of F-1819
- Item: F-1819
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1819-component-at-rest`, from main at 2a3333ccd

Size (agent): small, one pull request

Brief: [docs/adr/briefs/f1819-component-at-rest.md](briefs/f1819-component-at-rest.md)

## What is wrong

The default norm divides the imbalance of each velocity component by the variation of that component. Where a component is zero in the whole flow, as across a wedge, that is rounding divided by rounding: 0.5 to 1. `res_u` is the largest of the components, so it stays there. The cure exists, `solver.residual_norm = "balance"` ([ADR 1565](1565-f1428-registration-a-residual-norm-that-knows-what-rounding-can-resolve.md)). But the run does not name it, and says two things that are false.

Seen by hand with the program of main 3544a8f66 (Windows), a wedge of a pipe with symmetry on its sides, steady `simplec`:

| Case | What the run says | What holds |
|---|---|---|
| turbulent, layers slanted to 82 degrees, `face_flux` | "the velocity residual has grown: lowest 2.35e-2 at iteration 206, largest since 9.87e-1 … its reported numbers are not a solution" | continuity 5e-14, `res_p` 2e-9; speed across 1.4e-11 of 1.2 m/s |
| laminar, inlet and outlet, 600 iterations | "The floor of the pressure solves keeps this run from converging … set solver.flow_abs_tol = 1e-10" | with that key `res_u` is 0.76 at the end; with `balance` the run converges after 131 iterations |
| laminar, periodic along the pipe, body force | the same | with that key no change, and `balance` no longer converges with it; `balance` alone converges after 202 |

## Design

- **D1.** The segregated and the coupled steady solver keep the residual of each component of the last iteration beside their largest. Nothing that they solve or report changes. With the norms `scaled` and `balance`, which judge the components together, there is none to keep.
- **D2.** A component is *at rest* when its largest cell value is at most 1e-9 of the largest of all components after the iteration. In the cases above it is 1e-13 to 6e-11. The number decides only what is said, never when a run ends.
- **D3.** The watch that reports a grown residual (ADR 1387) takes the largest residual of the components that are not at rest. If none is at rest, or all are, it takes `res_u` as before.
- **D4.** A steady run that ends without converging, and in whose last 20 iterations `res_u` was above `solver.tolerance_u` while the components not at rest were below it, says so: which component is zero, its largest value, and the key. For `coupled`, which has no such norm, it says that the residual means nothing there. The advice of ADR 1728 about the floor of the pressure solves is then left out, since it does not help here; if it still holds with the other norm, the next run says it.
- **D5.** The default norm stays. Whether `auto` should use `balance` everywhere is a question for the maintainer: it would end runs that now go on to their limit, and ADR 1565 leaves it open.

## Checks

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| G1 | the turbulent wedge above, 600 iterations, targets 1e-6: `residual_growth()` and the log | no growth reported; the message of D4 names z and `residual_norm` | D3, D4 | | not stated | code verification (behaviour) |
| G2 | the same run is a case at all: `res_u` of its monitor after its lowest value | rises more than 10 times | the factor of ADR 1387 | 42 | 4 | code verification (control) |
| N1 | laminar wedge, 600 iterations: the messages at the end | names z and the key; not `flow_abs_tol` | D4 | | not stated | code verification (behaviour) |
| N2 | N1 with the key that the message names | converges, no message; largest difference of the velocity to N1 over the largest speed at most 1e-6 | tolerance 1e-8 of the run, two orders for the error against the residual | 1e-9 | 1000 | code verification |
| N3 | periodic laminar wedge: as N1, and with the key as N2 | as N1 and N2 | as N1 and N2 | as there | not stated | code verification |
| F1 | a true growth beside a component at rest, by the functions themselves: residuals 1e-6 for 100 iterations, then 1e-3, beside 0.9 of the component at rest | growth is reported; from `res_u` alone it is not | D3 must not hide it | | not stated | code verification (control) |
| F2 | a component that is slow but not at rest: 1e-7 of the speed across, its residual 0.5, by the function itself | counts as moving | D2 | exact | exact | code verification |
| B1 | `baseline_hashes`, `residual_growth_f1315`, `flow_abs_tol_f1647`, `residual_balance_f1428` | unedited, green | default unchanged | green | not stated | unchanged default output |

**Planted fault.** The watch takes `res_u` as it is: G1 must fail.

**Decision rule.** Done when every row holds. A miss of B1 or F1: nothing is merged, since a real warning would be lost. Another miss: partial. No limit changes after a run.

**Not covered:** solvers in time, variable density and VOF have the same norm; they have no such warning and do not end on it. The coupled solver refuses oblique symmetry planes, so its part is tested by F2 only.

**A second harm, seen while looking for a case for F1.** The flow of the first case, continued from iteration 500 with the default velocity correction, truly leaves its solution: continuity 3e-13, then 2 after 80 iterations and 1e40 after 280. The watch of today reports nothing, because `res_u` was 0.9 before and is 0.6 after. So the noise hides a real growth as well. No whole run was found that is settled for 50 iterations and then leaves within a short test, so F1 uses the functions; `residual_growth_f1315` keeps the whole run in two dimensions.

## Sources

None outside the repository: ADR 1387, ADR 1565, ADR 1728.

## Amendment 1, 2027-01-01: the second harm was overstated

The section "A second harm" says that the watch reported nothing because the noise hid the growth. Two things are wrong with that.

- The run had `solver.steady_divergence_guard = "off"`, which the section does not say. With the default guard the run ends.
- The noise was not the cause. With `balance`, so without noise in `res_u`, the watch of ADR 1387 is silent as well. The flow leaves its solution about 50 iterations after the restart, before the watch, which needs 50 quiet iterations, has a low level to compare with.

The same case repeated by hand (Windows), and printed here at the lead's request: does a run that truly leaves its solution get reported, and does that depend on the norm? The flow settles for 500 iterations with `face_flux`, then goes on with `gradient`. "F-1797" is a build of its branch of 2027-01-01, with a carried scalar that enters with 1 and starts at 0.

| Program | Divergence guard | Norm | What the run says |
|---|---|---|---|
| main 3544a8f66 | on (default) | default | pressure swings and grows, iteration 524; ended by the growth of the continuity error, 581 |
| main 3544a8f66 | on | `balance` | the same, same iterations |
| main 3544a8f66 | off | default | pressure swings and grows, 524; goes on to its limit |
| main 3544a8f66 | off | `balance` | the same |
| F-1797 | on | default | the same as main with the guard on, and the scalar grows, 563 |
| F-1797 | off | default | the scalar grows, 563; the run ends at 660, scalar at 2e7 |
| F-1797 | off | `balance` | the same, same iterations |
| F-1797, from the start, without the settled part | off | default | the scalar grows, 63; the run ends at 86 |

So each of these reports is independent of the norm. The guard of F-1797 compares the values of the scalar, not a residual. It looks at carried quantities only; a flow without one is left to the divergence guard and to the warning about the pressure.

Row F1 stays: by the functions, a growth after a long quiet time is hidden by the noise. No whole run has shown that.

## Amendment 2, 2027-01-02: results

Hosted run 53208990878 (the code of 32460b7b1, Ubuntu, release): every test passed.

| Row | Result |
|---|---|
| G1, G2 | pass: the residual rises more than 10 times after its lowest value, no growth is reported, the message names z and the key |
| N1, N2 | pass: the run stalls and names the key; with the key it converges, and the two velocities agree within 1e-6 |
| N3 | pass: the same with periodic ends |
| B1, three of four | `residual_growth_f1315`, `flow_abs_tol_f1647`, `residual_balance_f1428` pass, unedited; five of their tests are marked as ignored and did not run |

The runner prints no output of tests that pass, so how far the numbers of G2, N2 and N3 stay from their limits is not known from this run.

**Not run yet:** F1 and F2 (tests inside the library), `baseline_hashes` of B1 and the planted fault. The checks of the pull request run them. After the hosted run came only this text, the proposal and a merge of main with F-1503.

**Decision.** Done, if those checks are green. By the rule above, a miss of F1 or of `baseline_hashes` means that nothing is merged.

## Amendment 3, 2027-01-02: a periodic channel whose default residual calls an exact result a failure

A case that came up after the results: a turbulent channel of 128 bricks (the mesh `f1755_bricks.msh` of request 1843), periodic along x with a body force, symmetry across z, SIMPLEC, `k_omega_sst`. Since the seam repairs of main the flow is exact: both wall forces are right to 11 digits and the continuity error is 2e-12. The default residual stays near 0.5, so the run uses all 8000 iterations, ends with exit code 5 and warns that it "has left its solution". With `residual_norm = "balance"` it converges after 5005 iterations. Main 04f537b22, default norm; read from its result files, not run with this branch:

| | At the end |
|---|---|
| Velocity along x | 17.2 to 21.4 m/s |
| Largest velocity across (y, z) | 8.5e-13 and 3.1e-13 m/s, so 4e-14 of the speed: both at rest by D2 |
| `res_u`, `res_p` | 0.55, 6.4e-3 |

Does this item cure it without the key? **In the messages yes, in the end of the run no.**

- **The warning "has grown" should go.** It came from `res_u` of the components at rest (lowest 1.0e-2, largest since 0.87). It was first found at iteration 5081; the run with `balance`, the same flow, has at most 5.3e-11 m/s across at iteration 5005, so they were at rest by then and D3 leaves them out. `res_p` alone reaches 2.3 times its lowest held level, and the warning needs 10.
- **The notice of D4 should come instead.** It names the component at rest and the key `solver.residual_norm = "balance"`, which does cure the case.
- **The run still takes 8000 iterations and ends with exit code 5.** This item changes messages only; the test for convergence reads the same `res_u` as before.
- **Leaving out the components at rest would not be enough either.** `res_p` stays at 3e-3 to 8e-3 as well, for the same reason: no pressure acts in this flow (at most 4e-11), so its residual is rounding by rounding too. `balance` has a floor for both.

So this case speaks for the later question, `balance` as the default, and not for a wider D3.

**A gas is not covered.** The variable-density solver norms each velocity component and the temperature by their own size too. By its code, a gas of one temperature keeps `res_T` near 1 and ends as not converged. D3 and D4 look at the two constant-density solvers only. That is open, and belongs to the same later question.

Size (actual): small; 3 amendments; 0 heavy runs; 1 question (the default norm, kept for the maintainer); the bytes read were not measured.
