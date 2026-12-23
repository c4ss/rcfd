# ADR 1393: F-1316 registration: `face_flux` is advised before the run on steep faces

Status: **REGISTERED 2026-12-23, written before any code of F-1316 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1316-steep-faces-advice.md` ([the brief](briefs/f1316-steep-faces-advice.md)) under `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1316-steep-faces-advice` off 6510de183. Scratch folder `E:/projects/cfd/w49i-work/f1316-steep-faces-advice-scratch`.

Size (agent): done; 0; 1; 0; 300000

## The angle alone cannot be the rule

Steady `simplec` with `velocity_correction = "gradient"` (both defaults) can run away on steep faces; `face_flux` cures it (ADR 0084, ADR 1377). The brief asks for a warning above an angle. Before this text, the meshes of the shipped cases and of the runs of ADR 1377 were measured by a temporary test on a gate branch; no flow was run. How each case behaves was known from ADR 1377 and ADR 1387.

| Case | Steepest face | Faces over 55 degrees, over 70 | Behaviour |
|---|---|---|---|
| `naca0012-aoa2`, `-aoa4` and their rotated twins | 80.3 | 82, 12 | settle |
| `cases/axial_fan_cgrid` | 79.7 | 700, 288 | settles |
| FAN-01 example | 78.4 | 1049, 114 | stands in a harmless cycle, no growth; `face_flux` gains nothing |
| `cases/axial_fan_sector` | 69.6 | 49, 0 | settles |
| default passage | 73.4 | 398, 4 | **runs away** |
| default passage, capped | 61.1 | 320, 0 | **runs away**, slowly |
| ramp of 60 degrees, viscosity 0.5 (ADR 1387) | 59.8 | 151 | **leaves its solution** |

The cases that settle have steeper faces, and more of them, than the ones that run away. Every angle that catches the default passage also warns on six shipped cases that need nothing. A second measure, the ratio of the full to the orthogonal pressure operator of a cell, was tried as well and does not separate them either: its largest value is 2.46 in the sector that settles and 2.34 in the passage that does not.

## What separates them

ADR 0084 found the mode in the viscous part of the iteration: it needs no convection, and it is there in the Stokes limit. So the size of the cells against the viscosity should count. With `Re_f = U d / nu` for an internal face, `d` the distance of its two cell centres and `U` the largest speed prescribed:

| Case | Faces of 55 degrees or more: smallest `Re_f` | with `Re_f` below 0.5 |
|---|---|---|
| the five passages of ADR 1377 that run away | 0.08 to 0.13 | 228 to 292 |
| ramps of 58 and 60 degrees, viscosity 0.5 | 0.11 | all, 78 and 136 |
| `axial_fan_sector`, capped twin | 0.61, 0.61 | 0 |
| `axial_fan_cgrid` | 1.5 | 0 |
| FAN-01 example | 50 | 0 |
| NACA cases | 11000 | 0 |

The default passage and the shipped sector are the same flow on a fine and on a coarse mesh; only the second settles.

This is fitted to known cases, and the gap from 0.13 to 0.61 is not wide for the sector. The runs below therefore change the viscosity alone, on the same meshes, and must turn each kind of case into the other.

## The rule SV306

A warning, category `solver`, path `solver.velocity_correction`, fix `face_flux`, for a case that the steady incompressible solver runs, with `algorithm = "simplec"` and `velocity_correction = "gradient"`, if one of these holds for the internal faces of 55 degrees or more (the angle at which ADR 0084 saw the first blow-up; `STEEP_FACES` of ADR 1387):

- **(a)** at least one has `Re_f` below 0.5;
- **(b)** they are at least a quarter of all internal faces. This is the evenly sheared mesh, where ADR 0084 and ADR 0081 measured the blow-up from the start also at a cell Reynolds number of 10 (channel B). The largest share in a shipped case is 7 %.

`nu` is the molecular viscosity. `U` is the largest speed among the initial cells and the boundary values of the simulation as built, so expressions, moving walls and the frame's walls count. `U` = 0 (a flow driven by a force or by heat alone): (a) says nothing.

**The message** names the number of steep faces, the steepest one with its angle and place, how many meet (a), and the cure. It calls itself a risk and not a prediction.

**Where.** It needs a built simulation, like SV301 and SV302 (ADR 0172), and joins their list: `rcfd check`, `--check-only`, the start of `rcfd run`, of a chain stage and of `run_headless`, `check_case_headless`. `validate_case` builds the simulation too and gets the same rule. `rcfd validate` builds none and does not show it.

**Existing tests that look at this.** `rules_w19c` E2 allows only SV101 and SV103 as warnings on the repository's own case texts. It evaluates the static rules, so it does not see SV306, as it does not see SV301 and SV302. `validate_case_corrected_f1032` V3 wants the SV codes of `validate_case` on the shipped examples to equal those of the static rules: it stays true exactly as long as SV306 is silent on every shipped example. `setup_warnings_w49j` LH3 wants no hint from `steady_guard_hint` for an inner cell of a channel sheared by 70 degrees: that function is left alone.

## The guard's advice

The guard of ADR 0077 closes with "lower the relaxation factors (solver.alpha_u, solver.alpha_p) or use a more dissipative convection scheme". Where the rule above holds, this is replaced by: set `solver.velocity_correction = "face_flux"`; lowering `alpha_u` made this growth faster (ADR 1377: guard trips at 118 and 144). Everywhere else the text stays, letter by letter; `hint_w49j` pins it. The limiter's hint of ADR 0172 keeps its precedence.
For `algorithm = "simple"` the same replacement is made **if and only if** run T4 below does not trip and T3 does. SV306 itself stays with `simplec`.

For which patterns the old advice holds is shown by a pair of runs each:

| Pattern | Run that trips | With the advice followed |
|---|---|---|
| steep and viscous | T1: default passage, `alpha_u` 0.7 (K7) | T2: the same with `face_flux` |
| the same with `simple` | T3: `simple`, 0.7 and 0.3 (K6) | T4: the same with `face_flux` |
| relaxation too weak, orthogonal mesh | T5: cavity 20 x 20, `simple`, 0.95 and 0.8 | T6: 0.7 and 0.3 |
| convection scheme not dissipative | T7: found by trying, an orthogonal mesh with `central` at a high cell Reynolds number | T8: the same with `upwind` |
| `coupled` | T9: the inviscid cavity of `w36b_coupled_guard` G2 | T10: lower factors; T11: `upwind` |
| wall cell under unlimited `linear_upwind` | ADR 0171: neither helps, the limiter does; its hint is there already | |

## Checks

Hosted flow runs, `ubuntu-24.04`, four threads, by `rcfd run`; at most three jobs at a time, on a gate branch that is deleted afterwards. "Settles": exit 0, or no `residual_growth` and no trip and both residuals at the end within ten times their lowest. "Runs away": a trip, `residual_growth`, or both residuals above 1e-2 at a cap of 600.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| S1 SV306 by `rcfd check` on every shipped steady case | silent on all | acceptance 1 | silent | 0.61 against 0.5 | code verification |
| S2 the default passage, its capped twin, the ramp of 60 degrees at viscosity 0.5, a channel sheared by 60 degrees | warned, by (a), (a), (a), (b); count, steepest face and fix named | acceptance 1 | as said | 0.13 against 0.5 | code verification |
| S3 the coarse sector with viscosity 0.02, 0.04, 0.08, 0.2; ramps of 45, 55 and 60 degrees with 0.05, 0.1, 0.2, 0.5, 1; cap 600: none that is silent and has faces of 55 degrees runs away | 0 | the claim of this ADR | 0 | none | code verification |
| S4 the coarse sector at viscosity 0.08 (`Re_f` from 0.15) | warned, and runs away | the same, hold-out | open | none | code verification |
| S5 the default passage at viscosity 0.0025 (`Re_f` from 0.62), cap 1000 | silent, and does not run away | the same, hold-out | open | none | code verification |
| S6 every warned case of S3 to S5 with `face_flux` | settles | the advice must help | settles | none | code verification |
| S7 warned cases of S3 that settle all the same | counted, no limit | honesty of the warning | a few | none | code verification |
| V1 the guard's text in T1; the texts of T5 and of T7 | names `face_flux`, does not say "lower the relaxation factors"; the old text, letter by letter | acceptance 2 | as said | exact | code verification |
| V2 T2; T6; T8 | do not trip | acceptance 2 | do not | none | code verification |
| F1 `face_flux` against `gradient` on `axial_fan_sector`, `axial_fan_cgrid`, `sst_channel` (tolerance 1e-10 to 1e-12): relative distance of velocity and of pressure, root mean square over the cells | `<= 1e-6` | acceptance 4; ADR 0084 A5 found 2e-9; threshold of this protocol | 1e-8 | 100 | code verification |
| F2 the same on the other shipped steady cases that accept the key and converge (tolerance about 1e-5) | `<= 1e-2` | acceptance 4; threshold of this protocol | 1e-3 | 10 | code verification |
| F3 iterations with `face_flux` over those with `gradient`, each case of F1 | `<= 1.5` | acceptance 4 ("its cost"); threshold of this protocol | 1.0 | 1.5 | code verification |
| B every shipped steady case, base and branch | exit code and all files equal byte for byte, status stream without wall times | acceptance 3 | equal | exact | unchanged default output |
| X `baseline_hashes`, `case_hashes_w48u`, `hint_w49j`, `setup_warnings_w49j`, `w35b_steady_guard`, `rules_w19c`, unit tests of `rcfd-api`, `validate_case_corrected_f1032`, the MCP goldens; hosted `windows-latest` | 0 failed | rules 3 and 7 | 0 | exact | unchanged default output |

**In the suite:** S1 and S2 on the shipped files and small meshes, the three conditions of the rule each changed alone, V1 on the ramp and on the cavity, `validate_case` on the ramp.

**Mutations:** MU1 the rule ignores the Reynolds number (S1; committed). MU2 the guard keeps the old advice (V1).

## Decision rule

**Done** if every row meets its limit. **Partial** otherwise, with the miss named. If S1 fails, no shipped case is taken out and no number is moved: the rule goes back to the lead. If S4 or S5 misses, the Reynolds number is not the reason it is said to be; the rule is then reported as fitted, not explained.

## Not covered

- Faces below 55 degrees: ramps of 48 to 50 degrees with a viscosity of 0.5 to 1 did not settle in ADR 1387 either.
- Turbulence: the eddy viscosity lowers the true `Re_f`; the rule uses the molecular one and may stay silent.
- Flows without a prescribed speed; `simple`; `rcfd validate`.
- The general text of exit code 6 in the error catalogue ("lower the time step or the relaxation factors").
- Whether `face_flux` should be the default: the maintainer's question. F1 to F3 are evidence for it.

## Amendment 1 (2026-12-23): the guard looks at the angle alone

Written after job "rule" of run 51269339062 and before any change of the code. No limit and no number of the rule is changed.

**What the runs showed.** Beside the registered ones, that job ran small ramps with a symmetry plane, to find a case for the tests of the suite. Two of them, 58 and 60 degrees at viscosity 0.1, have 138 and 241 faces of 55 degrees or more with a smallest `Re_f` of 0.55, so SV306 is **silent**, and both are stopped by the guard (iterations 125 and 77). The guard then gave the old advice. Followed, it does not help: with `alpha_u` 0.7 they are stopped at 92 and 77. With `face_flux` nothing trips.

**The change.** For `simplec` with the gradient correction the guard names `face_flux` whenever the mesh has an internal face of 55 degrees or more, the condition ADR 1387 already uses for its advice. Before a run a false alarm costs the user's trust; after a run has diverged it costs one more run, so the wider condition is right there.
As this now covers flows at a high Reynolds number too, the half of the old advice about the convection scheme is kept: "set `solver.velocity_correction = "face_flux"` ...; if it still diverges, use a more dissipative convection scheme". Row V1 gets the ramp of 60 degrees at viscosity 0.1 as a further case.

The condition of SV306 is **not** widened to catch these two ramps: they were seen first. The gap goes into the results.

## Addendum 1 (2026-12-23): the results

**A steady `simplec` case like the default fan passage is now told `face_flux` before it runs, and no shipped case gets the warning. But the warning is not a sure sign: it also appears on cases that settle, and it can miss one that does not.** Two rows miss their limit, S4 and F1.

Code as in commit 71d9d7e06. Flow runs: `ubuntu-24.04`, x86_64, four threads, run 51269339062, made with commit 95da5bd4b, which has the same rule and differs only in the guard's text and condition (amendment 1, and `simple`, below). Tests: `windows-latest`, run 51272224823 (all of `rcfd-api`, `rcfd-cli`, `rcfd-mcp`, `rcfd-workspace`, `rcfd-runner`, with the code before `simple` was added), 51280878314 (the new test and the mutations, final code) and 51287046190 (25 test programs that read the guard, the rules or the hashes, final code).

| Row | Limit | Measured | Met |
|---|---|---|---|
| S1 the 20 shipped steady cases | silent | silent on 20, of which 7 have faces of 55 degrees or more | yes |
| S2 the passage, plain and capped; the ramp; the sheared channel | warned, by (a), (a), (a), (b) | 328 faces, 73.4 degrees, 292 viscous; 260, 58.3, 228; 136, 59.4, 136; 750 of 750, 60.0 | yes |
| S3 silent with faces of 55 degrees, and runs away | 0 | 0 of the registered runs; see below for others | yes |
| S4 the coarse sector at viscosity 0.08 | warned, and runs away | warned, and **settles** in 566 iterations | **no** |
| S5 the passage at viscosity 0.0025, cap 1000 | silent, does not run away | silent; no trip, no growth. But it **does not converge**: the pressure residual stands at 2.17e-2 from about iteration 400 to 1000 | yes, as worded |
| S6 the six warned cases of S3 and S4 with `face_flux` | settle | all six | yes |
| S7 warned cases that settle all the same | no limit | 4 of 6: the sector at 0.04, 0.08 and 0.2, and the ramp of 60 degrees at 0.2, slowly | - |
| V1 the guard's text | as registered | T1 names `face_flux`, without the old advice; T5 and T7 have the old text | yes |
| V2 T2, T6, T8 | do not trip | do not trip | yes |
| F1 `face_flux` against `gradient`, tight cases | `<= 1e-6` | velocity 9.2e-11, 1.3e-10, 6.0e-11; pressure 1.3e-10, 3.2e-10, **2.6e-3** (`sst_channel`) | **no** |
| F2 the other cases that accept the key and converge | `<= 1e-2` | largest 4.2e-4, pressure of `kepsilon_channel`; all others at most 9.6e-7 | yes |
| F3 iterations, cases of F1 | `<= 1.5` | 1.011, 1.025, 1.000 | yes |
| B base and branch, 20 cases | equal | all files equal, all exit codes equal | yes |
| X | 0 failed | 0 failed with the final code (114 passed in 25 programs, and the 6 new tests). Whole crates, code before `simple`: 3512 passed, 2 failed, both explained below | yes |

### What S4 says about the rule

The Reynolds number of the steep faces separates the known cases, and it is **not** what makes the difference between the coarse sector and the fine passage: made as viscous as the passage, the sector still settles. By the decision rule the rule is therefore reported as fitted, not explained.

The other side is not safe either. Two ramps under a symmetry plane, 58 and 60 degrees at viscosity 0.1, are silent (smallest `Re_f` 0.55) and are stopped by the guard. They were not in the registered list. No number was moved to catch them.
Two registered ramps of 55 degrees, at viscosity 0.5 and 1, run away in silence too. Their steepest internal faces lie just below 55 degrees, so row S3 does not count them.
And the passage at viscosity 0.0025 (S5) is silent and stands still far above its tolerance. Whether `face_flux` lets it converge was not run.

What holds in the runs made here: where a warned case ran away or was slow, `face_flux` cured it (the ramp of 60 degrees: 88 to 92 iterations against none in 600), and where it was not needed it cost next to nothing. So a false alarm sends nobody the wrong way.

### Whether the advice is safe

Over all 19 shipped cases that accept the key, the iterations change by a factor of 0.93 to 1.03 and the velocity by at most 1.8e-7, or 2.2e-5 for the FAN-01 example, which does not converge with either.
`sst_channel` misses F1 on the pressure alone. That channel is driven by a body force and its pressure is zero but for round-off: 5e-9 in the root mean square, beside a squared speed of 417. The two runs differ there by 1.3e-11. The limit was badly set for a pressure that vanishes; it stays, and the row is missed. `kepsilon_channel` in F2 is the same kind of case.
`cavity/adapt_re100` refuses the key (`[mesh.adapt]`, ADR 0262). It runs on box meshes only, so SV306 cannot name a fix there that is refused.

### For which patterns the old advice of the guard holds

| Pattern | Without | With the advice | Holds |
|---|---|---|---|
| relaxation too weak, orthogonal cavity (`simple`, 0.95 and 0.8) | T5 trips at 11 | T6, 0.7 and 0.3: converges in 157 | **yes**, the factors |
| convection scheme: step, viscosity 1e-4, `central` | T7 trips at 310 | T8, `upwind`: no trip in 600; not converged | **yes**, the scheme |
| steep faces, `simplec`, `alpha_u` 0.7 | T1 trips at 118; with 0.9 it grows more slowly (ADR 1377) | T2, `face_flux`: no trip, residuals 2.7e-4 and 4.6e-4 at 600 and falling | no, `face_flux` does |
| steep faces, `simple`, 0.7 and 0.3 | T3 trips at 144 | T4, `face_flux`: no trip, 2.7e-4 and 1.5e-3 at 600 | no, `face_flux` does |
| `coupled`, inviscid cavity | T9: not a number at iteration 1 | T10 lower factors and T11 `upwind`: the same | no, neither |
| wall cell under unlimited `linear_upwind` | ADR 0171 | the limiter, named already | no |

Since T3 trips and T4 does not, the guard names `face_flux` for `simple` as well, by the registered rule. The `coupled` case keeps the old text: nothing that helps is known.
On the small ramps under a symmetry plane, `alpha_u` 0.7 brought the stop forward in four of six pairs, left it in one and put it off by six iterations in one.

### Changed, and seen on the way

- The registered table counts the steepest face with the boundary faces. The rule counts internal faces, so its message says 58.3 degrees for the capped passage (61.1 in the table) and 72.7 for the NACA cases (80.3).
- In the ramps under a symmetry plane, run with `face_flux`, the pressure residual falls to 3e-14 while the velocity residual stands at 1.0e-2 to 2.0e-2 from iteration 60 on. Such a run can never meet its tolerance. Not looked into; entered below.
- The test of the shipped cases first failed on `naca0012-ogrid.recipe.toml`, which is the recipe of a mesh and no case; the test skips it now.
- In run 51272224823 `structural_run_f990` failed, because my workflow had not built `rcfd-solid-run`. With it built, the test passes (run 51287046190).
- `rules_w19c` E2 and `validate_case_corrected_f1032` V3 pass. E2 does not see SV306, as registered. V3 sees it, and passes because no shipped example gets it.

**Mutations.** MU1 (committed): caught by s1. MU2: caught by v1.

Size (actual): partial; 0 further registrations, 1 amendment; 1; 0; 400000

**Decision by the rule: partial**, S4 and F1 missed.

### For the lead: roadmap entries

Proposed status: partial.

> ADR 1393, 2026-12-23, partial: the set-up rule SV306 warns in rcfd check, validate_case and at the start of a run when steady simplec with the gradient correction meets internal faces of 55 degrees or more that are viscous (U d / nu below 0.5) or a quarter of all faces; it names count, steepest face and the fix face_flux. The angle alone cannot be the rule: shipped cases settle at 80 degrees, the default passage runs away at 73. Silent on all 20 shipped steady cases, whose files stay equal byte for byte. The steady guard names face_flux on steep faces in place of lower relaxation factors, for simplec and simple; elsewhere its text stays, with a run for each pattern. face_flux on 19 shipped cases: velocity within 2.2e-5, iterations 0.93 to 1.03 times.

> Gap: S4: the coarse sector made as viscous as the passage is warned and settles, so the criterion is fitted, not explained; silent all the same: two ramps at 58 and 60 degrees that run away, and the passage at viscosity 0.0025, which stands still at 2.2e-2. F1: relative pressure distance 2.6e-3 (limit 1e-6) on sst_channel, whose pressure is round-off (5e-9). The default is the maintainer's.

> Follow-up: SV306 from the growth of the pressure mode itself, not from angle and Reynolds number. Deps: F-1316. Acceptance: Every limit not stated here is registered in the ADR before the run. Measured in ADR 1393: the rule (steep faces that are viscous) warns on the coarse axial_fan_sector at viscosities 0.04 to 0.2, which settles, and is silent on ramps of 58 and 60 degrees at viscosity 0.1, which the guard stops at iterations 125 and 77, and on the default passage at viscosity 0.0025, whose pressure residual stands at 2.17e-2 from iteration 400 (with face_flux: not run). An estimate of the growth factor of the period-two pressure mode of ADR 0084, made on a copy of the solver before the run as SV301 does for the pressure lag, replaces or refines the criterion. It puts every case of ADR 1377 and ADR 1393 on the right side, or the ADR names those it does not. Its cost is stated in iterations of the run and stays below a registered number. The shipped cases stay silent, and default bits stay.

> Follow-up: The velocity residual stands still beside a symmetry plane in a settled flow. Deps: F-1316. Acceptance: Every limit not stated here is registered in the ADR before the run. Seen in ADR 1393: a 2D ramp of 58 or 60 degrees under a symmetry plane, steady simplec with face_flux, 800 cells: the pressure residual falls to 3e-14, the normalised velocity residual stands at 1.0e-2 to 2.0e-2 from iteration 60 to 600, so the run ends with exit code 5. The cause is named by runs that change one thing each (the symmetry plane, the ramp, the correction, the algorithm), and it is said whether the solution or only the residual is at fault. If it is the residual, it is corrected behind an opt-in or proposed to the maintainer with what would move; baseline_hashes stay.

## Addendum 2 (2026-12-23): the ramps under a symmetry plane

The velocity residual that stood still in these ramps is explained in ADR 1403: `solver.component_diagonal = "averaged"` brakes the flow along the plane. Those runs settled on a wrong flow; with `corrected` they converge. The ramps of the registered list have a fixed wall on top and are not affected. The rule SV306 and its numbers stand as they are.
