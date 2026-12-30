# ADR 1698: F-1615 registration: Coulomb friction for the contacts of the solid case file

Status: **REGISTERED 2026-12-27 as a plan, before any code of F-1615 and before any run of its checks.** The lead reads it before the code starts. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief [f1615-contact-friction](briefs/f1615-contact-friction.md) and under [the rules](../process/agent-rules.md), version 10. Branch `contact-friction`, on top of F-1614, because a tightened section is the first stage of a loading.

Size (agent): done; 0; 0; 2; 350000

Acceptance (F-1615, from the message of the lead): "Coulomb friction for contacts of the case file", with closed forms for a block on a plane at and past the slip limit, a belt on a drum or a similar curved case, and partial slip after Cattaneo and Mindlin if the Hertz mesh allows it.

## What is there

`contact.rs` holds one gap, one multiplier and one penalty for each contactor point: a node, or one weighted gap for each node of a mortar face. The linear body has Newton steps with a symmetric supernodal factor, and multiplier updates until the overlap is within the tolerance. Load steps are proportional, start from zero and carry the normal multipliers. No tangential quantity exists.

## Method

**Tangential slip.** For a contactor point, `g_T = (1 - n n^T) d`, with `d` the change of the relative displacement of the two sides since the last converged load step. It uses the weights of the gap: `d = sum_a w_a u_a`, where `w` are the entries of the gap's gradient without `n`. A mortar pair weights the points of its faces as it does for the gap. The point opposite is the one at the start of the step. Displacements are small, as in F-1576.

**Stick and slip.** Each point carries a tangential multiplier `l_T` (N, a vector), kept from step to step. With the area `A`, the tangential penalty `e_T` and the normal force bound `b = mu l_N`:

- trial force `t* = l_T - e_T A g_T`;
- stick if `|t*| <= b`: `t = t*`;
- slip otherwise: `t = b t*/|t*|`.

After each converged Newton solve `l_T <- t` and `l_N <- t_N`, beside the update that exists. A step is done when the overlap is within the tolerance, the slip of every sticking point is within the same tolerance, and `|b - mu t_N|` is below 1e-10 of the largest normal force of the pair.

This is the augmented Lagrangian with a return to the friction cone of Simo and Laursen, *Computers & Structures* 42 (1992) 97-116. An alternative is one system for displacements and multipliers: Alart and Curnier, *Computer Methods in Applied Mechanics and Engineering* 92 (1991) 353-375. The agent knows both by their abstracts and by later papers that describe them, not by their full text; the equations above are derived here.

**The tangent.** With the bound tied to the current normal force, `t = mu t_N(u) t*/|t*|`, the tangent has the block `mu e_N A (t*/|t*|) n^T`, which has no mirror image: the matrix is not symmetric. The one factor for such a matrix in the project is the envelope `L D U` (`EnvelopeLu`). Its fill grows with the band of the mesh, so it does not serve parts of the size F-1576 is for. The choice:

- **Default: the bound is held during a Newton solve** at `mu` times the last normal multiplier, as defined above. Then the tangent is symmetric and not negative: `e_T A (1 - n n^T)` in stick, `e_T A (b/|t*|) (1 - n n^T - s s^T)` in slip, with `s = t*/|t*|`. The supernodal `L D L^T` takes it with no change. The coupling moves into the updates that run anyway. The price is more updates; they contract by about `mu` times the ratio of the tangential to the normal compliance, so a large `mu` is slow, and the solve ends with an error that says so instead of a wrong answer. Laursen and Simo published a symmetrised form on the same idea (1993; not read).
- **Check only: the full tangent with `EnvelopeLu`**, as a library option and not a key of the file. Both ways solve the same equations, so they must agree (check U1).

A new unsymmetric supernodal factor is not needed for this and is not part of the item.

**Bits.** A pair with `mu = 0` takes the operations of today, one for one.

## Path dependence

The result depends on the order of the loads, so the file must say it.

```text
[contacts.seat]
friction = 0.15                      # the coefficient; absent = 0, no friction

[contact_solver]
stages = [["press"], ["press", "push"]]   # names of [loads]; absent = one stage with all loads
steps = 10                           # equal load steps in each stage
```

- From stage to stage each load goes linearly from its old share (0 or 1) to its new one. A load that a stage leaves out goes back to 0, so loading and unloading can be told. `"temperature"` and the names of `[constraints]` with a value other than 0 are names of loads too.
- With `[preloads]` the tightening is a stage of its own before the first one. The locked solve then starts from its state: displacements, both multipliers. Today it starts from zero, which only holds without friction. F-1614 without friction keeps its bits.
- An interference is put on in the first step without friction, and the tangential state starts there. A real press fit has slipped on assembly, and the file does not know how.
- The report gives the largest change of the contact forces when the steps are halved only if the user runs both; the documentation says to do that.

## The result

- Report, per contact with friction: `friction_force` on the first surface (vector, N), `friction_share` (its size over `mu` times the normal force), `sliding_share` (area of slipping over area of closed points), `largest_slip` (m, with its node), `dissipated` (J, over the path). Per stage the same, with the normal force.
- `.vtu`: `contact_traction` (Pa, 3 components, tangential) and `contact_slip` (m, 3 components); `contact_status` gains no value, so its meaning stays: a new array `contact_sliding` is 1 where a closed point slips.

## Refusals

- `friction` below 0 or not finite; `stages` with an unknown or a repeated name, an empty list, or without a contact.
- A contact that slides as a whole with nothing to stop it: the matrix is singular, or the step does not converge with all closed points slipping. The error names the contact, the stage and the load share reached.
- `loose_bodies` counts a closed contact with friction as held along the surface too. It cannot know whether the friction suffices; the refusal above does.

Rigid targets, large rotations and different static and sliding coefficients: not covered, and refused where a key exists.

**An existing test changes.** `x1_every_refusal_at_its_key` of `solid_case_bodies_f1576.rs` expects `friction = 0.1` and `friction = 0.0` to be refused. Both rows must go when the key begins to work. The exact lines are in the question below.

## Closed forms, from first principles

- **Block, shear below the limit.** A block under uniform pressure `p` and uniform shear `s < mu p` on its faces: uniform stress, no slip, `t = s` at every point.
- **Block past the limit.** A block pressed by `N` and moved by a prescribed displacement: once all slides, the friction force is `mu N` against the motion, whatever the pressure distribution. It turns round with the motion.
- **Bar on a floor.** A bar with `E A`, pressed with the line load `q` on a rigid floor and pulled by `F` at its end: friction `mu q` over the length `F/(mu q)`, end displacement `F^2/(2 E A mu q)`. After taking `F` away the end stays at half of that, because the friction turns round over half the length at twice the size. This holds the path: a solver without memory gives 0. The floor is a body whose nodes are all held.
- **Belt on a drum.** Tension `T1` at one end, full slip over the angle `a`: `T2 = T1 exp(mu a)`.
- **Partial slip of a cylinder on a cylinder** (Cattaneo 1938, Mindlin 1949; Johnson, *Contact Mechanics*, Cambridge 1985, section 7.2). Pressed by `P`, then pushed by `Q < mu P`, both per length, equal materials: the half-width of the stick zone is `c = a (1 - Q/(mu P))^(1/2)`, and the shear traction is `mu p0 ((1 - x^2/a^2)^(1/2) - (c/a)(1 - x^2/c^2)^(1/2))` inside it. The plane case is chosen because the form is exact there for equal materials; for spheres it is an approximation, since the slip is not quite parallel to `Q`.

## Checks

"Table" is the [tolerance table](../process/tolerances.md): closed form exact for the discrete problem 1e-6, exact for the continuum 1e-3, one problem by two routes 1e-8.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| K1 block below the limit, Hex8 and Tet10: traction at every node; slip over the shear displacement | 1e-6; 1e-6 | table | 1e-9 | 1e3 | closed form |
| K2 block past the limit, there and back: friction force over `mu N` at the end of each stage | 1e-6 | table | 1e-9 | 1e3 | closed form |
| R1 bar on a floor, slip length 100 heights, 200 elements in it: end displacement after pulling; after release | 1e-3; 1e-3 | table | 3e-4 | 3 | closed form |
| T1 belt on a quarter drum, thickness 1e-3 of the radius, 90 elements, mu 0.3: `T2/T1` | 1e-3 | table | 3e-4 | 3 | closed form |
| M1 cylinder on cylinder, `Q/(mu P)` = 0.5: friction force over `Q`; half-width of the stick zone | 1e-6; one element | equilibrium, table; the mesh gives no more | 1e-9; half an element | 1e3; 2 | closed form |
| M2 shear traction of M1 at every node of the stick zone over `mu p0` | see question 2 | | 5 % | | closed form |
| P1 two plates held by a bolt of F-1614 with preload `P`, one plate pushed across until all slides: friction force over `mu` times the normal force found; that force and the shear in the bolt's section together over the push | 1e-6; 1e-6 | table (equilibrium) | 1e-9 | 1e3 | closed form |
| U1 K2, R1 and M1 with the full tangent and `EnvelopeLu` against the default: displacements | 1e-8 relative | table | 1e-10 | 100 | code verification |
| L1 the file against the library on K2: displacements | equal bits | acceptance of F-1576 | equal | exact | code verification |
| X1 every refusal at its key; a block pushed by a load beyond its grip, named with the load share | all | acceptance | all | exact | input refusal |
| D1 the existing tests of contact, solid cases and preloads, unedited but for the two rows; a pair with `friction = 0` against one without the key | 0 failed; equal bits | rule 3 | 0 | exact | unchanged default output |

Negative controls: N1, R1 in one stage without the release must not give the residual displacement (more than 1e-2 away). N2, M1 with `P` and `Q` put on together must differ from the stick zone of M1 by more than its limit, or the check does not see the path. Planted faults: MU1, the tangential multiplier not kept between steps, R1 must fail; MU2, the bound with the normal force of the first step, K2 must fail.

Decision: all met: done. A miss of M1's half-width or of M2 alone: partial, with the miss as an ignored `*_known_miss`; the Hertz edge on quadratic faces has registered misses already (F-601, F-623). Any other miss: not merged as done, no limit changed.

## Size

Two pull requests.

1. Library: tangential state, stick and slip, the held bound, the start from a given state, the full tangent as an option. K1, K2, R1, T1, U1, D1, MU1, MU2 through library calls.
2. Case file: `friction`, `stages`, the state from tightening to service, report and `.vtu`, refusals, documentation. M1, M2, P1, L1, X1, N1, N2.

## Questions for the lead

1. The two rows of the existing test. The first pull request leaves them alone. Recommendation: take them out in the second, with approval of the exact lines, `(contact("friction = 0.1"), format!("{k}.friction")),` and `(contact("friction = 0.0"), format!("{k}.friction")),`, no replacement.
2. The limit of M2. The tolerance table has no row for a nodal traction beside the edge of a contact zone. Recommendation: 10 % of `mu p0`, approved as the limit of this check before the code; without an approval M2 is printed and decides nothing.

## Not covered

Large sliding across many faces, large rotations, rigid targets, different static and sliding coefficients, friction that depends on speed or temperature, wear, heat from friction, contact in time and in modes.

## Amendment 1, 2026-12-27: the answers of the lead (before any code)

1. **No existing test changes.** The two rows on `friction` left X1 of F-1576 before that test ever ran (amendment 2 of [ADR 1677](1677-f1576-registration-several-bodies-ties-and-contact-in-the-solid-case-file.md)). The paragraph "An existing test changes" and question 1 above no longer hold, and D1 reads: the existing tests, unedited.
2. **M2 is printed and decides nothing.** The tolerance table has no row for a nodal traction beside the edge of a contact zone, and the lead approves no limit that the table lacks. The proposed 10 % of question 2 is not a limit. In the decision, a miss of M1's half-width alone gives "partial"; M2 has no part in it.

## Amendment 2, 2026-12-27: details that part 1 settles (before any run)

**The first solve of a contact that is not closed yet.** The bound is `mu` times the last normal multiplier, which is 0 before the first solve. A body that friction alone holds along the surface would have a singular matrix there. While every normal multiplier of a pair is 0 at the start of a step, its closed points therefore stick in the first solve of that step, without a bound. That solve is never accepted; its tangential forces are cut to `mu` times the normal force found, and the updates go on as registered.

**The length of a Newton step.** With the bound held, the forces are the slope of a convex energy. A whole step that ends well beyond the lowest point along it (slope there below -0.5 times the one at the start) is cut back to near that point. This is only done with friction and the held bound.

**An interference** enters with the first load step, with friction. To put it on without friction, as the section "Path dependence" says, solve once without friction and start the path from the end of that solve. Part 2 does this for the case file.

**R1.** The bar is one half of a bar squeezed between two floors: height `H` = 1 from the floor to the plane of symmetry, whose `u_z` is 0. An interference of 1e-5 `H` gives the pressure, not a line load. A bar on one floor carries the moment of the friction about its axis to its ends, and that moves the pressure there by an amount of the order of `mu H/L`, above the estimate. The same happens to a smaller degree here at the loaded end, so `mu` is 0.02 (shift of the end displacement about `2 mu/L` times a factor below 1, 2e-4 to 4e-4 at the most). Poisson's ratio is 0, the cross-section has 2 cells over the height, and the reading is the mean of `u_x` over the end face. The formulas and the limits stay.

**T1.** The drum has flat facets of 1 degree, each touching the circle at a node of the belt, so the contact normal at the node is the radius. With facet edges at the nodes the normal would be half a degree off, which is 3 percent of the friction.

**K1** has Poisson's ratio 0 and the shear traction on the two end faces that a uniform shear stress needs; its floor, like all floors here, has its nodes held. **K2** presses in two steps, so that MU2 sees a first step with half of the force.

**Added checks of the library**, beside the table: a path cut in two at the end of a stage and started again gives the displacements of the whole path within 1e-8 (table, one problem by two routes); the refusals of the library calls (X0). N1 is read in R1, in part 1 already.

## Amendment 3, 2026-12-27: details that part 2 settles (before any run)

**A point that closes with nothing opposite at the start of the step** has no start for its slip, so it bears no friction in that step, and the test for a settled step passes over it. The library marks it (`FrictionNode::skipped`), the report counts it for each contact (`closed_without_friction`), and the user's text names smaller steps or a larger search distance.

**An interference goes on with the first load step, with friction.** The section "Path dependence" and amendment 2 promised a solve without friction first. That solve has no loads, so a body that only the loads press onto another would leave it without any contact force, and the matrix would be singular. The promise is withdrawn. The text for the user says what happens.

**Stages.** An empty inner list is allowed: it takes all loads away. An empty `stages` is refused, as registered. Two more refusals: a load that no stage names, since it would never act, and a name that a load and a constraint share. A constraint whose value is 0 is no load.

**Defaults with friction:** `max_iterations` 200, 400 updates and 200 repeated active sets, in the place of 30, 20 and 3. Without friction nothing changes.

**A body that runs away.** A Newton step with friction that moves a node farther than the diagonal of the model ends the solve with an error. Without this a very large rigid motion could make the relative residual small.

**The report** has the entries as registered, those of each stage under `stages`, the tightening as the first of them. The slip and the work add up over the tightening and the stages. The loads and the constraint values that the rest of the report and the `.vtu` use are those at the end of the last stage.

**M1.** Both bodies are parts of a cylinder of radius 0.05 with the half-width of contact 1e-3, meshed to 8 half-widths, Tet10, 8 elements to the half-width. The push is a uniform shear stress with its share on the two sides, so that it has no moment about the contact. A small interference closes a strip at the start; it does not change the pressure under a given force. The half-width at rest is the mean over both sides of the middle between the last node at rest and the first that slides. **N2** takes ten steps with press and push together: in the limit of small steps nothing slides before the edge of the contact, so the zone at rest is about the whole contact, more than two elements from the closed form.

**P1.** The plate stands between a base and a cap, which two bolts beside it pull down. The surfaces of the contact are held along the axis across the push, so that all slips have one direction, and the push is 3 times the friction of the preload. The shear of the bolts is the sum of the constraint forces on the upper sides of their sections.

**U1 for M1** runs through library calls on the model the case file builds, with 4 elements to the half-width. **L1** is K2 with a move to one side and back to 0, as a stage can only take a value away, not turn it round. **D1** in the file compares `friction = 0.0` with no key.

## Amendment 4, 2026-12-28: after the first hosted runs

The first small hosted runs of the friction files (Linux, run 52183043404) met K1, K2, R1, L1, D1 and X1, and missed T1, U1 and the second half of P1; M1, M2 and N2 did not end within an hour. The causes were looked for with runs of the same cases on one computer, so the numbers below were seen before this text. No limit is changed.

**The first solve of a contact without a known normal force.** Amendment 2 lets its closed points stick. The code let only the points stick that were closed at the moment, so a point that opened lost its hold along the surface too, the state had no energy to go down along, and the solve went to and fro (T1). Now every point with a face opposite sticks in that solve, closed or open. It is never accepted, as before.

**A solve that has reached rounding ends.** Hundreds of updates start very close to their end, and the energy test of the Newton solve cannot be met there. ADR 1677, amendment 3, takes such a state at the last iterate, so each of these solves used up all its iterations. With friction it is taken at any iterate whose last two residuals meet the tolerance and are no more than rounding; the bound of rounding then has the part of the gaps too. In the same way the bound `mu l_N` is compared with the normal force no closer than the residual of the solve. Without friction the rule of ADR 1677 stays, to the operation.

**Rounding above the tolerance.** The thin belt of T1 moves by 4e-3 as a whole, and rounding leaves up to 2e-9 of its forces, more than the default tolerance of 1e-10. A case file has no key for that tolerance, so a user would meet the same end. With friction, a residual that falls no more is therefore taken up to 1e-8, if it is within the bound of rounding too. A solve that still does not converge says in its error what rounding may leave. T1 runs with the default tolerance.

**The full tangent** has no energy, and whole steps overshot (U1). A step is halved until the residual falls.

**A direction in which nothing can slip takes no part.** The cylinders are held along their axis on both end faces. A contactor node there cannot slip along the axis, and neither can the edge opposite. The friction along the axis at these nodes was then all but free: no body answered to it, a slip of rounding size and the lean of the normal went into it with every update, always the same way, and it grew until it reached the bound. The normal forces followed it, so a load step needed hundreds of updates. Friction now leaves out a direction of the coordinate axes in which constraints give the contactor node, and every node of the face opposite that bears more than 1 % of the point, the same values in every stage. The slip is then measured in the directions that remain. What the bodies would bear there is borne by the constraints, and the report says it as their reaction. On a plane of symmetry this is exact, since no friction acts across it.

**The updates of the forces are mixed.** An update leaves a share of the error of the forces, on the cylinders about 0.5 to 0.75. While no point opens, closes, sticks or slides anew, the updates are close to a linear map, and the next forces are taken as the mix of the last ones, 16 at most, whose change would be the least (Anderson, *Journal of the ACM* 12 (1965) 547-560; known to the agent by its use elsewhere, and derived here). The mix is thrown away when a point changes its state or the change grows to more than twice the least one, and it is cut to forces that are allowed: no tension, no friction above its bound. It gives the start of the next solve and nothing else: the tests of the overlap, the slip and the bound stay, on a state in equilibrium. When a load step with a mix fails, it is done again from its start without one, and only the failure of that is told. A contact without friction does not use it.

Seen on the cylinders with 4 elements to the half-width, one computer, 2 threads:

| | updates in the 4 load steps | iterations | time |
| --- | --- | --- | --- |
| with the mix alone | 29, then more than 170 without an end | - | stopped at 150 s |
| the held direction left out | 32, 44, 47, 38 | 384 | 100 s |
| both | 16, 19, 17, 16 | 199 | 60 s |

**M1, the sum.** As in P1, the normal force has a part along the push, here 5e-3 of it. The check now takes the whole force of the contact along the push over `Q`. The limit stays 1e-6.

**A circle of faces**: the rule D2 of [ADR 1720](1720-f1639-registration-a-contact-solve-that-goes-round-in-a-circle.md) holds with friction as well. Once faces are held, the slip is measured over them too.

**T1, the set-up.** The end that is drawn got one value of `u_x` for its whole face. That bends the belt at the end and lifts it off. The end now turns about the axis of the drum: `u_x = -angle r`, with the same angle at every node. The limit of T1 stays 1e-3.

**P1, the sum.** The balance of the plate left out a force. The normals of the bent surface lean a little, so the normal force of the contact has a part along the push as well, about 1.5e-5 of it, which is what the check missed by. The sum now has the friction, that part and the shear of the bolts. The limit stays 1e-6.

## Amendment 5, 2026-12-28: after the third small hosted run

Run 52248025514 (Linux) met K1, K2, R1, T1, U1 of the library, P1, L1, D1 and X1, and M1: the force along the push over `Q` 1.5e-12 off (limit 1e-6), the half-width at rest 0.41 elements off (limit 1). It missed N2, which ended with an error, and U1 on the cylinders, 1.6e-5 against 1e-8. No limit is changed.

**N2, a bound that is too old.** Press and push grow together, the push at half of what the friction can bear. In the second of ten steps the push is therefore just as large as `mu` times the normal force of the first step, which is the bound of its first solve. Every point slides there, and nothing holds the body: the matrix is singular. A load step that fails is now tried again with all points sticking in its first solve, as amendment 2 does for a contact without a normal force; that solve is never accepted, and the bound follows from its normal force. A mix that had a part in the failure is left out before that. So a step is tried three times at the most, and a body that friction cannot hold still ends with the error.

**A sliding point must have settled too.** The test of a finished step looked at the slip of the points that stick and at the bounds, and not at the force of a point that slides. Now the change of that force in the last solve, over the tangential penalty, must be within the slip tolerance as well.

**U1 on the cylinders** compares two solves to 1e-8 of the displacement. The file asks for an overlap of 1e-12 m, which with this penalty leaves the forces of a node open by about 1e-3 N. U1 now takes 1e-15 m for both solves. That this is the cause of the miss is an estimate until the next run.

## Amendment 6, 2026-12-28: the cause of the miss of U1 on the cylinders

Run 52252991284 met every friction check, N2 among them, but U1 on the cylinders: 1.560e-5 against 1e-8, to four digits the value from before the tighter tolerance. So the estimate of amendment 5 was wrong. A diagnosis run on one computer compared the two solves step by step, at 1e-14 m:

| load step | contactor points with another target face, of 468 | points in another state | largest difference of the displacements |
| --- | --- | --- | --- |
| 1 | 0 | 0 | 2.7e-10 |
| 2 | 5 | 0 | 4.45e-5 |
| 3 | 5 | 0 | 3.43e-5 |
| 4 | 5 | 0 | 1.56e-5 |

Both solves meet a circle and hold their faces from then on (D2 of [ADR 1720](1720-f1639-registration-a-contact-solve-that-goes-round-in-a-circle.md)), but not at the same iterate, so a few points near an edge keep different ones of their two faces. Each solve is in equilibrium over its own faces. The two answer two slightly different problems, and 5e-5 is what the choice of a face in the strip is worth on this mesh. Where the faces agree the tangents agree within the limit.

**A state carries its faces.** `ContactState` has the faces held at its end (`faces`, empty when none is), and a solve that starts from it holds them. Without this a path that goes on from a state, as the loads after a tightening do, could change faces at the joint.

**U1 on the cylinders** compares the two tangents over the same faces: the default is solved once, and then both are solved from rest with the faces of its end held. The check now also asks that both end with the same faces; else it compares two problems. The tolerance is 1e-14 m. The limit stays 1e-8.

## Amendment 7, 2026-12-30: planted fault MU1 was none

The first run of the planted faults (Linux, run 52296897866, commit e755c7a39) caught MU2, that of the preload's rounding and the two of F-1653. MU1, the tangential multiplier set to zero at the start of each load step, was not caught: R1 passed with it.

The expectation was wrong, not R1. The multiplier at the start of a step is only the first guess of its updates. What a point that rests has to hold follows from the place where it stood when the step began: the updates go on until it is back there, and they find the same force from any guess. The memory of the path is that place.

**MU1 now** measures the slip in every step from the bodies without load, not from the start of the step. R1 must fail. Tried once on one computer before this text: the end displacement after the release is 100 % off (limit 1e-3), nothing of the stretch stays. No check and no limit is changed.

## Addendum 1, 2026-12-30: results

Hosted runs of commit 103924cac, amendment 6 included: Linux 52284186862 and Windows 52284191330. Both files of this item and those of F-1576, F-1614 and F-1639 pass on both: 33 tests, 0 failed, 1 ignored by its own registration. A passing test keeps its values out of the log of a hosted run, so the values below are from the same tests' code run as a program on one computer (Windows), or from the run named.

| Check | Value | Limit | Linux, Windows |
| --- | --- | --- | --- |
| K1 Hex8; Tet10: traction; slip | 1.4e-15, 9.3e-15; 9.5e-17, 2.9e-16 | 1e-6 | met |
| K2 friction force over `mu N`, there and back | 4.1e-15; 5.2e-15 | 1e-6 | met |
| R1 end displacement, pulled; released | 6.2e-5; 3.7e-4 | 1e-3 | met |
| N1 without the release | 1.0 away | more than 1e-2 | met |
| T1 ratio of the forces of the belt | 2.4e-4 | 1e-3 | met |
| M1 force along the push; half-width at rest | 1.5e-12; 0.41 elements (run 52248025514) | 1e-6; 1 element | met |
| M2 | printed, decides nothing | none | |
| N2 press and push together | | more than 1 element away | met |
| P1 both parts | | 1e-6; 1e-6 | met |
| U1 K2; R1; the cylinders over the same faces | 1.5e-13; 1.4e-9; 4.3e-10 | 1e-8 | met |
| L1, X1 | | equal bits; all | met |
| D1 `friction = 0`, and one stage, against the solve without | equal bits | equal bits | met |

Time: the test of M1, M2 and N2 takes 19 to 23 minutes on a hosted computer, U1 on the cylinders 8 to 9. N2 needs its second try in two of its ten steps; most of its time goes into the ordinary updates.

Planted faults (Linux, run 52853725795): all three are caught. MU1 as amendment 7 has it: R1 misses its end displacement after the release by 100 %. MU2: K2 finds half of the friction force. That of F-1614 for the solve at rounding: H1 of the preload test fails.

Open: the part of D1 that asks for every existing test of contact, solid cases and preloads. Only the three files named above have run; the others run with the pull request.
