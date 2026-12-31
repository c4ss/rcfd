# ADR 1793: F-1737 registration: a tie takes an interference

Status: **REGISTERED 2026-12-31, written before any code of F-1737 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, by the lead's assignment. Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: b4656dda6 of the main branch.

Size (agent): done; 0; 0; 0; 250000

Read: `tie.rs`, `mpc.rs`, `contact.rs` and `preload.rs` of `rcfd-fem`, `solid_case/bodies.rs`, the tests of F-1576 and their record ([ADR 1677](1677-f1576-registration-several-bodies-ties-and-contact-in-the-solid-case-file.md)).

## What is wanted

A joint that surely stays closed, such as a pressed-in ring, needs no contact solve: a tie is enough and is linear. But a tie has no way to say that the parts overlap. A thermal expansion that stands for the overlap also stretches the ring along its axis and around its hole, so it is no replacement.

`[ties.<name>]` takes `interference`, a length, as `[contacts.<name>]` does: the overlap along the normal, for a round fit the difference of the two radii (not of the diameters).

## Design

- **D1, the jump.** With `n` the outward normal of the first surface and `d` the interference, the tie holds `u_first - u_second = -d n` in the place of 0. Both methods make rows `u_s = sum c u + g`. For `node_to_surface`, `g = -d n` at the node. For `mortar` the jump is the interpolation of these nodal values, and `D u_s = M u_m + D g` gives the same `g`. No weight changes.
- **D2, the normal at a node** is the mean of the normals of its faces there, each weighted by the angle of the face at the node, so that it does not depend on how the diagonals lie. A component that a displacement constraint holds is set to 0 and the rest gets the length 1 again: at a mirror plane the normal lies in the plane. A node is refused where a face normal is more than 30 degrees from the result: the surface goes round an edge there, or the node is held along the normal, and no single direction exists.
- **D3, along the surface nothing slides**, as in every tie. With heat such a joint holds a shear that a real fit would let go. The documentation says it.
- **D4, the distance of the drawn surfaces does not count**, as in every tie: the whole overlap is that of the key. For a contact it is added to that of the meshes.
- **D5, the pressure.** The force of the tie on each unknown of the first surface comes from the reactions. Where a node of the first surface of one tie is on the second surface of another, the share of the other is taken off. The traction `t` on the first surface is the one whose nodal loads are these forces (its mass matrix, for each component over the nodes that have a row), and the pressure is `-t . n`.
- **D6, the report.** With the key, the entry of the tie gets `interference`, `normal_force` (the integral of the pressure), `mean_pressure`, `largest_pressure` and `smallest_pressure` with their nodes, and `tension_share`: the share of the area where the pressure is below -0.01 of its largest magnitude. Above a `tension_share` of **0.02** the `warnings` of the report say that the joint would open there and a contact is needed. The `.vtu` gets the point array `tie_pressure`. The 0.01 keeps the scatter of the nodes out; the 0.02 is a choice: less than one row of facets on a usual fit.
- **D7, without the key** nothing changes: rows, report, `.vtu`, settings text and settings hash. The key has both omit markers. `interference = 0` is as without it. A negative value is refused.

Limits of the method: small displacements; static analysis only, as for every tie of a case file.

## The closed form

Two thick rings, radii `a < b < c`, axial strain 0, temperature rise `T`. In each ring `s_r = A - B/r^2`, `s_t = A + B/r^2`, `s_z = 2 nu A - E alpha T`, and `u = (1 + nu)/E ((1 - 2 nu) A r + B/r) + (1 + nu) alpha T r`. The inner ring has `A = -p b^2/(b^2 - a^2)`, `B = -p a^2 b^2/(b^2 - a^2)`; the outer one `A = p b^2/(c^2 - b^2)`, `B = p b^2 c^2/(c^2 - b^2)`. `u_outer(b) - u_inner(b) = d` gives `p`. The fields need no sliding, so that a tie and a contact without friction have the same answer.

The case: 20, 30 and 50 mm, height 8 mm, `d` = 25 um, inside 210 GPa, 0.3, 12e-6 1/K, outside 70 GPa, 0.33, 23e-6 1/K; a quarter with mirror planes. It is the module `crates/rcfd-api/tests/ring_fit/`, which the item on press fits by contact (F-1736) uses too.

Flat pair: blocks with held sides and held ends, `p = d/(h1/M1 + h2/M2)`, `M = E (1 - nu)/((1 + nu)(1 - 2 nu))`.

## Checks

`crates/rcfd-api/tests/solid_case_tie_interference_f1737.rs`, on Windows and Linux. "Off" is relative to the closed form. "Inner nodes" are those of the fit not on the four outlines of the surface.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A1 flat pair, mortar, matching and non-matching cells, Hex8 boxes in a case file: pressure at every node, jump | 1e-8 | linear field, patch test | 1e-11 | 1e3 | code verification |
| A2 flat pair, `node_to_surface`: matching, every node | 1e-8 | the same rows as mortar | 1e-11 | 1e3 | code verification |
| A3 the same, non-matching: mean pressure | 2e-2 | fails the patch test by design | 5e-3 | 4 | code verification |
| B1 rings, mortar, Tet10, matching and non-matching, straight and curved: mean pressure | 1e-2 | closed form | 2e-3 | 5 | code verification |
| B2 the same: pressure at the inner nodes, curved | 3e-2 | closed form | 1e-2 | 3 | code verification |
| B3 the same, straight | 1e-1 | closed form; 7.4e-2 with contact in ADR 1677 | 5e-2 | 2 | code verification |
| B4 the same: mean hoop stress at the fit in each ring | 1e-2 | closed form | 3e-3 | 3 | code verification |
| B5 the same: mean of the radial jump, against `d` | 2e-3 | D1 | 5e-4 | 4 | code verification |
| B6 rings of Hex20, curved, non-matching, mortar: B1, B2 and B4 | as there | closed form | as there | as there | code verification |
| B7 rings, `node_to_surface`, all four: mean pressure; mean hoop stress | 2e-2; 5e-2 | closed form | 5e-3; 1e-2 | 4; 5 | code verification |
| B8 half the cell size (Tet10, curved, non-matching, mortar): the error of the mean pressure falls, or is below 1e-4 | met | convergence | met | - | code verification |
| B9 with a rise of 60 K: mean pressure, mortar, curved, non-matching | 1e-2 | closed form | 2e-3 | 5 | code verification |
| C1 a rise that opens the fit in the closed form: `tension_share` 1 and the warning; with `d` alone 0 and no warning | exact | D6 | exact | exact | code verification |
| C2 unit test: the share of a pressure linear along a strip that changes sign on a line of nodes | 1e-12 | D6 | 1e-15 | 1e3 | code verification |
| D1 three blocks, one surface first in a tie and second in another: both pressures | 1e-8 | three springs | 1e-11 | 1e3 | code verification |
| D2 a stack of three blocks, tie with the key and a contact: both pressures | 1e-3 | springs in series | 1e-4 | 10 | code verification |
| E1 without the key: settings text without the word under the tie; hash, report and `.vtu` equal to those with `interference = 0`; no `tie_pressure` | equal | D7 | equal | exact | unchanged default output |
| E2 the existing tests of ties, unedited | 0 failed | D7 | 0 | exact | unchanged default output |
| E3 refused: a negative value, a surface round an edge, a surface held along its normal | met | D2, D7 | met | exact | code verification |

The pressure at single nodes of `node_to_surface` on non-matching cells is printed and has no limit.

Planted faults: the jump with the other sign (A1 fails); the share without the sign of the pressure (C1 fails).
