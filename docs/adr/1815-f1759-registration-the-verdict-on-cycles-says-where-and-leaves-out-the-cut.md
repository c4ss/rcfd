# ADR 1815: F-1759 registration: the verdict on cycles says where, and leaves out the cut

- Status: registered 2027-01-01, before the code and before every run named in the rows
- Item: F-1759, a complaint of users about F-1738 ([ADR 1794](1794-f1738-registration-metal-that-yields-in-a-solid-case.md)) and F-1737 ([ADR 1793](1793-f1737-registration-a-tie-takes-an-interference.md))
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1759-verdict-names-the-place`, on the state of trial 15

Size (agent): small, one pull request

Brief: [docs/adr/briefs/f1759-verdict-names-the-place.md](briefs/f1759-verdict-names-the-place.md)

## What the users saw

A piece cut out of a larger part, three cycles of heat and load, metal that yields. The verdict was `yields_in_every_cycle`. It rested on one place on a cut face. There the displacements come from an elastic run and do not belong to metal that yields. A warning said that metal yields at the cut, but the verdict read like one on the part.

In the same report the smallest pressure of a tie was absurd at one node: far beyond the mean, and a pull where the joint is pressed.

## What was found before this text, by reading and by looking at that run

- `judge` takes the largest added strain over all points. It does not keep the place, and does not know the cut.
- The warning takes the cells with a node on a cut face. In that run the largest strain was in such a cell.
- `tie_pressure` solves `M t = f` with the mass matrix `M` of the surface. The node with the extreme pressure is at the edge of the surface and has one very flat triangle. **The force there is real**, about as large as at other nodes. Divided by almost no area it becomes an absurd pressure. The users guessed the area rightly.
- The next highest pressures are at nodes of the edge too, which have a normal share of the area. They are no slivers: an edge has peaks of stress, and they depend on the mesh.

## Decision

- **D1, the place.** Each entry of `yielding.cycles` gets `largest`: `added_plastic_strain`, `over_strain_at_first_yield`, `at` (coordinates), `element`, `node` (the nearest of that element), `material`, `element_sets` and `surface_sets` (those of the element and of its nodes). It also gets `volume_still_yielding`: the volume of the points that added more in this cycle than the bound of "settled", a thousandth of the strain at first yield.
- **D2, the cut.** With `[cut_out]` the cells near a cut face are judged apart. Near means `N` layers: the cells with a node on a cut face are the first, the cells with a node of those the second, and so on. Layers and not metres, since the error at a cut has the size of its cells. `N` comes from row N.
- **D3, the verdict.** `yielding.verdict` is then the verdict on the rest of the part. **That changes the meaning of this key with `[cut_out]`, and only there.** `yielding.at_cut` has `verdict`, `layers`, `share_of_volume` and the values of D1 for each cycle. The fields of D1 in `cycles` are those of the rest. `added_plastic_strain` and `over_strain_at_first_yield` of each cycle keep their meaning, the largest anywhere.
- **D4, said in words.** Where the cut region yields in every cycle or has not settled, a warning names the place, says that the verdict leaves it out, and advises to cut further away. Where the region holds more than half of the volume that can yield, a warning says that the verdict speaks for little.
- **D5, the tie.** A node is left out of `largest_pressure` and `smallest_pressure` when its area is below 0.05 of the mean area of the nodes it shares a face with. By neighbours and not by the whole surface, so that a fine zone in a coarse surface stays in. New: `left_out` with `nodes`, `largest_force` and `largest_force_node`, so that the force is not hidden; and `largest_pressure_inside` and `smallest_pressure_inside` without the nodes on the outline, as contacts have it. Sums, mean, `tension_share` and the point array stay as they are.
- **D6, contacts.** Row T3 decides whether `contacts.*.largest_pressure` has the same fault. If so it gets the rule of D5; if not it stays.

## Rows

"Block": 80 x 20 x 20 mm of 4-node tetrahedra, strength 200 MPa, kinematic hardening 1 GPa, held at one end; the other end is the cut face. Three cycles of: displacements of the finished run on, off. The finished run is written by the test. It has an error of its own at the cut: a bump of the width `w`, whose strain goes ten times over that of first yield.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| N | block, cells of 5 and of 2.5 mm, `w` = one cell: smallest `N` of 1, 2, 3 for which the rest adds at most 1e-3 of the strain at first yield in the last cycle, on both | **decides** `N`; if none does, 3 and a known miss | D2 | 2 | decides, no margin | solution verification (diagnosis) |
| N2 | the same with `w` = two cells | reported, judges nothing | an error wider than the cells reaches further | not met with 2 | none | solution verification (diagnosis) |
| V1 | block of N, `w` = one cell: the verdict over all points, `verdict`, `at_cut.verdict` | `yields_in_every_cycle`, `settled`, `yields_in_every_cycle` | D3 | met | exact | code verification |
| V2 | block with a neck in the far half and, besides the bump, a pull that makes the neck yield in turns | `verdict` is `yields_in_every_cycle`, and `largest.at` lies in the neck | real yielding is found | met | exact | code verification |
| V3 | V2 without the bump, and the whole block without `[cut_out]` under the same pull: added strain in the last cycle away from the cut | 1e-6 relative | same cells, same loads | 1e-10 | 1e4 times | code verification |
| V4 | bar between fixed ends of ADR 1794 row A, heated and cooled: `volume_still_yielding` over its volume; added strain against the closed form | 1e-9; 1e-6 | every point yields alike | 1e-14; 1e-9 | 1e3 times | code verification |
| V5 | without `[cut_out]`: verdict, all older keys; no `at_cut` | as before, bit for bit | D3 | same | exact | unchanged default output |
| T1 | two blocks joined by a tie with interference, the second wider; one edge node of the first has a single triangle, made flatter: area 1, 0.1, 0.01 of its first size. Pressure at the node by area, times that area | within a factor 3 of the first | force finite, so pressure goes as 1 / area | 1.5 | 2 times | code verification (cause) |
| T2 | T1 at 0.01: `largest_pressure` and `smallest_pressure` against those at 1; `left_out.nodes`; `left_out.largest_force` against the force at the node | within a factor 2; 1; 1e-9 relative | D5 | 1.2; 1; 1e-14 | 1.6 times; exact; 1e5 times | code verification |
| T3 | T1 with a contact in place of the tie, 1 and 0.01: `largest_pressure` over that of 1 | **decides** D6: above 2 it has the fault | D6 | 1.1 | decides, no margin | code verification (cause) |
| T4 | the same tie, 1: nothing left out, older keys as before | 0; bit for bit | D5 | met | exact | unchanged default output |

**Planted faults.** (1) The region near the cut takes every cell: V2 must fail. (2) The place is that of the rest when asked for the cut, and the other way round: V1 must fail. (3) No node is left out of the extremes: T2 must fail.

**Decision rule.** Done if V1 to V5, T1, T2 and T4 hold and the older tests of F-1737, F-1738 and F-1659 stay green unedited. N and T3 set `N` and D6.

**Not claimed:** how far an elastic run is wrong inside the part. Leaving out the cells at the cut does not make the displacements there right. Row N2 shows that an error wider than the cells reaches past the region.

## Amendment 1 (2027-01-01): the first runs, and the reach of the cut

Hosted run 53071260128: the tie rows, V4 and all older tests. The other new tests had an invalid case text there. The cases of N, N2, V1 to V3 and T3 were then run by hand with the program; a hosted run has to confirm them. No limit has changed.

**Row N decides: three layers.** Strain that the last cycle still adds beyond so many layers, over that at first yield:

| Block | 1 layer | 2 layers | 3 layers |
| --- | --- | --- | --- |
| cells of 5 mm, error one cell wide | 0.92 | 0.0026 | 0 |
| cells of 2.5 mm, error one cell wide | 1.06 | 0.0040 | 0 |
| N2: cells of 5 mm, error two cells wide | 4.4 | 0.060 | 0.0017 |
| N2: cells of 2.5 mm, error two cells wide | 6.2 | 1.8 | 0.015 |

The limit is 0.001. Two layers, as estimated, are not enough. **With an error two cells wide three layers are not enough either**: the verdict on the rest then says `not_settled_yet`, though the part does not yield. The report tells the strain beyond one to five layers, so that a reader sees how it falls.

| Row | Found | Limit | Result |
| --- | --- | --- | --- |
| V2, V3 (by hand) | the neck is found with and without the error at the cut; cut and whole block agree to the digits shown | neck; 1e-6 | to be confirmed |
| T1, area 0.1 | pressure by area 0.43 of the first | 1/3 to 3 | met |
| T1, area 0.01 | 0.317 | 1/3 to 3 | **missed** |
| T2 | largest 1.000, smallest 0.673 of the first; one node left out; its force within 5e-14 | 2; 2; 1; 1e-9 | met |
| T3 (by hand) | largest pressure of the contact 1.29 times the first | 2 decides | no such fault: contacts stay as they are |
| T4, V4 | nothing left out; whole bar, closed form | as registered | met |

**T1.** With a hundredth of the area the pressure is 32 times as high, not 100 times: the force at the node falls too, to a third. The cause stands, since the pressure grows while the force falls, but the row asked for less than a factor 3. It is an ignored known-miss test.

T3 runs both shapes with the same gap tolerance of 1e-8 m. The default follows the smallest face, and with the flat triangle it was not reached within 20 passes. That is a fault of its own, not of this item: one flat triangle in a contact surface tightens the tolerance of the whole contact.

## Amendment 2 (2027-01-01): the hosted run

Run 53082011937, program and tests at 2abec87e9, Linux. It confirms what amendment 1 found by hand.

| Row | Found | Limit | Result |
| --- | --- | --- | --- |
| N | 3 layers needed on both cell sizes, 3 used | decides | 3 |
| V1 | both cell sizes: over all points `yields_in_every_cycle`, rest `settled`, cut `yields_in_every_cycle` | the same | met |
| V2 | `yields_in_every_cycle`, place in the neck | the same | met |
| V3 | 6.6e-13 | 1e-6 | met |
| V4 | volume 0, added strain 3.4e-13 off | 1e-9; 1e-6 | met |
| V5 | no `at_cut`, the verdict and the two older values of a cycle as before; the tests of F-1738 pass unedited | as before | met |
| T1 | 0.43 and 0.317 | 1/3 to 3 | met, **missed** |
| T2, T4 | as in amendment 1 | as registered | met |
| T3 | 1.29 | 2 decides | no such fault |

All three planted faults are caught: the region takes every cell (V2 then says `settled`), the two places are swapped (V1), no node is left out (T2). The tests of F-1737, F-1738 and F-1659 pass unedited.

Not done: the users' large case has not been solved again with this report.

## Amendment 3 (2027-01-01): a wrong cause in amendment 1

Amendment 1 says that the default gap tolerance follows the smallest face and that the flat triangle tightens it. **That is wrong.** The default is a millionth of the root of the mean face area of the surface, and the triangle changes it by 1.5 percent. The contact of T3 did fail to settle with the default tolerance, at the node with almost no area, but for another reason; F-1767 (ADR 1823) looks for it. T3 and its result stand: both shapes ran with one tolerance.

## Amendment 4 (2027-01-01): two small repairs

`volume_still_yielding` is 0.0 and not -0.0 when nothing yields. The older warning that metal yields at a cut face is left out where the verdict on cycles already names the place at the cut, since both give the same advice. No row and no verdict changes. **The program with these two repairs is not compiled yet**; the run of the next join judges it.
