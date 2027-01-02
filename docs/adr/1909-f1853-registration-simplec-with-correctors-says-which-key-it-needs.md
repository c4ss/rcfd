# ADR 1909: F-1853 registration: simplec with correctors says which key it needs

- Status: registered 2027-01-02, before any code of F-1853. The runs below used programs that exist
- Item: F-1853
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1853-correctors-with-simplec`

Size (agent): small, one pull request

Brief: [docs/adr/briefs/f1853-correctors-with-simplec.md](briefs/f1853-correctors-with-simplec.md)

## What was reported

A small laminar piece with joined ends and slanted cells diverges with `solver.non_orthogonal_correctors` at 1, 3 and 10, and not with 0. The correctors are there for slanted cells.

## What it is

Not the joined ends. The same mesh with an inlet and an outlet diverges too. It is the fault of [ADR 0050](0050-wave27b-robustness-adaptive-stepping.md): `simplec` with correctors weighs the slanted part of the pressure flux with the wrong coefficient unless `solver.simplec_non_orthogonal_compensation = true`. That key cures it here. Its default is `false`.

2895 prisms and tetrahedra, `linear_upwind`, `alpha_u = 0.8`, up to 1000 iterations:

| Correctors | `simplec`, joined ends | the same with the key | `simplec`, inlet and outlet | the same with the key | `simple`, joined / open |
|---|---|---|---|---|---|
| 0 | stable | not run | converged, 273 | not run | stable / not run |
| 1 | diverged, 365 | stable | diverged, 244 | converged, 251 | stable / converged, 585 |
| 3 | diverged, 266 | stable | diverged, 248 | not run | not run |
| 10 | diverged, 263 | stable | diverged, 232 | not run | not run |

10 x 10 x 10 bricks that lean along the flow, or lean to and fro from row to row, one corrector, joined ends, 1500 iterations (4000 for 12, 15 and 18 degrees):

| Angle | lean | to and fro | with the key |
|---|---|---|---|
| 10 | settles | settles | not run |
| 12, 15, 18 | settles | not run | not run |
| 20 | grows: `res_u` 0.22 at the end | settles | settles (lean) |
| 30 | diverged, 1159 | settles | settles (lean) |
| 40 | diverged, 197 | grows: `res_u` 0.26 at the end | settles (to and fro) |
| 50 | diverged, 107 | diverged, 1023 | settles (both) |

**What is wrong today is what we tell the user.** The message at the divergence names `solver.simplec_boundary_compensation`. With that key the run still diverges, at 312. The key that helps is not named, and the check of the case says nothing.

## Decision

No numerics and no default change.

- **D1, the message.** Where a steady `simplec` run with `non_orthogonal_correctors` above 0 and without the compensation diverges, and the mesh has an internal face of 20 degrees or more, the message names `solver.simplec_non_orthogonal_compensation = true`. It stands before the advice on the boundary. Every other part of the message stays word for word.
- **D2, the warning SV341.** The same set-up is said by `rcfd validate` where it builds the mesh, by `--check-only` and at the start of the run, with the number of such faces, the steepest angle and the key as the fix. It says that this is a risk and not a prediction. SV339 and SV340 are taken by open branches.
- **The angle** is 20 degrees, the smallest at which a run grew. It was found on the leaning bricks above. The rows check it on the tetrahedra and on the pipe of ADR 0050, which did not set it.

**Existing tests.** D2 is merged only if no existing test goes red by it. Read beforehand: `wrong_setups_f1460` wants no finding on any shipped case. Of those only `cases/cavity/adapt_re100.toml` has correctors with `simplec`, and it sets the key. Tests that use correctors with `simplec` and count all warnings were searched and none was found; the checks of the request decide. If one goes red, D2 is taken out and reported, and D1 stays.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| M1 | bricks leaning by 50 degrees, one corrector, joined ends, run to its stop: the message | names the key of D1 | D1; diverged at 107 | named | exact | code verification (behaviour) |
| M2 | M1 with the key set | no divergence in 1500 iterations | run above | stable | not stated | code verification |
| M3 | the same message without D1's sentence, against the message of a run that D1 does not concern | the other parts word for word | D1 | equal | exact | code verification (behaviour) |
| S1 | SV341 on bricks leaning by 30 degrees and on a pipe as in ADR 0050 | said once, with the key as the fix | D2 | said | not stated | code verification (behaviour) |
| S2 | silent: 0 correctors, the key set, `simple`, straight bricks, bricks leaning by 10 degrees, `pimple` | silent | D2 | silent | exact | code verification (behaviour) |
| S3 | S1 with and without the key's fix applied: `validate` accepts the fixed case | no finding of SV341 | the fix must work | none | exact | code verification (behaviour) |
| E1 | `baseline_hashes` and every existing test | unchanged | no number is touched | unchanged | exact | unchanged default output |

**Planted fault.** The search leaves out the internal faces, so no face counts as slanted: S1 must fail.

## Not covered

- Whether `simplec_non_orthogonal_compensation` should become the default with correctors. Every run above says yes. It changes results, so it is a proposal for the maintainer and not part of this item.
- `linear_upwind` and laminar flow only. Other schemes and turbulence were not run.
- With correctors and a side of fixed pressure the sum over the cells at that side does not close (3e-5 to 7e-3 of the flow here). That is known from ADR 0204 (Q3) and ADR 0221 and is not changed.

## Decision rule

The item is done when M1 to M3, S1 to S3 and E1 pass. A missed row is reported as missed; no limit changes after a run.

## Sources

- ADR 0050, ADR 0102 and ADR 0105 in this repository. No others.

## Amendment 1, 2027-01-02, before the code was compiled or run

- **The angle is 15 degrees, not 20.** `docs/case-schema.md` already says that `simplec` with two correctors and without the key is unstable from 15 degrees ([ADR 0084](0084-wave37a-sheared-mesh-simplec-linearisation.md), sheared boxes). I had not read that table when I chose 20. My leaning bricks settled at 15 and 18, so the limit is on the safe side for them. The rows stay as they are: S1 uses 30 and 35 degrees, S2 uses 10.
- **S1 without the pipe.** The built-in pipe mesh is being removed from rcfd (ADR 1638), so no new test may use it. In its place: bricks that lean to and fro by 35 degrees, made by the test.
- **Silent too with `solver.frozen_flow = true`**, which solves no flow.

## Results by hand, 2027-01-02

The program of 270f0f1b9 (Windows, one thread; the log shows that its crates were compiled from this branch).

- **M1:** the run with bricks leaning by 50 degrees diverges, and the message names the key before the advice on the boundary. **M2:** with the key it runs its 1500 iterations. **M3:** `simple` on the same bricks diverges without either hint.
- **S1:** said for bricks leaning by 30 degrees and to and fro by 30. **S2:** silent for 10 degrees, straight bricks, no correctors, the key set, and `simple`. **S3:** silent with the fix applied. `pimple` and 35 degrees were not run by hand.
- **Shipped cases:** none of the 24 in `cases` and `example-projects` gets SV341.
- **Correction to D2:** the command that builds the mesh and shows such warnings is `rcfd check`. `rcfd validate` reads the text only and says that it does not evaluate them. Nothing in the code changes by this.
