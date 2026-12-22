# ADR 1331: F-028 registration: the v profiles of the lid-driven cavity at Re 400 and 1000 against Ghia et al.

Status: **REGISTERED 2026-12-22, written before any code of this ADR and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f028-cavity-v-profiles.md` ([the brief](briefs/f028-cavity-v-profiles.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f028-cavity-v-profiles`, base 7e7b98342, scratch folder
`E:/projects/cfd/w49i-work/f028-cavity-v-profiles-scratch`.

Size (agent): done; 0; 1; 1; 200000

## What is missing

F-028's acceptance: "Lid-driven cavity Re=100/400/1000 matches Ghia et al. centerline profiles within 2 percent". The profiles are u on the
vertical and v on the horizontal centreline (Tables I and II of the paper). u is compared at all three Reynolds numbers, v at Re 100 only
(`crates/rcfd-fv/tests/cavity.rs`; [ADR 0060](0060-wave30b-incompressible-validation.md), "Ghia v at Re 400/1000" under what was not
obtained). No run is known to me that compared v at Re 400 or 1000 with the table, and I have seen no such number.

## The limit

The item's own: **0.02 of the lid speed on the largest absolute error over the points**, as F-028's note reads "within 2 percent" and as
`cavity.rs` applies it. The stricter limits of ADR 0060 (0.010 and 0.012) were registered there for u and for v at Re 100 on its
finest meshes; they are not limits of F-028 and are not used.

## The reference and its points

`validation-data/reference/w31c_ghia1982_v_centerline_read.csv`: Table II of Ghia, Ghia and Shin, J. Comput. Phys. 48 (1982) 387-411, columns Re 400
and 1000, read from three secondary copies ([ADR 0064](0064-wave31c-reference-reading.md); `docs/reference-data.md`, the wave 31C section). The printed
original was not read, by ADR 0064 or here. For this ADR one of the copies was read again on 2026-12-22, the gist
ivan-pi/caa6c6737d36a9140fbcf2ea59c78b3c; the file agrees with it at every point but the one of the second row below.

| Point | Finding (ADR 0064) | What is done here |
|---|---|---|
| Re 400, x = 0.9063: -0.23827 | a misprint of the printed table. The gist says "probably wrong" and the thesis marks it | **left out**. The error against the printed value is reported, without a limit |
| Re 1000, x = 0.9063: -0.5155 or -0.51500 | two copies against one | **kept**; the error counts against the reading that is further away |
| Re 400, x = 0.5: 0.05186 or 0.05188 | two copies against one | **kept**, in the same way |

Why the misprint can be told without a result of the solver: in the same column the neighbours are -0.44993 (x = 0.8594) and -0.22847 (x =
0.9453). With the printed value v would rise by 0.21 over the first 0.047, by 0.01 over the next 0.039, and by 0.036 over the 0.008 after that
(x = 0.9531): slopes of 4.5, 0.25 and 4.6. The columns of Re 100 and 1000 have no such step. No value is put in its place: none of the copies has one.

The walls x = 0 and 1 are boundary values (0) and prove nothing; they are not counted. This leaves **14 points at Re 400 and 15 at Re 1000**.

A second source for v was looked for in arXiv:1807.04896, which ADR 0060 uses for u: its Table A-1 has u only, so there is none here.

## Cases and meshes

Those of the u comparison, unchanged: unit square, lid speed 1, `cavity_2d` (uniform n x n), SIMPLEC, change below 1e-7, at most 12000 iterations;
linear upwind at Re 400, van Leer at Re 1000. The profile is sampled as in `cavity.rs`: the mean of the two cell rows beside y = 0.5 and 4-point
Lagrange interpolation, with the wall values.

| Re | Mesh of `cavity.rs`, the item's | Sequence of ADR 0060 | Limit applies on |
|---|---|---|---|
| 400 | 80 | 40, 80, 160 | 80 and 160 |
| 1000 | 128 | 32, 64, 128 | 128 |

The new test file is `crates/rcfd-fv/tests/cavity_v_profiles_f028.rs`. The test with n = 160 is `#[ignore]` as heavy; the two others are in the
normal suite if each takes at most 2 minutes on this machine when it is not loaded, otherwise they are `#[ignore]` as heavy too, like
those of `cavity.rs`. No existing test, golden or library file is changed.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| V4 | Re 400, n = 80 and n = 160: largest error of v over the 14 points | <= 0.02 on each | F-028 acceptance and note | 0.003 to 0.01 (u: 0.0033 and 0.0018) | 2 | validation |
| V10 | Re 1000, n = 128: largest error of v over the 15 points | <= 0.02 | the same | 0.004 to 0.015; largest near the minimum of v at x = 0.9063 | 1.3 | validation |
| C | every run converges | change < 1e-7 within 12000 iterations | ADR 0060 C6 | holds | exact | code verification |
| U | that the runs are those of the u comparison: the largest error of u on the same solutions, against the recorded 0.00326 (Re 400, n = 80), 0.00184 (n = 160) and 0.00444 (Re 1000, n = 128) | within 1e-4 | F-028 note; ADR 0060 addendum | 1e-5 | 10 | code verification |
| T | the largest and the RMS error of v on every mesh of both sequences, and the observed order of the RMS difference between meshes | none (reported) | the brief ("the mesh trend") | order 1.5 to 2 | n/a | solution verification |
| N | negative control: the profile at Re 400, n = 80 against the Re 100 and the Re 1000 column | > 0.02 each | the rules | above 0.1 | 5 | code verification |
| M1 | mutation: the linear-upwind face value without its gradient term (first-order upwind), committed as `cavity_v_profiles_f028.mutation.patch`; the Re 400 test must fail at V4 | caught | the rules | error 0.05 at n = 80 | 2.5 | code verification |
| Q1 | `cargo fmt --check` and clippy with `-D warnings` of `rcfd-fv`; `docs_site`; `process_report.py --check` | clean; `docs/adr/index.md` and the generated reference page may be named (the lead's) | the rules | clean | exact | code verification |

**Decision rule.** F-028 is done if V4, V10, C, U, N and M1 hold. If V4 or V10 is missed, the miss is recorded with the trend T and F-028 stays
partial; limit, meshes, points and schemes are not changed, and the missed row becomes an ignored known-miss test. A row stopped by a fault
of the test file itself is corrected and listed.

**Not covered**: the printed original of the paper; a mesh finer than 128 at Re 1000; non-uniform meshes; SIMPLE at Re 400 and 1000.

## Addendum 1: results (2026-12-22)

Commits: 48e44ce70 and 59732598f (this registration; the second corrects the kind of row U and a sentence on the misprint, before any code), cdeda58be (the
test), then the mutation patch and the `#[ignore]` of the Re 1000 test. The registered run was made once, at cdeda58be, in release, with 2 solver threads on a
machine that was fully loaded by other work.

| Id | Limit | Measured | Met |
|---|---|---|---|
| V4 | <= 0.02 on n = 80 and n = 160 | **0.00194** and **0.00518**, both at x = 0.9453 | yes, margins 10 and 3.9 |
| V10 | <= 0.02 on n = 128 | **0.01123** at x = 0.9453 | yes, margin 1.8 |
| C | change < 1e-7 within 12000 iterations | 6 of 6 meshes, 217 to 1548 iterations | yes |
| U | within 1e-4 of 0.00326, 0.00184, 0.00444 | 0.00323, 0.00184, 0.00443 | yes |
| T | none | below | reported |
| N | > 0.02 each | 0.226 against the Re 100 column, 0.161 against the Re 1000 column | yes |
| M1 | caught | v error 0.06038, fails at V4 | yes |
| Q1 | clean | `rustfmt --check` of the new file and clippy of `rcfd-fv` (all targets) clean; `docs_site` 2 passed; `process_report.py --check` names generated pages only | yes |

**T, the mesh trend of v**

| Re | n | Largest error | At x | RMS error | Largest error of u |
|---|---|---|---|---|---|
| 400 | 40 | 0.01232 | 0.8594 | 0.00874 | 0.01624 |
| 400 | 80 | 0.00194 | 0.9453 | 0.00102 | 0.00323 |
| 400 | 160 | 0.00518 | 0.9453 | 0.00260 | 0.00184 |
| 1000 | 32 | 0.07824 | 0.9063 | 0.04629 | 0.07923 |
| 1000 | 64 | 0.01337 | 0.9063 | 0.00721 | 0.01833 |
| 1000 | 128 | 0.01123 | 0.9453 | 0.00578 | 0.00443 |

The solution converges: the RMS difference of v between meshes falls from 0.00896 to 0.00215 at Re 400 (order 2.06) and from 0.03915 to
0.01226 at Re 1000 (order 1.67).

**The error against Ghia does not fall with the mesh, because the table has an error of its own there.** At x = 0.9453 the run passes through the table's value and
goes on past it: at Re 1000 -0.33636, -0.38432, -0.40311 against -0.39188. Two open sources read after the runs show which side is right
(`docs/reference-data.d/1331-F-028.part`); they set no limit:

| Re 1000, x | Ghia | rcfd, n = 128 | Botella and Peyret, spectral (copy of the University of Bonn) | Erturk et al., 601 x 601, interpolated |
|---|---|---|---|---|
| 0.9063 | -0.5155 | -0.52076 | -0.526439 | -0.5257 |
| 0.9453 | -0.39188 | -0.40311 | -0.410375 | -0.4092 |
| 0.9531 | -0.33714 | -0.34812 | -0.355321 | -0.3544 |
| 0.9609 | -0.27669 | -0.28687 | -0.293687 | -0.2929 |
| 0.9688 | -0.21388 | -0.22183 | -0.227923 | -0.2273 |

Against the spectral column rcfd is within 0.0073 at all 15 points; Ghia's own table is up to 0.0185 from it.

**What follows for the limit.** An exact solution would score about 0.0185 of the allowed 0.02 at Re 1000. A finer mesh there would therefore come closer to the limit,
not away from it: extrapolated from n = 64 and 128, v at x = 0.9453 is -0.409 with order 2 (error 0.017) and -0.415 with the order 1.35 observed at that point
(error 0.023, above the limit). The pass holds for the registered meshes, those of the u comparison, and n = 256 was not run.

**The misprint** (Re 400, x = 0.9063, not scored): rcfd gives -0.38467 (n = 80) and -0.38847 (n = 160) against the printed -0.23827, 0.146 and 0.150
apart. On every other point of that column the error is at most 0.0052 on these meshes. Had the point been scored, V4 would have been missed.

**Disclosures.** The Re 1000 test took 139 s, on the loaded machine; its time on an idle one was not measured, so by the registered rule it is
`#[ignore]` as heavy. In the normal suite only Re 400 on n = 80 runs (6 to 13 s). `rustfmt --check` was run on the one new Rust file instead of `cargo fmt`.
A web search for a second source of v was made after the results were known.

**Not run**: `--lib` of `rcfd-fv` and `baseline_hashes` (no library file is changed), a hosted gate, n = 256.

Size (agent), actual: done; 0; 1; 0; about 200000

**Decision by the rule: done.** V4, V10, C, U, N and M1 hold. No limit, mesh, scheme or point was changed after the registration.

## For the lead: roadmap entries

Status proposed: F-028 done, gap removed. The proposal is `docs/roadmap/proposals/1331-F-028.json`.

> ADR 1331, 2026-12-22, done: v on the horizontal centreline of the cavity against Ghia's Table II, limit 0.02 of the lid speed, on the meshes of the u comparison: Re 400 0.0019 (n = 80) and 0.0052 (n = 160) over 14 points, Re 1000 0.0112 (n = 128) over 15 points. The point Re 400, x = 0.9063 is a misprint of the table (ADR 0064) and was left out before the runs. At Re 1000 Ghia's table is itself up to 0.0185 from the spectral values of Botella and Peyret (secondary copy), and rcfd is within 0.0073 of them, so a finer mesh would come nearer to the limit; n = 256 was not run.
