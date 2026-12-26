# ADR 1585: diagnosis: the Linux value of cavity-coupled depends on the maths library of the machine

Status: **DIAGNOSIS 2026-12-26. Documents only: no code, test, recorded value or workflow is changed.** One question is open for the maintainer.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`, version 8.

Size (agent): done; 0; 0; 0; 0

## The question

`cavity_paths_match_registered_hashes` (`crates/rcfd-api/tests/baseline_hashes.rs`) registers 0xfa937c4ec7bcb078 for `cavity-coupled` on x86_64 Linux ([ADR 0137](0137-linux-gate-platform-values.md)). In run 51902910746 (job 160474316809) it gave 0xe1ef8e4f74bc80f8, on a branch and on unmodified main bd3a90985. The full Linux gate of 2026-12-24 (run 51637378936, commit 1b4a04d2b) had passed. Either (a) the value depends on the processor, or (b) a commit between the two moved a protected default on Linux.

## Answer

**Neither.** The commits agree with each other on every machine, and one processor gives both values. What decides is the maths library (`libm.so.6`) of the machine's system, and in it one function: `hypot`. The hosted image `ubuntu-26.04` has a build of glibc 2.43 whose `hypot` rounds some results differently. The failing job ran on that image, because `ubuntu-latest` now means it; the gate ran on `ubuntu-24.04`. No protected default has moved.

## What was run

Three hosted runs, seven jobs, 56 machine minutes, Rust 1.99.0, on a throwaway branch `gate-cavity`. Its workflow is not kept.

### Run 51919240504: both commits, four machines

Each machine built the test at 1b4a04d2b and at bd3a90985. The same two programs then ran on the machine itself and in three containers on it.

| Image | Processor | 1b4a04d2b | bd3a90985 | In containers `debian:bookworm` (glibc 2.36), `ubuntu:24.04` (2.39), `ubuntu:26.04` (2.43) |
|---|---|---|---|---|
| ubuntu-24.04 | Intel Xeon Platinum 8573C | registered | registered | registered, all six |
| ubuntu-24.04 | AMD EPYC 7763 (no AVX-512) | registered | registered | registered, all six |
| ubuntu-26.04 | Intel Xeon 6975P-C | e1ef8e4f74bc80f8 | e1ef8e4f74bc80f8 | registered, all six |
| ubuntu-26.04 | Intel Xeon 6973P-C | e1ef8e4f74bc80f8 | e1ef8e4f74bc80f8 | registered, all six |

Every cell was repeated with glibc's choice of FMA and AVX2, and then also of AVX and AVX-512, switched off (`GLIBC_TUNABLES=glibc.cpu.hwcaps=...`). No cell changed. A separate program that hashes 200000 results each of `powf`, `exp`, `ln`, `sin`, `cos`, `tanh` and `atan2` shows that the switch works in the containers and on the 24.04 machines. On the 26.04 machines it changes none of them: that library has its fused instructions compiled in.

### Run 51921570016, job `library`: only the library is swapped

On ubuntu-26.04 (AMD EPYC 9V74), one program at bd3a90985. "Plain" is the `libm.so.6` of the container `ubuntu:26.04`.

| libm | `hypot` taken from | cavity-coupled |
|---|---|---|
| the machine's | the machine's | e1ef8e4f74bc80f8 |
| plain | plain | registered |
| the machine's | plain | registered |
| plain | the machine's | e1ef8e4f74bc80f8 |
| the machine's | the machine's, through the same shim (control) | e1ef8e4f74bc80f8 |

So `hypot` alone is necessary and sufficient. Over one million fixed argument pairs the two versions give different digests. The machine's library holds 2873 fused multiply-add instructions, the plain one 1287. The call is the Givens rotation of GMRES, `h[k][k].hypot(h[k + 1][k])` in `crates/rcfd-linalg/src/solvers.rs`, which the coupled solver uses; the other four cavity paths do not differ. rcfd's own code picks no instruction set at run time here, and no dependency in `Cargo.lock` is a matrix library that does.

The package versions were 2.43-2ubuntu2.8 on the machine and 2ubuntu2.9 in the container, not equal. That the build and not this step matters rests on the fused instructions and on commit 4fb2ddaf7 (2026-11-13), which names the machine's library `amd64v3`. That commit pinned the repository's workflows to `ubuntu-24.04` because the same library broke `non_conformal` g0. What was missing is the rule for workflows that agents write themselves.

## Other recorded Linux values

All 17 integration test files under `crates/*/tests` with a Linux branch ran at bd3a90985 without their ignored tests: on ubuntu-26.04 with the machine's and with the plain libm (job `others`), and on ubuntu-24.04 (run 51924146694, AMD EPYC 9V45) as it is, without AVX-512, and without FMA and AVX2.

| Test file | 26.04, machine's libm | 26.04, plain libm | 24.04 | 24.04, no AVX-512 | 24.04, no FMA/AVX2 |
|---|---|---|---|---|---|
| `baseline_hashes`, `cylindrical_interface_w44b`, `sa_shells_linear_dynamics_bits_f630`, `design_dist_keys_f895` | fail | pass | pass | pass | pass |
| `revolved_sector_w45b`, `f894_bit_identity`, `fan01_hub_mesh_w49r`, `fan01_stall_w43c`, `example_projects_w48h`, `cgrid_w35d` | fail | pass | pass | pass | **fail** |
| `vof_bubble_refinement_w40d` | pass | pass | pass | pass | **fail** |
| `w33b_default_bits`, `fractional_step`, `w41d_tet_quality`, `tet_linux_f325`, `tetmesh_linux_f325` | pass | pass | pass | pass | pass |
| `sa_beam_opt_ins_default_f672_bits` | fail | fail | fail | fail | fail |

- Ten files, 14 tests, fail on ubuntu-26.04 for this reason alone.
- Seven files do depend on the processor as well: on one without FMA their Linux values would not come out. `cavity-coupled` is not among them. Every hosted machine met here has FMA. AVX-512 makes no difference.
- `sa_beam_opt_ins_default_f672_bits` fails everywhere and is no part of this: commit 6f3338add re-recorded H_S and H_F for Windows only, and the Linux gate already skips it (`docs/investigations/f1311-linux-gate/skip-list.tsv`).
- `non_conformal` (unit tests of rcfd-mesh) passes on ubuntu-24.04 in all three settings.

## Options

| | What | For | Against |
|---|---|---|---|
| 1 | Linux values belong to a named system: `ubuntu-24.04`. A workflow of one's own names it and never `ubuntu-latest` | true today for all repository workflows; no value, test or solver line changes | holds only while GitHub offers that image |
| 2 | The Linux jobs that compare bits run in a container with a fixed plain glibc | independent of the image: here three containers gave the registered value on all four machines | changes the gate's workflows; the time it costs is not measured |
| 3 | Record a second Linux value for the new library | tests run on both | edits `baseline_hashes.rs` and nine more files; the next library build needs a third |
| 4 | An own `hypot` in GMRES | one cause less | moves a protected default; the other nine files stay |

**Recommendation: 1 now, 2 when the image `ubuntu-24.04` is withdrawn.** Not 3 and not 4.

For option 1, a line for section 7.6 of `docs/test-process.md`, for the lead to enter:

> The recorded Linux values belong to `ubuntu-24.04`. A workflow of your own that runs tests names that image, not `ubuntu-latest`: the maths library of `ubuntu-26.04` rounds differently, and ten test files with recorded bits fail there without any fault in the code; see ADR 1585.

## Not shown

- Which argument pairs of the 60 iterations round differently, and which of the two results is nearer the exact one.
- Which functions move the other nine files; only the library as a whole was swapped for them.
- Whether tests without a Linux branch fail on ubuntu-26.04.
- Ignored tests and `f975_diagnosis` (a unit test of rcfd-fem) were not run.
- A real processor without FMA: only glibc's switch was used.

## Open questions for the maintainer

1. When GitHub withdraws `ubuntu-24.04`, shall the Linux jobs that compare bits move into a container with a fixed glibc (option 2)? Recommended: yes, with the registered values unchanged; nothing needs doing before that.
