# ADR 1607: F-1481 registration: a sound beam at the rounding floor of the eigensolver

Status: **REGISTERED 2026-12-27, written before any code of F-1481 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's task of 2026-12-27 and under [the rules](../process/agent-rules.md), version 10. Branch `f1481-modal-default-tolerance`. Base: d816b39e1 (origin/main).

Size (agent): done; 0; 0; 0; 250000

Acceptance (the follow-up `modal-default-tolerance` of [ADR 1597](1597-f1460-registration-wrong-set-ups-that-the-engine-must-name.md), word for word): "Every limit not stated here is registered in the ADR before the run. The beam of ADR 1597 (2 m, 0.1 m square, 40 x 2 x 2 Hex8, held at one end) asked for three modes at the default settings gives its frequencies within 1e-8 of those with four modes and residual_test = "backward", or the message names the setting to change. The cause, the last of an equal pair of modes left out or rounding, is shown by a control. Results of cases that converge today keep their bits."

## Where it stands

Known before this record: the beam asked for three modes ends with an error after 200 iterations, a relative residual of 2.7e-10 against the tolerance 1e-10 (section "Amendment 1" of ADR 1597). ADR 0354 gives the floor of the default residual `||A x - mu M x|| / ||A x||` as `c eps ||A|| / mu` and chose to leave the default as it is. The solver already takes a whole cluster into its test (gap 1e-6, ADR 0283 D6), so an equal pair that is cut by the asked number is iterated and tested together. Rounding is therefore the expected cause; the controls decide.

Three case files of `mode_wall_f1051` end the same way today (`coriolis_whirl`, `tet10`, `tet10_flat`; largest residual 4.8e-10); two of them have a twin that differs only in `residual_test = "backward"`.

## Design

- **D1. The rounding bound.** The product `A x` of a row with `p` entries has a rounding error of at most `gamma_p |A| |x|`. A residual with `||r|| <= (p + 2) eps (||A||_inf + |mu| ||M||_inf) ||x||`, with `p` the most entries in a row of `A` or `M`, is not larger than the rounding of its own products: more iterations have nothing left to reduce.
- **D2. Acceptance at the cap.** Only with the default residual test, and only where the solver ends with `NotConverged` today (the last iteration allowed, some wanted pair above the tolerance): if every wanted pair is within the bound of D1 and has a relative residual of at most 100 times the tolerance (1e-8 at the default), the iterate goes on to the Sturm count and is returned as a converged one is. The factor 100 is what the acceptance allows for the frequencies; an asked smaller tolerance keeps its proportion. Nothing is computed before the last iteration, and no line of the way to a converged result changes: such results keep their bits. The report shows such a run by `iterations` = 200 and by its residuals, as they are.
- **D3. The message.** Where every pair is within the bound of D1 but one is above 100 times the tolerance, the error says that the residual is at the rounding of the model and names `residual_test = "backward"`. This is a new variant of `EigenError`; `NotConverged` keeps its form and text for a run that is really not converged.
- The repair is in `lowest_eigenpairs`, so modal, pre-stressed, rotating, cyclic, transformed and superelement modes all have it. The buckling solver has the scale-aware test as its default and is not touched.

## Checks

New tests and programs only, hosted Windows and Linux, each row once. "Base" is the program of d816b39e1.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| K0 base: the beam, three modes, default | ends with the error | ADR 1597 | 2.7e-10 | 2.7 | control |
| K1 base: the same with four modes, so that no pair is cut | ends with the error: the cut pair is not the cause. If it converges, the pair is a part of the cause and D2 is reconsidered before any other run | acceptance | error | recorded | control |
| K2 base: section 0.1 x 0.12 m, three modes, no equal pair | recorded, beside K1 | acceptance | error | recorded | control |
| K3 only the rounding removed: the iteration of the solver written in the test with vectors, products and solves in twice the digits; same matrices, start, subspace size, residual test and tolerance | every wanted pair at most 1e-10 within 30 iterations, while the solver itself with that start uses 200 and stays above 1e-10 | D1; ratio of the 4th to the 12th eigenvalue | about 10 iterations; residual under 1e-11 | 3 | control |
| F three modes at the default settings against four with `backward`, and against the values of K3 | relative difference of each frequency at most 1e-8 | acceptance | 1e-10 | 100 | code verification |
| W `tet10_flat` and `coriolis_whirl` against their `_backward` twins by `rcfd solid` | they end without an error; each frequency within 1e-8 | D2 | 1e-10 | 100 | code verification |
| N a pencil that is not at its floor (second differences, n = 200, 2 pairs, 3 vectors) stopped at the iteration where its residual first is under 1e-8 | `NotConverged`, residual between 1e-10 and 1e-8 | D1: the bound is 4.5e-12 there | error | 200 | code verification |
| X the beam 100 m long, three modes | the default ends with an error that names `residual_test = "backward"`; with that setting it gives its modes | D3 | floor 1e-7 to 1e-5 | 10 | input refusal |
| S `rcfd solid`, base against branch, on every case file of `solid_cases`, `solid_cases_si` and `mode_wall_f1051` | every case that ends without an error on the base: equal exit code and bytes of all files; those that change are only the three named above | rule 3; acceptance | equal | exact | unchanged default output |
| T the existing tests of `lowest_eigenpairs` and of modal analysis, unedited; the whole set in the pull request | 0 failed | rule 3 | 0 | exact | unchanged default output |

## Mutations

- MU1 the acceptance of D2 left out: F. **Committed as a patch.**
- MU2 the bound of D1 not asked: N.
- MU3 the factor 100 not asked: X.

## Decision rule

**done** when every row is met and MU1 to MU3 are caught on both systems. **partial** otherwise.

## Not covered

Fewer iterations: such a run still makes all 200. The default residual test itself (ADR 0354 left it to the user). `lowest_buckling_factors` with `residual_test = "relative"`.

## Sources

ADR 0283, 0284, 0354, 1120, 1597, read in the repository. The rounding bound of a product is the standard one and was derived here; no outside source.
