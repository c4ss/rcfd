# ADR 1734: F-1653 registration: a contact case with almost no load ends at the rounding of its gaps

Status: **REGISTERED 2026-12-28, after the diagnosis below, before the change was written and before any check was run.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under [the rules](../process/agent-rules.md), version 10. Branch `contact-light-load`, on `contact-friction` (F-1615), whose bound for the rounding of the gaps it uses.

Acceptance (F-1653, from the message of the lead): a contact case with almost no load no longer ends "not converged" when nothing is left to solve; the repair comes from the scale of the problem, not from a looser limit; a solve that has not converged still says so; cases that converged keep their bits; the message names the test that failed and its value.

## The cause

The report came from a private model, which stays with its owner. The cause shows on a case made for this decision: half a pin (radius 10 to 15 mm, 5 mm wide) in half a ring (to 22 mm) with 0.04 mm of clearance, touching at the top with an interference of 1e-7 m, linear tetrahedra with `quadratic = true`, 12 cells round, pulled up by a traction on its bore. The solver before this decision:

| traction, Pa | reference force, N | residual where it stays | result |
| --- | --- | --- | --- |
| 1e5 | 18 | falls below 1e-10 | ends |
| 1e3 | 0.18 | 2e-10 to 5e-10, below 1e-10 by chance | ends after 9 iterations |
| 3e2 | 0.053 | 2.8e-9 | not converged |
| 1e2 | 0.018 | 2.6e-9 | not converged |
| 3e1 | 0.0053 | 1e-8 | not converged |

A solve ends when two tests pass: the relative residual (1e-10) and the energy of the last correction against the first (1e-10). The energy passes by eighteen decades. **The residual does not.** It is divided by the forces of the case, and what is left of it is not made of them. A gap is the difference of two positions, known to about 1e-16 of the face's size, and the penalty turns that into a force: with 9e15 N/m^3 and faces of some millimetres, about 1e-10 N. That force does not know the load. Below about 1 N of load it is more than 1e-10 of it, and no iteration takes it away.

ADR 1677 amendment 3 accepts a solve at rounding, but only for a residual that meets its tolerance, and its bound counts the stiffness alone (1e-10 of the reference and less here). ADR 1698 amendment 4 counts the gaps too and accepts up to 1e-8, for contacts with friction only.

## Decisions

- **D1.** Without friction too, a solve that reaches its last iteration is accepted at the rounding of its gaps. All of this must hold: the last three residuals are within what rounding can leave, the stiffness and the gaps together; none of them is above 1e-8, the value that ADR 1698 set; the last one is not below a tenth of the one before, so it no longer falls; the energy of the last correction is at most 1e-10 of the strain energy. `rounding` of the solve says that it was accepted this way, with the bound.
- **D2.** The rule of ADR 1677 is asked first and as it was. Only a solve that would have failed gets to D1, so what ended before keeps its bits.
- **D3.** Above 1e-8 the solve is refused even if rounding explains it: forces that wrong are no answer.
- **D4.** The error names each test that failed, its value and its limit, and says what rounding may leave of the residual. If that alone explains the residual it says that a smaller contact penalty leaves less.

The price stays that of ADR 1677: such a solve takes all its iterations.

## Checks

New test file `solid_case_light_load_f1653.rs` (rcfd-api), run hosted on Linux and Windows, on the case above. The force along z by hand: the traction times the area of the 12 flat facets seen from below, `24 r sin(pi/24) w` with `r` = 10 mm and `w` = 5 mm.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| L1 tractions of 1e3, 3e2 and 1e2 Pa: ends; the force of the contact along z | 1e-6 relative | [tolerance table](../process/tolerances.md), closed form (equilibrium) | 1e-8 | 1e2 | closed form |
| L2 `normal_force` at 3e2 Pa over that at 3e4 Pa, against 1/100 | 1e-4 relative | the closed zone hardly changes; seen 4e-6 between 1e3 and 1e5 Pa | 4e-6 | 25 | consistency |
| N1 3e2 Pa with 3 iterations allowed: refused; the text names the residual, its value above 1e-8, and its limit | all | D4 | all | exact | negative control |
| N2 3e2 Pa with a penalty of 1e18 N/m^3, whose rounding is a hundred times larger: refused, with the same names and the advice of D4 | all | D3 | about 3e-7 of residual | 30 | negative control |
| E1 the existing tests of contact, bodies, preload, joint, rounding and friction, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

Planted faults: MU1, the limit of 1e-8 is taken away; N2 must fail. MU2, the gaps are left out of the bound; L1 must fail.

Decision: all met: done. Any miss: not merged as done, no limit changed.

## Not covered

Large displacements (`[nonlinear]` in the library's contact solve) keep their tests. The residual could be made smaller by gaps taken from differences instead of positions, as ADR 0507 amendment 3 did for planes; that would change the bits of every contact with faces.

## Addendum 1, 2026-12-30: results

Hosted runs of commit fd234c430: Linux 52848721618 and Windows 52848796125, each 46 tests, 0 failed, 11 ignored by their own registrations. A passing test keeps its values out of the log of a hosted run, so the values are from the same tests' code run as a program on one computer (Windows), after the registration and before the hosted runs.

| Check | Value | Limit | Linux, Windows |
| --- | --- | --- | --- |
| L1 force along z at 1e3; 3e2; 1e2 Pa | 7.6e-12; 4.9e-9; 3.1e-9 | 1e-6 | met |
| L2 normal force at 3e2 Pa against 3e4 Pa | 7.8e-8 | 1e-4 | met |
| N1 three iterations | refused, residual 8.9e-2 named with its limit | refused | met |
| N2 a penalty of 1e18 N/m^3 | refused, residual 1.4e-7 named with its limit, and the advice | refused | met |
| E1 contact, rounding, friction, bodies, preload, joint | 0 failed | 0 failed | met |

Planted faults (Linux, run 52853725795): both are caught. Without the limit of 1e-8 N2 ends instead of being refused; without the gaps in the bound L1 does not converge.

Open: the other existing tests of solid cases run with the pull request.
