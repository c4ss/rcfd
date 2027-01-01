# ADR 1814: F-1758 registration: a contact solve with metal that yields ends at the first try

Status: **REGISTERED 2027-01-01, before any hosted run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1758-yielding-and-contact.md` ([the brief](briefs/f1758-yielding-and-contact.md)). Rules: `docs/process/agent-rules.md`, version 10. Base: F-1738 and F-1742 ([ADR 1794](1794-f1738-registration-metal-that-yields-in-a-solid-case.md)) joined with F-1699 ([ADR 1784](1784-f1699-registration-a-contact-node-beyond-the-outline-carries-what-lies-opposite.md)).

Size (agent): done; 0; 0; 0; 112000

## The problem

A user's press fit in a metal that yields lost a whole try in nearly every load step: whole Newton steps, up to the circle message or the limit of 30 iterations, with the residual near 1. In the first step of the hot stage many points of the fit opened and as many closed in each iteration. The second try of F-1681 ([ADR 1765](1765-f1681-registration-a-contact-solve-that-goes-round-says-where-and-what-to-do.md)) then ended well. Nothing in the log said that a second try would come, so the run was stopped before it.

A general case shows the same: a hard ring (bore 20 mm, fit 30 mm, 8 mm high) in a seat with a floor (rim 50 mm), 1352 nodes, four-node cells that do not match, both surfaces with `sliding = "small"`. It is pressed in, then heated to 250 C with 20 MPa on the ring, then cooled without load, each in 5 load steps.

## The four questions, answered by hand

Iterations of the first hot load step with the program before, by solve; F is a try that failed.

| Case | First hot step | All 15 steps |
| --- | --- | --- |
| interference 0.1 mm, 0.2 % of the seat yields | 30 F, 5, 2 | 116 |
| interference 0.2 mm, 59 % yields | 30 F, 7, 3 | 139 |
| strength out of reach | 4, 2 | 80 |
| 0.2 mm, 10 load steps in each stage | 30 F, 7, 3 | 230 |
| 0.2 mm, 20 load steps | 30 F, 6, 3 | 390 |
| 0.2 mm, first and second surface changed over | 7, 3 | 116 |
| 0.2 mm, `max_iterations = 12` | 12 F, 7, 3 | 121 |
| 0.2 mm, the fit as a tie with the same interference | 4, 3, 3, 3 | 214, with up to 8 updates of the contact forces |

- Q1. Elastic, the same model settles at once, with the same weight of the contact. With the fit as a tie this small case settles too, in at most 5 iterations; a larger one of a user lost first tries there as well. So the steps of the yielding zone go too far, by themselves in a large zone, and the contact flips along with them.
- Q2. The second try does one thing else: it ends each Newton step near the lowest energy along it. The first can begin so.
- Q3. Nothing more is needed. A smaller first step of a stage does not help: with 20 load steps the first hot one fails as well.
- Q4. No setting is safe to name. A lower `max_iterations` shortens the lost try, but it is the limit of the second try too, and a larger case can need more than 12 or 15 iterations there. Changing the surfaces over helped here by chance of the way. The advice is to let the run go on.

## The way taken

- D1. With metal that yields, without friction and without other contributions, every solve ends each of its steps near the lowest energy from its first iteration on. There is no try with whole steps before it and none after it.
- D2. The report counts such a solve not as begun again. `contact_out_of_circles` names a load step with yielding only where points were held to a face.
- D3. Words in the log, for every contact solve without friction that takes whole steps: when points changed in 5 iterations in a row and the residual stayed above half of its lowest value before, it says once that a second try with shorter steps begins after iteration `max_iterations` at the latest. At the start of that try it says so. No number changes by it.
- D4. A case without `[yielding]` runs the lines of before, apart from D3. With friction every solve searched already, so nothing changes there either.
- D5. With metal that yields, a solve whose residual rests at its rounding ends from the third iteration on. Before, that was looked at only at the last iteration allowed. Found by hand with D1 alone: one update of the contact forces stood at a residual of 2e-12 from its second iteration and went on to the 28th. The measure of what counts as rounding is not changed.

### Why the search is right here

The search looks for the place along a step where the slope of the energy is zero. That is the answer's side for sure only if the energy is convex.

- The metal: for a fixed state at the start of the load step the stress of the return map is the slope of an energy of the strain, and that energy is convex when the metal does not soften with the plastic strain. A negative `hardening` is refused (D5 of ADR 1794).
- The contact without friction: with `sliding = "small"` the gap is linear in the displacement, so its penalty energy with the multipliers is convex.
- The strains are small and the rest of the body is linear.

**A strength that falls with the temperature within a load step** does not disturb this. The temperature of a point is set at the start of the load step to that of its end and stays during all its iterations, and with it the strength, the elasticity and the hardening. The energy has other numbers than in the step before, but it is convex in each. A point whose stress lies outside the smaller strength at the start of the step yields at once; that is the large first correction which whole steps take too far. What the temperature does between the two ends of a load step is not seen; that is a question of the number of load steps, as before.

**Where the energy is not convex,** the search still ends a step only where the energy no longer falls, but it may be a place that is not the lowest. That can happen without `sliding = "small"`, where the face opposite and its normal change with the displacement. It was so in the second try before. A solve that does not settle then ends after `max_iterations` with the message of before: the place of the largest pressure, the share of the loads reached and the plastic strain. It gives no wrong answer, since the residual decides. At a limit load without hardening the energy has no lowest point, and the solve ends with the same message.

### By hand, with the change

The first number of each pair is without F-1744, the second with it, as the tests run. The questions above were asked without it.

| Case | Iterations before | After | Forces after each stage moved by, over the force when pressed in |
| --- | --- | --- | --- |
| 0.1 mm | 116; 122 | 86; 93 | 1e-13; 7e-10 |
| 0.2 mm | 139; 165 | 110; 134 | 8e-14; 2e-8 |
| strength out of reach | 80; 83 | 81; 84 | 1e-13; 3e-10 |

So nothing is lost where the metal turns out not to yield, apart from the slopes of the energy that each step asks for.

## Checks

New test file `crates/rcfd-api/tests/solid_case_yielding_search_f1758.rs` (S) and a unit test in `contact/watch.rs` (T). The case is the one above.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| S1 | 0.1 and 0.2 mm: no solve begins again, in the log and in the report; iterations of the longest solve | 0; 15 | D1, D2 | 0; 10 | 0; 1.5 | code verification |
| S2 | the same: normal forces of fit and floor after each stage against those with whole steps in the first try, recorded by hand, over the force when pressed in | 1e-6 | convex, so one answer | 2e-8 | 50 | code verification |
| S3 | strength out of reach: iterations of the whole case; forces as in S2 | 95; 1e-6 | 15 % over the 83 before | 84; 3e-10 | 1.13; 3000 | code verification |
| T | the early words come once, at the fifth iteration of a round, and not when the residual falls, when no point changes or when the contact rests in between | yes | D3 | yes | none | code verification |
| R | the tests of F-1738, F-1742 and F-1681, unedited | pass | D1, D3 | pass | none | code verification |
| B | the other tests of contact, unedited, those with recorded bits among them | pass | D4 | pass | none | unchanged default output |

Planted faults, each a patch: the first try takes whole steps again (S1 must fail); the early words come also while the residual falls (T must fail).

The estimates are values of the program itself, and the limits of S1 and S3 were set after they were known. They guard against losing a try again; they do not show that the count is the least possible.

Not covered: what `[yielding]` with friction costs; the number of iterations that a large plastic zone needs at all.

## Amendment 1, 2027-01-01, before any hosted run: a solve that is stuck does not end early

Asked by the lead. D5 lets a solve end from its third iteration on, so a row must show that it ends only at its rounding. The rule is a function of its own now (`watch::at_rounding`), with the same terms: each of the last three residuals meets the limit and is no more than what rounding can leave at this displacement, and the last correction is small against the strain energy.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| E | three residuals at rounding end a solve; three of 0.98, three that stand still below the limit but above rounding, only two at rounding, and three that are no numbers do not; where rounding allows more than the limit, the limit holds | yes | D5 | yes | none | code verification |

Planted faults: the bound of rounding is left out; two residuals do in place of three. E must fail with each.

By hand, the whole solve: with D5 and whole steps in the first try, the case of 0.2 mm still went to its 30th iteration in the first hot step, with a residual near 1. So D5 did not end a solve that goes round.

## Results of the code joined with F-1744, 2027-01-01

Two hosted runs on Linux and Windows: 53072469524 (220abddd6 with amendment 1) and 53075403223 (the same with one import of a unit test added). The first did not compile the unit tests for want of that import; the library was the same.

| Check | Linux | Windows | Limit |
| --- | --- | --- | --- |
| S1, solves begun again; longest solve | 0; 10 | 0; 10 | 0; 15 |
| S2, forces, 0.1 mm; 0.2 mm | 3.6e-9; 2.6e-8 | 7.4e-9; 4.4e-8 | 1e-6 |
| S3, iterations; forces | 84; 2.1e-9 | 84; 4.2e-9 | 95; 1e-6 |
| T, E | pass | pass | yes |
| R, the tests of F-1738, F-1742, F-1681 | pass | pass | pass |
| B, other tests of contact, those with recorded bits | see below | pass | pass |

Each of the four planted faults is caught: whole steps in the first try give 30 iterations in S1; the three others fail in T and E.

On Linux four files with recorded bits fail: `sa_contact_f601_default_bits`, `sa_contact_f615_default_bits`, `sa_contact_project_f604_default_bits` and `sa_tie_default_bits`. Their bits were recorded on Windows, and the maintainer's list leaves them out on other systems. As a control the same files ran on Linux without F-1758: every digest is the same.

## Amendment 2, 2027-01-01, after those runs and before the next: without F-1744, and the ring held

The runs above were made on F-1744. F-1758 now lands on F-1699 alone, so that it does not wait for F-1744; the library code of F-1758 is the same. The next run judges this join.

**The case was badly posed.** In its cold stages nothing held the ring along the axis: no friction, no load, and the floor had opened. With F-1699 alone faces that lean held it by chance. With F-1744 it moved 165 mm, and the forces of S2 above belong to that. So they say that two ways end at the same place, and nothing about a press fit. In the tests 1 MPa now presses the ring on the floor in every stage. All numbers by hand before this amendment are of the loose ring.

By hand, the ring held, F-1699 alone, iterations of all 15 steps:

| Case | Before | After | Forces moved by |
| --- | --- | --- | --- |
| 0.1 mm | 105, with one lost try | 75 | 3e-13 |
| 0.2 mm | 129, with one lost try | 99 | 5e-14 |
| strength out of reach | 76 | 74 | 1e-13 |

**This corrects Q1.** With the ring held the first hot step settles at the first try, in 3 and 5 iterations, and the one try that is lost is in the last step. So a loose body was a part of the cause there. Yielding loses tries without one too: in the last step here, and in a user's case with the fit as a tie. **And Q4:** a small load that holds the loose body helps the program of before, in this case.

The checks change as follows, the others stay:

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| S1 | 0.1 and 0.2 mm held, and 0.2 mm loose as before: no solve begins again; iterations of the longest solve | 0; 15 | D1, D2 | 0; 8 | 0; 1.9 | code verification |
| S2 | 0.1 and 0.2 mm held: forces against those with whole steps in the first try | 1e-6 | convex, so one answer | 1e-11 | 1e5 | code verification |
| S3 | strength out of reach, held: iterations of the whole case; forces as in S2 | 87; 1e-6 | 15 % over the 76 before | 74; 1e-11 | 1.18; 1e5 | code verification |

## Results without F-1744, 2027-01-01

Status: **DONE.** Hosted run 53077042632 (8293aa8f2) on Linux and Windows; every check is met.

| Check | Linux | Windows | Limit |
| --- | --- | --- | --- |
| S1, solves begun again; longest solve: 0.1 mm, 0.2 mm, 0.2 mm loose | 0; 4, 5, 8 | 0; 4, 5, 8 | 0; 15 |
| S2, forces: 0.1 mm; 0.2 mm | 5.1e-10; 7.6e-10 | 5.1e-10; 7.6e-10 | 1e-6 |
| S3, iterations; forces | 74; 5.2e-10 | 74; 5.2e-10 | 87; 1e-6 |
| T, E | pass | pass | yes |
| R, the tests of F-1738, F-1742, F-1681 | pass | pass | pass |
| B, other tests of contact | pass | pass, those with bits recorded on Windows too | pass |

The forces differ by more than the 1e-11 estimated and by far less than the limit. Each of the four planted faults is caught: with whole steps in the first try S1 has a solve of 30 iterations in all three cases.

Size (actual): six commits of the agent; three hosted runs; not measured.

## Amendment 3, 2027-01-01, after the run joined with F-1744, before the next one: other recorded forces

Run 53093883737 had F-1758 together with F-1744. S2 and S3 missed their limit of 1e-6 there, with 5.9e-4, 4.5e-4 and 5.9e-4. The forces to compare with had been recorded with the normals of the single faces, and F-1744 takes other normals. The iterations met their limits.

The same three cases were run by hand with the normals of F-1744 and whole steps in the first try, as before this item. Their forces take the place of the old ones in the test where both items are joined. The limits stay. The forces of the missed run are within 1e-9 of them, over the force when pressed in.

## Results joined with F-1744, F-1759 and F-1763, 2027-01-01

With the forces of amendment 3 every check is met on Linux and Windows (run 53101506248): S1 at most 5 iterations in a solve and none begun again, S2 at most 7.6e-10, S3 74 iterations and 5.0e-10. The loose ring, the third case of S1, now ends the run (ADR 1819, L4).

## Amendment 4, 2027-01-01, after a run with the whole test list of solid cases, before the next one: a word of the log is no iteration

Run 53114428025 had the tests of F-1639 in it. C5 there counts the lines of a stage and wants one for each iteration. The early words of D3 came as a line more, since a note carried the `stage` too: 18 of 17 and 17 of 16.

A note now has `note` alone, as the description of the line already said. Its text still names the stage. The test of F-1639 stays as it is.
