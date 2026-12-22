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
comparisons within the band." [ADR 1119](1119-f971-registration-rotating-modes-against-published-values.md) used 160 elements along the beam at every slenderness and missed one of eight (V6, 5.54e-4).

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
