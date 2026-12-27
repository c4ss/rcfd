# ADR 1619: F-1490 registration: omega and k do not fall below zero from the old levels of bdf2

Status: **REGISTERED 2026-12-27, written before any library code of F-1490 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1490-sst-bdf2-below-zero.md` ([the brief](briefs/f1490-sst-bdf2-below-zero.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): registered; 0; 0; 0; 142537

## The acceptance

The proposal `docs/roadmap/proposals/1616-F-1488.json`, follow-up `sst-bdf2-omega-below-zero`:

> (1) The cause: a control that changes only the old levels of bdf2 in the equation of omega, and one that does it in that of k, each on the eight rows: named by which omega stays at or above zero in every sweep. The known control N2 of ADR 1614 (no old level brings a cell below zero) is one of them. (2) The repair, opt-in, with a published source: a second-order time term for k and omega that falls back to implicit Euler in a cell where the old levels would give a negative right side; bdf2_bounded (ADR 0016), which [mesh.sliding] refuses today, is the first candidate. With it and the bounded wall production all sixteen refined rows and the four bases stay at or below 2 Q in every sweep to t = 3.106, and no cell goes below zero before it is clipped. (3) The order in time: on a smooth case without a cell in the fallback the observed order of k and omega is at least 1.8 over three steps, and the bits are those of bdf2. (4) How many cells fall back is reported per run. Restart gives the bits of the uninterrupted run, on a sliding and on a resting mesh. A planted fault is caught. Without the key every bit stays, and no recorded baseline moves. At most 4 job hours.

The lead adds: the cause before the repair; the smallest repair; if the cause needs a changed default or an existing test changed, stop and report.

## What was read

[ADR 1616](1616-f1488-registration-sst-wall-omega-production-bounded.md), addendum 1, and [ADR 1614](1614-f1486-registration-why-omega-runs-away-with-upwind.md), whose words are used here: a row, a base, `Q`, "cured", "reduced", "runs away", N2, N4. `KOmegaSst::update` and `begin_step` in `sst.rs`, `old_volumes` and `solve_paired` in `sst/moving.rs`, `add_ddt` and `bounded_theta` in `ddt.rs`.

## By hand

**Where a value below zero can come from.** With `upwind` and no gradient the matrix of k and that of omega have a positive diagonal and no positive entry beside it. Every source on the right side is at or above zero: production, the positive part of the cross diffusion, the wall value. The destruction and the negative cross diffusion are on the diagonal. So the exact solution is at or above zero unless the old levels are not. With equal steps they give `(2 q_1 - q_0 / 2) / dt`, which is below zero when `q` fell to less than a quarter in the last step. The mesh of these cases turns rigidly, so the terms of the changed volumes vanish. What is left is the error of the linear solve, whose tolerance is relative to the whole field.

So "omega falls below zero" has two possible causes only, the old levels of omega itself and the linear solve. Old levels of k cannot do it in the same sweep. **"The run runs away" is another question.** k at its limit of 1e-12, or an omega that is small and positive, can still start one, and there the old levels of k may count.

**A first candidate that does not hold by this argument.** `bdf2_bounded` takes the weight of `bdf2` from the ratio of the last two slopes, cut to 0 and 1. For omega = 900, 783, 136 the ratio is 5.5, the weight 1, and the sum is `2 x 136 - 783 / 2 = -120`. It falls back when a fall begins and not when it gets steeper. ADR 0016 calls it project-defined, without a published source.

**What is expected.** Omega: no value below zero with F on omega alone, but for the error of the linear solve. The run: cured in most of the eight rows with F on omega, in all with F on both.

## Design: one control run

A throwaway branch, not merged. Cases, switches and prints are those of ADR 1616, with `turbulence.wall_omega_production = "bounded"` in every row unless it says "without". New is a switch on the time term of each of the two equations, and nothing else of the step:

| Id | What it does in a cell |
| --- | --- |
| F | implicit Euler where the old levels sum below zero, `bdf2` elsewhere |
| E | implicit Euler everywhere |
| C | the sum of the old levels is cut at zero, the diagonal stays (N2 of ADR 1614) |
| B | `bdf2_bounded` |

`wF` is F on omega, `kF` on k. N4 solves both equations to 1e-12. T is the whole run, flow too, with `euler`.

| Rows | Controls |
| --- | --- |
| the eight rows of ADR 1616 that are not cured | none, `wF`, `kF`, `wF kF`, `wC`, `kC`, `wE`, `kE`, `wE kE`, `wB kB`, N4, T, `wF kF` N4, `wF` N4 |
| the eight refined rows that are cured, and the four bases | none, `wF`, `kF`, `wF kF`, `wF kF` N4, `wF` N4 |
| the four bases without the bounded production | `wF`, `wF kF` |

Each sweep prints the largest omega over `Q`, the lowest value of k and omega before the cut, its cell and old levels, and in how many cells the control acts.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A0 | the rows | the eight rows without a control | the verdicts of ADR 1616, addendum 1 | ADR 1616 | the same | exact | code verification |
| A1 | the cause of the value below zero | `wF` and `kF` on the eight rows, both also with N4 | named "old levels of omega" if with `wF` N4 no omega is below zero in any sweep of the eight rows, and with `kF` one is in each | acceptance, by hand | so | none (named) | code verification |
| A2 | the linear solve | `wF` against `wF` N4: sweeps with an omega below zero | reported | by hand | a few without N4, none with it | none (reported) | code verification |
| A3 | the cause of the runaway | which of `wF`, `kF`, `wF kF` keeps all eight rows at or below 2 `Q` in every sweep | named | acceptance | `wF kF` | none (named) | code verification |
| A4 | the candidate `bdf2_bounded` | `wB kB` on the eight rows | reported: cured or not, below zero or not | acceptance | omega below zero in at least one row | none (reported) | code verification |
| A5 | nothing gets worse | the twelve other rows with `wF` and `wF kF` | at or below 2 `Q` | acceptance | cured | - | code verification |
| P1 | the repair, all rows | the sixteen refined rows and the four bases with the key and the bounded production | at most 2 `Q` in every sweep to t = 3.106 | acceptance | below 1 | 2 | code verification |
| P2 | the repair, the sign | P1: lowest k and omega before the cut | at or above 0 in every sweep | acceptance | above 0 | exact | code verification |
| P3 | the order in time | a smooth transient case, k and omega, three steps each half the one before, no cell in the fallback | order at least 1.8 at the finest pair; the bits of `bdf2` | acceptance | 2.0 | 0.2 | solution verification |
| P4 | the count | cells in the fallback per run | reported | acceptance | below 5 % of the cell solves | none (reported) | code verification |
| P5 | restart | stopped, saved and continued, on a sliding and on a resting mesh, with a cell in the fallback after the stop | the bits of the uninterrupted run | acceptance | equal | exact | code verification |
| P6 | the default | key left out and key at its default: bits, case hash, written case; `f286_default_bits`, `f1191_linux_flow_results`, `case_hashes_w48u`, `baseline_hashes`, `sliding_restart_f1452`, unedited | equal; pass | acceptance | equal | exact | unchanged default output |
| P7 | refusals | the key where nothing reads it | refused, and the message names the key | rule 3 | - | exact | code verification |
| P8 | a planted fault | the fallback taken out | a new test fails | acceptance | fails | - | code verification |

## How the repair is chosen, fixed before the run

1. If `wF` meets A3 and A5, the repair is F on omega alone. If only `wF kF` does, it is F on both. The acceptance speaks of both, so in the first case the ADR says that k was not needed and why.
2. If neither does, and `wE kE` or T does, F is the wrong threshold. The next control is registered in an amendment before it runs. Nothing is built.
3. If not even T cures a row, the time term is not the cause of that row's runaway. It is named by its first cell and term, and nothing is built for it.
4. If omega is below zero with `wF` N4, the argument above is wrong. That is said first and the cause is searched again.
5. If P2 fails only by the error of the linear solve, that is a miss of P2 with its size. The limit does not move.

An amendment registers the key, its name, its source and the exact cases of P3 and P5 before the library code. The default stays: a change of it, or of an existing test, is reported and not made.

## Decision rule

**done** when A0 to A5 are answered and P1 to P8 are met. **partial** when P1, P2 or P3 is missed, or a row of A3 stays without a repair. **todo** when no cause is named.

## Not covered

Steady runs; schemes of k and omega with a gradient, whose correction can bring a value below zero by itself; other models; the time term of the flow; a new default.

## Open questions for the maintainer

None yet.
