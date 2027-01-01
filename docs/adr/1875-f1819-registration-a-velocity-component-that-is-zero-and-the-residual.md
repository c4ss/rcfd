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
| G1 | the turbulent wedge above, without temperature, 600 iterations: `residual_growth()` and the log | no growth reported; the message of D4 names z and `residual_norm` | D3, D4 | | not stated | code verification (behaviour) |
| G2 | the same run is a case at all: `res_u` of its monitor after its lowest value | rises more than 10 times | the factor of ADR 1387 | 42 | 4 | code verification (control) |
| N1 | laminar wedge, 600 iterations: the messages at the end | names z and the key; not `flow_abs_tol` | D4 | | not stated | code verification (behaviour) |
| N2 | N1 with the key that the message names | converges, no message; largest difference of the velocity to N1 over the largest speed at most 1e-6 | tolerance 1e-8 of the run, two orders for the error against the residual | 1e-9 | 1000 | code verification |
| N3 | periodic laminar wedge: as N1, and with the key as N2 | as N1 and N2 | as N1 and N2 | as there | not stated | code verification |
| F1 | a flow that truly leaves its solution in such a wedge: the mesh of G1 with the default velocity correction and the guard off, 200 iterations | growth is reported | D3 must not hide it | | not stated | code verification (control) |
| F2 | a component that is slow but not at rest: 1e-7 of the speed across, its residual 0.5, by the function itself | counts as moving | D2 | exact | exact | code verification |
| B1 | `baseline_hashes`, `residual_growth_f1315`, `flow_abs_tol_f1647`, `residual_balance_f1428` | unedited, green | default unchanged | green | not stated | unchanged default output |

**Planted fault.** The watch takes `res_u` as it is: G1 must fail.

**Decision rule.** Done when every row holds. A miss of B1 or F1: nothing is merged, since a real warning would be lost. Another miss: partial. No limit changes after a run.

**Not covered:** solvers in time, variable density and VOF have the same norm; they have no such warning and do not end on it. The coupled solver refuses oblique symmetry planes, so its part is tested by F2 only.

## Sources

None outside the repository: ADR 1387, ADR 1565, ADR 1728.
