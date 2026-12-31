# ADR 1672: F-1590 registration: `simple` at the default pressure relaxation warns

Status: **REGISTERED 2026-12-27, written before any code of F-1590 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1590-simple-alpha-p.md` ([the brief](briefs/f1590-simple-alpha-p.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 0; 150000

## The question

`solver.alpha_p` is 1.0 and `solver.alpha_u` is 0.9 unless a case sets them, for every algorithm. That suits `simplec`, the default algorithm. Whoever writes `algorithm = "simple"` and nothing else gets a pressure relaxation of 1 with it, and no message. The schema says "SIMPLE: ~0.3" in its text only.

## What is known

Searched: `docs/adr`, `docs`, `cases`, `bench`, the tutorials, the Studio and all tests for `simple` without `alpha_p` or with 1.

**Diverged, all with constant density and without pseudo-time:**

| Flow | `alpha_u`, `alpha_p` | Seen | Where |
|---|---|---|---|
| lid cavity 20 x 20, `linear_upwind` | 0.9, 1 | guard at iteration 14 | [ADR 0077](0077-wave35b-solver-robustness-under-automation.md), amendment 1 |
| lid cavity 12 x 12, `upwind` | 1, 1 | guard at iteration 6; 0.7 and 0.3 settle in 71 | ADR 0077, S2; [ADR 0105](0105-wave42a-error-control-without-a-chosen-step-simplec-divergence-hint.md), D1n |
| lid cavity 128 x 128 (bench C2) | 0.9, 1 | not finite | [ADR 1097](1097-f1130-registration-coupled-steady-solve-at-the-segregated-fixed-point.md), which also cites a paper with the same finding on its three cases |
| lid-driven box of a particle case, both schemes | 0.9, 1 | iteration 14 | [ADR 0194](0194-f254-registration-particle-wall-interaction.md) |
| layer with a body force | 0.9, 1 | not finite; 0.7 and 0.3 finite | [ADR 1506](1506-f1234-registration-per-component-pressure-coupling.md), amendment 2 |
| forward vent | 0.9, 1 | diverged | [ADR 0102](0102-wave41b-simplec-boundary-compensation-forward-vent.md), D3 |
| rotating sector | not recorded, 1 | did not converge | [ADR 0113](0113-wave44c-mrf-cyclic-seams.md) |
| vortex and backflow in a sector, six set-ups | 0.9, 1 | iterations 12 to 15; 0.7 and 0.3 stable in all six | F-1484, run 52135994447, the record of pull request 1472 |

**Runs that are healthy with it:**

- `frozen_flow = true`: the pressure is not solved (heat, electric and particle cases of the tests).
- The start is already the flow: air at rest between walls at rest (`dispersion_f255`), and a uniform stream between walls that move with it, which holds to 1e-10 (`duct_diagnosis`, the control of [ADR 0042](0042-wave24-duct-diagnosis.md)).

No case was found in which `simple` with 0.9 and 1 solved a flow that had to develop.

**Not known:** `alpha_u` below 0.9 with `alpha_p` 1; pseudo-time (`pseudo_mode`); variable density.

**By hand.** `simple` drops the sum over the neighbours in the velocity correction. For a smooth change that sum is `alpha_u` of the diagonal, so the pressure correction is too large by `1 / (1 - alpha_u)`, ten times at 0.9. `simplec` keeps the sum, which is why 1 suits it. At a lower `alpha_u` the factor falls, 2 at 0.5, so the finding must not be carried there without a run.

## Design

A warning **SV319**, category `solver`, path `solver.alpha_p`, from the case alone, so that `rcfd validate`, `rcfd check`, the start of a run and `validate_case` all show it. It fires when all of these hold:

1. `solver.algorithm = "simple"`, `solver.alpha_p` is 1, `solver.alpha_u` is 0.9 or more;
2. `solver.frozen_flow` is false, `solver.pseudo_mode` is `off`, the density is constant;
3. the start is not already the flow. It is when every patch only repeats `initial.velocity` (a `fixed` value equal to it, an outlet at pressure 0, a symmetry plane for air at rest) without an expression or a `bc_kind`, and no source, body force, bulk velocity, buoyancy or two-way particles act.

Severity: a warning, not an error, since the run is allowed; not a hint, since every flow on record that had to develop was lost.

The message names the key, the reason and the pair `alpha_u = 0.7`, `alpha_p = 0.3`, and `simplec` as the other way. No `fix`: the pair is two keys and a fix sets one. No default changes; no solver line changes.

SV319 is free: the highest code in use is SV318.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| W1 | the rule warns | lid cavity with `simple` alone, with `alpha_p = 1.0` written, with `alpha_u = 1.0`; air at rest with a lid given as an expression, or with a source | one SV319 each, warning, at `solver.alpha_p`; the text has 0.7, 0.3 and `simplec` | brief | one | exact | code verification |
| W2 | only where it is justified | `alpha_p = 0.3`; `alpha_u = 0.7`; `simplec`; `piso`; frozen flow; pseudo-time; air at rest; uniform stream | none | brief, the table above | none | exact | code verification |
| W3 | the message is true | lid cavity 12 x 12, `nu = 0.01`, `upwind`, `simple` alone, 60 iterations | the guard says diverged | ADR 0077 | iteration 6 to 14 | 4 | code verification |
| W4 | the value to try works | the same with 0.7 and 0.3 | converged at 1e-6 within 3000 iterations | ADR 0077, S2 | 71 | 42 | code verification |
| S1 | outside the evidence | the same with `alpha_p` 1 and `alpha_u` 0.8, 0.7, 0.6, 0.5, 400 iterations | printed | - | not known | none (reported) | code verification |
| Q1 | rules | the hosted checks of the pull request; `process_report.py --check` | pass | rules | pass | exact | code verification |

**Planted fault,** committed: the rule asks for `alpha_p` above 1, which no case can have; W1 must fail.

S1 widens nothing by itself: a change of condition 1 needs an amendment.

## Decision

- **done**: W1 to W4 and Q1 pass and the fault is caught.
- **partial**: W3 or W4 misses; the message then says what was found.
- **todo**: W1 or W2 cannot be met.

## Not covered

Pseudo-time, variable density, `alpha_u` below 0.9, and values of `alpha_p` between 0.3 and 1. Things that can drive air at rest and are not in condition 3 (electric forces, films): there the rule is silent.

## Open questions for the maintainer

See the addendum on the existing test, if one pins the rule list.

## Addendum 1 (2026-12-27): an existing test pins the list; stopped before the push

Found by reading, before any run: `e2_no_error_level_false_positives_and_warnings_are_only_sv103` in `rules_w19c.rs` evaluates every complete case text in the test sources and allows only the warnings SV103 and SV101. Four of these files hold lid cavities with `simple` at `alpha_p` 1: `w35b_steady_guard`, `w36b_limiter`, `w37a_velocity_correction`, `heat_exchanger`. They are the runaway cases of ADR 0077 and ADR 0105, so SV319 is right there and the test would fail.

The change it needs lets SV319 stand in those four files and nowhere else. It is written as a patch for the maintainer and is not applied (sha256 41f9254b65adbbbf72ee4ca6b01b1ba06b033e58f6047a7c265b7246dcb0f73e). Two ways around it were not taken: a hint in place of a warning, since no healthy case asks for it, and a rule that needs a built simulation, since that would only hide the finding from this test and from `rcfd validate`.

**Open question for the maintainer:** may this one test allow SV319 in those four files? Recommended: yes. Nothing is pushed and no check has run until then.

## Addendum 2 (2026-12-27): the edit of `rules_w19c.rs` is approved

The maintainer approved the patch of addendum 1 on 2026-12-27 (point 47 of the lead's list, sha256 41f9254b65adbbbf72ee4ca6b01b1ba06b033e58f6047a7c265b7246dcb0f73e); it is applied unchanged. This answers the open question. All checks run first in the pull request.
