# ADR 1569: F-1437 registration: the bilinear map keeps its foot at the rounding floor

Status: **REGISTERED 2026-12-26, written before any code of F-1437 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's task of 2026-12-26 (given as text) and under [the rules](../process/agent-rules.md), version 8. Branch `f1437-bilinear-foot`. Base: 7aa2385fc (origin/main, with F-1083 merged).

Size (agent): done; 0; 0; 0; 200000

Acceptance (docs/roadmap/proposals/1564-F-1083.json, key `bilinear-map-foot-lost-to-rounding`): "Every limit not stated here is registered in the ADR before the run. In the bilinear projection of F-504 a wall point on or near a small quadrilateral far from the origin is mapped to its foot inside the patch, not to the nearest edge, in every order of the corners. The failing case is the default bladed rotor head of ADR 1564: the centres of its blade faces, with the corners listed from each of the four corners in both directions, lie within a registered distance of the patch; today up to 55 of 768 are put 1e-2 m off. The registered checks of ADR 0414 hold as before, and the default projection gives the bytes it gave before."

## The fault

`on_bilinear` (`crates/rcfd-fv/src/cosim/mapping.rs`) looks for the foot by Newton's method in the patch's own coordinates `(s, t)` and takes it only when the last step is `<= 1e-14` there. ADR 0414 D2 gives the reason: on a flat patch the second step is below that. It is not, when the patch is small against its distance from the origin: the difference between the patch's point and the wall point is known to about `eps M`, `M` the largest coordinate, so `(s, t)` only to about `eps M / h`. With `M` = 1.35 m and `h` = 0.02 m that is 1.5e-14. The steps then stay there, 1.11e-14 in run 51847906002 of ADR 1564, for all 50 iterations, and the right foot is dropped for the nearest edge.

The same place in the code of others:

- `rcfd-fem/src/contact.rs`, `project`: the same search with the same 1e-14. ADR 0517 amendment 1 has already mended it, by taking a last step of at most 1e-10.
- `rcfd-fem/src/tie.rs`, `solve`: the same number, but the last iterate is used whether or not it is reached. No wrong foot; up to 25 iterations for nothing.
- `rcfd-fem/src/fracture.rs`, the foot on an elliptical front: a step of an angle `<= 1e-14`, and a refusal with a message where it is not reached. A needless refusal is possible, a wrong foot is not.
- In `mapping.rs` itself the triangles, the segments and the radial basis have no iteration.

Only `on_bilinear` is changed here.

## Design

- **D1. When.** Nothing changes for a point whose search reaches 1e-14: the same iterate is taken, bit for bit. Only when all 50 steps have been made without it is the last iterate looked at again. A search that left the patch, or met a Hessian that is not positive definite, still gives no interior point.
- **D2. The stop.** The last iterate is taken when its last step moved the point of the patch by at most `16 eps M` **in metres**, `|ds X_s + dt X_t| <= 16 eps M`, with `M` the largest absolute coordinate of the four corners and the wall point. That is the size of the numbers subtracted, and needs no division by `h`.
- **D3. Why 16.** With the unit roundoff `u = eps/2`: a component of the patch's point is a sum of four products of a weight (at most three roundings) and a coordinate, `<= 8 u M`; the subtraction and the dot products with the tangents add `<= 8 u` of numbers of size `M`; three components give the factor `sqrt 3`. So the floor is below `14 eps M`; 16 is the next power of two.
- **D4. The danger of a looser stop.** Three things bound it. The last step is a displacement of at most `16 eps M`, about 5e-15 m at 1.35 m, not a share of the patch. The tests `0 <= s, t <= 1` and "no farther than the nearest edge" stay as they are, so a point beside the patch still goes to the edge. And a search that converges slowly has larger steps than that and is refused as today. In an arithmetic search over 400000 strongly warped patches with points up to two sides away no search ended without converging or leaving, at `M` near 1.

## Checks

`crates/rcfd-fv/tests/bilinear_foot_f1437.rs`, hosted Windows and Linux, each row once. The corner orders are the eight of a quadrilateral: from each corner, in both directions. `M` and `h` are the largest coordinate and the shorter side.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| C0 the failing case on the base commit: centres of the 768 blade faces of the default head farther than 1e-9 m from the patch, per order | on Linux 0, 1, 46, 43, 0, 42, 55, 0; on Windows at least 30 in one order | ADR 1564, run 51847906002 | the same | exact | code verification (control) |
| C1 the reason: of the points of C0, those whose search makes 50 steps, the last above 1e-14 in `(s, t)` and at most `16 eps M` in metres, and ends inside the patch | all | the fault as named above | all | exact | code verification (control) |
| F1 the same case with the repair, all orders: largest distance; largest error of a weight against 1/4 | `<= 1e-12` m; `<= 1e-11` | tolerances.md, only rounding, 1e-12; the weight is a length over `h` of at least 7.5e-3 m, with ten times room | 1e-15; 1e-13 | 1000; 100 | code verification |
| F2 rectangles of sides 1:1 and 4:1, flat and with one corner raised by 0.1 `h`, turned at random, at `M/h` = 1, 1e2, 1e4, 1e6 and 1e9; 25 feet inside each, on the patch and lifted by 0.05 `h`; all orders: error of the distance; of a weight | `<= 32 eps M`; `<= 64 eps M/h` | first principles: D3, once for the search and once for the rounding of the points themselves; twice that for a weight, whose length is the shorter side | 4 `eps M`; 8 `eps M/h` | 8 | code verification |
| F3 the flat ones with a point *beside* the patch, by `h/2`, 1e-3 `h` and `64 eps M`, on each side: the point goes to the edge: weights of the two far corners; error of the distance | 0; `<= 32 eps M` | D4; first principles | 0; 4 `eps M` | 8 | code verification (negative control) |
| F4 the same distances *inside* the edge: weight of the far corners against the distance over the side | `<= 64 eps M/h` | as F2 | 8 `eps M/h` | 8 | code verification |
| B1 bytes of every row and distance of `Projection` with and without correction and of `RadialBasis`: head in all orders and walls BP, BC of F-362, base against repair | equal | acceptance; rule 3 | equal | exact | unchanged default output |
| B2 bytes of every row of the bilinear map on the same: base against repair | equal but for the points of C0 | D1 | equal | exact | unchanged default output |
| A the tests of ADR 0414 and those that use the bilinear map, unedited: `cosim_f362`, `cosim_f504`, `si_solid_dynamic_bilinear`, `si_solid_dynamic_nonmatching`, `si_fsi_piston`, `si_solid_coupled`, `mode_wall_f1051`, `build_bladed_rotor_blade_f1083` | 0 failed | acceptance | 0 | exact | code verification |
| A2 every number these tests print, base against repair | listed; a stored value that moves stops the work and is asked about | the lead's task | none moves | | unchanged default output |

C0 and C1 are read on the base; they are not in the committed test, which would fail there. B1, B2 and A2 are made by a job on a gate branch.

At `M/h` = 1e9 a weight is known to `64 eps 1e9` = 1.4e-5 only. That is the coordinates' own rounding and no map can do better.

## Mutations

- MU1 the repair is taken out (the last iterate is never looked at again): F1 and F2. Committed as a patch.
- MU2 the test `0 <= s, t <= 1` is skipped: F3.
- MU3 the stop is made at the first step and at any size: F2 on the raised corner, and W1 of ADR 0414.

That the *size* of `16 eps M` matters, and not only that there is a last iterate, cannot be shown by a mutation: no search was found that ends without converging. It rests on D3 and D4.

## Decision rule

**done** when every row is met in its one run, MU1 to MU3 are caught and no stored value moves. **partial** otherwise.

## Not covered

The searches in `tie.rs` and `fracture.rs`; the cost (such a point still takes 50 steps); a strongly warped patch with several nearest points (ADR 0414 D2); feet on the diagonal split of the default projection, which has no such search.

## Sources

ADR 0263, 0414, 0517, 1564, read in the repository; the error bound is derived from first principles.

## Open questions for the maintainer

None.

## Addendum 1 (2026-12-26): results

One run, 51870177770, on hosted Windows and Linux, code a5475fc48. The Windows numbers are given where the two differ only by rounding.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| C0 | the registered counts on Linux; 30 in one order on Windows | Linux the same counts for the same orders; Windows 44, 46, 41 and 56 in four orders, 0 in the others; 187 of 6144 on each | yes |
| C1 | all | 187 of 187; the largest last step is 0.90 `eps M` | yes |
| F1 | 1e-12 m; 1e-11 | 4.6e-16 m; 7.0e-15 (Linux 7.7e-15) | yes |
| F2 | 32 `eps M`; 64 `eps M/h` | at most 0.059 and 0.027 of the limit | yes |
| F3 | 0; 32 `eps M` | 0; at most 0.041 of the limit | yes |
| F4 | 64 `eps M/h` | at most 0.022 of the limit | yes |
| B1 | equal | 26397 rows, 0 differ | yes |
| B2 | equal but for C0's points | 25926 rows, 374 differ: the 187 points of C0, with and without the correction, and no other | yes |
| A | 0 failed | 0 failed in 8 test files; 10 tests marked `ignore` there are not run, as always | yes |
| A2 | none moves | 781 printed lines; the only differences are a process id, a start time and a temporary path | yes |

The list of C0 was registered in the order of the diagnosis of ADR 1564, which turns first and then reverses. In the order of the test the Linux counts read 0, 1, 46, 43, 42, 55, 0, 0.

**No stored value moves.** Which results move: only those of a wall point that lies inside a quadrilateral, not at a corner, and whose search ended at the rounding floor. In F2 the code without the repair (MU1, which is the old code) loses 3118 of the 8000 feet, all types and places together, by up to half a side. So the fault was not rare for small faces far from the origin on meshes that do not match; none of the numbers the tests of row A print shows it. Why their walls did not meet it was not looked at.

The step at the floor is 0.90 `eps M` at most on the blade, against the 14 of D3's bound: the bound adds the worst of every rounding.

Mutations, on both systems: MU1 caught by F1, F2 and F4; MU2 by F3, F1 and by U1-B, U2-B and W2 of ADR 0414; MU3 by F1, F2 and by W1 of ADR 0414. The committed patch is MU1.

Decision by the rule: **done**.

Existing tests, goldens and mutation patches edited: none. New F ids: none.

Size (actual): done; 0; 0; 0; 210000

## For the lead: roadmap entries

> F-1437: done, ADR 1569. The bilinear projection takes the last iterate when its last step is within `16 eps M` of the coordinates; rows that converged before keep their bits, the other maps too.
> Seen and not changed: `rcfd-fem/src/fracture.rs` refuses a point near an elliptical front when its angle does not settle to 1e-14 (a needless refusal is possible, none has been seen); `rcfd-fem/src/tie.rs` makes up to 25 steps for nothing. Neither gives a wrong foot. No follow-up is proposed.
