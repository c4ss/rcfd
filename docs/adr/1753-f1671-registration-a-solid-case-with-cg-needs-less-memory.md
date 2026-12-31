# ADR 1753: F-1671 registration: a solid case with cg needs less memory, with the same bits

Status: **REGISTERED 2026-12-31, written before any code of F-1671 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1671-cg-less-memory](briefs/f1671-cg-less-memory.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 10b0302cb, the branch of F-1668. Scope: ADR 1738.

Size (agent): done; 0; 0; 0; 160000

Read: `precond.rs`, `matrix.rs` and `reorder.rs` of `rcfd-linalg`; `solve.rs`, `constraint.rs` and `mpc.rs` of `rcfd-fem`; `cost.rs` of `rcfd-api`; ADR 1713 with its amendment 6.

## The problem

**Correction of 2026-12-31.** The size, memory and time of the large case that led to this work were taken out of this record and replaced by words, since numbers of a user's own case do not belong in a public repository. No limit, and no value or conclusion about the cases made for these checks, changed.

A large case with heat and `cg` took more than four times the memory it had been told at its peak, and more than twice as much for most of its time. Amendment 6 of ADR 1713 says where that goes. With nz the entries of the matrix of the free unknowns and L the entries of the incomplete factor, bytes:

| Held | Now | Needed |
| --- | --- | --- |
| the whole stiffness matrix K, only for the reactions | 16 nz | its rows at the held unknowns |
| the matrix of the free unknowns | 16 nz | 16 nz |
| while the pattern of the factor is made: a level for each entry, in lists by column | 16 for each place of the lists, about 1.4 L | none at levels 0 and 1 |
| columns of the factor | 8 L | 4 L |
| values before and after the factorisation | 16 L | 8 L |

## Design

- **D1, the pattern at levels 0 and 1.** An entry of level 1 comes from two stored entries, so a list of the stored entries by column is enough, 4 bytes for each entry below the diagonal of the matrix. A row is collected with one mark for each column and sorted. The rows are gone through twice, first to count, so the columns get their room at once. Above level 1 the level is needed: there the lists stay, with 8 bytes an entry instead of 16.
- **D2, columns of 4 bytes** in the factor. More than 4e9 unknowns are refused by an assertion, as the product of two matrices does; such a factor would not fit any computer.
- **D3, the factor in place.** The factorisation reads the value of an entry once, just before it writes the result there. So one array serves both. After a breakdown the values are taken from the matrix again.
- **D4, K is let go before the solve.** Its rows at the prescribed unknowns are kept, which is all that the reactions read. This holds for every solver of the elimination path. The path with linear constraints takes no preconditioned `cg` and stays as it is.
- **D5, `IncompleteCholesky::new`** is the factor with level 0 and shares the code.
- **D6, the estimate follows.** With `cg` the memory is the larger of 32 nz (both matrices, while the free one is taken from K) and 16 nz + the vectors + the preconditioner. That is 12 L for `ic_fill` at levels 0 and 1 and for `ic0`, the larger of 12 L and 4 L + 8 C above (C as in ADR 1713: the room of the lists), and unchanged for `block_jacobi`. With `node_rcm` the permuted matrix stays a further 16 nz. The rows of D4 are not counted. A direct solve is told what it was before, which is now 16 nz too much.

**Left out:** the matrix of the free unknowns keeps columns of 8 bytes, since its type is used by every solver: 4 nz. With `node_rcm`, not the default, the making of the permuted matrix keeps its list of 24 bytes an entry.

## Checks

New files `crates/rcfd-fem/tests/cg_memory_f1671.rs` and `crates/rcfd-cli/tests/solid_cg_memory_f1671.rs`. The cases of M are the two of check Q4 of ADR 1713: blocks of Tet10 with 37 845 and 123 525 nodes, conduction with a table, `cg` with its defaults.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A pattern, pivots, shift, breakdowns and the applied factor against the old algorithm written out in the test: levels 0 to 3, natural order and `node_rcm`, matrices of Tet10 and Hex8, a matrix that breaks down more than once, one whose stored pattern is not symmetric | bit for bit equal | the old code | equal | exact | unchanged default output |
| B reactions from the kept rows against those from K, with displacements given at some unknowns | bit for bit equal | the old code | equal | exact | unchanged default output |
| C the files of both cases of M, and of smaller ones with `ic0`, `block_jacobi`, `node_rcm`, level 2 and `amg`: the program before and after | byte for byte equal | the old program | equal | exact | unchanged default output |
| M1 peak working set after over before, both cases | at most 0.60 | the table above | 0.45 | 1.3 | performance |
| M2 plateau, the median working set during the iterations, after over before, both cases | at most 0.80 | the table above | 0.66 | 1.2 | performance |
| M3 peak over the memory told, both cases with `ic_fill` and with `block_jacobi` | 0.5 to 1.5 | check Q4 of ADR 1713 | 0.95 to 1.2 | 1.25 | validation |
| T time of the whole run after over before, median of 3 pairs for the smaller case and of 2 for the larger, in turn | at most 1.10 | acceptance criterion | 0.95 | 1.15 | performance |
| H the smaller case of M under `--max-memory 1.2GB` ends well; before it was told 1.3 GB and refused | exit code 0 | F-1668 | met | exact | code verification |
| K every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

C, M and T are run with the built programs on the development machine, Windows, one at a time. The large case of the problem above is only checked, not run: the number it is told is reported, without a limit.

**Planted faults,** a patch each: (1) after a breakdown the values are not taken from the matrix again: A must fail. (2) one prescribed row is left out of what is kept: B must fail.

**Decision rule.** Done when A to K hold, K on every system the pull request runs on, and both faults are caught; partial otherwise. A change of any bit ends the part that makes it.

## Not covered

- The conduction before the solve and the assembly of K, which take the peak once the factor is small enough.
- `amg`: only D4 helps it.
- Solves with linear constraints, contacts or preloads.

## Amendment 1 (2026-12-31, with the code, before any run of a check)

Checks A and B are in `crates/rcfd-api/tests/cg_memory_f1671.rs`, where a case file makes the Tet10 mesh. H uses the mesh of the smaller case of M with a constant conductivity and fewer constraints. No limit changed.

For the lead: roadmap entries

- F-1671: the proposal is `docs/roadmap/proposals/1753-F-1671.json`, written with the code.

## Results 1 (2026-12-31, development machine, Windows, the built programs before and after)

GB of 1e9 bytes, medians: 3 pairs for the smaller case, 2 for the larger, in turn. Other programs were being compiled during a part of both series. Told: the estimate of the new program.

| Case | Peak | Plateau | Time | Told | Peak / told |
| --- | --- | --- | --- | --- | --- |
| 37 845 nodes, `ic_fill` | 1.32 to 0.57 (0.43) | 0.92 to 0.57 (0.61) | 0.96 | 0.6 | 0.9 to 1.0 |
| 123 525 nodes, `ic_fill` | 4.55 to 1.87 (0.41) | 3.16 to 1.87 (0.59) | 0.97 | 1.9 | 1.0 |
| 37 845 nodes, `block_jacobi` | 0.40 to 0.40 | 0.34 to 0.20 (0.59) | 0.89, 1 pair | 0.35, scaled | 1.1 |
| 123 525 nodes, `block_jacobi` | 1.12 to 1.11 | 1.12 to 0.64 (0.57) | 1.00, 1 pair | 1.0 | 1.1 |

| Check | Result |
| --- | --- |
| C | holds: the report and the field file are byte for byte equal in every pair above, and with `ic0`, `node_rcm`, level 2, `amg` and `block_jacobi` on 9 thousand nodes |
| M1 | holds: 0.43 and 0.41 (limit 0.60) |
| M2 | holds: 0.61 and 0.59 (limit 0.80) |
| M3 | holds: 0.9 to 1.1 (limits 0.5 and 1.5). The smaller cases are not told a number, since it is below 1 GB. That of `ic_fill` comes from the refusals under limits of 0.550 and 0.575 GB and none under 0.600; that of `block_jacobi` is scaled from the larger case |
| T | holds: 0.96 and 0.97 (limit 1.10) |
| H | holds with the built program: before, the case is told 1.3 GB and refused under 1.2 GB; now it ends well |

With `block_jacobi` the peak does not fall, only the plateau: the assembly takes it. The large case of the problem above is told less than half of what it was told before this item. It was only checked, not run.

A, B, K and the planted faults run hosted.

## Results 2 (2026-12-31, hosted, Windows: run 52888712172 of commit 03cf8dd73)

37 test files that solve with `cg`, estimate a cost or read the limit: 144 tests passed, none failed; 25 are marked to be ignored.

| Check | Result |
| --- | --- |
| A | holds: 28 factors, Tet10, Hex8 and one-sided, levels 0 to 3, both orders, with 0, 1 and 3 breakdowns |
| B | holds: 9978 of 61 101 entries kept for 180 rows of 945 |
| H | holds, in 86 s |
| K | holds for these files on Windows; Linux and the whole list are open |

The three planted faults are caught, each at its own assertion: the values after a breakdown (A, the pivots), the left-out row (B, the reactions), and the fault of the level that belongs to F-1632 (the entries).

F-1671 stays partial until Linux and the pull request have run.

## Results 3 (2026-12-31, hosted, Linux: run 52893241282 of commit a5124cc12)

The same 37 files: 144 tests passed, one failed, 26 are ignored. **A, B and H hold.** The run had no planted faults; they were caught on Windows.

The failed one is `s1_basic_files_give_the_same_report_and_vtu` of `si_solid_case_default_bits`. Its hashes were recorded on Windows. It is on the list of tests that a gate on Linux leaves out (docs/investigations/f1311-linux-gate/skip-list.tsv, the maintainer, 2026-12-23), and a selected run runs it all the same. All nine hashes of the reports agree here; five of the field files do not. It passes on Windows. So it says nothing about this change on Linux, neither for nor against it: that the field files keep their bits is shown on Windows only.

F-1671 stays partial until the whole test list has run in the pull request.
