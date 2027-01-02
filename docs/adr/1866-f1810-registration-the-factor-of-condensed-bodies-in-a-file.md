# ADR 1866: F-1810 registration: the factor of condensed bodies in a file

- Status: registered 2027-01-01, before its code and before any run of it
- Item: F-1810, from a user's case: a large contact solve with friction and `condense` ends for lack of memory in the step that condenses the bodies
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1810-factor-in-a-file`, on `solid-stack`

Size (agent): medium

Brief: [docs/adr/briefs/f1810-the-factor-of-condensed-bodies-in-a-file.md](briefs/f1810-the-factor-of-condensed-bodies-in-a-file.md)

## What the step holds today, from the code

With `m` contact unknowns, in bytes:

| Part | Size | When |
| --- | --- | --- |
| the factor of all bodies with its rows at the contact unknowns | `8 sum(trapezoids)` | reserved at the start, kept to the end of the solve |
| the matrix seen from the contacts (ADR 1724) | `4 m (m + 1)`, its lower half | reserved at the start, kept |
| the largest front | half the square of its order, which has the contact unknowns of a body in it | reserved at the start, until the step ends |
| parts that wait for their parent | as they come | on the way |

There are no right-hand sides in it. The bodies are eliminated one after another already, since they share nothing but contact unknowns. Each iteration of the contact needs the factor of every body twice, once down and once up, so none can be dropped. In the iterations the matrix seen from the contacts has a factor of its own beside it, and columns for changes of it (ADR 1751 D6).

## Design

- **D1, the key.** `[contact_solver] condensed_factor = "memory"` (default) or `"file"`, left out of hashes and written files at its default. It is refused without `condense`.
- **D2, writing.** With `"file"` the trapezoid of each supernode goes to one file as soon as it is made, and is never held with the others. The file has the numbers as they are, so every result keeps its bits.
- **D3, reading.** Plain reads at a place in the file, no memory mapping. A pass reads each trapezoid where it uses it and drops it after. Supernodes of one level are read side by side as they are worked on side by side.
- **D4, the file.** It lies in the folder of the results, without one in the folder for temporary files of the run. It goes when the factor goes: at the end, after an error and after a stop. The size is known before the first number is made; if the disk has less room, or a write or a read fails, the run ends with an error that names the folder, the need and the free space. Where the system does not say the free space, the error says so.
- **D5, told.** The report has under `contact_condensation` the size of the file and the seconds spent reading. The estimate says the memory with and without the key.
- **D6, the estimate repaired.** It counts the columns for changes up to a quarter of the contact unknowns; the code keeps up to half, with their products. It is to count half. This raises the estimate with `condense`, also without the new key.
- **D7, counted.** `CondensedLdlt::peak_bytes` is the most memory of the four parts above at once, counted from the lengths of the arrays, not asked from the system.

Not chosen: the contact parts of the fronts straight into the matrix seen from the contacts. That saves the second copy in the largest front too, but adds in another order and so changes the last digits. Numbers of half the length need a correction in every iteration, for half the saving.

## Rows

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| M1 | two blocks of tetrahedra on each other, 50 000 to 100 000 unknowns, all nodes of both faces kept: `peak_bytes` with the file over that without | 0.5 | the gain that is worth a key | 0.35, a guess: the factor is about two thirds | 1.4 | code verification |
| M2 | the same: the size of the file against the sum of the trapezoids of the symbolic phase | equal | D2 | equal | exact | code verification |
| M3 | the same: `peak_bytes` of both ways against the count of the symbolic phase | equal | D7 | equal | exact | code verification |
| M4 | the columns for changes and their products that a solve with many changes holds, against the count of D6 | at most it | D6 | 0.8 | 1.2 | code verification |
| B1 | library: condensed right-hand side, matrix, pivots and solution, file against memory, bodies with one and with several separate parts | every bit | D2 | equal | exact | code verification |
| B2 | solid case: two bodies with friction in stages, with a preload, and states as a cycle: report and `.vtu`, file against memory | every byte but times and the entries of D5 | D2 | equal | exact | code verification |
| T1 | the case of M1, one condensation and 20 passes: time with the file over that without | 2 | a price a user can pay | 1.2, a guess | 1.7 | code verification |
| F1 | the folder after a run that ends well, one that ends with an error and one that is stopped, on Windows and Linux | no file left | D4 | none | exact | code verification |
| F2 | a free space below the need, given by the test; a write that fails; a file cut short before it is read | an error that names folder and need, no result | D4 | met | exact | code verification |
| F3 | a folder that does not exist; the key without `condense` | an error that names it; refused before the solve | D1, D4 | met | exact | code verification |
| S1 | the settings hash and the written file of a case without the key | unchanged | D1 | equal | exact | unchanged default output |
| D1 | the older tests of the supernodal and condensed factors, of contact and of the estimate, unedited | 0 failed | default output | 0; a test that holds the estimate of today can fail by D6, and goes to the lead | exact | unchanged default output |

Every size is printed with its parts, so that the guess of two thirds can be judged.

**Planted faults.** (1) A trapezoid is read from a place one number off: B1 must fail. (2) The file is not taken away: F1 must fail. (3) The factor is also kept in memory: M1 must fail.

**Decision rule.** Done if all rows hold. If M1 is missed the key is not merged. If only T1 is missed it is merged with the measured price in its documentation and the item stays partial.

## Amendment 1 (2027-01-01, before its code and before any of its runs): the time of reading

The first hosted run (53181291329, Windows) had T1 at 1.981 with its limit of 2, and B1 took 0.07 s of reading for a factor of 185 kB in three solves. A user's case was slower still. So the price is too high, also where the system has room to keep the file in memory.

**Where it may go, by reading the code.** (1) One call for each supernode, and most supernodes are small. (2) On Windows the calls on one open file wait for each other, so the threads read in turn. (3) Each read makes two new arrays; the system has to clear and map their pages. (4) A trapezoid goes through memory as a whole before it is used, so its numbers leave the cache and come back. Run 53198612727 measures the calls and the small supernodes up to 125 000 unknowns, without these changes.

- **D8, small trapezoids stay in memory,** those with fewer than 4096 numbers. D2 then holds for the others, and the size of the file, the estimate and D7 count them so. The number may be changed once after run 53198612727, before the run that judges T2.
- **D9, a file of its own for each thread,** opened on the same file, on Windows; on Linux one is enough.
- **D10, by blocks of columns.** A pass reads the 64 columns it works on next, or more where they are short, into an array that the thread keeps, and uses them while they are in the cache. Large blocks are read by several threads.
- The order of the work and of every sum stays, so every bit does.

**Not chosen.** Several right-hand sides in one pass over the file: each iteration needs the result of the one before, so there is one at a time. Reading ahead in the order of the file by a further thread: it helps where the disk decides, not where the system has the file in memory, and the passes go by levels of the tree and not in that order. It stays open.

**The estimate with the file can be too high,** by the columns for changes of the dense factor (D6) and the squares beside them. They are counted at the most that the code can hold, which is about as much as the dense factor itself. A run whose contact changes at few nodes holds far fewer. The count stays, since a run that needs them has to have the room.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| T2 | the grid of B1 with 125 000 unknowns, one face kept, warm file, 30 solves of one condensed right-hand side and one expansion each, without the condensation: time with the file over that without, the better of two turns each | 1.5 | the lead | 1.4, a guess | 1.07 | code verification (performance) |
| T3 | the same: seconds of reading, number of reads a solve, bytes in memory and in the file | told, no limit | none | none | none | code verification (performance) |
| M2 | now: the size of the file, and with it that of the small trapezoids, against the sums of the symbolic phase | equal | D8 | equal | exact | code verification |

T1, M1, M3, B1 and B2 stay with their limits, and run again. In B1 a larger grid is added, since the smallest ones then have no number in the file. T2 is judged on Windows and on Linux.

**Decision rule for T2.** If it is missed on a system, the code stays as far as it is faster than before, the guide gives the measured price beside the saving and says to use the key only where the run does not fit in memory otherwise, and the item stays partial.

### Addendum 1 to amendment 1 (2027-01-01, before any of its runs): how T2 is measured

The lead asked for it. Both factors are held at once, and one solve of each is made in turn, 30 times, so that other work on a hosted machine hits both alike. T2 is the median of the one over the median of the other, with 4 threads; the limit stays 1.5. T3 tells the same with 1 and with 4 threads, which shows whether the threads wait for each other, and how much memory the small trapezoids hold. The log and the report of a run say that too (`bytes_in_memory`), and the estimate counts it. M1 keeps its limit.

### Addendum 2 to amendment 1 (2027-01-01): before the cure, and the number of D8

Hosted run 53198612727, Windows, 4 threads, the code before D8 to D10; for D8 a trial that was not kept. One condensed right-hand side and one expansion, warm file, mean of 30 solves, the first of two turns:

| Unknowns | In memory | File as it was | Small ones in memory: below 256 numbers | below 1024 | below 4096 | below 16 384 |
| --- | --- | --- | --- | --- | --- | --- |
| 8000 | 4.9 ms | 50 ms | 12 ms | 10 ms | 8.2 ms | 7.2 ms |
| 27 000 | 15 ms | 166 ms | 39 ms | 33 ms | 32 ms | 30 ms |
| 64 000 | 33 ms | 428 ms | 115 ms | 105 ms | 95 ms | 92 ms |
| 125 000 | 62 ms | 826 ms | 258 ms | 232 ms | 220 ms | 213 ms |
| share of the numbers in memory, 125 000 | | | 4 % | 7 % | 11 % | 18 % |

- So a solve took 13 times as long as in memory at 125 000 unknowns. Nearly all of it was the 170 000 calls a solve, most of them for a few numbers. The guess behind T1 was wrong by far; T1 hides it, since the condensation is most of its time.
- **T1 is missed in this run, 2.014 with its limit of 2.** It was 1.981 in the run before. It runs again with the cure.
- D8 alone leaves a factor of 3.5. D9 and D10 are for the rest.
- **The number of D8 stays 4096.** Four times as many numbers saves 4 % of the time and takes half as much again of the memory.

## Amendment 2 (2027-01-01): the results, and what is left

**Two tests asked for the wrong thing and were corrected** after run 53181291329; the code was not. F1 in the solid case counted `case.not-a-solution.vtu`, the last state that a failed solve leaves on purpose, as a file of the factor. S1 looked for the key in the tree of the main tables, which does not hold `[contact_solver]`; it now reads the tree of the contact tables. Limits as they were. A test that an edit of a case keeps the key was added.

Hosted run 53202854813, with D8 to D10, Windows and Linux, 4 threads:

| Row | Windows | Linux | |
| --- | --- | --- | --- |
| M1 | 0.356, limit 0.5 | 0.356 | met; 0.304 before D8 |
| M2, M3, M4 | equal; within the count | the same | met |
| B1, B2 | every bit, every byte | the same | met |
| T1 | 1.194, limit 2 | 1.098 | met; 2.014 and 1.981 on Windows before the cure |
| **T2** | **1.85, limit 1.5** | 1.41 | **missed on Windows,** met on Linux |
| F1, F2, F3, S1 | met | met | met |
| planted faults | 3 of this item, and 3 older ones of the estimate and the sizes: all found | the same | found |

T2 and T3, one solve, in memory and with the file:

| Unknowns | Threads | Windows | Linux |
| --- | --- | --- | --- |
| 8000 | 4 | 4.5 and 6.1 ms, 1.36 | 3.9 and 4.6 ms, 1.18 |
| 27 000 | 4 | 16 and 25 ms, 1.52 | 12 and 16 ms, 1.31 |
| 64 000 | 1 | 46 and 75 ms, 1.61 | 45 and 60 ms, 1.33 |
| 64 000 | 4 | 35 and 61 ms, 1.73 | 32 and 44 ms, 1.38 |
| 125 000 | 1 | 109 and 184 ms, 1.69 | 112 and 153 ms, 1.37 |
| 125 000 | 4 | 71 and 131 ms, 1.85 | 70 and 99 ms, 1.41 |

At 125 000 unknowns a solve reads 3012 times, in place of about 170 000, and takes 131 ms on Windows in place of 826. The file has 274 MB, the small trapezoids 33 MB in memory. The ratio grows from each size to the next, on both systems and with 1 and 4 threads, so a larger model pays more than these numbers say.

**What is left, on Windows.** The reading added up over the threads doubles from 1 to 4 threads, 94 to 192 ms; on Linux it grows by half, 77 to 118 ms. So the calls still wait for each other there, although each thread has an open file of its own. Where they wait was not measured. With one thread the ratio is 1.69 already, so that is not all of it. No further cure now, by the decision of the lead. The test of T2 on Windows is ignored as a known miss, with its limit unchanged.

**In memory nothing changes.** The code before this item and the final code give the same bits in all 78 solves that were compared, 60 with a condensed factor of up to 46 656 unknowns and 18 with a dense one, with 1 and with 4 threads, on Linux and on Windows (run 53214110438).

**Older tests (D1).** D9 and D10 took the code of every solve with a dense or condensed factor apart into blocks of columns, so the older tests of the factors, of contact and of the estimate ran again on the final code, unedited: 191 files on each system (run 53214110438).

- **Windows:** 189 files are green. Red is G1 of `solid_case_together_f1660`, which holds the estimate of before D6; its edit waits for the maintainer and is not part of this branch. Red too is `b2_a_limit_above_the_need_changes_nothing` of F-1668. It compares all that two runs say, and since F-1771 that includes the time to a tenth of a second, so it is red by chance. That is a fault of F-1771, not of this item, and ADR 1827 D17 is its cure.
- **Linux:** 179 files are green. Red is G1, and eleven files that hold bits recorded on Windows; those eleven are green on Windows.

**F-1810 is partial,** for T2 on Windows.
