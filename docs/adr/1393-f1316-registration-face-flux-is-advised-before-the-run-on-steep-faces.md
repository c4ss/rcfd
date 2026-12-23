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
