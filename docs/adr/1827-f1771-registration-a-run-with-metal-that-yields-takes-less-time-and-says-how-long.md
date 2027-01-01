# ADR 1827: F-1771 registration: a run with metal that yields takes less time, and its check says how long

- Status: measurement recorded 2027-01-01, before code. The rows for the repair come as amendments, each before its code
- Item: F-1771, from a user's wish: the check told a range of sixteen times for a case with `[yielding]`, and the run takes far longer than the same part without it
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1771-condense-with-yielding`, on solid trial 17

Size (agent): medium, in two steps: the estimate first, the solve second

Brief: [docs/adr/briefs/f1771-yielding-in-less-time.md](briefs/f1771-yielding-in-less-time.md)

## The idea that was asked for, and why it is dropped

The idea: cells that stay elastic are condensed once onto the contact nodes and the cells that yield, and only the rest is factored in each iteration. It was measured first, with timers that are not in the repository.

**Case.** The ring in a seat of F-1758: 4-node tetrahedra, two contacts, three stages of five load steps with heat and unloading, `sliding = "small"`, a small load that holds the ring in every stage. 2 threads; the machine did other work, so the times are rough and the counts are not.

| 51 700 unknowns | No `[yielding]` | 0.2 % of the cells yield | 8 % yield |
| --- | --- | --- | --- |
| whole run, s | 225 | 226 | 364 |
| numeric factorisation, share of the solve | 83 % | 83 % | 85 % |
| ordering of the unknowns | 8 % | 6 % | 6 % |
| force and tangent of the metal | 0 | 1.4 % | 1.3 % |
| iterations in 15 load steps | 79 | 81 | 94 |
| factorisations | not counted | 31 | 54 |

One factorisation takes 5.7 s, one solve with a finished factor 0.1 s.

**What would be kept** is a dense matrix. With the contact nodes and one layer of cells around the yielding ones it has 6 300 of 51 700 unknowns when 0.2 % yield, and 13 700 when 8 % do. A dense factor of 13 700 rows takes about 4e11 multiply-adds. The sparse factor of everything takes about 3e10 to 5e10; this number is an estimate and was not counted. So the dense one costs some ten times more, and about 2.3 GB for the three matrices. Where the count of kept rows grows in proportion to the mesh, a finer mesh makes it worse.

**Heat.** When the stiffness depends on the temperature, all cells of the material differ from the first stiffness in every load step with another temperature: 10 224 cells instead of 48 in one case. The condensation would have to be made again in each of them, to save about two factorisations per load step.

So it could pay below about 1 % of yielding cells only. Without yielding, `condense` does pay: 9.5 s against 33 s at 16 000 unknowns. **Dropped**; `condense = "on"` stays refused beside `[yielding]`.

## Step A, next: the estimate of the check

It counts 10 to 40 factorisations per load step, a rule that came from elastic contact solves with one load step (ADR 1713, amendment 3). It then halves and doubles the time. In the runs above its lower end was above what was needed.

## Step B, to be measured before it is registered

The last sparse factor stays and serves as the preconditioner of conjugate gradients for the changed matrix; a new factor is made when that takes too many steps. No cells have to be chosen, and the residual is that of the true matrix. It is dropped if it takes more than about 30 steps in a solve. It would come behind a setting, since an answer within the tolerance of the solver does not have the same bits.
