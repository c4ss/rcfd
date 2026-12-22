---
type: source
tags: [adr-thread, performance, linear-solvers, benchmark]
sources: []
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: the speed of the default path, and what may change its bits (F-1128 to F-1134)

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a.
**Kind:** ADR thread (registrations with result addenda), 2026-11-30 to December 2026.
**How read:** the result sections, amendments and addenda of every ADR of the table were read in full, and the numbers here come from them; ADR 0943 was read whole; the designs of 1096 to 1099 were read by a script-made digest only. ADR 1100 is on [[adr-thread-structural-materials-nonlinear]]; its line below is from the roadmap note.

The question was how much faster rcfd can run if the default results may not change by one bit ([[bit-identical]]). ADR 0943 set up a benchmark of 17 small cases (11 flow, 6 structural), changed the code, and measured. The follow-ups looked at large meshes and at methods that do change the bits, each as an opt-in.

## Current state

- **On small meshes the thread pool was the cost.** On 16 threads the flow cases now run 1.4 to 4.7 times faster in wall time, because short kernels are done serially in the same chunk order (F-1128, ADR 0943). Before the change, 89.9 % of the samples of case C4 at 16 threads were in the pool, the kernel and waits.
- **On one thread the gain is smaller:** the geometric mean of the time ratio is 0.631 for the flow cases (limit 0.5, missed) and 0.989 for the structural ones.
- **Every default result kept its bits:** 34 of 34 comparisons.
- **The hoped-for factor of 100 is not reachable** with the default bits unchanged. The best ratio of any case is 0.212.
- **Large meshes gain almost nothing from threads:** at 160 000 to 1 000 000 cells, 16 threads are at most 1.23 times faster than one (F-1129, ADR 1096). The cause was not profiled; F-1185 (todo) is the follow-up.
- **The coupled solve in fixed-point form does not pay yet** (F-1130 partial, ADR 1097). It reaches the same answer, but it takes longer than its reference on one case, diverges on another as written, and its question 4 is open.
- **Two kernel ideas were tried and taken off the default path** (F-1132 partial, ADR 1099): rows shared out by owner, with 32-bit indices. They are bit-identical and not faster.
- **The GPU part (F-1133) is not started.** In ADR 0943 the CUDA path was 1.9 to 10.3 times slower than the CPU on these small cases.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [0943](../../docs/adr/0943-speedup-registration-benchmark-set-bit-identity-checks-and-opt-in-limits.md) | 2026-11-30 | registration, results, answers | F-1128 | A benchmark set, the bit-identity checks and the opt-in limits | ADR partial (two limits missed); the item is done in the roadmap |  |
| [1096](../../docs/adr/1096-f1129-registration-large-mesh-benchmark-set.md) | 2026-12-16 | registration | F-1129 | The same on large meshes | done |  |
| [1097](../../docs/adr/1097-f1130-registration-coupled-steady-solve-at-the-segregated-fixed-point.md) | 2026-12-16 | registration | F-1130 | The coupled matrix solved as a segregated fixed point | partial |  |
| [1098](../../docs/adr/1098-f1131-registration-amg-hierarchy-kept-while-the-matrix-bits-are-equal.md) | 2026-12-16 | registration | F-1131 | Keep the AMG hierarchy while matrix and settings are equal bit for bit | done |  |
| [1099](../../docs/adr/1099-f1132-registration-owner-run-kernels-with-32-bit-indices.md) | 2026-12-16 | registration | F-1132 | IC0 and LDU kernels run by row owner, 32-bit indices | partial: slower than the limit; both off the default path by amendments 1 and 2 |  |

F-1134 (modified Newton in the structural solver, ADR 1100) is partial: 1.255 of the base time against a limit of 0.6, by the roadmap note.

## Key numbers and limits

- **ADR 0943, where the time goes after the change:** case C2 spends 26.6 % in the IC0 preconditioner and 15.1 % in the LDU matrix-vector product; case S4 spends 48.0 % in the supernodal Cholesky factor.
- **ADR 0943, opt-in AMG pressure** (`SimpleSolver::amg_pressure`): case C2 at 0.541 of its time (limit 0.5, missed); the fields differ by 5.04e-10 (limit 1e-8, met). There is no case key, by the answer of 2026-11-30.
- **ADR 0943, the `fast` build profile:** ratio 0.99, dropped.
- **ADR 1096, one thread:** time ratios 0.902, 0.816 and 0.879 for meshes of 160 000, 196 608 and 1 000 000 cells, with equal digests at 1, 4 and 16 threads. The machine was not quiet.
- **ADR 1097:** `Simulation::set_coupled_segregated_fixed_point`. Two routes agree to 4.71e-11 (limit 1e-8). Case C4 takes 118 outer iterations; its fields differ by 6.71e-7 (limit 1e-6, met) and its time ratio is 2.141 (limit 0.2, missed). Case C2 takes 22 iterations. Against the default SIMPLE factors 0.7 and 0.3 (6101 iterations) the time ratio is 0.0417, and the fields differ by 7.36e-6, which misses the limit. When the default was continued to 1e-11 it stopped at 20 000 iterations, so the comparison is not decided.
- **ADR 1098:** case C8 at 0.958 (limit 0.97). The margin is one tick of the clock, 15.625 ms.
- **ADR 1099:** case C2 at 1.053 (limit 0.9, missed). The code of `FusedLdu` is in the library and unused.

## Open questions

- ADR 1097 question 4: how the miss against the default SIMPLE is read. The ADR recommends that it stands. F-1192 (todo) is the follow-up.
- Why 16 threads bring so little on a large mesh (F-1185, todo).
- F-1133: whether the GPU path pays on a large mesh.

## Related

- [[bit-identical]], [[amg]], [[krylov-methods]], [[simple]], [[block-coupled-solver]], [[rcfd-linalg]], [[rcfd-gpu]]
- [[adr-thread-structural-linear-solvers]] (the supernodal factor), [[adr-thread-amg-coarse-lu]], [[adr-thread-structural-materials-nonlinear]] (ADR 1100)
- [[roadmap-parallel-and-gpu]], [[roadmap-numerics-and-solvers]]
