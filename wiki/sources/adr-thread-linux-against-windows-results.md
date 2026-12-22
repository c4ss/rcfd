---
type: source
tags: [adr-thread, linux, windows, platform-values, bit-identical, gate, rounding, eigensolver, rcfd-fem]
sources: []
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: results that differ between Linux and Windows (F-975, F-1191)

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a.
**Kind:** ADR thread (four registrations with result addenda and one scoping record), 5 ADRs, 2026-11-26 to 2026-12-16.
**How read:** all five ADRs from the first line to the last (2026-12-22). The logs they cite were not opened.

The same code gives slightly different numbers on Linux and on Windows, because functions such as `sin` and `exp` come from the system's C library and may differ in the last bit. Additions, products and square roots do not differ. Most tests never notice. Two kinds do: tests that compare a hash of every bit, and tests whose expected result was itself decided by rounding. This thread follows both, first in one eigenvalue solve (F-975), then across the whole Linux gate (F-1191). The earlier part of the story, the rule for a Linux value beside a Windows one (ADR 0137) and the example projects built on Linux, is on [[adr-thread-daily-gate-and-edit-lock]] and [[adr-thread-example-projects-and-linux-values]].

## Current state

- **F-975 is done** (ADRs 0806 and 0814). `whirl_stability` of a cyclic wheel of beams failed to converge at rest. It now converges, and calls that converged before keep their bits. The diagnosis test states its expected result per platform.
- **F-1191 is partial**, as both of its registrations proposed (ADRs 1142 and 1143). The first part is there: the 122 failures of one Linux gate are classified, and the six results that miss their tolerance are explained. The Linux gate itself is unchanged.
- **The maintainer has chosen the way** (ADR 1141, 2026-12-16): a list of tests that the Linux gate does not run, each row approved, with a Linux value under ADR 0137's rule where one is wanted. ADR 1143 proposes 115 rows. No approval of a row is recorded in these ADRs, and neither `.github/workflows/gate.yml` nor a `scripts/*.tsv` file holds such a list at d9f1af34a.
- **Windows stays the platform of record.** A gate runs on Windows unless Ubuntu is chosen at the dispatch, and only the Windows job counts as a green gate (ADR 1141, after ADR 0653).
- **Six expected results are accidents of rounding, on Windows too** (ADRs 1142 and 1143). Changing one input by its last bit moves each of them on Windows. Restating them is F-1202 (the three flow results) and F-1207 (the three others). F-1208 is to make one hash independent of the path separator. All three are todo.
- **Older items on Linux values are todo:** F-325 (the tetrahedral mesher) and F-857 (the fan hub mesh, whose test is row 21 of the proposed list). Whether they wait for F-1191 is an open question of ADR 1141.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [0806](../../docs/adr/0806-f975-registration-normwise-deflation-fallback-of-the-state-qr.md) | 2026-11-26 | registration, 2 amendments | F-975 | Why the whirl eigenvalue solve of the wheel sector stalls, and a remedy | done after a corrected check: a fallback with a wider deflation test; 6.055e-12 against the other route (limit 1e-8); 4 of 4 mutations caught | 0814 (its test DG1) |
| [0814](../../docs/adr/0814-f975-registration-the-stalled-set-of-dg1-on-linux.md) | 2026-11-26 | registration (diagnosis) | F-975 | Why the diagnosis test DG1 fails on Linux | done: `sin` differs by one last bit at two arguments; the expected set is now stated per platform; 3 of 3 mutations caught | |
| [1141](../../docs/adr/1141-the-linux-gates-failures-against-windows-records-scoping-record.md) | 2026-12-16 | scoping record | F-1191 | What to do about 122 tests that fail on Linux and pass on Windows | option 4 chosen by the maintainer: a list the Linux gate does not run; questions 2 to 4 open | 1143 (the counts) |
| [1142](../../docs/adr/1142-f1191-registration-why-three-flow-results-differ-on-linux.md) | 2026-12-16 | registration (diagnosis) | F-1191 | Why three flow results differ | partial: all three move further on Windows under one last bit than between the platforms | |
| [1143](../../docs/adr/1143-f1191-registration-linux-classes-and-three-flips.md) | 2026-12-16 | registration (classification + diagnosis) | F-1191 | The classes of the 122 failures, and why three outcomes flip | partial: 104 hashes, 10 output bytes, 1 regenerated file, 6 beyond tolerance, 1 other; all three outcomes flip under one last bit; check A5 missed | |

## The eigenvalue solve (F-975)

- **What failed** (ADR 0806): at rest, every eigenvalue of a paired harmonic index occurs twice. Rounding leaves a tiny entry between the two copies, about 0.1 to 0.2 machine epsilons times the matrix norm. The QR iteration drops an entry only if it is small against its neighbours, and refused this one by a factor of about 130 to 140. After 30 steps the solve gave up.
- **What changed** (ADR 0806): only when the first iteration fails, a second one runs on a copy and also drops an entry below $\tau = m\,\varepsilon\,\lVert H_0\rVert_F$, with $m$ the order of the matrix. The error this adds is of the size the solve accepts already. The size argument and its bound are cited from memory, as the ADR says.
- **One check had a faulty set-up** (ADR 0806, V1): its reference doubled a list in which each frequency already stood twice. The maintainer approved the correction, and the corrected run gave 3.658e-12 against a limit of 1e-8.
- **Why Linux differed** (ADR 0814): `sin` at $\pi/4$ and at $4\pi/3$ differs by one last bit between the two C libraries. With the Linux values put in, Windows gives the Linux matrices bit for bit and the same result. The number of threads changes nothing.
- **What the test had really recorded** (ADR 0814): that both paired indices stall on Windows was chance. With last bits changed at random, 2 to 8 of 16 copies stall, on both platforms. Windows expects a stall at indices 1 and 2, Linux at index 2 only. The old test stays as an ignored record.
- **Limits of this:** the per-platform sets belong to the two C libraries of the run (glibc 2.39 on Linux). A new version may change them, and the test would then fail (ADR 0814).

## The Linux gate (F-1191)

- **What was seen** (ADR 1141): a Linux gate reached its tests for the first time in weeks and 122 failed (run 49811006578). ADR 1141 rests on one agent's reading, which the lead did not verify except where it says so. ADR 1143 counted again with a script, `scripts/f1191_linux_classes.py`.
- **The classes** (ADR 1143): 104 recorded hashes, 10 tests of output bytes, 1 regenerated file, 6 results beyond their tolerance (3 numbers, 3 outcomes), 1 other, which by reading is a hash too.
- **Output bytes** (ADR 1143, two of the ten looked at): the beam file differs by numbers. In the tool output of `solid_nl_transient_f1144` one case differs only by path separators, and the other by separators and two last digits. The remaining eight and the command-line half were not looked at.
- **Aerofoil at 17 degrees, `f884` FT-G and FT-T** (ADR 1142): the first operation that differs is `exp` in the wall law of the turbulence model, in the first iteration. The `powf` that had been suspected differs later. FT-G gives a lift of -7.2348 on Linux and 0.0571 on Windows after 600 iterations. This is neither divergence nor a second solution: the iteration never settles, up to 2400 iterations on either platform, and its lift swings by hundreds.
- **Fan passage, `f885` SR** (ADR 1142): the meshes already differ before the first step, in 26 458 of 46 575 coordinates. Which function of the mesh generator is first is not shown.
- **Refused fan mesh, `f726` NC1** (ADR 1143): the mesh has blown up to coordinates near 1e93 before the check reads it. The refusal holds everywhere; which line it names is rounding noise.
- **Solid block, `f844` RB0 and `hg7` NCB** (ADR 1143, one and the same solve): the local iteration of one element, 475, stops converging on one platform and just converges on the other. Windows then fails and Linux passes.

## Key numbers and limits

| Test | Limit of the test | Linux less Windows | One last bit changed, on Windows | ADR |
|---|---|---|---|---|
| `f884` FT-G, lift at 600 iterations | 0.018 | -7.292 | +5.177 and -103.4 | [1142](../../docs/adr/1142-f1191-registration-why-three-flow-results-differ-on-linux.md) |
| `f884` FT-T, lift at 600 iterations | 0.018 | -0.0420 | +0.0722 and -0.0557 | [1142](../../docs/adr/1142-f1191-registration-why-three-flow-results-differ-on-linux.md) |
| `f885` SR, largest relative difference | 1e-6 | 2.51e-4 | 3.76e-4 and 3.35e-4 | [1142](../../docs/adr/1142-f1191-registration-why-three-flow-results-differ-on-linux.md) |
| `f726` NC1, line named | exact | line 3 against line 1 | 2 of 4 changes flip it (Linux 4 of 4) | [1143](../../docs/adr/1143-f1191-registration-linux-classes-and-three-flips.md) |
| `f844` RB0 and `hg7` NCB, pass or fail | exact | passes, fails on Windows | 2 of 4 changes flip it (Linux 2 of 4) | [1143](../../docs/adr/1143-f1191-registration-linux-classes-and-three-flips.md) |

- **How often the functions differ** (ADR 1142, 4096 arguments each, this Windows machine against glibc 2.39): `cbrt` 1247, `hypot` 529, `cos` 139, `sin` 130, `tanh` 92, `exp` 19, `atan2` 4, `powf` 2, `ln` 1, `sqrt` 0. By one last bit, but for `tanh` with up to two.
- **A last bit grows fast** (ADR 1142): on Windows it becomes 1e-8 to 1e-5 within one iteration. Why is not explained there; the ADR offers a decision inside the iteration as an inference.
- **The proposed list** (ADR 1143): 115 rows, the hashes, output bytes and the regenerated file. The six results beyond tolerance are not in it.
- **What stayed unmet** (ADR 1143): check A5, because the script does not see a Linux value that stands in a helper function; `cargo fmt` of `rcfd-fem`, which cannot run on the Windows machine; and 22 rows the process report refused for abbreviated kinds.

## Open questions

For the maintainer, all from ADRs 1141 to 1143:

- **The list:** approval of the 115 rows, row by row, and whether `f735_gp_zero_mean::z5_existing_modes_equal_main` becomes a 116th.
- **Must a Linux gate be green for anything?** ADR 0653 says no today (ADR 1141, question 2).
- **The three flow tests** (ADR 1142; F-1202). The agent recommends that FT-G assert only that the run completes, stays finite and is not steady, or use a case that converges; that FT-T use the mean over the last 600 of 2400 iterations; and that SR get a tolerance near 5e-3.
- **The refused fan mesh** (ADR 1143, question 1; F-1207). The agent recommends asserting the refusal without the line number, with a row of the list until then.
- **The solid block** (ADR 1143, question 2; F-1207). The agent recommends rows of the list now, and later no assertion on an outcome that flips.
- **Path separators in `f1144` D1** (ADR 1143, question 3; F-1208). The agent recommends a row first and then a hash that does not depend on the separator.
- **F-857 and F-325:** whether they wait for this item (ADR 1141, question 4).

> [!warning] Contradiction
> **Whether the three flow results are explained.** `docs/roadmap.json` (F-1191, gap) lists the cause for FT-G, FT-T and SR as missing. `docs/adr/1142-f1191-registration-why-three-flow-results-differ-on-linux.md:315-367` gives the first difference, the operation (for SR the stage only) and the behaviour under a changed last bit for all three, and the note of the same item quotes it. The gap text is the one of ADR 1143, written beside ADR 1142.

> [!warning] Contradiction
> **What belongs on the Linux list.** ADR 1142 (lines 403-404) says that FT-G, FT-T and SR belong on it for as long as they stand as they are. ADR 1143 (line 350) does not propose the six results beyond tolerance, and its questions 1 and 2 recommend rows for three of them. The 115 rows hold none of the six.

> [!warning] Contradiction
> **The counts.** ADR 1141 (line 25) has 105 hashes and no other class; ADR 1143 (line 276) has 104 and 1 other. The difference is one test, `z5_existing_modes_equal_main`, whose message the script's rule does not match.

> [!warning] Contradiction
> **Whether the six results are a matter of last digits.** ADR 1141 (lines 26-27) says that none of them is. ADRs 1142 (line 346) and 1143 (lines 304-314) show that a change of one last bit moves or flips each of them. Both can be meant: the differences are large, their origin is a last bit.

> [!warning] Contradiction
> **When a run counts as diverged.** The rule registered in ADR 1142 (lines 132-134) calls an arm diverged if the size of the lift exceeds 100, read over the last 600 iterations. Its addendum (lines 362-364) reports lifts between -770 and +1222 in that window and calls no arm diverged, because the last value is below 100.

> [!warning] Contradiction
> **The Linux record of `sa_beam_opt_ins_default_f672_bits`.** The roadmap note of F-975 says that the lead re-recorded its value `H_W` on Linux on 2026-11-26. ADR 1141 (lines 49-50) calls the Linux record stale. The test file (`crates/rcfd-fem/tests/sa_beam_opt_ins_default_f672_bits.rs:32-36`) shows both: `H_W` is new, while the two other values changed on Windows on 2026-12-16 and were not taken again on Linux.

## Related

- [[adr-thread-daily-gate-and-edit-lock]] (ADR 0137, the rule for a Linux value; ADR 0653, the daily gate), [[adr-thread-example-projects-and-linux-values]], [[adr-thread-studio-ci-job]] (the Studio's tests on Linux)
- [[bit-identical]], [[gate]], [[known-miss]], [[mutation-testing]], [[cyclic-symmetry]], [[incompatible-modes-hex8]], [[spalart-allmaras]], [[law-of-the-wall]], [[naca0012]], [[rcfd-fem]]
- [[roadmap-structural-solver]] (F-975), [[roadmap-quality-docs-and-validation]] (F-1191)
