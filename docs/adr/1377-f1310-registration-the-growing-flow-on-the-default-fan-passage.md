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

## Addendum 2 (2026-12-23): the cause is the pressure mode of `simplec`, which `face_flux` removes

**The cause.** With `simplec`, `alpha_p` = 1 and `velocity_correction = "gradient"`, all defaults of the shipped fan case, the cell velocity is corrected with the full gradient of the pressure change and the face flux with its orthogonal part only (ADR 0084). On the 73 degree faces of the default passage the difference feeds a pressure change that flips its sign in every iteration and grows by 2 to 3 % each time. It is H1, in the reading H1b.
One changed key, `solver.velocity_correction = "face_flux"`, stops it, and the run converges after 2397 iterations. The skewed faces behind the trailing plane, the long span cells and the size jump are not the cause.

**The maintainer's own fan case is not affected.** `example-projects/axial-fan/cases/fan01-passage-upwind.toml` (`c_grid`, SST) runs with the same solver settings, but nothing grows there: the change per iteration stands still at a small cycle of two iterations (table U below). `face_flux` does not remove that cycle and changes the pressure rise by 7e-6 of itself, so the case gains nothing from the key. What keeps it at `not_converged` is another matter.
The span cells of the `c_grid` are capped already. But if only the default of `span_grading` were switched, that case would be **refused**.

Platform of all flow runs: `ubuntu-24.04`, x86_64, four threads, one binary (harness 272fc2bc4, built in run 51226791064). V is in matrix 1. Matrix 1 is run 51226791064, matrix 2 is 51231340272, matrix 3 is 51239316682, W is 51241290264.

### The runs, one change each, on the default mesh (138192 cells)

"Factor" is the growth of the alternating part of the pressure change per iteration, with its 95 % interval; "class" is the registered class on the velocity residual, with its rate. 600 iterations unless stated.

| Run | The change | Factor | Mode | Class, rate |
|---|---|---|---|---|
| G | none | 1.0204 [1.0121, 1.0288] | growing | grows, 1.031 |
| **K1** | `velocity_correction = "face_flux"` | 0.9928 [0.9926, 0.9930] | **stopped** | settles |
| **K2** | `alpha_p = 0.5` | 0.9927 [0.9926, 0.9929] | **stopped** | settles |
| K2a | `alpha_p = 0.95` | 0.9874 [0.9874, 0.9875] | **stopped** | settles |
| **K5** | two non-orthogonal correctors, compensated | 0.9927 [0.9926, 0.9929] | **stopped** | settles |
| K3 | skew-corrected pressure gradient | 1.0338 [1.0297, 1.0380] | growing | grows, 1.039 |
| G1 | `n_mid = 1`: skewness 0.75 | 1.0117 [1.0094, 1.0140] | growing, guard trips at 241 | grows, 1.034 |
| C1 | `n_mid = 1` and capped | 1.0004 [1.0003, 1.0005] | growing | stalls |
| T | `trunc_te = 0.03`: skewness 3.1 | 1.0000 [0.9998, 1.0002], again with 1800 iterations | undecided twice, so **not stopped** | grows, 1.021 |
| K4 | flux term on seams and outlet | 1.0228 [1.0159, 1.0296] | growing | grows, 1.028 |
| K6 | `simple`, 0.7 and 0.3 | no window | trips at 144 | grows, 1.135 |
| K7 | `alpha_u = 0.7` | no window | trips at 118 | grows, 1.126 |
| K8 | linear solves to 1e-8 | 1.0265 [1.0211, 1.0320] | growing | grows, 1.033 |
| K9 | pseudo-time 1/20 s | 1.0254 [1.0193, 1.0316] | growing | grows, 1.033 |
| K10 | centrifugal term off | 1.0250 [1.0197, 1.0303] | growing | grows, 1.030 |
| R0 | frame and shroud at rest | 1.0234 [1.0172, 1.0297] | growing | grows, 1.011 |

In K1, K2 and K5 no alternation is left: what falls by 0.7 % per iteration is the ordinary slow part of the solution. K5 stops the mode, but its continuity stays at 4.4e-4, so it is no remedy.

T stands at a ceiling in both judged windows, with changes of 49 m/s per iteration. Before that it grows, by 1.0214 per iteration from 50 to 100, where G has 1.0297 (read from the records afterwards, not a registered window). So the shape of the cells sets how fast the mode grows; it does not decide whether there is one.

**Where it starts (A3).** In G, and in every growing run with `n_mid` 3 except K6 and K7, the change is largest inside the blade passage near the hub, cells (36, 7 to 8, 8), r = 0.105 m, z = 0.370 m. In K6 and K7 it is one or two cells away in the same passage. The band behind the trailing plane holds 0.0002 of it. In G1 and C1 it is in the last columns before the outlet, (67, 20, 11) and (67, 20, 19).

### Each rival

| | Verdict | By |
|---|---|---|
| H1 the period-two pressure mode | **holds**; one of its registered predictions missed, see below | K1 stops it, K3 does not; successive changes have a product of -1.000 |
| H1a it is the relaxation alone | refuted | K1 stops it with `alpha_p` still at 1 |
| H1b it is the unequal correction of cell and face | **holds** | K1 |
| H2 the skewness behind the trailing plane | refuted | K3 and G1 grow; the place is another |
| H3 the long span cells as such | refuted | C1 grows; the capped passage grows (D3) |
| H4 the jump of the cell size | refuted | the capped passage has the larger jump and grows more slowly |
| H5 the lagged rotation source | refuted | K9 grows; `2 Omega V / a` is at most 0.30, above 1.1 in no cell |
| H6 the pressure field of the rotation | refuted | K10 and R0 grow |
| H7 the flux term on seams and outlet | refuted | K4 grows |
| H8 loose linear solves | refuted | K8 grows |
| H9 the omitted non-orthogonal part, as stated | refuted | it says K1 does not stop the mode, and K1 does |
| H10 no steady state exists | refuted | K1 converges |

**What stays open.** K1, K2 and K5 each stop the mode alone. K2 only damps an overshoot of any origin. K1 and K5 both act on the same mismatch, one by making the cell follow the face, the other by giving the pressure equation the part that the face lacks. So the omitted non-orthogonal part feeds the mode, but only through the unequal correction.
That the mode sits at the 73 degree faces was not shown apart: no run changed the angle and nothing else. Capping lowers the angle and shortens the cells together.
C1 at 61.1 degrees still grows, by 0.04 %.

**The converged solution itself is unstable under these settings (W).** The first W started from the state of K1 at its tolerance and ended at once: that state meets the tolerance under the shipped settings too, so both settings have the same solution, and the run shows no growth or decay. W was therefore repeated from iteration 2000 of K1, before the tolerance (a deviation from the registered start).
With the settings of G the alternating part falls to 2.8e-10 Pa in 20 iterations and then grows by **1.02777 per iteration, the same in all ten blocks**, to 1.4e-3 Pa at the 600th, seven powers of ten, in the cells (37, 7 to 8, 8). So it is no matter of the start: no initial state, however good, would keep this run at the solution. 1.0278 lies inside the interval of G.
The velocity residual was still falling to 1.9e-10 there while the pressure change had already grown more than a thousandfold.

### The capped passage to convergence (A5)

| Run on the default passage, cap 3000 | End | Torque, N m | Rise, Pa |
|---|---|---|---|
| D3: capped, shipped settings | **not converged**, 3000 | -1.905e-3 | -4.002 |
| capped with `face_flux` | converged after 2407 | -4.665971e-2 | -7.070700 |
| geometric with `face_flux` | converged after 2397 | -4.662307e-2 | -6.821156 |

**Capping does not cure the default passage.** The alternating part grows by 0.18 to 0.21 % per iteration from iteration 300 to 1500. From about 1850 on it stands still: every iteration moves the velocity by up to 30 m/s, in a flow driven at 1 m/s and 6 m/s, back and forth in the same cells (36 to 37, 7, 7). The torque there is 4 % of the converged value, and steady to three digits. The reason is the same mode, since the one change to `face_flux` makes this passage converge.

Two measures read this run wrongly. In 300 iterations the class said "settles"; over 3000 it says "grows, 1.0026". The measure of amendment 2 says "stopped", because its last 200 iterations lie where the mode has reached its ceiling (factor 1.000000, an interval of 1e-9 below 1). It is not stopped: `A` is 102 Pa there, against 2.9 Pa at iteration 150. The measure has no word for a mode at its ceiling.

Converged, the capped and the geometric passage differ by 0.08 % in torque and 3.7 % in pressure rise.

### Whether the solver says so (A4)

**It reports a result.** G through `rcfd run` with the shipped cap of 6000 iterations: the run is not stopped. It ends with exit code 5 and "warning: stopped after 6000 iterations without meeting the tolerances"; the report says "Converged false".
It writes the field, the monitors and a report that lists a torque of **+0.186 N m** (the converged value is -0.0466) and an inlet pressure of -9.44 Pa. In the last 1000 iterations the torque swings between -2.37 and +2.25 N m. No message says that the residuals grew: the velocity residual was lowest near iteration 70 (3.7e-3) and passed ten times that at 172. The only hints come before the run, that the angle exceeds 70 degrees and the skewness 4.
The capped run D3 is the more dangerous one: its wrong torque stands still to three digits. This is proposed as an item of its own, below.

### The maintainer's fan case (U)

4920 cells, skewness 1.58, 78.4 degrees, 1500 iterations.

| | Residual u, p | Rise, Pa | Alternating part, last 200 | Largest change of velocity |
|---|---|---|---|---|
| U1 as shipped | 4.673e-6, 7.927e-7 | 41.56520 | 1.000000, steady at 3.1e-4 | 1.48e-2 m/s, cell 215 |
| U2 with `face_flux` | 4.520e-6, 9.012e-7 | 41.56547 | 1.000004, steady at 2.5e-4 | 1.48e-2 m/s, cell 215 |

U1 repeats the residuals of the shipped record. The cell is at the hub near the outlet, r = 0.124 m, z = 0.371 m. The harness used a speed limit of 60 m/s, which fits the shipped case (shroud at 6 m/s) but not this fan (38.9 m/s); it printed "no window", and the numbers above come from the recorded values with a limit of 389 m/s. The harness is corrected.

### The shipped case (B1)

`cases/axial_fan_sector`, 13332 cells, the only shipped fan case on this topology.

| | Converged after | Torque, N m | Rise, Pa |
|---|---|---|---|
| as it is | 356 | -4.703422e-2 | -7.683905 |
| capped | 358 | -4.663908e-2 | -8.009385 |
| change | | 0.84 % smaller | 4.2 % larger |

The mode is absent in both. `cases/axial_fan_cgrid` and both example projects are on the `c_grid`: no change of value, but see below.

### What making `capped` the default would move (B2)

Measured with the schema default switched and nothing else, `windows-latest`, runs 51231339982 and 51239316429.

1. **The settings hash does not move, though the mesh does.** `cases/axial_fan_sector`: settings `718b37f2008dc997`, toml `32af5fd5bbdd8b1f` and json `49b680695777f5df` stay; the mesh goes from `61ca579595e43d14` to `f91a93dfa0018741` (13332 cells in both). An old and a new run count as the same set-up, and an old snapshot builds the new mesh in silence. The way out is that of amendment 1: leave the key out only while it is `geometric`, or make a new, always written value the default. Either needs a rule for old snapshots without the key.
2. **Every `c_grid` case is refused** at `mesh.fan.span_grading`, the maintainer's fan case among them. `cases/axial_fan_cgrid`: mesh `961115a048c56c94`, then refused. The refusal would have to look at whether the key was written.
3. **Shipped results**: those of table B1.
4. **Tests that fail** (34 tests in 14 suites, of 39 suites run). The first nine files are in rcfd-api, the last five in rcfd-workspace:

| Test file | Failing | Why |
|---|---|---|
| `case_hashes_w48u` | h1 | the mesh hashes above |
| `span_grading_f1266` | c, n1 | they state that the default is `geometric` |
| `default_passage_runaway_f1310` | p1 | skewness of the default 7.567, then 1.597 |
| `case_facts_estimate_cgrid_adr0846` | s1, s2, n1 | `c_grid` refused |
| `case_facts_estimate_files_adr0844` | a2, a3b, a4 | `c_grid` refused |
| `fan01_validation` | h3 | `c_grid` refused |
| `fan_cgrid_case` | q6d, s1, s3, r1 and the example case | `c_grid` refused |
| `participation_checks_f1118` | e1 | digests of the reports: examples `06c1c1a01c0cb92f`, then `588e2fbb4c1bead2`; generators `365e9b67a61b8194`, then `6ad3c1c482706f38`; no new code |
| `seam_flux_w33a` | d2, d3, d4 | `c_grid` refused |
| `build_mesh_axial_fan_f1096` | e1, e2, e3, f1, f3, f4 | `c_grid` refused |
| `flow_category_regions_f1100` | c1, c2, r1, v1 | `c_grid` refused |
| `shipped_store_adr0748` | both | `c_grid` refused |
| `shipped_store_f834` | sf2 | `c_grid` refused |
| `store_plan_f834` | sf3 | `c_grid` refused |

No test of rcfd-cli or rcfd-mcp fails. `baseline_hashes` passes. The registration expected more of the listed tests to move; those not named here pass. Tests marked as ignored were not run in the copy, so what the heavy FAN-01 records would do is not measured.

### Recommendation

**Against making `capped` the default as a cure of this run-away.** The registered rule says so twice: D3 does not converge, and one solver setting that keeps the solution cures both meshes. W shows that it keeps the solution. `capped` stays a choice for a better mesh.
For a user of the `h_slit` passage the remedy today is `velocity_correction = "face_flux"`. Whether it should be the default, or be advised by a rule on steep passages, is proposed below; nothing is switched here. Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

### Checks

| Row | Result |
|---|---|
| P1 | met: 7.567 and 1.597 |
| P2 | fell away with amendment 2 |
| P3 | met: the control of both matrices equals run 51223915043 in every recorded value over 300 iterations |
| N1 | met |
| **F** | **missed** at iteration 300, 12.4 % against 10 % (addendum 1). It compares platforms, and no statement above does |
| **A1** | **missed by the letter**: H1 predicts that T grows as fast as G. It grows at the same place, at 0.72 of the pace. All other predictions of H1 are met, and each other rival has at least one that missed |
| **law of K2a** | **missed**: factor 0.987 against 0.927 plus or minus 0.02. One overshoot `m` for the whole mesh does not describe the mode |
| A2, A3 | met |
| A4 | met: stated; it reports a result, and an item is proposed |
| A5 | met: the reason is named by a run |
| B1, B2 | met |
| X | met on `windows-latest`: 39 suites of rcfd-api, rcfd-workspace, rcfd-cli and rcfd-mcp, 0 failed, among them the three named |
| MU1, MU2 | both caught, by p1 and by n1 |

One run was made that no table registers: `n_mid = 1` with `face_flux`. The mode is stopped (0.9927), as with `n_mid` 3.

Size (actual): partial; 0; 4; 1; 450000

**Decision by the rule: partial.** F, one prediction under A1 and the law of K2a missed as registered. The cause itself is named by runs that change one thing each, and W shows it on the solution. F weighs nothing on it: all comparisons are within one platform. Whether these misses should hold the item open is the lead's to judge.

**Held:** nothing. No existing test, golden, hash or default was changed. Added: `crates/rcfd-api/tests/default_passage_runaway_f1310.rs` and its mutation patch.

**Not covered:** a change of the angle alone; other topologies; turbulence, but for the one example fan; the 120 mm fan at 81 degrees; the ignored heavy tests under a switched default.

### For the lead: roadmap entries

Proposed status: partial.

> ADR 1377, 2026-12-23, partial: the flow on the default h_slit passage runs away through the period-two pressure mode of simplec (ADR 0084): cell velocity and face flux are corrected with different gradients on 73 degree faces. velocity_correction = "face_flux" alone stops it and the run converges (torque -0.04662 N m); the converged solution is unstable under the shipped settings, 1.0278 per iteration. Skewness behind the trailing plane, long span cells, size jump, rotation source, seams and linear solves are refuted, each by its own run. span_grading = "capped" only slows the mode: that run ends in a two-iteration cycle with 4 % of the torque, and converges with face_flux. Recommended against capped as the default; nothing was switched. The FAN-01 c_grid example is not affected.

> Gap: No limit of the cause itself is open. Missed as registered: the hosted run differs from the Windows run by 12.4 % at iteration 300 (limit 10 %); one prediction of the cause (truncated trailing edge grows as fast; it has 0.72 of the pace); the damping law for alpha_p 0.95. The maintainer decides on the default.

> Follow-up: A steady run whose residuals have grown says so. Deps: F-1310. Acceptance: Every limit not stated here is registered in the ADR before the run. Measured in ADR 1377: the default h_slit fan passage grows from iteration 100 on, runs to its cap of 6000 iterations, exits with code 5 and reports a torque of +0.186 N m where the converged value is -0.0466; the capped passage ends in a two-iteration cycle that moves the velocity by 30 m/s per iteration, with a torque steady to three digits and 4 % of the converged value. Neither run says so. The end of such a run, its report and its metrics name the growth or the cycle, the iteration at which it began and the cell of the largest change. Both runs above get the message, no converging run of the suite does, and the FAN-01 c_grid example with its small standing cycle is judged explicitly. The advice names velocity_correction = "face_flux" where simplec runs with the gradient correction; the closing advice of the steady guard to lower the relaxation factors is checked against ADR 1377, where alpha_u 0.7 made the growth faster (1.126 against 1.031 per iteration). What a run computes stays bit for bit.

> Follow-up: simplec on steep meshes: face_flux advised by a rule, or the default. Deps: F-1310. Acceptance: Every limit not stated here is registered in the ADR before the run. Measured in ADR 1377: on the default h_slit passage (73.4 degrees) simplec with velocity_correction = "gradient" leaves its own converged solution by 1.0278 per iteration, and "face_flux" converges; on the capped passage (61.1 degrees) the same holds, more slowly. A setup rule names the key before the run on meshes where the mode can grow, with a threshold from registered runs, among them passages that converge without it (the shipped sector at 69.6 degrees) and turbulent ones. For the maintainer's decision, nothing is switched: the ADR lists what making face_flux the default would move, with old and new values, and the iterations to convergence of every shipped steady case under both, and recommends for or against. Default bits stay.
