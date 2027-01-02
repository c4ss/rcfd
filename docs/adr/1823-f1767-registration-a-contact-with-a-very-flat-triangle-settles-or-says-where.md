# ADR 1823: F-1767 registration: a contact with a very flat triangle settles, or says where it does not

- Status: registered 2027-01-01, before the code and before every run named in the rows
- Item: F-1767, found beside F-1759 (ADR 1815, row T3)
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1767-contact-with-a-flat-triangle`, on solid trial 16 with F-1758

Size (agent): small, one pull request

Brief: [docs/adr/briefs/f1767-contact-with-a-flat-triangle.md](briefs/f1767-contact-with-a-flat-triangle.md)

## What was seen

Two blocks pressed together by an interference, `[contacts]` without friction. One corner triangle of the first surface is made flatter, to a hundredth of its area. The solve ends with an error: "the gap tolerance 3.48e-9 not met after 20 augmentations", at one node, the tip of that triangle, with a gap of 4.1e-9 m left. With the whole triangle it settles.

**A first explanation was wrong.** The item was opened because the default gap tolerance was said to follow the smallest face. It does not: it is a millionth of the root of the **mean** face area, and the triangle changes it by 1.5 percent. Another length would repair nothing.

## The cause, as read in the code, not yet shown

After each Newton solve the force of a node is raised by `eps A g`: penalty, area of the node, gap left. Against a body of stiffness `k` at the node, the gap left falls in each pass by the factor `k / (k + eps A)`. With almost no area that is close to 1. For the case above, `k` taken as Young's modulus times the cell size, the factor is about 0.8, so 20 passes are few.

## Decision

- **D1.** Where the solve would return the error of the gap tolerance after the last allowed pass, it goes on as long as the largest gap above the tolerance fell by at least 1 percent in the last pass, to at most 100 passes in all. Nothing else changes, so **every solve that settles today keeps its bits**. Only without friction; with friction there are 400 passes already.
- **D2.** It is an option of the solver (`ContactOptions::more_augmentations`), 0 by default, so calls from a program behave as before. `[contact_solver]` of a solid case sets it to 80.
- **D3.** When a load step took more than 20 passes, the report has a warning: how many, and, if a node of a contact has less than 0.05 of the mean area of its surface, which one and where.
- **D4.** When it does not settle either, the error names the node with the largest gap and its share of the mean area, if that is below 0.05.
- **Not chosen:** a larger penalty for such nodes, or leaving them out of the test of the gap. The first changes the matrix, and the second accepts a gap that nobody then sees.

## Rows

"Joint": blocks of 20 x 20 x 10 and 40 x 40 x 10 mm, 4-node tetrahedra, 7e10 Pa, interference 1e-5 m, held at the far faces, one corner triangle with `s` of its area. Default tolerance unless said.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| K1 | `s` = 0.01, program as today: error, at the tip | the same | what was seen | met | exact | code verification (control) |
| K2 | the cause: `s` = 0.01, tolerance 1e-10 so that many passes are needed: gap at the tip over that of the pass before, passes 10 to 15, with `penalty` as by default and ten times it | ratio `r1` and `r10` with `(1/r10 - 1) / (1/r1 - 1)` between 7 and 13 | `1/r - 1 = eps A / k` is in proportion to the penalty | 10 | 30 percent | code verification (cause) |
| P1 | `s` = 1, 0.1, 0.01 with the change | settles, at most 100 passes | D1 | 25 for 0.01 | 4 times | code verification |
| P2 | `s` = 0.01: normal force over that with tolerance 1e-10 | 1e-3 relative | the gap left is 1e-4 of the interference at one node | 1e-6 | 1e3 times | solution verification |
| P3 | `s` = 1e-4 | settles in at most 100 passes, or ends with an error that names the tip and its share of the area | D4 | the error | exact | code verification (behaviour) |
| P4 | `s` = 0.01: the report has the warning of D3 with the tip and its place; `s` = 1 has none | the same | D3 | met | exact | code verification (behaviour) |
| P5 | a tolerance that can not be reached (1e-30 m), `s` = 1 | an error after at most 100 passes, and earlier if the gap no longer falls | D1 | about 25 | 4 times | code verification (behaviour) |
| R1 | `s` = 1, program with and without the option: displacement and reactions | same bits | D1 | same | exact | unchanged default output |
| R2 | older tests of contact, friction, preload, yielding, and the two known misses of F-601 | unedited, as before | D2 | same | exact | unchanged default output |

**A case that fails today may now settle.** That is meant, and P1 is the row for it. Tests that expect the failure: one (`c2_augmentations_exhausted_name_the_nodes`, with its own number of passes) and two ignored known misses of F-601, all three by calls from a program, where the option stays off.

**Planted faults.** (1) The option is not set by the solid case: P1 must fail. (2) The passes go on whether the gap falls or not: P5 must fail.

**Decision rule.** Done if K1, P1 to P5, R1 and R2 hold. If K2 is missed, the cause is open and the item is partial, whatever the other rows say.

## Addendum 1 (2027-01-02): the first run with rows, and four faults of the tests

Run 53240631824 on Linux. Two runs before it ended at clippy without a row.

- **Met:** P3, settled, in 1 pass; P5, an error after 20 passes. Both planted faults are caught, by P1 and by P5. The two known misses of F-601 miss as before, after 20 augmentations.
- **P1 in values:** `s` = 1, 0.1 and 0.01 settle in 1, 3 and 31 passes, and the warning names the node with its place, 2.7e-3 of the mean area. The test ended red at P4, since it took the number of the node from its own mesh; the reader of the mesh file numbers the nodes in another way. The place is that of the tip.
- **K1, K2 and R1 did not run:** the mesh that the test puts together had no node sets to hold it at.
- **P2 could not have run.** In P1 the gap at the tip goes from 4.12e-9 m after 20 passes to below 3.48e-9 after 31, about 1.5 percent a pass and not the 20 percent estimated above. So 1e-10 needs some hundred passes, and a case file ends at 100. The reference now comes from a call from a program with 400 passes, with the same mesh, penalty and contactor. The check and its limit are as registered.
- **What this says of D1:** a fall of 1.5 percent a pass is close to the 1 percent at which the passes end. A flatter or stiffer case than `s` = 0.01 that is still pressed can end with the error, which then names the node.

No limit and no code outside the test is changed. All rows run again.

## Amendment 1 (2027-01-02, before its run): what a user with a flatter triangle does

The margin between 1.5 percent a pass and the end at 1 percent is thin, and the fall is in proportion to the area. So a triangle somewhat flatter than `s` = 0.01 is expected to end with the error.

- **D5.** The error, the warning of D3 and the guide say what helps: larger faces at that place, no slivers along the edge of the surface, or a larger `tolerance` where the gap left is small beside what counts.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| P6 | `s` = 0.007, 0.005, 0.003 and 0.001, as a case file: each settles, or ends with an error that names the tip, its share of the area and what helps; and each with `tolerance` = 2e-8 m, which is 0.2 percent of the interference | as said; all four settle with the larger tolerance | D5 | 0.007 and 0.005 end with the error | exact | code verification (behaviour) |

**Decision rule, added:** if any `s` of P6 ends with the error at the default tolerance, that is a named limit of this item, with its `s`, and the item is partial, also when K1 and K2 hold.

## Addendum 2 (2027-01-02): results

Run 53248349942 on Linux, with clippy and the format clean.

| Row | Result | |
| --- | --- | --- |
| K1 | the error after 20 passes, 4.12e-9 m left at the tip | met |
| K2 | a pass leaves 0.9834 of the gap, and 0.8554 with ten times the penalty: 10.000, limits 7 and 13 | met |
| P1 | 1, 3 and 31 passes for `s` = 1, 0.1 and 0.01 | met |
| P2 | the normal force is off by 4.9e-7, limit 1e-3; the reference took 242 passes | met |
| P3 | settles in 1 pass | met |
| P4, P5 | the warning names the tip and its place, none for `s` = 1; the error after 20 passes | met |
| P6 | `s` = 0.007 and 0.005 end with the error, which names the tip and what helps; 0.003 and 0.001 settle in 1 pass; with the larger tolerance all four settle in 1 pass | met, with the limit below |
| R1 | the same bits | met |
| planted faults | caught by P1 and P5 | found |
| R2 | the two known misses of F-601 miss as before, after 20 passes | open for the other older tests, which the checks of the request run |

**The cause is shown.** The fall is in proportion to penalty times area, as in the decision above. Its stiffness was estimated wrong: a pass leaves 98 percent and not 80.

**Named limit, so F-1767 is partial.** In this joint triangles of 0.5 and 0.7 percent of the area still end with the error. They miss the tolerance of 3.48e-9 m with 3.7e-9 and 4.4e-9 m, and the gap falls by less than 1 percent a pass. Much flatter ones settle at once, as their gap is below the tolerance from the first pass on. What helps is in the error and in the guide.
