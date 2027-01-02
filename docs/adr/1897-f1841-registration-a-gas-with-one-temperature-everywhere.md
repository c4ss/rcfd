# ADR 1897: F-1841 registration: a gas with one temperature everywhere settles, and its run ends as not converged

- Status: registered 2027-01-02, before any code of F-1841
- Item: F-1841
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1841-gas-of-one-temperature`, on top of the branches of F-1836 (ADR 1892) and F-1819 (ADR 1875)

Size (agent): small, one pull request

Brief: [docs/adr/briefs/f1841-gas-of-one-temperature.md](briefs/f1841-gas-of-one-temperature.md)

## What is wrong

A steady run with variable density asks `res_T` to fall below `solver.tolerance_u` before it counts as converged. That residual divides the imbalance of the energy equation by the variation of the temperature. Where the gas has one temperature everywhere, that is rounding divided by rounding, and it stays near 1. Seen on a pipe in [ADR 1892](1892-f1836-registration-wall-forces-of-a-gas-of-variable-density.md), amendment 5: `res_u` at 5.7e-15, `res_T` at 1, and the run ended as not converged with exit code 5. A gas of one temperature is the natural first check against a run of constant density.

**Does `solver.residual_norm = "balance"` ([ADR 1565](1565-f1428-registration-a-residual-norm-that-knows-what-rounding-can-resolve.md)) cure it? No.** Read in the code: the setting goes to the solver of constant density only. The gas solver never reads it, and nothing says so. The notice of [ADR 1875](1875-f1819-registration-a-velocity-component-that-is-zero-and-the-residual.md) does not cover the gas either.

## Design

- **D1.** With `solver.residual_norm = "balance"` a steady run of a gas takes the imbalance of its energy equation for zero where it is at most 1e-12 of the terms that balance. That is the rule and the number of ADR 1565 (`ResidualParts::res_balance`), with the sum of the sizes of all terms of the equation, `sum |a_ij| |x_j| + |b_i|`. It holds for both modes: low-Mach solves for the temperature, compressible for the total enthalpy.
- **D2.** Only `balance` does this. `auto`, the default, stays `reference` for a gas. Runs in time (`pimple`) do not stop by this residual and keep it.
- **D3.** A steady run of a gas that ends without converging, and in whose last 20 iterations `res_T` alone was above its target while the solved quantity spanned at most 1e-9 of its largest value, says so and names the key. All else that the run must meet (`res_u`, `res_p`, the turbulence) was below its target then, so the key is enough. The advice of ADR 1728 about the floor of the pressure solves is left out, as in ADR 1875 D4. The number decides only what is said.
- **D4.** Exit codes, results and residuals without the key stay. A gas case that has `balance` written already, without effect until now, can now end as converged.

**Not in this item.** A velocity component at rest in a gas, and a pressure without variation, have the same trouble. `balance` keeps leaving `res_u` and `res_p` of a gas alone. That is a follow-up.

## Checks

A laminar channel, 40 x 16 cells, 4 long and 1 high, Reynolds number 100 with the speed 1 and the height, `simplec`, `linear_upwind`, targets 1e-8, at most 600 iterations. The gas enters with the temperature 2.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| E1 | low-Mach, walls at 2, default norm: how it ends, and the notice | not converged; `res_T` above 0.01; the notice names `res_T` and the key, and there is none about the pressure floor | D3, D4 | `res_T` 1 | 100 | code verification (behaviour, control) |
| E2 | E1 with `balance` | converges, no notice; largest difference of the velocity to E1 over the largest speed at most 1e-6 | N2 of ADR 1875 | 1e-9 | 1000 | code verification |
| E3 | E1 and E2 with `k_omega_sst`, 1500 iterations, targets 1e-6 | as E1 and E2; difference at most 1e-4 | the targets are 100 times higher | 1e-7 | 1000 | code verification |
| E4 | walls at 2.000002, so a real heating of one millionth: `balance` against the default | both converge at the same iteration, temperature and velocity bit for bit equal, every `res_T` equal | D1: what rounding can resolve is judged as before | equal | exact | code verification |
| E5 | compressible mode, walls at 4: `balance` against the default | as E4 | D1 | equal | exact | code verification |
| B1 | `baseline_hashes`, `component_at_rest_f1819`, `vd_sst_case_f1503`, unedited | pass | D4 | pass | exact | unchanged default output |

**Planted fault.** The floor is left out, so that the energy equation is judged by its variation with `balance` too. E2 must fail.

## Decision rule

Done when every row holds. A miss of E4, E5 or B1 means that nothing is merged. A miss of E1 or E3 is recorded and makes the item partial. Limits do not change after a run.

## Sources

None outside the repository: ADR 1565, ADR 1875, ADR 1892.

Size (actual): filled in at the end.

## Amendment 1, 2027-01-02: E4 could not hold, seen before any run of the new code

The case texts of the rows with the default norm, run by hand with a program without this item (F-1836 at 924329973, Windows):

| Row | Ends | Last `res_T` |
|---|---|---|
| E1 | 600 iterations, not converged; `res_u` and `res_p` below 1e-8 from iteration 80 on | 1 |
| E3 | 1500 iterations, not converged; the others below 1e-6 from iteration 74 on | 1 |
| E4 | 600 iterations, **not converged** | 2.9e-8 |
| E5 | converged after 83 | 5.2e-12 |

With a heating of one millionth the default norm cannot reach 1e-8 either: rounding of the temperature itself leaves 2.9e-8. And the floor of D1 acts there earlier. It lies at 1e-12 of the terms, which is about `1e-10 / heating` in `res_T` in this channel: 1e-4 for one millionth, 1e-8 for one hundredth. So a weak heating is judged less sharply with `balance`, and "equal bits" holds only from about one hundredth on. E4 becomes two rows, the limits set now:

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| E4a | walls at 2.000002, `balance` against the default after 600 iterations | converges; largest difference of the temperature over the heating of 2e-6 at most 1e-3 | the floor of 1e-4 in `res_T`, ten times for the error against the residual | 1e-6 | 1000 | code verification |
| E4b | walls at 2.02 | as E4 was | D1 | equal | exact | code verification |

The decision rule takes E4a and E4b in the place of E4. The documentation says how weak a heating `balance` still resolves.

## Amendment 2, 2027-01-02: first hosted run, E4b and E5 missed

Run 53241548061 (Linux, at 9daa338dd): clippy and 12 of 14 tests green, E1, E2, E3 and E4a among them. **E4b and E5 missed.** Both compare the default with `balance` inside one program on one machine, so this is no difference between systems. Both runs end as converged at the same iteration (80 and 83), but the recorded `res_T` differ, for two reasons:

1. **A fault of the code.** With `balance` the residual came from `residual_parts`, which sums the rows of the matrix in another order than `normalised_residual`. The last digits differ from iteration 2 on: 2e-15 of the value at first, 1e-6 of it where `res_T` is near 1e-9. Cured: the residual is always that of `normalised_residual`, and `residual_parts` only decides whether it counts as zero.
2. **A fault of the rows.** D1 makes `res_T` zero below the floor, and a run passes the floor before it ends. In E4b that is from iteration 49 on, where the default gives 2.9e-9; in E5 from iteration 72 on, where it gives 3.7e-11. Both lie below the target of 1e-8, so nothing is decided by it. But "every `res_T` equal" contradicts D1, and cannot hold.

The test stopped at the comparison of `res_T`, so the equality of temperature and velocity has not been judged yet. By the decision rule nothing is merged with this miss. The rows stand as they are until the lead or the maintainer has decided on their wording.

## Amendment 3, 2027-01-02: E4c and E5c, written after a run

E4b and E5 stay **missed** in their first wording, for the reasons in amendment 2. The lead has decided that two new rows take their place in the decision rule, because "every `res_T` equal" contradicts D1 and no code could meet both. **These rows were written after a run had shown the miss.** What the run had not shown is whether temperature and velocity are equal.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| E4c | walls at 2.02, `balance` against the default, in one program on one machine | both converge at the same iteration; temperature and velocity bit for bit equal; every `res_T` bit for bit equal, except where `balance` gives 0, and that only where `res_T` of the default is below the target of 1e-8 | D1: nothing is taken for zero that still decides something | equal | exact | code verification |
| E5c | compressible mode, walls at 4 | as E4c | as E4c | equal | exact | code verification |

**Second planted fault.** The floor lies 1000 times too high. E4c must fail, because `res_T` is then 0 while that of the default is still above the target.

**Decision rule.** A miss of E4c or E5c means that nothing is merged, as it was for E4b and E5. That holds above all for temperature and velocity.
