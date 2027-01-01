# ADR 1881: F-1825 registration: exact zeros in the matrices of the coupled solver

- Status: REGISTERED 2027-01-01 23:30 UTC, before any code of F-1825 and before any run of its checks
- Item: F-1825
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`, version 10

Size (agent): partial; 0; 0; 1; 120175

Brief: [docs/adr/briefs/f1825-zeros-of-the-coupled-solver.md](briefs/f1825-zeros-of-the-coupled-solver.md)

## What was seen

F-1813 (ADR 1869, its branch) took the stored zeros out of the multigrid's prolongator. Its [steady run](https://github.com/c4ss/rcfd/actions/runs/53203657378) also counted zeros in the matrix that `solver.algorithm = "coupled"` hands to the multigrid: 53 percent on a duct of bricks with wall layers (L, 48,598 cells), 54 percent on one without (N, 51,597 cells). A row stores about 24 entries. The repair of F-1813 leaves these zeros alone.

## Where the zeros come from

Read in `coupled.rs`, not counted yet.

- The matrix is `S = C - sum_k D_k diag(M_k)^-1 G_k`.
- `G_k` (pressure gradient) and `D_k` (continuity) store an entry for every face of a cell and every direction `k`, with the component `k` of the face's area as its value. Where the face stands square to an axis, two of three components are exactly zero, and they are stored.
- The products `D_k M^-1 G_k`, and the wide part of `C` (the interpolated pressure gradient of Rhie and Chow), reach the neighbours of the neighbours. A neighbour across a corner is reached through two faces. If these face different axes, one factor is zero for every `k`. On a mesh of bricks along the axes that makes 12 of 25 entries.
- On slanted or round cells these products are not zero. On tetrahedra few zeros are expected, if any.

So there are two groups: the corner entries of `S`, used by the multigrid, and the zero components in `G_k` and `D_k`, used in every product of the linear solver.

Open: the duct has a bend of a quarter circle, where the corner entries in the plane of the bend should not be zero. Yet its share is as high as the count for straight bricks. Z-1 is to show why.

## Plan

Nothing is built before F-1813 is in `main`, because its rule for zeros is used again here.

- **A:** `S` is handed to the multigrid without its exact zeros.
- **B:** A, and `G_k` and `D_k` store no exact zeros either.

Diagonals stay stored in every case. The fallback of ADR 1869, amendment 6, holds for A as well: where the strength limit is zero, the zeros stay.

**The rule: no result may change.** If one bit differs, the sign of a zero included, the variant is not built without a key, and the lead decides whether a key is worth having.

## Rows

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| Z-1 | share of exact zeros in `M_k`, `G_k`, `D_k`, `C`, the products and `S`, and for `S` by place: the cell itself, across a face, two cells straight on, across a corner; on L, N and a duct of tetrahedra | reported | no limit | `G_k` and `D_k` two thirds, `S` half, `M_k` none; tetrahedra near none | none | solution verification |
| Z-2 | A and B against today on L, N and the tetrahedra, 20 iterations: linear iterations, residuals, continuity and largest change after each, velocity and pressure at the end | equal in every bit | the rule above; a term of zero changes no sum | equal | none | unchanged default output |
| Z-3 | every multigrid cycle and every product with `G_k` and `D_k` with and without the zeros, in the existing tests of the coupled solver | equal in every bit | as Z-2 | equal | none | unchanged default output |
| Z-4 | seconds an iteration against the program with F-1813, measured as in ADR 1869, E-6 | at most 0.95 on L or N, and at most 1.02 on all three meshes | less than 5 percent is not worth the code; 2 percent is the scatter of two equal runs | A 0.95, B 0.90 | 1.0 | solution verification |
| Z-5 | existing tests of the coupled solver and `baseline_hashes`, unedited | pass | rule 3 | pass | none | unchanged default output |

**Planted fault:** the zeros of `S` are stored again. A test that counts the entries of `S` on a small mesh of bricks must fail.

## What it should bring

Little, as far as the run of F-1813 tells. With its repair an iteration on L takes 1.99 s, 39.9 s for 20. All multigrid cycles together take 5.8 s of that, the finest level 1.0 s. Variant A can save at most part of these and of the building of the hierarchy. What the other 34 s go into was not measured. If the products with `G_k` and `D_k` have a large share, B brings more than A. Z-4 is measured before either is proposed, and if it is missed the item is closed with the numbers.
