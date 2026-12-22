# ADR 1337: F-1204 and F-875 registration: the rotating beam against the published table, with elements of one shape

Status: **REGISTERED 2026-12-22, written before any code of this ADR and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/audit-gaps-1222.md` ([the brief](briefs/audit-gaps-1222.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `audit-gaps-1222`, base 7e7b98342, scratch folder
`E:/projects/cfd/w49i-work/audit-gaps-scratch`.

Size (agent): done; 0; 0; 0; 50000

## What is missing

F-1204: "The comparison of ADR 1119 (Banerjee and Kennedy 2014, Table 1 Case B, modes 1 and 2 at eta = 0, 0.02, 0.05, 0.1, band 5e-4 in sigma lambda) is made again with solids
whose element length over section thickness is the same at every slenderness, the remainder of the extrapolation in slenderness measured and registered before the run; all eight
comparisons within the band." [ADR 1119](1119-f971-registration-a-published-rotating-cantilever-reproduced-by-the-solid-solver.md) used 160 elements along the beam at every slenderness and missed one of eight (V6, 5.54e-4).

F-875 is partial because the milestone `fan-structure` names no published datum; F-971 and this comparison are one.

## Design

**D1.** As ADR 1119 D1 to D4 (L = 1, section `b` by `2b`, `b = sqrt(12)/sigma`, Hex20, clamped at one end, Backward residual 1e-12, extrapolation `(4 L(2 sigma) - L(sigma))/3`), but
`0.8 sigma` elements along the beam: 160, 320, 640 at sigma 200, 400, 800. The element length is then 0.36 `b` at each. The section keeps 2 by 2 elements.

**D2. Known before this text.** The remainder was measured with a draft of the test on smaller solids (sigma 100, 200, 400 with 80, 160, 320 elements). The
table was not read in that run. `L_inf(200,400) - L_inf(100,200)`:

| nu | 0 | 2 | 5 | 10 |
|---|---|---|---|---|
| mode 1 | 1.1e-6 | 1.3e-6 | 5.5e-6 | 5.0e-5 |
| mode 2 | 2.76e-4 | 2.76e-4 | 2.77e-4 | 3.17e-4 |

The remainder is of order `sigma^-4`, so 16 times less is expected one step on: at most 2.0e-5. The author also knew ADR 1119's results.

**D3. A second reference.** The Bernoulli-Euler beam `int v''^2 + nu^2 int (1 - x^2)/2 v'^2 - nu^2 int v^2 = L^2 int v^2`, clamped at x = 0 (hub radius 0, motion in the plane of rotation), solved by
Rayleigh-Ritz with `x^2` times Legendre polynomials. With 10, 12 and 14 functions it gives the same values within 1e-8: mode 1 3.51601527, 3.62179696, 4.07389586, 5.04897488; mode 2
22.03449156, 22.52631117, 24.95001013, 32.11968578. The draft's `L_inf(200,400)` was seen to be within 3e-5 of them.

## Checks

New test file `crates/rcfd-fem/tests/si_rotating_beam_fixed_aspect_f1204.rs`.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| V1 to V4 | mode 1, eta 0, 0.02, 0.05, 0.1: `L_inf(400,800)` against `sigma lambda` of the table | <= 5e-4 each | the acceptance | 0 to 4e-4 | small: the band is the table's rounding | validation |
| V5 to V8 | mode 2, the same | <= 5e-4 each | the acceptance | 0 to 4.5e-4 | small, as above | validation |
| P1 to P8 | the remainder `L_inf(400,800) - L_inf(200,400)` | <= 5e-5 each | a tenth of the band; D2 | 2.0e-5 | 2.5 | solution verification |
| B1 to B8 | `L_inf(400,800)` against D3 | <= 5e-5 each | a tenth of the band | 2e-6 | 25 | code verification |
| M1 | mutation of the rotating stiffness (spin softening left out), committed as `si_rotating_beam_fixed_aspect_f1204.mutation.patch` | the test fails | the rules | caught | exact | code verification |
| Q | `rustfmt --check`, clippy of `rcfd-fem` with `-D warnings`, `docs_site`, `process_report.py --check` | clean but for generated pages | the rules | clean | exact | code verification |

**Decision rule.** F-1204 is done if V1 to V8, P1 to P8 and M1 hold. F-875 is done if F-1204 is and the milestone's text names the reference; that text is given to the lead, who owns the file.

**Not covered**: out-of-plane modes; Coriolis coupling as such (the table is planar); the known miss V6 of ADR 1119, whose test stays as it is; a measured datum (the table is a computation by a
dynamic-stiffness method).

## Addendum 1: results (2026-12-22)

One run with all rows (33.5 s), then the test split as below and run again.

| Id | Limit | Measured | Met |
|---|---|---|---|
| V1 to V4 | 5e-4 | 1.2e-5, 2.06e-4, 1.07e-4, 2.7e-5 | yes |
| V5 | 5e-4 | **5.105e-4** (22.0344895 against 22.035) | **no** |
| V6 to V8 | 5e-4 | 3.09e-4 (5.54e-4 in ADR 1119), 8.0e-6, 3.17e-4 | yes |
| P1 to P8 | 5e-5 | 1.8e-6 to 2.52e-5 | yes |
| B1 to B8 | 5e-5 | 1.9e-6 to 3.2e-6 | yes |
| M1 | fails | V2 to V4 and V6 to V8 fail, by 0.09 to 6.2 (nothing changes at rest) | yes |
| Q | clean | rustfmt and clippy of `rcfd-fem` clean, `docs_site` passes after the correction below, `process_report.py --check` names only `docs/adr/index.md` (generated) | yes |

**Cause of the miss: the last printed digit of the table.** Row V5 is the beam at rest. Its value by D3 is 22.0344916, `lambda` = 0.220344916, which rounds to 0.22034 at five decimals; the table prints
0.22035. The Bernoulli-Euler value itself is 5.084e-4 from the table, so a solver without any error misses this band. The solid is 2.1e-6 from it. In ADR 1119 the row was met because the error
of the longer elements happened to go towards the table. Rounding twice (0.220345, then 0.22035) would give the printed digit; that is a guess.

I could have seen this before the run: D3 lists 22.03449156 and the table was in the repository, but the two were not compared.

**Correction in the registration.** The file name in its link to ADR 1119 was wrong and is corrected (found by `docs_site`); no other character above this addendum is changed.

**The test.** V5 is an ignored record of the known miss, as V6 is in the test of ADR 1119; the other 23 rows run. No existing test was edited.

Size (agent), actual: partial; 0; 0; 0; about 45000

**Decision by the rule: F-1204 partial, F-875 partial.** V5 missed. The band was not widened.

## For the lead

**A question for the maintainer.** The acceptance of F-1204 cannot be met by a correct solver. Either (a, recommended) it is amended so that a row also counts as met when the solid is within 5e-5 of the exact
beam value and that value is within one unit of the table's fifth decimal (1e-3 in `sigma lambda`): all eight rows then hold on the numbers above; or (b) it stays, and the item with it. With (a) the
gap of F-971 (mode 2 at nu = 2) also closes but for the run of its fetch script, and the milestone can name the reference.

**Text for `docs/milestones.json`, `fan-structure`, if (a) is taken.** Add `F-971` to `headline`, `crates/rcfd-fem/tests/si_rotating_beam_fixed_aspect_f1204.rs` to `cases`, and begin `reference` with:

> a published benchmark solution, not a measurement: the in-plane frequencies of a rotating cantilever, J. R. Banerjee and D. Kennedy, J. Sound Vib. 333 (2014) 7299-7312, Table 1 Case B, recorded in docs/reference-data.md, section "F-971 A rotating cantilever: Banerjee and Kennedy (2014), Table 1 (ADR 1119)", and compared at rest and at three speeds in ADR 1337;

and go on with the present text.

> ADR 1337, 2026-12-22, partial: the comparison of ADR 1119 with elements of one length over thickness (0.36) at every slenderness: remainder of the extrapolation at most 2.5e-5, seven of eight rows within 5e-4, among them mode 2 at nu = 2 (3.1e-4, missed in ADR 1119). Mode 2 at rest missed, 5.105e-4: the exact Bernoulli-Euler value is itself 5.084e-4 from the printed 0.22035. The solid is within 3.2e-6 of independent Rayleigh-Ritz values in all eight rows.

> ADR 1337, 2026-12-22, partial: F-1204 met seven of eight comparisons with the published rotating cantilever (Banerjee and Kennedy 2014); the eighth misses by the last printed digit of the table. The milestone text that names this reference is ready in the ADR; it waits for the maintainer's answer on the acceptance of F-1204.
