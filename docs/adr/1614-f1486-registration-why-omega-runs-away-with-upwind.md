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

## Amendment 1 (2026-12-27, after the first control run, before the second): the bases were not the cases that ran away

Run 52084286516, 3 minutes 16 seconds, 72 rows. No limit moves. What it showed:

- **P0 is missed, by my set-up.** All four bases stayed in their range (largest omega 0.16 and 0.19 `Q`, lowest 3.5 to 6.3). I took implicit Euler from the text of the case. The red tests of pull request 1443 use `bdf2`: the named pair, the options, the resting walls and the command line all do, and the two of R1 run Euler and `bdf2` in turn. So P1 to P3 name nothing for these bases, and the 59 other rows without a runaway, though valid as runs, decide nothing about the cause.
- **Euler against `bdf2` is itself a control** on the same mesh and step, if the `bdf2` bases run away. It is row T below, and its Euler side is taken from this run.
- **Eight rows did not start**, the case being refused, and are void: B4 on all four bases, since k-omega SST needs at least one wall patch, and B2 and B3 with `piso`, which the model takes only on a sliding mesh. The summary of the run printed "cured" for them; that is wrong, no step was made.
- **One Euler row ran away**: the sector with `pimple` and all cell counts x 8, 8.4e11 at step 6. The same with `piso` did not. So a finer mesh at the same step can start it, against cause (a).

**What that row shows, term by term.** In cell 681 omega swings from sweep to sweep: 803, 1.3, 663, 0.52, 730, 0.15, 790. In the first sweep of a step the destruction `beta omega_old omega` is formed with a low omega and is nearly absent, so the neighbours fill the cell; in the second it is formed with the high value and empties it. Then, at sweep 8, the solve returns -5.8e-4: the terms do not add up to zero there but leave 6.9, more than any single term, which is the residual of the linear solver. The clip makes it 1e-10, and in the next sweep the cross diffusion, divided by that, is 7.8e7. The last link is H1, the way into the low omega is not the negative cross diffusion I expected (it is 1e-5 to 1e-3 there).

Two more ways to a low omega follow, and one from `bdf2`:

- **H3, the lagged destruction.** The gain from sweep to sweep is `-beta omega / (1/dt + a + beta omega)`, `a` from transport. It nears -1 when `beta omega dt` is large: 24 at the wall value of the coarse mesh, 1500 at x 8. Taking the destruction linear about the last value, `2 beta w0 w - beta w0^2`, has the same solution without the swing.
- **H4, the old levels of `bdf2`.** They enter as `2 w_n - w_(n-1) / 2`, which is negative when omega falls to less than a quarter in one step. Upwind does not protect against that.
- **H5, the tolerance of the linear solver**, which is relative to the whole field, where the wall is 1e4 times the low cells.

### Bases and rows of the second run

Bases: ring and sector, `pimple` and `piso`, with **`bdf2`**; everything else as registered. All rows A1 to C4 and O run on them. Changed set-ups, each forced by a refusal:

| Id | Now |
| --- | --- |
| B2, B3 | with `pimple`, and with `pimple` and `n_outer = 1` in place of `piso`; the comparison for the latter is the sliding base with `n_outer = 1` (row "one") |
| B4 | the outer wall `zero_gradient` for the turbulence model, the inner one kept; B4i the reverse |

New rows, one change each:

| Id | Removes only | How |
| --- | --- | --- |
| T | the second-order time scheme | `euler`, from the first run |
| N1 | the lag of the destruction of omega | switch: linear about the last value |
| N2 | a negative sum of the old levels in the omega equation | switch: not below zero |
| N3 | the same by the existing key | `time_scheme = "bdf2_bounded"` |
| N4 | the error of the linear solve | relative tolerance 1e-12 for k and omega |
| E8 | - | the Euler sector with `pimple` and x 8, by itself and with each of `dt` / 2 and / 8, "one", O, B1, B2, B3, C1 to C4, N1, N4 |

### How they are read

- P0 to P3 apply to the `bdf2` bases as registered. The residual of the solve is printed as a term of its own; if it is larger than P2 allows, P2 is missed and the residual is named.
- A base that does not run away has nothing to cure: it is a miss of P0 and does not count in PA to PC. This is an addition to the decision rule, made after the first run and before the second.
- T, N1, N2, N3 and N4 test the discretisation, so they count for (c) in PC beside C1 to C4. This too is an addition.
- E8 is a second runaway. Its cause is read from its own rows and not mixed with that of the bases.

## Amendment 2 (2026-12-27, after the second control run, before any library code): the texts

Run 52086548079 is read in full in addendum 1. What it decides for the texts: three of the four bases run away with `upwind`, so "use upwind" alone is no safe advice; on those three, a quarter of the step and `wall_omega = "low_re"` each keep omega in its range. On finer meshes a quarter of the step did not (A3, x 4 and / 4), so the text names the mesh. Only texts change: no number of a run, no default, no stop.

**D1, the message of the runaway.**

- With a scheme without a limiter the advice stays word for word, and gets: `; "upwind" is no guarantee: omega of k_omega_sst ran away with it too (ADR 1614)`.
- With any other scheme, when omega ran away in a transient `k_omega_sst` run with `wall_omega = "automatic"`, there was no advice. New: `; k_omega_sst with turbulence.wall_omega = "automatic" can do this with any turbulence.convection, from the cells at the wall: in a sliding ring with 4 cells across each side a quarter of the time step, or wall_omega = "low_re", kept omega in its range (ADR 1614)`.
- Every other run keeps its message, byte for byte.

**D2, SV309** gets at its end: `. "upwind" is no guarantee either: with bdf2 omega ran away in a sliding ring with it (ADR 1614)`. When it is given and its fix stay.

**D3**, the same in `docs/case-schema.md` (SV309) and `docs/dynamic-mesh.md`.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| M1 | the message names the limit | the sector, `piso`, `bdf2`, on the default mesh: the runaway names omega, step 9, cell 50, and has the sentence of D1 | exact | run 52086548079 | as stated | exact | code verification |
| M2 | the advice is true | M1 with a quarter of the step, and with `low_re`, each to 3.106: no runaway | none | run 52086548079 | none | exact | code verification |
| M3 | nothing else is advised | the function of D1: steady run, other model, `low_re`, k instead of omega: no sentence; `linear_upwind`: the old advice and the new half sentence | exact | D1 | as stated | exact | code verification |
| M4 | SV309 | has the sentence of D2, for each of the four schemes | exact | D2 | as stated | exact | code verification |
| M5 | nothing old breaks | `turbulence_range_f1340`, `turbulence_runaway_said_f1340`, `turbulence_runaway_stop_f1349` of `rcfd-api`, `runaway_said_f1340` of `rcfd-cli` and `rcfd-mcp`, `sliding_restart_f1452`, `docs_site`, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

Mutation, committed beside the test: the sentence of D1 is not given for a limited scheme: M1 must fail.
