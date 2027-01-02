# ADR 1914: F-1858 registration: a steady run that swings stops on its mean, and wall values have means too

Status: **REGISTERED 2027-01-02, written before any code of F-1858 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: c608ab420 of the main branch.

Size (agent): done; 0; 0; 0; 110000

## What happens today

A large steady run of a user swings with a period of some hundred iterations and does not settle. Its single values move by several per cent, the means of two neighbouring periods agree far better. Every condition of `[convergence]` looks at single values, so the run goes on to `solver.max_iterations`. [ADR 1703](1703-f1622-registration-means-over-the-iterations-of-a-steady-run.md) gives means of reports and cell fields and names two gaps: a stop on such a mean, and, here added, the values at walls. What ADR 1703 D2 says of these means holds here: they are means over the states of a solver, no time average.

## Design, part 1: `type = "mean_change"`

`[convergence.<name>]` takes the type `mean_change` with the present keys `monitor`, `window` (N), `tolerance` and `relative`. It compares the means of three neighbouring windows of L samples, m1, m2, m3, the last one being m3.

- **D1, whole cycles.** If N is no multiple of the period, two means differ for that reason alone: with a sine of amplitude A by up to 2 A sin^2(pi N/P) P / (pi N). So the period P is looked for in the last 2 N samples by the rule of ADR 1703 D3. Where there is one, L = k P with k = floor(N / P). Otherwise L = N. The user has to choose N as long as the longest swing or longer; nothing shorter can tell a swing from a drift.
- **D2, no stop by chance.** Without a period found, the difference of two means can go through zero in passing. Then the test of D3 must hold for the last sample and for each of the N - 1 before it. So the condition needs 3 L samples with a period, and 4 N without.
- **D3, a slow drift.** With d1 = m2 - m1 and d2 = m3 - m2 the condition is

  max( |d1|, g |d2| ) <= tolerance, g = max(1, r / (1 - r)), r = min(|d2| / |d1|, 0.9) if d1 and d2 have the same sign, else 0.

  For a value that comes to its end like exp(-i / tau), r = exp(-L / tau), and |d2| r / (1 - r) is exactly the way that m3 still has to go. So the tolerance bounds the distance to the end, not the last change. For a steady drift r is 1 and has no end; the bound 0.9 makes g = 9, so it stops only where the drift over a window is below a ninth of the tolerance. That is the slowest drift that the condition takes for none.
- **D4, relative.** `relative = true` divides by |m3|. For a value whose mean is near zero use an absolute tolerance.
- **D5, no number.** A value that is not finite in the samples used, or a missing one, never stops a run.
- **D6, cost.** The test is made at every sample whose number is a multiple of max(1, floor(N / 50)). A stop is at most 2 % of a window late.
- **D7, the reason** of the stop gives the mean, L, the period and the change, so a reader sees what was compared. `[iteration_means]` with `last = N` writes the means themselves.

The period search moves from `rcfd-api` to `rcfd-post` unchanged and keeps its old name there.

## Design, part 2: `iteration_means.walls`

- **D8.** `walls` is a list of wall values, each written by patch today: `wall_shear`, and `wall_heat_flux` and `film_coefficient` of F-1796 (ADR 1852) once that is on the main branch. Each is averaged over the iterations from `from` on, face by face, on the patches of `postprocessing.wall_patches` (empty = every wall), and stands in `wall_<patch>.vtp` as `<name>_iteration_mean`, whether or not `postprocessing.derived` asks for the last state. A shear is averaged as a vector. A film coefficient is averaged as such; it is not the mean flux over a mean difference of temperature.
- **D9, refusals**, at the key: `walls` without `from`; an unknown name; a value that the run cannot give, with the words that `postprocessing.derived` has for it. Restart as in ADR 1703 D5.

Without the new type and the new key nothing changes: no file, no name, no bit.

## Checks

The series of part 1 are y(i) = 1 + 0.05 sin(2 pi i / P + 0.4) + the addition named, relative, tolerance 2e-3, P = 160 unless named.

| Row | Check | Limit | Source of the limit | Estimate | Kind |
| --- | --- | --- | --- | --- | --- |
| S1 | N = 160, 200, 320 with P = 160, and N = 200 with P = 163.4, 57.5 and 20.5: stops; the mean in the reason against 1 | stops at the first test that has 3 L samples; mean within the tolerance | D1, D2 | 480, 480, 960 samples; mean off by at most 5e-4 | code verification |
| S2 | N = 40, 80, 100, 150, shorter than the period, 2000 samples: no stop | none | D2 | none | negative control |
| S3 | a drift of half the tolerance per window, N = 320, 2600 samples: no stop; of a twentieth: stops | as said | D3: 9 / 2 and 9 / 20 of the tolerance | 4.5 and 0.45 | negative control |
| S4 | the addition 0.1 exp(-i / tau), tau = 1000 and 2000, N = 320: distance of the mean from 1 at the stop, over the tolerance | at most 1.1 | D3: 1, and 2 % of a window for the sampling | 1.00 | code verification |
| S5 | a NaN, and an infinite value, 10 samples before a stop is due: no stop while it is among the samples used, a stop after them | as said | D5 | as said | code verification |
| S6 | numbers without relation in +-0.05, N = 200, tolerance 1e-2: the mean at the stop | within the tolerance | D3; the mean of 200 such numbers is off by 2e-3 | 1.2e-3 | code verification |
| S7 | a constant; 3 N samples without a period; an empty series | stops at 4 N; no stop; no stop | D2 | as said | code verification |
| R1 | a small steady run with a report: the run stops on the condition, `converged`, with its name in the reason; the same series through the function gives the same iteration | equal | wiring | equal | code verification |
| R2 | the same run without the condition up to that iteration: velocity, pressure, monitors | equal bits | no result changes | equal | unchanged default output |
| W1 | a cavity with `walls = ["wall_shear"]`, `from` = 11: the array in `wall_<patch>.vtp` against sums made by the test after each iteration | relative 1e-12 | rounding, [tolerances.md](../process/tolerances.md) | 1e-15 | code verification |
| W2 | the same for the two values of the heat | relative 1e-12 | as W1 | 1e-15 | code verification |
| W3 | the same run with and without `walls`: fields, monitors, `solution.vtu`; without it no new name in a file | equal bits | no result changes | equal | unchanged default output |
| W4 | the refusals of D9 | an error at the key, each | D9 | as said | code verification |
| M1 | planted fault: g = 1; S3 or S4 falls | caught | rule of the mutations | caught | negative control |

The estimates come from a script outside the repository that computes D1 to D3 with the series of the table. It was run before this registration; the limits follow from the design and not from it.

**Decision rule.** Done if all rows hold. W2 needs F-1796 on the main branch; without it the item is partial and W2 stays open.

## Not covered

- A stop on the mean of a field.
- Swings of several periods without a common one: then D2 applies, with N as long as the longest.
- Runs in time: the condition takes their samples step by step, with the same weight for each step.

## For the lead: roadmap entry

F-1858, "A steady run that swings can stop on its mean, and wall values have means": new.
