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
