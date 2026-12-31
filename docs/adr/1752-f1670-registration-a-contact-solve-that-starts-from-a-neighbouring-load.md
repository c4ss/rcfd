# ADR 1752: F-1670 registration: a contact solve that starts from a neighbouring load

Status: **DONE 2026-12-31**: the study stands below with its numbers, and no start from another load is offered; S1 to S3 hold (addendum 1). The refusal was registered before its tests ran.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1670-neighbouring-load.md` ([the brief](briefs/f1670-neighbouring-load.md)). Rules: `docs/process/agent-rules.md`, version 10. Base: the branch of F-1667 ([ADR 1749](1749-f1667-registration-the-contact-pressure-at-single-nodes-where-the-faces-do-not-match.md)).

Size (agent): done; 0; 0; 0; 48972

## The question

A design loop solves the same part under loads that differ little. Can a contact solve start from the answer to the load before and end in the answer of a fresh solve? Twice it did not: K7 of [ADR 1743](1743-f1661-registration-a-solid-run-can-be-stopped-and-continued.md) was 9.3e-5 off with the contact forces taken over, and L5 of [ADR 1751](1751-f1669-registration-each-iteration-of-a-condensed-contact-solve-costs-less.md) 4.3e-5 off with the displacement alone (limit 1e-8 for both). The lead asked for a study first: where is the answer proven not to depend on the start?

**The answer: nowhere in `rcfd solid`.** The one class with a proof has no case there, and no cheap check tells the states apart. What a start could save is small. Other loads stay refused, and the refusal now says why and what to do.

## The study

**What can be proven.** Without friction and with the contact forces `lambda` held, one Newton solve looks for a lowest point of

`P(u) = u K u / 2 - f u + sum_i max(0, lambda_i - e_i g_i(u))^2 / (2 e_i)`,

with the gap `g_i` and the penalty `e_i > 0` of point `i`. Let the bodies be held without the contact, so that `K` is positive definite on the free unknowns, and let every `g_i` be concave. Then `lambda_i - e_i g_i` is convex, the square of its positive part is convex, and `P` is strictly convex. It has one lowest point, whatever the start. The updates of `lambda` begin at zero and follow from these points, so the whole solve has one answer, up to the tolerance of the Newton solve.

- **A rigid plane** gives a gap that is linear in `u`. The proof holds.
- **A rigid sphere or cylinder** gives `|x - c| - r`, which is convex and not concave. The proof fails, and so does the claim. Take a point on two springs, `k/2` sideways and `k` upwards, whose rest is `r/4` above the centre of a circle of radius `r` that it cannot enter. On the circle at the angle `t` from the top the energy is `k r^2 sin^2 t / 4 + k (r cos t - r/4)^2 / 2`. It is lowest at `cos t = 1/2`, so at 60 degrees to the left and to the right. In both places the springs press the point on the circle, with a force of `k r / 2`. So two stable states exist without friction, with a body that is held without contact.
- **Another body** gives a gap to the nearest of many faces, each of which moves. It is not concave, and it jumps where the nearest face changes.

So "no friction, and held without contact" is not enough. Rigid planes exist in the library only: `[contacts]` of a case takes two surfaces of bodies.

**What was measured.** A program with the withdrawn start of ADR 1751 (commit `d4667ccee`) and a few added lines, not committed, printed for every contact point the face opposite. Cases of ADR 1724 and ADR 1751: `W`, a joint with a given shortening of its bolt, and `B`, a pressed pair, with 1 and 5 thousand nodes. Each was solved with the full load, then with 0.5, 0.75, 0.9, 1, 1.1, 1.25, 1.5 and 2 times the load, once fresh and once from the displacement of the full load. That makes 32 pairs.

- In 29 pairs both ways end within 2.4e-13 of each other. In three they do not, all of them W1:

| W1, load | Difference after the first Newton solve | At the end | Contact force | Points with another face opposite, of 216 | Energy of the second state, relative to the first |
|---|---|---|---|---|---|
| 1 | 4.2e-5 | 4.1e-5 | 1.2e-6 | 1 | 7e-9 lower |
| 1.25 | 2.2e-15 | 4.3e-5 | 5.2e-7 | 0 | equal |
| 2 | 3.0e-5 | 3.0e-5 | 1.2e-6 | 3 | 1.5e-7 lower |

- **The cause is the face opposite a point**, as ADR 1751 supposed. The points of another face are counted after the first Newton solve. One point near the border of two faces is enough: with either face the body is in balance, to a residual of 7e-15.
- **At load 1 the solve started from its own answer** and still ended elsewhere.
- **At 1.25 the first solves agree.** The way there differs: one of the two went round in a circle, after which [ADR 1720](1720-f1639-registration-a-contact-solve-that-goes-round-in-a-circle.md) holds the faces for the updates that follow. Addendum 1 of ADR 1751 says that the two first solves end in different states at 1.25. That is not what is seen here: they part in the updates.
- **The fresh answer is not the better one.** Where the energies differ, the fresh state has the higher one. The displacement of W1 is thus known to about 4e-5, whichever way it is found.

**No cheap check tells the states apart.**

- Both states meet every tolerance, and the residual is as small in one as in the other.
- That every point keeps its face would do, if it held for all displacements on the way. It does not: between the unloaded body and 0.5, 1 or 2 times the load 13 to 18 of 216 and 29 to 51 of 882 points change their face, also where both ways agree. Not counted is W1 at load 1, where the faces were held.
- The energy would only say which of two states is lower, and needs both.
- A fresh solve tells, and costs what the start was to save.

**What a start could save.** On W5 it took 4 to 13 iterations in place of 12 to 16, once one more than the fresh solve and else 5 to 9 fewer. For 20 thousand nodes a further load takes 4.4 s of matrix work beside the condensed bodies (W20 in ADR 1751), so at most some 3 s of it. Another run condenses the bodies again first, 14.0 s for J20 ([ADR 1754](1754-f1672-registration-tightening-and-loads-share-one-condensation.md)), since a saved state does not hold them. Within one run the loads of `[fatigue.states]` share them already, and each of these solves starts fresh.

## What is done

1. A run that is to go on from a state of other loads stays refused. Without friction the message now gives the reason, another state of equilibrium, and the way that is left, `[fatigue.states]`. With friction it says as before that the result depends on the way of the loading.
2. The case file guide says the same.
3. No start from a neighbouring load is offered, not even for rigid planes, since no case has one.

The text of F-1670 in the plan (ADR 1738) judged such a start by the spread that the overlap tolerance leaves. That would have accepted these states. The lead asks for a proof or a refusal in its place, and this ADR follows that.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S1 | J1 with 0.75 of the load from the state of the full load: refused, and the message names other loads, another state of equilibrium and `[fatigue.states]` | all three | point 1 | all | exact | code verification |
| S2 | the same with F1, with friction: refused, and the message names friction and the way of the loading | both | point 1 | both | exact | code verification |
| S3 | the tests of F-1661, unedited | pass | rule 3 | pass | exact | unchanged default output |

**Planted fault,** committed: without friction the loads are not compared. S1 must fail.

**Decision rule.** Done if S1 to S3 hold and the fault is caught. The item then ends with the answer of the study.

**Not covered.** A rule for the face opposite a point that does not jump, for instance a normal averaged over the faces, might leave one state only. That changes the results of every contact and is a question of its own. The cases measured have at most 5 thousand nodes and flat contact surfaces. How far the two states of a larger or a curved contact lie apart is not known.

## Addendum 1 (2026-12-31): results

[Run 52917128904](https://github.com/c4ss/rcfd/actions/runs/52917128904) on ubuntu-24.04, green.

| Id | Measured | Limit | Met |
|---|---|---|---|
| S1 | refused; the message names other loads, another state of equilibrium and `[fatigue.states]` | all three | yes |
| S2 | refused; the message names friction and the way of the loading | both | yes |
| S3 | the tests of F-1661 in `rcfd-api` and `rcfd-cli` pass, unedited; its known miss K7 stays ignored | pass | yes |
| Fault | S1 fails: the run goes on in place of being refused | caught | yes |

By the decision rule F-1670 is **done**, with the answer of the study: no start from the answer to another load. Not run on Windows; only the text of a message differs there from the base. Existing tests edited: none.

A first run was cancelled before it did anything, because the new test did not compile.

Size (actual): done; 0; 0; 0; not measured
