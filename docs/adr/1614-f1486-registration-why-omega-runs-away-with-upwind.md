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

- With a scheme without a limiter the advice stays word for word, and gets: `; ADR 1614: "upwind" is no guarantee, omega of k_omega_sst ran away with it too`.
- With any other scheme, when omega ran away in a transient `k_omega_sst` run with `wall_omega = "automatic"`, there was no advice. New: `; ADR 1614: k_omega_sst with turbulence.wall_omega = "automatic" can do this with any turbulence.convection, from the cells at the wall; in a sliding ring with 4 cells across each side a quarter of the time step, or wall_omega = "low_re", kept omega in its range`.
- Every other run keeps its message, byte for byte.

**D2, SV309** gets at its end: `. ADR 1614: "upwind" is no guarantee either, with bdf2 omega ran away in a sliding ring with it`. When it is given and its fix stay.

**D3**, the same in `docs/case-schema.md` (SV309) and `docs/dynamic-mesh.md`.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| M1 | the message names the limit | the sector, `piso`, `bdf2`, on the default mesh: the runaway names omega, step 9, cell 50, and has the sentence of D1 | exact | run 52086548079 | as stated | exact | code verification |
| M2 | the advice is true | M1 with a quarter of the step, and with `low_re`, each to 3.106: no runaway | none | run 52086548079 | none | exact | code verification |
| M3 | nothing else is advised | the function of D1: steady run, other model, `low_re`, k instead of omega: no sentence; `linear_upwind`: the old advice and the new half sentence | exact | D1 | as stated | exact | code verification |
| M4 | SV309 | has the sentence of D2, for each of the four schemes | exact | D2 | as stated | exact | code verification |
| M5 | nothing old breaks | `turbulence_range_f1340`, `turbulence_runaway_said_f1340`, `turbulence_runaway_stop_f1349` of `rcfd-api`, `runaway_said_f1340` of `rcfd-cli` and `rcfd-mcp`, `sliding_restart_f1452`, `docs_site`, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

Mutation, committed beside the test: the sentence of D1 is not given for a limited scheme: M1 must fail.

## Addendum 1 (2026-12-27): results of the two control runs

Runs 52084286516 (Euler, 3 min 16 s) and 52086548079 (`bdf2`, 4 min 49 s), Linux; 8 minutes of the 3 hours. The instrumented code is on no branch that will be merged.

### The cause

**The production of omega in a wall cell, divided by an eddy viscosity that has vanished** (H2). H1, my expectation, is withdrawn: C4 cures and C1 does not, which is the condition set down above.

| | ring, `pimple` | ring, `piso` | sector, `pimple` | sector, `piso` |
| --- | --- | --- | --- | --- |
| P0 largest omega over `Q` | 8.7e9 | **2.29, no runaway** | 1.7e5 | 5.1e5 |
| the watch | 1.355e9, step 5, cell 350 | none | 7.270e7, step 11, cell 53 | 2.663e8, step 9, cell 50 |
| P1 first cell above `2 Q` | 275 at (-1.926, -0.152) | 315 at (0.152, -1.926) | 47 at (1.674, 0.966) | 43 at (1.799, 0.706) |
| its step, sweep | 3, 5 | 5, 5 | 3, 5 | 6, 6 |
| omega before, after | 997, 5923 | 828, 4812 | 995, 5911 | 890, 5175 |
| k in it | 1e-12 | 1e-12 | 1e-12 | 1e-12 |
| P2 largest term: production | 4.96e5 | 3.43e5 | 4.95e5 | 3.96e5 |
| P2 sum over that term | 4e-8 | 6e-8 | 5e-11 | 8e-8 |
| cross diffusion there | -1.2e-2 | -9e-7 | -2.8e-3 | -6.5e-5 |
| first omega at the floor, step | 5 | 7 | 8 | 8 |

The value, step and cell of the watch are those of the messages in the checks of pull request 1443.

**Every first cell is a wall cell of the outer wall (radius 1.93), and what leaves its range first is k, not omega**: k is at its lower limit of 1e-12 one sweep before omega starts to grow. Then `P = 10 beta* k omega` and `nu_t = k / omega`, k cancels, and the source is `0.9 gamma omega^2 = 0.5 omega^2`: 4.96e5 for omega = 997, as measured. The strain in that cell is 0.45, so the source of the published equation is at most `gamma S^2 = 0.11`. Omega grows by 4.5 to 6 per sweep.

**Why the cells named in the messages lie elsewhere.** The next cells get their omega from the wall cell. When k there recovers, omega falls so fast that the old levels of `bdf2` go negative and it is clipped to 1e-10; then the cross diffusion, divided by that, makes the 1e8 to 1e9 of the message. That is the mechanism of ADR 1415, here as the last link. Without the cross diffusion (C1, C3) the run stays between 2 and 700 `Q`: no longer a runaway, and still wrong.

**What takes k to its limit may be the old levels of `bdf2`.** The arithmetic fits: in the ring with `pimple` `2 k_1 - k_0 / 2 = 2 x 1.61e-3 - 0.5 x 1e-2 = -1.8e-3`, in the ring with `piso` `2 x 9.88e-4 - 0.5 x 4.40e-3 = -2.2e-4`, each in the step after which k is at 1e-12. With Euler all four stay in range. No control changed the old levels of k alone (N2 does it for omega), so this is arithmetic and not proven.

### The rows

"yes" is cured, "no" runs away, "red." is reduced. The ring with `piso` has no runaway and does not count.

| Row | ring, `pimple` | ring, `piso` (not counted) | sector, `pimple` | sector, `piso` |
| --- | --- | --- | --- | --- |
| A1 `dt` / 2 | yes | yes | **no** | yes |
| A1 `dt` / 4, / 8, / 16 | yes | yes | yes | yes |
| A2 x 2, x 4 (x 8 sector) | no | no | no | no |
| A3 x 2 and / 2, x 4 and / 4 | no | no | no | no |
| B1 `low_re` | yes | yes | yes | yes |
| B2 no motion, B3 no interface (`pimple`) | yes (1.66; 0.62) | - | no | - |
| B2, B3 with `n_outer = 1` | - | red. | - | red. |
| B4 outer wall off | yes | yes | yes | yes |
| B4i inner wall off | no | red. | no | no |
| C1, C3 cross diffusion | red. | red. | red. | red. |
| C2 its negative part | no | red. | no | no |
| **C4 wall production `gamma S^2`** | **yes** | **yes** | **yes** | **yes** |
| N1 destruction linear | red. (20) | yes | red. (304) | yes |
| N2 old levels of omega | red. | red. | red. | red. |
| N3 `bdf2_bounded` | refused with `[mesh.sliding]` | refused | refused | refused |
| N4 tight linear solve | no | red. | no | no |
| O ten outer iterations | no | - | no | - |
| T Euler (first run) | yes | yes | yes | yes |

### The rule, applied as registered

- **P0 missed**: three of four bases run away. **P1 met**, **P2 met**. **P3 missed**: the source was formed at omega = 828 to 997, not below 0.05. That is H1 refuted.
- **PA: (a) holds, by A1 only.** A quarter of the step and every smaller one cure all counted bases. The limit found, `dt = 0.0388` on 4 cells across each side, is none in general: on finer meshes the same step, and a step refined with the mesh, run away in all bases. So "too coarse" is right for the step and wrong for the mesh.
- **PB: (b) holds, by B1.** The motion and the interface are not needed: the sector runs away without them.
- **PC: (c) does not hold by the letter**, as it asks that neither (a) nor (b) does, though C4 cures all. I leave the rule as it stands. **In substance the fault is one formula, inside the wall treatment**, and C4 changes nothing else.
- **What acts first** is that production, in all four bases; so (b) is the start, and a small step only keeps k off its limit. That `low_re` cures says no more than this alone would: it takes out the law of the wall altogether. C4 is what names the formula.

### What this does not explain

- **On finer meshes there may be a second way in.** In eight of the refined `bdf2` rows (all with x 4 or x 8 cells at the same step, the ring with `piso` also at x 2 and at x 4 with / 4) the first cell to leave its range is an inner one, and it leaves downwards. In the ring with `piso` and x 2, omega in cell 925 falls from 783 to 136, and the old levels may be what takes it below zero in the next step: `2 x 136 - 783 / 2 = -120`. That is arithmetic; no control was run on these meshes. C4 was not run on the finer `bdf2` meshes, so whether the proposal below is enough there is **open**.
- **The Euler row at x 8** is bounded with C4 or `low_re`, and with C1, C3, N4, one outer iteration or `dt` / 8; not with `dt` / 2, C2 or O. It needs several links at once. With C4 the lowest omega is still 5.8e-4, so the swing from sweep to sweep stays.

## Proposed repair, for the maintainer; not built

**Today**, in a wall cell with `y+` up to 5 (above that omega is prescribed), `wall_omega = "automatic"`:

`P_omega = gamma min(G, 10 beta* k omega) / nu_t`, with `G = u_tau^2 f_t S` and `S` from Spalding's law, but `nu_t` from the model's k and omega.

**Proposed**: `P_omega = gamma min( min(G, 10 beta* k omega) / nu_t , S^2 )`, in these cells only.

**Source.** NASA Turbulence Modeling Resource, page "Menter Shear Stress Transport Model", SST-2003 (<https://tmbwg.github.io/turbmodels/sst.html>): the production of omega is `gamma P / nu_t` with `P` limited to `10 beta* rho omega k` in both equations. There `P = nu_t S^2`, so `P_omega <= gamma S^2` always. The code keeps this bound in every cell but the wall cells, where `P` comes from another eddy viscosity than the one it is divided by. The bound is my conclusion from the page, not a sentence on it. The same page calls `gamma S^2` itself, as printed in the paper of 2003, a misprint for the limited form. So C4, which used `gamma S^2`, is a control and not the formula to build; the proposal is never larger than C4 in any sweep, but **it has not been run**.

**What else changes.** Wherever today's term is below the bound, no bit. Where it is above, omega in the wall cell gets smaller and the eddy viscosity larger. With omega there near `6 nu / (beta_1 y^2)` the new term is at most this share of the destruction:

| `y+` of the wall cell | 1 | 2 | 3 | 4 | 5 |
| --- | --- | --- | --- | --- | --- |
| `gamma S^2 / (beta_1 omega^2)` | 0.1 % | 1.9 % | 9 % | 30 % | 72 % |

Today's term can be 6.7 times the destruction at any `y+`. So the change is negligible near `y+` = 1, can matter from 3 to 5, and is none above 5 and with `low_re`. The fan cases use `automatic`; how many of their wall cells lie between 2 and 5 was not looked at.

**What would move if the default changed.** Any recorded number of a `k_omega_sst` run with `automatic` and wall cells below `y+` 5. Tests that hold exact bits of such runs: `f286_default_bits.rs` (steady and transient SST) and possibly `f1191_linux_flow_results.rs`; `baseline_hashes.rs` runs no SST case by its list. 144 test files name the model; which of them move can only be measured.

**Recommendation: an opt-in key first**, for example `turbulence.wall_omega_production = "bounded"`, default today's form and left out of the case hash, checked on the bases, the finer `bdf2` meshes, the flat plate, the channel and one fan passage. The default is a second question, to be asked with those numbers.

## Decision

**partial**: the cause is named and the texts say it; P0 and P3 are missed, and the repair waits for the maintainer. Rows M1 to M5 of amendment 2 run in the hosted checks of the pull request; their result goes into addendum 2.

Size: the reading list of the brief, 123091 bytes; the logs and other files read were not counted.

## Open questions for the maintainer, after the runs

1. May the bounded production be built behind an opt-in key, as recommended? Until then a sliding `bdf2` run with SST on such a mesh ends in a runaway that the watch reports.

## For the lead: roadmap entries

> F-1486 partial, ADR 1614: omega runs away with `upwind` on the coarse sliding ring because its production in a wall cell is the production of the law of the wall divided by the cell's own eddy viscosity; when k falls to its limit of 1e-12 the source is `0.5 omega^2` and omega grows five times per sweep. Replacing that one term by `gamma S^2` keeps omega in range in all four bases; no motion and no interface are needed for it. A quarter of the step or `low_re` avoids it on that mesh, a finer mesh does not. The message of the runaway, SV309 and two pages say so. The repair is proposed and not built.

> New: the bounded production of omega in the wall cells of k-omega SST, opt-in (follow-up `sst-wall-omega-production-bounded`).

## Addendum 2 (2026-12-27): the texts

Run [52091664615](https://github.com/c4ss/rcfd/actions/runs/52091664615), Windows, eight test files on 47802b318: 44 tests, 0 failed.

| Id | Limit | Measured | Verdict |
| --- | --- | --- | --- |
| M1 | the sentence, omega, step 9, cell 50 | as stated | met |
| M2 | no runaway with a quarter of the step or `low_re` | none | met |
| M3 | nobody else gets the advice | as stated | met |
| M4 | the sentence of SV309, four schemes | as stated | met |
| M5 | the older test files and `docs_site`, unedited | 0 failed | met |

The planted fault runs in the checks of the pull request and had no result when this was written.

**Changed after that run, words only:** at the lead's request addendum 1 and the proposal say "may be" where the second way in and the part of the old levels of `bdf2` rest on arithmetic. No code, no test and no number changed.

The repair goes on as F-1488. The decision stays **partial**.
