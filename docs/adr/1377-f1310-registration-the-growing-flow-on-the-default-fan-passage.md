# ADR 1377: F-1310 registration: why the flow on the default h_slit fan passage grows, and what capped span cells as the default would move

Status: **REGISTERED 2026-12-23, written before any code of F-1310 and before any build or run.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1310-default-passage-runaway.md` ([the brief](briefs/f1310-default-passage-runaway.md)) under `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1310-default-passage-runaway`. Scratch folder `E:/projects/cfd/w49i-work/f1310-default-passage-runaway-scratch`.

Size (agent): done; 0; 4; 1; 300000

This item finds a cause. It changes no solver code, no default, no shipped case and no recorded number.

## What was read, and what was known

ADRs 0065, 0068, 0072 and, from the notes on FAN-01 in `docs/milestone-fan.md`, ADRs 0075, 0077, 0078, 0081, 0084, 0085, 0102, 0110 and 1365, the longer ones in the parts on divergence and convergence. The code of `simple.rs`, `fan_mesh.rs`, `fan_case.rs`, `runctl.rs` and the divergence guard. Nothing was built or run.

**Known when this was written: F1 of ADR 1365**, one run each on 138192 cells (torque in N m, pressure rise in Pa, normalised residuals):

| Iteration | default: torque, rise, u, p | capped: torque, rise, u, p |
|---|---|---|
| 50 | -3.86e-3, -13.3, 4.2e-3, 1.4e-2 | -9.57e-3, -14.1, 3.2e-3, 6.9e-3 |
| 100 | 6.03e-3, -9.02, 4.8e-3, 5.4e-2 | -1.86e-2, -11.0, 1.5e-3, 4.5e-3 |
| 200 | 4.42e-1, 35.1, 6.4e-2, 5.6e-1 | -2.90e-2, -8.56, 7.0e-4, 4.4e-3 |
| 300 | 1.62, 174, 2.3e-1, 4.7e-1 | -3.63e-2, -7.71, 4.7e-4, 5.1e-3 |

Two things in this table were not said in ADR 1365. The growth is slow, about 2.6 % per iteration between 100 and 200, so it is not a scheme that fails at once. And on the capped passage the **pressure** residual does not fall: 4.3e-3 at 150, 5.1e-3 at 300. Capping may cure the growth or only slow it; row D3 decides.

**What the repository knows of growing SIMPLE runs:**

- ADR 0077: `linear_upwind` and `tvd_van_leer` diverge on the FAN-01 passage within 10 iterations. Not this case: the shipped case is `upwind`.
- ADR 0084: `simplec` with `alpha_p` = 1 has a **period-two pressure mode** on strongly non-orthogonal faces. The cell velocity is corrected with the full pressure gradient, the face flux with its orthogonal part only. Sheared channels diverge from 55 degrees. `solver.velocity_correction = "face_flux"` removes the mode and keeps the solution. The shipped case has these settings, and the default passage 73.4 degrees.
- Against it as the whole answer: `cases/axial_fan_sector` has 69.6 degrees and converges.
- ADRs 0083 and 0110: other FAN-01 passages oscillate without growing, away from the worst faces; the causes tried there were falsified one by one.
- ADRs 0085 and 0110: the lagged rotation source was suspected twice and was not the cause; the single-cell model needs `x = 2 Omega V / a > 1.1`.
- ADR 0102: `simplec` leaves out a flux term on periodic seams and pressure outlets; `solver.simplec_boundary_compensation` adds it.
- ADRs 0065 and 0072: the seam mass mismatch and the leak of the moving shroud change results by parts in a thousand; neither made a run grow.

**From the code.** With `upwind` and no non-orthogonal correctors the kernel computes no velocity gradient, and the pressure equation has only its orthogonal part. The skewness then has one large way in: the Green-Gauss **pressure gradient of the cell**, whose face value is taken where the line between the centres meets the face, not at the face centre. In a cell of height `h` with an offset `s` along the span, a span gradient of the pressure appears as a false gradient across the cell, `s/h` times as large. Behind the trailing plane `s/h` is of the size of the skewness, 7.6. `solver.pressure_interpolation = "skew_corrected"` acts on this and on nothing else.

## Rival explanations, and the run that tells them apart

| | Explanation | What it predicts, that others do not |
|---|---|---|
| H1 | period-two pressure mode on non-orthogonal faces | K1 stops it, K3 does not; the change of the pressure alternates in sign; T (skewness 3.1, still 71 degrees) grows as fast as G |
| H2 | skewness behind the trailing plane, through the pressure gradient of the thin cells | K3 and G1 stop it; T grows more slowly; it starts in the band behind the trailing plane |
| H3 | the long span cells as such | G1 still grows, C and C1 do not |
| H4 | the jump of the cell size along the span | C grows more than G, since its jump is larger (2.25 against 1.60) |
| H5 | the lagged rotation source in large cells | `x > 1.1` in some cell; K9 stops it; it starts there |
| H6 | the pressure field of the rotation, feeding H2 | K10 and R0 stop it as well as K3 |
| H7 | the flux term missing on seams and outlet | K4 stops it; it starts at a seam or at the outlet |
| H8 | loose linear solves on cells of aspect ratio 810 | K8 stops it |
| H9 | the omitted non-orthogonal part of the pressure equation | K5 stops it, K1 does not |
| H10 | the flow has no steady state | no setting that keeps the equations settles (K1, K2, K8, K9) |

H4 is already in trouble from F1. H1 and H2 can both act through the correction of the pressure; K3, G1 and T separate them.

## The runs

Flow, boundaries and solver keys are those of `cases/axial_fan_sector`; a run differs from G in what its line says and in nothing else. All start from the case's own initial state.

**The mesh.** The growth must be shown by a mesh that keeps what the default mesh has behind the trailing plane: `n_mid` 3, the first cell height from `y_plus`, and span cells as long as the default's. Candidates, coarsest first (`n_up`, `n_chord`, `n_down`, `n_side`, `n_gap`; all with `n_mid` 3, `n_span` 22, `n_bl` 2, every other key at its default):

- M3: 8, 10, 8, 8, 8; 14160 cells
- M2: 10, 12, 10, 10, 8; 21288 cells
- M1: 14, 16, 14, 12, 10; 36960 cells
- D: the default itself, 138192 cells

D1 below runs first. The first candidate that meets P1 and P2 (a) to (d) is the mesh `M` of all further runs; P2 (e) is judged at the end. If (e) fails, or if no candidate qualifies, the coarse runs do not count for A1 and the runs are G, C, G1, T, K1, K2, K3 and K9 on D, 300 iterations each.

**On the mesh `M`, 600 iterations each:**

| Run | The one change |
|---|---|
| G | none (`span_grading = "geometric"`); run twice |
| C | `span_grading = "capped"` |
| G1, C1 | G and C with `n_mid = 1`: skewness 0.75 on the default mesh, same span cells and same jump |
| T | `trunc_te = 0.03`: skewness 3.1, angle 70.8 on the default mesh, same span cells |
| K1 | `velocity_correction = "face_flux"` |
| K2 | `alpha_p = 0.5` |
| K3 | `pressure_interpolation = "skew_corrected"` |
| K4 | `simplec_boundary_compensation = true` |
| K5 | `non_orthogonal_correctors = 2` with `simplec_non_orthogonal_compensation = true` |
| K6 | `algorithm = "simple"`, 0.7 and 0.3 |
| K7 | `alpha_u = 0.7` |
| K8 | linear solves to a relative 1e-8, set on the solver in the test |
| K9 | `pseudo_mode = "physical"`, `pseudo_dt` = 1/20 s |
| K10 | `centrifugal = false` |
| R0 | frame and shroud at rest |

K1, K2, K8 and K9 keep the solution and change only the way to it (ADRs 0084 and 0110). The others also change the discrete solution or, in R0, the flow; they show what the growth needs, not what a user should set.

**Afterwards, on `M`:** W, the converged state of the first of K1, K2 and K9 that converges, continued for 600 iterations with the settings of G: growth means the solution itself is unstable under these settings, none means a start-up growth. V, the case G through the driver of `rcfd run` with the shipped cap of 6000 iterations.

**On D:** D1 G and D2 the decisive change of the settings and of the mesh, 300 iterations each; D3 the capped passage to convergence, cap 3000 iterations.

**What is recorded** in every iteration: the residuals, continuity, torque, pressure rise, the largest change of velocity and of pressure with its cell `(i, j, k)` and place, the share of the squared change in each region, and the sign of the product of two successive changes of the pressure. The regions: the two columns behind the trailing plane in the blade band; the same ahead of the leading plane; blade walls; tip gap; hub and shroud layers; seams; inlet and outlet columns; the rest. For G also `x` of every cell.

**Classes**, on the residual of the velocity. *Grows*: it reaches 10 times its smallest value so far, or a guard trips. *Settles*: it does not grow and ends at most at 0.2 of its value at iteration 50. *Stalls*: neither. These are thresholds of this protocol, in the manner of ADR 0084, not accuracy limits. They were set knowing F1, where the default reaches more than 50 times and the capped passage 0.144. The *rate* is the mean growth factor per iteration from 2 to 10 times the smallest value.

## Checks

`crates/rcfd-api/tests/default_passage_runaway_f1310.rs`. "Row n" is the row of the tolerance table ([the table](../process/tolerances.md)).

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| P1 the mesh `M`, before any flow: skewness with geometric and with capped span cells | `>= 6`; `<= 4` | the default has 7.57; the quality limit of ADR 1365 Q | 7.5; 3 | 1.3 | code verification |
| P2 the same growth as on D: (a) G grows and C does not; (b) rate less 1, ratio to that of D1; (c) region with the largest share in the window of the rate; (d) sign of successive changes; (e) class under each change of D2 | as said; within `[0.5, 2]`; same; same; same | the brief ("how you know that it is the same growth"); thresholds of this protocol | as said | 2 | code verification |
| P3 G run twice on `M` | equal residuals, bit for bit | tolerances row 1 | equal | exact | code verification |
| N1 control of the locator: a change put into a cell of each region by hand | that cell and that region named | negative control of P2c | as said | exact | code verification |
| A1 the cause: one explanation has all its predictions met, and each other one has at least one missed | as said | acceptance ("the ADR names the cause") | H1 or H2 | none | code verification |
| A2 the skewness, the size jump and the solver settings are separated: class and rate of G, C, G1, C1, T and K1 to K10 | a class for every run | acceptance | as in the table | none | code verification |
| A3 the cells where the change grows first, on `M` and on D | named with indices and place | acceptance | the band behind the trailing plane | none | code verification |
| A4 the end of V: state, exit code, message, files written, and whether torque and pressure rise are among them | stated | acceptance | `not_converged`, exit 5, results written, no word on growth | none | code verification |
| A5 D3: converged to the shipped 1e-10, or the reason named by a run | one of the two | acceptance | open: the pressure residual did not fall in F1 | none | code verification |
| B1 `cases/axial_fan_sector`, the one shipped case on this topology, as it is and capped, both converged: torque and pressure rise | both converged; the change stated | acceptance; ADR 1365 S1 | open | none | solution verification |
| B2 the sources with the default switched, in a copy: the tests of the list below that then fail, with old and new values | every failure listed | acceptance | see below | none | code verification |
| X `baseline_hashes`, `case_hashes_w48u`, `span_grading_f1266` on this branch | 0 failed | rules 3 and 7 | 0 failed | exact | unchanged default output |

P1 and N1 stay in the suite; the flow runs are ignored tests, heavy.

**Mutations**, on a copy: MU1 the case key `span_grading` is not passed on (P1; committed); MU2 the locator reports the cell of the smallest change (N1).

## What would move if `capped` became the default

By reading; B2 measures it, with a copy whose schema default is switched and nothing else.

- **Moves:** the mesh of `cases/axial_fan_sector` and all its results; its line in `case_hashes_6867e40.txt` (mesh `61ca579595e43d14`); the tests that build this topology without the key: in rcfd-api `fan_sector`, `seam_flux_w33a`, `mrf_cyclic_seams_w44c`, `rotating_foundation`, `fan01_validation`, `fan01_diagnosis_w35c`, `fan01_rotor_frame_w36c`, `w35b_*`, `w36b_limiter`, `wall_velocity_consumers_f1271`; `study_build_parameter_f1101` (rcfd-cli); `design_build_parameter_f1292`, `inspect_mesh_families_f1158`, `refine_built_mesh_f1099` (rcfd-mcp); `build_mesh_axial_fan_f1096`, `span_grading_f1266` (rcfd-workspace, and its namesake in rcfd-api). Most compare no stored number and may pass.
- **Does not move:** both `axial-fan` example projects and `cases/axial_fan_cgrid` (`c_grid`); callers of the library functions of `rcfd-mesh`, which pass their own options, among them the 120 mm fan tests; `baseline_hashes`, which has no fan.
- **Breaks:** `fan_case.rs` refuses `capped` with `c_grid`. With `capped` as the default every `c_grid` case would be refused, unless the refusal looks at whether the key was written.
- **Goes unnoticed:** the key is left out of the settings hash and of the written case while it has its default. After a switch an old run without the key and a new one have the same settings hash on different meshes, and an old snapshot, opened again, builds the new mesh. B2 records both hashes.

**Rule for the recommendation.** For the switch, if G grows on D, D3 converges, and the two items above ("breaks", "goes unnoticed") have a stated remedy. Against it, if D3 does not converge or if one solver setting that keeps the solution cures both meshes, since then the mesh is not what needs changing. The decision is the maintainer's in either case.

## What the programme costs

From F1: about 100 iterations in 200 s on 138192 cells on the shared machine, so 1.5e-5 s per cell and iteration. An estimate, not a result.

| Part | Runs | One run | Serial |
|---|---|---|---|
| the choice of the mesh | 6 | 2 to 6 min | 22 min |
| changes on `M` (M2) | 15 | 3 min | 48 min |
| W, V | 2 | 3 and 32 min | 35 min |
| D1, D2 | 3 | 10 min | 30 min |
| D3 | 1 | up to 100 min | 100 min |
| B1 | 2 | 2 min | 4 min |

About 4 hours one after the other. Four processes of four threads each may bring it to about 2 hours; D3 sets the lower end. V and D3 are the two that are longer than a few minutes. B2 needs one more build in a target folder of its own and the listed tests, not timed. If only D shows the growth, the eight runs there take 80 min in place of the 15.

## Decision rule

**Done** if P1 to P3, N1, A1 to A5, B1, B2 and X meet their limits. **Partial** if no single explanation is left (A1), with the ones still standing named, or if another row misses. A row that misses is recorded with its limit. Two causes that are both needed (each stops the growth alone, and the predictions of both are met) are reported as such, and A1 then counts as missed.

## If a growing run is reported as a result

By reading, V will not be stopped: the guard of ADR 0077 trips when continuity grows by 1e6 within 50 iterations, or at 1e6 times the reference speed. In F1 continuity grew by about 150 in 250 iterations. If V confirms it, this is proposed: "A steady run whose residuals have grown says so". Acceptance: the end of the run and its metrics name the growth, the iteration it began at and the cell; no converging run of the suite gets the message; what a run computes stays bit for bit.

## Not covered

A fix of the solver; other topologies; turbulence; any statement about the accuracy of the torque. The 120 mm fan, which has 81 degrees also with capped cells (ADR 1365), is not run; whether the cause found here acts there is for a later item.

## Open question for the maintainer

Should `capped` become the default of `mesh.fan.span_grading`? The recommendation comes with the results, by the rule above.

## Amendment 1 (2026-12-23): the runs are hosted, F1 comes first, and what a switch would hide

Written before any build or run, on the lead's decision of 2026-12-23. No limit above is changed.

**Place.** All runs go to GitHub's runners, by a temporary workflow on the branch `gate/f1310-passage`, which is deleted afterwards. The branch of the item gets no workflow. One job builds the test binary once; each variant is a job of its own, at most 12 at a time, four threads each, with a time limit. This machine only checks that the code compiles. The flow runs use
`ubuntu-24.04`. X, B2 and the mutations use `windows-latest`, where the recorded hashes were made. F1 of ADR 1365 ran on the maintainer's Windows machine. The platform stands beside each number.

**Long runs.** V and D3 stop themselves before their job's limit and write a checkpoint, from which a second job can go on.

**F1 first.** The default and the capped passage on D, 300 iterations, before any other run:

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| F the hosted runs against F1 of ADR 1365, at every 50th iteration: (a) torque and pressure rise at 50 and 100, both passages; (b) the same from 150 to 300, capped; (c) the same from 150 to 300, default; (d) residual of the velocity; (e) the classes | relative `<= 2e-2`; `<= 2e-2`; `<= 0.1`; ratio within `[0.8, 1.25]`; default grows, capped does not | the lead ("register how close"); thresholds of this protocol. The linear solves stop at a relative 1e-3, and a growing run also enlarges a difference of platform and of thread count | 1e-3; 1e-3; 1e-2; 1.01 | 10 | code verification |

These two runs are D1 and the first 300 iterations of D3. If F misses, no further run starts and the lead is told.

**Rivals.** The addendum says of each of H1 to H10 whether it holds or is refuted, and by which run. If two changes each reduce the growth and neither stops it, or two explanations stay, the run with both changes is made beside the one with each.

**What moves: this comes first in the list.** `mesh.fan.span_grading` is left out of the settings hash, and of the written case, while it has its default. If only the default is switched, a case without the key keeps its hash and gets another mesh. An old and a new run then count as the same set-up, and an old snapshot opened again builds the new mesh, with nothing to show it.
The way out, either of:

1. the hash and the written case omit the key when it is `geometric`, the value of every run made so far, and no longer when it has its default; a case that takes the new default then carries `capped` in both;
2. a new value, say `auto`, that is the default and is always written and hashed.

Both change the settings hash of every case with a `mesh.fan` table that takes the new default, as they should. Way 1 still leaves an old snapshot without the key to be read as `geometric`, which needs its own rule in the reader; way 2 has the same need. B2 records the hash of `cases/axial_fan_sector` with the default switched and nothing else done: by reading, unchanged, on a changed mesh.

## Addendum 1 (2026-12-23): F1 repeated hosted; row F misses in one number, and the runs stop there

Run 51223915043 of the temporary workflow, `ubuntu-24.04`, x86_64, four threads, harness 8bb04eaca. Two flow runs of 300 iterations on D, 8 minutes each. F1 of ADR 1365 ran on Windows.

**Row F.**

| Part | Limit | Measured | Met |
|---|---|---|---|
| (a) torque and rise at 50 and 100, both passages | `<= 2e-2` | equal in all seven digits | yes |
| (b) the same, 150 to 300, capped | `<= 2e-2` | equal in all seven digits | yes |
| (c) the same, 150 to 300, default | `<= 0.1` | 0 to 200; at 250: 2.7e-2 and 6.1e-2; at 300: 6.0e-3 and **0.124** (195.6 Pa against 174.1) | **no** |
| (d) residual of the velocity, ratio | `[0.8, 1.25]` | 1.00 to 200, 0.94 at 250, 0.876 at 300 | yes |
| (e) classes | default grows, capped does not | grows, settles | yes |

The limit stays and F is missed. By amendment 1 no further run starts until the lead has decided. The two runs agree to every printed digit for 200 iterations, through the whole window in which the growth is measured. They part after it, when speeds have passed 60 m/s in a flow driven at 1 m/s and 6 m/s.

**What the two runs show already.** Not yet the cause: no change of one thing has been run.

- Successive changes of the pressure have opposite signs in both passages: the normalised product is -0.99 from iteration 10 and -1.000 from 100. That is a period of two iterations, the sign that H1 predicts.
- The change is largest **inside the blade passage near the hub**: velocity in the cells (36, 7 to 8, 8), at r = 0.105 m, z = 0.370 m, pressure at the hub beside the blade, (36, 19, 0). The band behind the trailing plane, with the skewed faces, holds 0.0002 of it. That speaks against the place H2 predicts.
- **The capped passage has the same mode in the same place, and there it grows too**: the largest change of the velocity per iteration falls to 0.77 m/s at iteration 75 and rises to 1.28 m/s at 300, by 1.0022 per iteration, against 1.028 on the default. Its falling velocity residual hides this. Capping has slowed the growth and has not removed it, on this evidence.
- `2 Omega V / a` is at most 0.26 and 0.13, nowhere above 1.1: the condition of H5 is not met in any cell.

**The classes are not sharp enough.** The registered class calls the capped run "settles" while its mode grows. The classes stay as registered; a second measure is needed beside them.

**The meshes, P1.** M3: skewness 12.09, capped 4.95, missed. M2: 12.09 and 3.17; M1: 12.09 and 2.13, both met. Their angles are 81.8 and 79.2 degrees geometric, 81.8 and 71.2 capped, against 73.4 and 61.1 on D. So they are worse than the default in the very quantity H1 needs.

**Proposed as amendment 2, not in force:**

1. The limit of F (c) applies up to iteration 200. The miss stays recorded.
2. All runs go on D itself: 300 iterations take 8 minutes there, so no coarser mesh and no proof of likeness is needed. P2 falls away with it. 600 iterations for each run of the table.
3. Beside the class: the *mode*, the mean growth per iteration of the largest change of the pressure over the last 100 iterations with a normalised product below -0.9. Above 1 the mode grows, whatever the class says. No such iterations: the mode is absent.
4. D3 stays, and the capped passage is also run with the decisive change of the settings.

## Amendment 2 (2026-12-23): the programme goes on, with its own control and an exact measure of the mode

Written on the lead's decision of 2026-12-23, after the two runs of addendum 1 and before any other flow run.

**Row F stays missed**: 12.4 % against 10 % at iteration 300, equal in every digit up to 200. Its limit is not narrowed. The programme goes on all the same, because every variant is compared with the default run of the same platform and the same binary (run 51223915043, or its repeat, which each matrix contains), not with the Windows numbers.
Agreement across platforms is therefore not needed for the cause. How the miss bears on the status is judged at the end.

**All flow runs are on D**, 600 iterations unless stated. P2 falls away: there is no coarser mesh whose growth must be shown to be the same. P1 and P3 are applied to D: P1 is the quality of D and its capped twin; P3 compares the control of a matrix with run 51223915043 over 300 iterations.

**The measure of the mode**, reported beside the class:

- *Field*: the pressure `p` of every cell of the mesh, unweighted, after each iteration `n`. `d(n) = p(n) - p(n-1)`.
- *Alternating part*: `a(n) = (d(n) - d(n-1)) / 2`, *smooth part* `s(n) = (d(n) + d(n-1)) / 2`. A change that flips its sign every iteration is wholly in `a`, a steady drift wholly in `s`. `A(n)` and `S(n)` are their root mean squares over the cells.
- *Window*: the last 200 iterations of the run. If `A` has fallen below 1e-6 of `A(10)` before, the 200 iterations up to that one, and none before 11: below it `A` shows the tolerance of the linear solves. If the run trips or a speed passes 60 m/s (ten times the shroud's), the 100 iterations before that: from there the growth is no longer that of a small change.
- *Factor*: the window is cut in 10 blocks of equal length; in each the slope of `ln A` over `n` is fitted; `g` is the exponential of the mean slope. Its interval is the mean slope plus and minus 2.262 standard errors of the ten slopes (95 %, 9 degrees of freedom).
- **Stopped**: the whole interval of `g` below 1, and the same for the factor of `S`. **Growing**: the whole interval of `g` above 1. **Undecided**: 1 lies inside; the run is made once more with 1800 iterations and judged on its own last 200; if 1 still lies inside, it is *not stopped*.
- **Slower is not stopped.** A run with `g` below the control's and not below 1 is called *slowed*, with both numbers. Only *stopped* counts as "stops it" in the table of rivals.

Tests of the measure, in the suite: synthetic changes with factors 1.002, 0.998 and 1.03 on top of a decaying drift give growing, stopped and growing, with the factor inside its interval; a mode that ends at a floor is judged before the floor.

**The registered class of the capped run was wrong.** It says "settles", because the velocity residual falls; the largest change of the velocity grew at the same time by 0.22 % per iteration. The class is still reported, and this is stated wherever it stands.

**Two readings of H1.** An overshooting pressure update has the factor `1 - alpha_p m` with `m` above 2. The control's 1.028 gives `m` = 2.028, the capped passage's 1.0022 gives `m` = 2.002.

| | Reading | Test |
|---|---|---|
| H1a | the overshoot comes from the relaxation: `alpha_p` = 1 is too much for this pressure equation, whatever the velocity does | K1 (`face_flux`, `alpha_p` 1) does not stop it |
| H1b | it comes from the coupling: the cell velocity is corrected with another gradient than the face flux | K1 stops it with `alpha_p` still at 1 |

A smaller `alpha_p` damps an overshoot of any origin, so K2 (0.5) alone cannot tell the two apart. K2a, `alpha_p = 0.95`, tests the law itself: predicted factor 0.927, `|1 - 0.95 * 2.028|`, accepted within 0.02 (a threshold of this protocol).
If both K1 and K2 stop the mode, what stays open is which part of the mismatch feeds it, the non-orthogonal faces or the width of the cell gradient, since `face_flux` removes both; C1 and K5 bear on it, and the addendum says how far.

**Order.** First matrix, at most 12 jobs at a time: the control G; the four deciding runs K1, K2, K3, G1; K2a; the capped passage to convergence (D3, cap 3000) and the same with `face_flux`; V; `cases/axial_fan_sector` as it is and capped (B1, 2000). Second matrix: the control again, C1, T, K4 to K10, R0, W. H1 to H10 are judged when both are in.

**The maintainer's own fan case**, `example-projects/axial-fan/cases/fan01-passage-upwind.toml`: `c_grid`, `simplec`, `upwind`, SST, `alpha_p` and `velocity_correction` at their defaults, so the same settings as here on another mesh. Its shipped run ended `not_converged` after 1500 iterations with residuals of 4.7e-6 and 7.9e-7.
U1 is that case as shipped, U2 with `face_flux`, 1500 iterations each, with the same measure. Reported without a limit. Nothing in the project is changed.
