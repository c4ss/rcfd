# ADR 1614: F-1486 registration: why omega runs away on a coarse sliding ring with the default upwind scheme

Status: **REGISTERED 2026-12-27, written before any code of F-1486 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1486-omega-ring.md` ([the brief](briefs/f1486-omega-ring.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 0; 160000

## The acceptance

> Every limit not stated here is registered in the ADR before the run. Measured in the checks of pull request 1443: in the SST cases of `crates/rcfd-api/tests/f1452/mod.rs` (ring and 60 degree sector, 4 cells across each side, dt 0.1553, `wall_omega = "automatic"`, `turbulence.convection` at its default `upwind`) omega reaches 1.5e7 to 1.4e9 at steps 3 to 11, where the start, the walls and the speed explain 2.1e3 to 3.2e3. The cells named lie inside the outer ring, at radius 1.68 to 1.93, between the interface at 1.5 and the wall at 2.0. ADR 1415 found such a runaway with schemes without a limiter only and recommends `upwind`. The first cell and the first source term that leave their range are named. The cause is then decided between three by controls that each remove only one: (a) the mesh or the step is too coarse: it goes away on finer meshes or with smaller steps; (b) the treatment of the wall or of the sliding interface: it goes away on the same mesh with another `wall_omega`, or without the interface or the motion; (c) a fault in the equations or in their discretisation, such as the cross-diffusion term in a cell at the floor of omega: it stays in both. For (a) or (b) the message of the runaway or the set-up names the limit found; for (c) the fault is repaired, or the repair is proposed if it moves a default. If `upwind` is no safe advice, the texts that recommend it (the runaway message and SV309) say so. No default changes and no recorded baseline moves without the maintainer.

## What was read

`sst.rs` and `sst/moving.rs` (the sweep of k and omega), `turbulence_range.rs` (the watch), the cases in `f1452/mod.rs`, [ADR 1415](1415-f1340-registration-a-runaway-of-the-turbulence-quantities-is-reported.md), "Amendment 1", [ADR 1534](1534-f1340-registration-a-runaway-is-said-wherever-the-end-is-read.md), and the messages of the checks of pull request 1443. Everything below is derived from the code; no other source is used.

## By hand

**The wall is not the size.** Half a cell is 0.0625, so the wall face holds `60 nu / (beta_1 y^2) = 2.05e3`. That is what the watch calls explained. A cell reaches 1e7 only through a source.

**The sources of omega in one sweep** are: the time term, convection and diffusion (upwind without a gradient: both only average, they cannot leave the range of the neighbours), the destruction `beta omega^2` (implicit), the production `gamma P / nu_t`, and the cross diffusion `D = (1 - F1) 2 sigma_w2 / omega  grad k . grad omega`. Two of them can be large.

**H1, the cross diffusion.** If `D < 0` the code puts `|D| / omega = 2 sigma_w2 |grad k . grad omega| / omega^2` on the diagonal. One cell from the wall, `grad omega` is up to `2e3 / 0.125 = 1.6e4`; with `grad k = 1` and `omega = 5` the coefficient is about 1e3 per second, times `dt` about 170. So one sweep can divide omega by more than a hundred, with any convection scheme. No undershoot of a face value is needed: this is another way to the low omega of ADR 1415. If `grad k` then turns, `D > 0` is explicit and divided by the low omega: with `grad k = 4` and `omega = 1e-3` the gain in one step is `dt * 1.1e5 / 1e-3 = 1.7e7`, the size seen. So omega need not be at the floor of 1e-10; 1e-3 is enough.

**H2, the production in a wall cell.** With `wall_omega = "automatic"` a wall cell takes `P` from the law of the wall and still divides by its own `nu_t`. With the limit `P <= 10 beta* k omega` and `nu_t = k / omega` the source is at most `0.9 gamma omega^2`, against a destruction of `0.075 omega^2`: when `k` is small, omega can grow by a factor of up to about 6.7 in each sweep. This acts in the cells at the wall only (radius 1.94), and three of the four cells named lie at 1.68 to 1.81. It would show as a steady growth over several sweeps, H1 as one jump.

I expect H1, and expect neither the wall treatment nor the interface to be needed for it.

## Design: one control run

A throwaway branch, not merged. The sweep of omega writes, for every cell and sweep, omega, k, `F1`, `nu_t`, `S`, both gradients and each term of the balance; environment variables remove one term each. Nothing in this pull request but the documents until that run has been read.

**Bases**: ring and sector of `f1452/mod.rs` with SST, `pimple` and `piso`, implicit Euler: four cases, to the end time `20 x 0.1553 = 3.106`. `Q` is the reference of the watch: the largest of the start, the prescribed wall value and `U / y`.

**The range of omega in a cell** is 0.05 to `2 Q`. Below: a hundredth of the start; the destruction alone takes 5 to 2.2 in that time. Above: what the start, the walls and the speed explain, twice.

**A run "runs away"** when omega is above `1e3 Q` (the limit of the watch) and **"is cured"** when it stays at or below `2 Q` in every sweep. Between the two it is "reduced", which is neither.

| Id | Removes only | How |
| --- | --- | --- |
| A1 | the length of the step | `dt` / 2, / 4, / 8, / 16, same end time |
| A2 | the size of the cells | all cell counts x 2, x 4, and x 8 (sector only), same `dt` |
| A3 | both, at the same Courant number | x 2 and / 2, x 4 and / 4 |
| B1 | the wall treatment | `wall_omega = "low_re"` |
| B2 | the motion of the mesh | no `[mesh.sliding]`, the inner wall a `moving_wall` at the same rate; the interface stays |
| B3 | the interface as well | `annulus_3d` and `annulus_3d_sector` with 8 cells across, the inner wall as in B2 |
| B4 | the wall for the turbulence model | `turbulence = "zero_gradient"` on both walls |
| C1 | the cross diffusion, both signs | switch; `F1` keeps its own |
| C2 | its negative part, which lowers omega | switch |
| C3 | its positive part, which raises omega | switch |
| C4 | the division by `nu_t` in a wall cell | switch: `gamma S^2` there |
| O | the lag between the sweeps | `n_outer = 10` (`pimple` only) |

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P0 | the case | the four bases | each runs away; the watch names the cell and step of the same run | acceptance | 1e7 to 1e9 at steps 3 to 11 | 10 | code verification |
| P1 | the first cell | in each base the first sweep in which a cell is above `2 Q`, and the first in which one is below 0.05: cell, place, sweep, lowest omega; does it reach the floor of 1e-10? | named | acceptance | low first, between 1e-10 and 1e-2 | none (named) | code verification |
| P2 | the first source | the terms of the balance of that cell in that sweep: the largest one is the source named; the terms add up to zero | sum at most 1e-6 of the largest term | acceptance | cross diffusion; 1e-9 | 1e3 | code verification |
| P3 | H1 | in each base, the omega at which the source of P2 was formed | below 0.05 | by hand | 1e-3 | 50 | code verification |
| PA | cause a | A1, A2, A3 on the four bases | (a) holds if, in one of the rows, a level and every finer one are cured in all bases | acceptance | not cured at every level | - | solution verification |
| PB | cause b | B1 to B4 on the four bases | (b) holds if one of B1 to B3 is cured in all bases | acceptance | B1 to B3 run away; B4 cured, since no steep fall of omega is left | - | code verification |
| PC | cause c | C1 to C4 on the four bases | (c) holds if one of C1 to C4 is cured in all bases and neither (a) nor (b) holds by A1 to A3 or B1 to B3 | acceptance | C1, C2 and C3 cured; C4 not | - | code verification |
| PO | the lag | O | reported | by hand | none | none (reported) | code verification |
| PQ | the documents | `process_report.py --check`, doc links | clean | rules 7, 9 | clean | exact | code verification |

B4 takes away the wall value that makes omega steep, so a cure by B4 alone shows where the gradient comes from and not that the wall treatment is wrong. It is recorded and does not decide for (b) by itself.

If the bases disagree, no cause is claimed for all of them; each is named by itself. If several of (a), (b), (c) hold, all are said, and the one that acts first (P1, P2) is called the start.

### Negative controls

C4 and B1 are the controls that should fail under H1. If C4 cures and C1 does not, H2 is the cause and H1 is withdrawn.

## What follows from the result

- (a) or (b): an amendment registers the text of the runaway message, with the limit found, and its test and mutation, before that code.
- (c): the repair is written as a proposal in an addendum, with its size on these cases, and not built. The shipped fan cases use the same model.
- In both: if `upwind` runs away in P0, "use upwind" is no safe advice. An amendment registers the new sentences of the message and of `SV309`. Existing tests that hold the old sentences are named to the lead and not edited.

## Decision rule

**done** when P0 to P3 are met, one cause is decided by PA to PC, and the texts say what was found. **partial** when the cause is (c) and its repair waits for the maintainer, or when a row is missed. **todo** when no cause can be named.

## Not covered

Other models; steady runs; a new default; the accuracy of k and omega on a mesh this coarse.

## Open questions for the maintainer

None yet.
