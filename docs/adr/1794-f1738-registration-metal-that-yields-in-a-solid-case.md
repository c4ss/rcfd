# ADR 1794: F-1738 registration: metal that yields a little and then holds, in a solid case

Status: **REGISTERED 2026-12-31, written before any code of F-1738 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Rules: [agent-rules.md](../process/agent-rules.md), version 10. The brief is the lead's message of 2026-12-31. Base: ff1dbb2b8 (F-1681) with 544aefc43 (F-1692).

Size (agent): partial; 1; 0; 0; 600000

Read: ADR 0475 (F-422), 1721, 1743, 1765, 1777; `mat_j2.rs`, `nonlinear.rs`, `contact.rs` with `friction.rs` and `condense.rs`, `mat_table.rs`, `mat_ortho.rs`, `thermal.rs`, `recover.rs` and `preload.rs` of `rcfd-fem`; `bodies.rs`, `stages.rs`, `preloads.rs`, `temperature.rs`, `checkpoint.rs` and `stress_error.rs` of `solid_case`. The arithmetic below was evaluated in plain Python before this text; no code of rcfd was run.

## The problem

A part may yield in a thin zone once and then carry its load without yielding again: a press fit in a soft metal, a bead, a hot thin wall. An elastic run says only that the stress is above the yield strength. It refuses what holds, and it makes the grip of a fit too high. rcfd has the law (F-422), but only the nonlinear static solve of the library takes it, without contact, preload, heat or a case key.

## Which solves exist, and what each lacks

| Solve | Contact | Preload | Heat | State at the points | Lacks |
| --- | --- | --- | --- | --- | --- |
| `nonlinear::solve`, large rotation | no | no | refuses a temperature load (`check_driver_model`) | yes, committed per load step | contact, ties by rows, heat, stages |
| `contact::solve`, `Kinematics::TotalLagrangian` | yes, no friction, no small sliding | no: it takes no linear rows, and a section is made of them | no | yes | rows, heat, friction, stages |
| `contact::solve`, `Kinematics::Linear`, with stages | yes, with friction | yes | yes, as nodal loads | no: one stiffness, made once | a force and a tangent that follow the strain; a state from step to step; strengths over temperature |
| the same with condensed bodies | yes | yes | yes | no | besides: the condensation holds only for a stiffness that stays |
| `solve_static_report` | no | by two solves | yes | no | a Newton iteration |

The third has the whole chain already: tightening, then stages of loads and heat, each in load steps, with one Newton iteration per solve. It is the path taken. A case without a contact takes it too, with no pair.

## Design

Strains are small, as everywhere in this solve.

- **D1, the material as a difference.** `K` stays the elastic stiffness of the model of the first stage. A new part, `contact/yielding.rs`, adds for the elements that need it the force `sum w B^T (s - D_0 e + s_h)` and the tangent `sum w B^T (C - D_0) B`. Here `e = B u`, `D_0` is the elasticity in `K`, `(s, C)` the stress and the consistent tangent, and `s_h` the heat stress that the nodal loads of the load step contain. The sum with `K u` and the loads is the true balance, so the Newton iteration has its full tangent. The elements are those of a yielding material, and those with tables over temperature in a case that has one; for these `D` changes from stage to stage.
- **D2, the law** is `mat_j2::return_map` at `e - e_h(T)`, with `E`, `nu`, yield strength and hardening at the temperature `T` of the point in this load step. The temperature goes linearly from the one at the end of the stage before to that of this stage; a stage without `"temperature"` has the reference temperature.
- **D3, hardening over temperature.** The back stress is `(2/3) H(T) e_p` and the yield strength `sigma_y(T) + H(T) a`: functions of the state and not sums over the way. This follows from the stored energy `H(T) e_p:e_p / 3`, whose derivative by `e_p` is the back stress. So one state of 13 numbers does, and a point heated and cooled without new yielding comes back.
- **D4, steps.** Every solve of a load step starts from the state at the end of the step before; the state is taken over when the step is accepted, after all augmentations. A failed solve leaves nothing behind. The state goes from the tightening to the loads with the contact state.
- **D5, an energy.** For a fixed old state the return map without softening is the lowest point of a convex energy, so the search along a step that F-1615 and F-1681 use holds here too. Softening is refused.
- **D6, the interference in steps.** What yields depends on the way, so an overlap at the start is put on in equal shares over the load steps of the first solve: at the share `s` a point that overlaps by `d` in the undeformed state has `(1 - s) d` taken off. Only with yielding.
- **D7, stress and rest stress.** The model of the result carries the plastic strain of its points, and `recover` takes it off, as it does with the heat strain. Every reader of the stress is right then: the `.vtu`, the report, `[stress_error]`, the stress by material.
- **D8, cycles.** The last `cycle_stages` stages can be gone through `cycles` times. The verdict compares the largest growth of the equivalent plastic strain within a cycle, `g_n`, with the strain at first yield, `e_y = sigma_y / E` at the reference temperature. `g_n <= 1e-3 e_y`: `settled`. Else, with at least 3 cycles, `g_n >= 0.9 g_(n-1)`: `yields_in_every_cycle`. Else `not_settled_yet`. One cycle gives no verdict. The bounds 1e-3 and 0.9 are a choice.
- **D9, refused in the first stage, each at its key:** `[fatigue.states]`, `open_start`, `[cut_out]`, `[flat_faces]` with a `force`, a checkpoint, blocks of another formulation than the usual one, a material that is not isotropic. `condense = "on"` is refused, and `"auto"` solves without and says so in the report.

A case without `[yielding]` runs none of this and keeps every byte.

## Keys

```text
[yielding]
cycles = 3                      # default 1
cycle_stages = 2                # the last so many stages make the cycle; default: all

[yielding.materials.alloy]      # the entry [materials.alloy]
yield_strength = "200 MPa"
hardening = "1 GPa"             # stress over plastic strain; default 0
hardening_rule = "kinematic"    # or "isotropic"; required with a hardening above 0

[temperature.materials.alloy]
temperatures = [293.15, 423.15, 573.15]
yield_strength = ["200 MPa", "170 MPa", "90 MPa"]    # the column that [fatigue.states] has
hardening = ["1 GPa", "0.8 GPa", "0.4 GPa"]          # new
```

A strength is given once: as a number or as a column. The way is `[contact_solver] stages` and `steps`, which a case with `[yielding]` may have without a contact; an interference alone is the stage `[]`. New keys carry `.hash_omit_default()` and `.write_omit_default()`.

**Results.** In the `.vtu` the point array `plastic_strain`, the largest equivalent plastic strain at the integration points of the cells around a node. In the report `yielding`: the largest plastic strain with its place, the volume that has yielded, per stage the growth of the plastic strain and for each contact the normal force and the largest pressure, and under `cycles` the growth of each cycle and the verdict.

## Stages of the work

1. **This registration:** the whole chain of press in, bolt up, heat, load, cool down, and cycles, with one factor of the whole matrix in each iteration. That is enough for parts of moderate size. A large part takes long, because the factor can not be kept.
2. **A further registration:** the condensed bodies as the preconditioner of conjugate gradients, so that a large part pays one condensation; the checkpoint; `[fatigue.states]` on the settled cycle.

## Closed forms

**The thin ring under inner pressure, von Mises, no hardening.** Inner radius `a`, outer `b`, no stress along the axis, plastic up to `c`. With `k = 2 sigma_y / sqrt 3` the yield condition holds for `s_r = k cos(f + pi/6)`, `s_t = k cos(f - pi/6)`. The balance `r ds_r/dr = s_t - s_r` gives

`ln(r/c) = -(sqrt 3 / 2)(f - f_c) - ln(sin f / sin f_c) / 2`, `tan f_c = sqrt 3 b^2 / c^2`,

the second from the elastic ring outside. So `p = -k cos(f_a + pi/6)`, for any Poisson ratio. Outside, `u(b) = 2 q c^2 b / (E (b^2 - c^2))` with `q = -s_r(c)`. The unloading is elastic if the rest stress stays below yield: `s_t(a) - p (b^2 + a^2)/(b^2 - a^2)`. Derived here; an integration of the balance by Runge-Kutta agreed with `p` within 2e-13. For `b = 2 a`, `c = 1.5 a`: `p = 0.70224 sigma_y`, rest stress `-0.72769 sigma_y`; the whole ring yields at `p_m = 0.76976 sigma_y`.

**The press fit.** While the outer ring is partly plastic, its pressure and the growth of its outer radius lie on the curve above, whatever the interference. Once it is plastic throughout, the pressure is `p_m(sigma_y)`. Heated without a difference in expansion to a strength `sigma_h` it is `p_m(sigma_h)`, and it stays that after cooling: the grip that is lost. Below yield the pressure changes with a difference in expansion as that of two elastic rings.

**The bar between fixed ends,** heated by `dT` and cooled: `s = -E (alpha dT + e_p)` and the return map in one dimension. Without hardening it settles when `E alpha dT <= sigma_y(hot) + sigma_y(cold)` and yields in turns above.

## Checks

New files `crates/rcfd-fem/tests/yielding_f1738.rs` (library) and `crates/rcfd-api/tests/solid_case_yielding_f1738.rs` (files). Cells with 20 nodes; the ring is a quarter with symmetry planes, one layer of thickness `0.02 a`.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A1 uniform block stretched, pressed and stretched again, sides free; no hardening, isotropic, kinematic: stress and plastic strain at each stage against the return map in one dimension | 1e-8 | tolerance table, closed form exact for the discrete problem | 1e-10 | 100 | code verification |
| A2 bar between fixed ends, 4 cycles, from a file: `E alpha dT` = 241.5 and 644 MPa, strength 200 MPa cold and 120 MPa hot, the three rules: stress and plastic strain at each stage | 1e-8 | as A1 | 1e-10 | 100 | code verification |
| A3 the verdicts of A2: 241.5 MPa settled for all rules; 644 MPa without hardening and kinematic: yields in every cycle; isotropic: not settled | equal | D8 with the closed form | met | exact | code verification |
| B1 ring at `p` for `c = 1.5 a`: growth of the outer radius | 1 % | acceptance of F-422 | 0.3 % | 3 | code verification |
| B2 the same: hoop stress at the integration points outside the layer of cells that holds `c` | 1 % of `sigma_y` | acceptance of F-422 | 0.4 % | 2.5 | code verification |
| B3 unloaded: hoop stress at the integration points of the innermost layer against the closed form at their radius | 2 % of `sigma_y` | acceptance of F-422 | 0.6 % | 3 | code verification |
| B4 `0.98 p_m` is borne; `1.02 p_m` ends with an error that names the stage, the load share and the limit load as the likely cause | said | acceptance of F-422 | met | exact | code verification |
| C1 press fit of an elastic disc in a yielding ring, partly plastic: mean contact pressure and growth of the outer radius lie on the curve | 1 % | acceptance of F-422 | 0.4 % | 2.5 | code verification |
| C2 with an interference that makes the whole ring plastic: mean pressure `p_m` | 1 % | as C1 | 0.4 % | 2.5 | code verification |
| C3 the same without `[yielding]` | pressure above `1.2 p_m` | negative control | 2 | 1.6 | negative control |
| C4 C2 heated to half the strength and cooled, twice, equal expansion: mean pressure `p_m` of the hot strength hot and cold; the second cycle settled | 1 % | as C1 | 0.4 % | 2.5 | code verification |
| C5 C2 heated with a difference in expansion that lowers the pressure by a tenth, constant strength: change of the pressure against two elastic rings | 1 % of the change | as C1 | 0.3 % | 3 | code verification |
| D a bar with a preloaded section between fixed ends, cooled until it yields and warmed again: force after each stage | 1e-8 | as A1 | 1e-10 | 100 | code verification |
| E patch test: two blocks with a contact between them, pressed beyond yield, hardening: stress uniform; with friction and a push along the surface, the friction force is the coefficient times the normal force | 1e-6 | tolerance table, as A1 | 1e-9 | 1000 | code verification |
| F1 the tangent with contact, heat and yielding against central differences of the force | 1e-6 | acceptance of F-422 | 1e-8 | 100 | code verification |
| F2 rate of convergence: a fit whose ring is plastic throughout before and after a load step, so that no set changes: order of the last three residuals above 1e-12 | at least 1.8 | acceptance of F-422 | 2 | 1.1 | solution verification |
| G C1 with a strength that is not reached against the case without `[yielding]`: displacement, pressure | 1e-8 | tolerance table, one discrete problem by two routes | 1e-10 | 100 | code verification |
| H the refusals of D9 and of the keys: a hardening without a rule, a strength twice or not at all, a negative number, cycles without stages, each at its key | said | D9 | met | exact | input refusal |
| K every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

F-422 missed two of these limits on a sphere: the rest stress (2.6 %) from the scatter of its mesh, and the order (1.3 to 1.4) because the set of yielding points still changed. B3 compares at the points and F2 keeps the set fixed for that reason; the limits are the same.

**Planted faults,** two patches: the state at the points is not taken over from stage to stage (A2 must fail); `recover` leaves the plastic strain in (B2 must fail).

**Decision rule.** The item is partial after this stage, since the second one is open. This stage is complete when A1 to K hold on every system the hosted runs use and both faults are caught; a miss is recorded with its limit.

## Not covered

- **The model.** Small strains; one straight hardening line. It has no softening or hardening over cycles, no creep, no relaxation in time and no ageing. An aluminium alloy above about 150 C creeps and ages, and then loses more grip than this says; the figure of 150 C is a rule of thumb from memory and not from a source read. A verdict after a few cycles says nothing about changes over hundreds of cycles, and kinematic hardening on a straight line never shows growth cycle by cycle (ratchetting), which real metals do.
- The order of press fit and bolting: both act in the tightening.
- Roughness, wear and thread shapes; large rotation.
- Cells with 4 or 8 nodes lock when much of a part flows; the report warns.

For the lead: roadmap entries

- F-1738: the proposal is `docs/roadmap/proposals/1794-F-1738.json`, written with the code.

## Amendment 1 (2026-12-31, before any code and any run)

The lead asked for the order of press fit and bolts, for the size that the first stage bears, and for open words on what F-422 missed.

- **A1, press in first, then bolt up.** With `[yielding]` the tightening of a case with contacts and preloads has two stages, each with its own load steps. In the first the overlap is put on and each section has a hundredth of its force, since a section without any force leaves its body loose. In the second the forces grow to their full size. The report names them `press in` and `bolt up`. This replaces the third line of "Not covered". Both together are not offered; a case without `[yielding]` keeps its one tightening.
- **A2, `[cut_out]` is taken,** and leaves the list of D9: a small piece on a fine mesh is the case that the first stage has the size for. With `[yielding]` it may have `stages`; the name `cut_out` in a stage puts the displacements of the finished run on the cut faces, and a stage without it holds these faces where they are undeformed. The finished run is elastic, so the yielding must stay away from the cut.
- **A3, the size.** Without `condense` a solve factors the whole matrix in every iteration today, and a piece with about 90 000 unknowns of 4-node cells takes seconds per iteration. The first stage adds the work at the points and the search along a step, not another factor. It is measured on a general block of that size (check P). For the second stage there are two designs to weigh: the condensed elastic bodies as a preconditioner, or the cells that yield, with a ring of neighbours, kept beside the contact nodes, with a report or a wider zone when a cell outside begins to yield.
- **A4, what F-422 missed** is not repaired here. On a sphere of irregular cells the rest stress at the bore was off by 2.6 % and the order of the iteration was 1.3 to 1.4. B3 and F2 are set up without the two causes, so they do not show that a general mesh meets these limits. The guide says so: one layer of cells across the plastic zone and its scatter cost some per cent of the rest stress; a load step in which the zone grows takes more iterations and not a wrong answer.
- **A5, sources.** The figure of 150 C comes from the lead's brief. A search on 2026-12-31 gave an open paper on Al-Si-Cu-Mg castings after 500 h at 100 to 150 C (doi 10.3390/ma15082830); its page could not be opened, so nothing is taken from it.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| N a ring fit as C1 beside a separate preloaded bar: after `press in` the normal force of the fit equals that of the case without the bar; after `bolt up` the bar has its force | 1e-8 | tolerance table, one discrete problem by two routes | 1e-10 | 100 | code verification |
| O a block pulled beyond yield and let go: `[cut_out]` in the stages `["cut_out"]`, `[]` against the same displacements by `[constraints]` | 1e-8 | as N | 1e-10 | 100 | code verification |
| P a general block of 4-node cells with about 90 000 unknowns, a press fit and yielding: seconds per iteration and largest memory, beside the same case without `[yielding]` | none, reported | A3 | less than twice the time | - | measurement |

A further planted fault is not added. `Size (agent)` stays as it is.

## Sources read (2026-12-31)

The figure of 150 C, which the text above calls a rule of thumb, has no source that was read (A5). Nothing in the design, the checks or their limits rests on it. The closed forms are derived in this text.

## Amendment 2 (2026-12-31, after local runs of the program, before any hosted run)

The cases of the test files were run with the release program from files that a script wrote with the same content. The tests themselves have not run yet. All limits stay.

| Check | Limit | Program, local |
| --- | --- | --- |
| A2 plastic strain at stages 1, 2 and 8, three rules, both ranges, over the strain at first yield; the stress is judged by the test | 1e-8 | 7.4e-12 |
| A3 verdicts | equal | met, all six |
| B1 growth of the outer radius | 1 % | 0.011 % |
| B2, B3 the mean stress of the cells at their middle, not the points that the test takes: loaded; innermost layer let go | 1 %; 2 % | 0.74 % in the layer that holds `c`, which the check leaves out; 0.03 % |
| B4 0.98 borne, 1.02 refused with stage, share and limit load | said | met |
| C1 pressure on the curve, plastic up to 1.17 `a` | 1 % | 0.011 % |
| C2 pressure of the plastic ring | 1 % | 1.7e-6 |
| C3 without `[yielding]` | above 1.2 `p_m` | 2.05 `p_m` |
| C4 pressure of the four stages after the fit; second cycle | 1 %; settled | 1.9e-6; settled |
| C5 change by heat | 1 % | 2.7e-5 |
| D force, cooled and warmed again: the reaction against the force of the section | 1e-8 | 2e-12 |
| G pressure | 1e-8 | 7e-14 |
| H refusals | said | met; one case of the script and the test had a wrong key of `[solver]`, corrected in the test |
| N force of the fit after "press in"; force of the bar | 1e-8 | 0; 5e-16 |
| O reactions and plastic strain, cut-out against constraints | 1e-8 on the stress | 2e-12 |
| **F2 order** | at least 1.8 | **0.82, missed** |

- **F2 is missed.** With hardening 2 GPa and the tenth of 10 load steps the residuals are 1.0, 0.246, 1.07e-2, 4.9e-5, 4.5e-9 and 2.3e-12. The last is the rounding of this system, which an elastic step reaches at once (1.5e-12), so the registered floor of 1e-12 lies below it. Without it the order is 1.72, a miss too. On a coarser mesh the last three residuals above the rounding gave, with 2 GPa, 1.58, 1.74 and 1.91 for 10, 20 and 60 load steps, and with 20 GPa 1.72 and 1.88 for 10 and 40: smaller steps come nearer to 2. That fits an iteration that has not reached its final order yet, which is a guess; F1 judges the tangent itself. The limit stays, and the test is `f_the_iteration_converges_at_second_order_known_miss`, ignored. A solve takes 5 or 6 iterations here.
- **P, size,** on this machine with 4 threads, other work beside it, so the times are rough. Two rings of 4-node cells, 86 130 unknowns and 147 840 cells: without `[yielding]` 6 iterations, 16 s, 940 MB. With it, one stage of 5 load steps: 37 iterations, 151 s, 1121 MB. Pressed in, heated and cooled, 15 load steps: 73 iterations, 250 s, 1166 MB. That is 3 to 4 s for an iteration.
- **A table that ends at the temperature of the part.** The temperature at a point is a sum over the nodes, and rounding could put it just beyond the last entry, which was refused. The new code takes the temperature of a node when the two agree to 1e-12. The same refusal exists without `[yielding]`, for `youngs_modulus` over temperature with `uniform` at the last entry. That is older code and stays as it is; it is for the lead.
- **The driver** got a wrapper, so that the planted faults of other items still apply without an edit.

## Amendment 3 (2026-12-31, after more local runs of the program)

- **Planted faults, in the program.** A program with both patches was built and run on the cases of A2 and of the ring. Without the state from stage to stage the second stage of A2 has no plastic strain where 0.61 of the strain at first yield is due, so A2 fails. With the plastic strain left in, the hoop stress of the innermost cells is 1.39 and not 0.47 `sigma_y` loaded, and -0.006 and not -0.654 let go, so B2 and B3 fail. That the tests catch them has still to be shown by a hosted run.
- **F2, where the order goes.** All runs are without friction and use the default tolerance.
  - Contact alone: in the second load step, in which nothing yields and no point opens or closes, one iteration leads from 1.0 to 1.5e-12. So its tangent is exact there.
  - Yielding alone: the ring under inner pressure, no contact, the whole ring plastic at the end, hardening 2 and 20 GPa, 10 and 40 load steps, the last two steps of each. The iteration falls from 1.8e-5 to 7.8e-11 or from 6.6e-6 to 2.7e-11 at once. A tangent that is wrong by a share `x` can not do better than a factor `x` per iteration, so its error is below about 5e-6. The order of the last three residuals above the rounding goes from 1.47 to 2.2, and `r_(n+1) / r_n^2` stays between 0.04 and 2.
  - Both together: 1.55 to 1.91, as without contact, and `r_(n+1) / r_n^2` up to 3.3.
  - So the contact is not the cause, no point opens or closes in these steps, and a wrong tangent is unlikely; F1 has the last word on that. What remains is that the constant of the second order is not the same from one iteration to the next, while the residual has only three or four iterations between the start and the rounding at 2e-12 to 1e-11. Whether points still change between elastic and plastic within these iterations is not reported by the solve, so it is not known whether such kinks take part.
  - The limit stays missed.
- **The cause of the miss of F2 is not proven.** A count of the points that change between elastic and plastic in each iteration would settle whether kinks take part; it is not made yet.

## Amendment 4 (2026-12-31, before any program that holds both F-1736 and F-1738 exists)

F-1736 (ADR 1792, on a branch of its own) has the key `drawn_distance = "ignore"`: the distance of the two undeformed meshes is left out of the gap. D6 here puts the overlap of the undeformed state on in steps, and reads it from that same gap, so the two should agree. Nobody has run them together. These checks are for the first program that has both. The rings and the material are those of C1 and C2, outer ring yielding, quarter, 20-node cells, 16 cells round the quarter on both sides unless said otherwise.

| Check | Limit | Source |
| --- | --- | --- |
| R1 interference 1.1e-4, without the key, with `"count"` and with `"ignore"`: mean pressure against the program of F-1738 alone, 0.55448506 of the yield strength | 1e-8 | one discrete problem; the meshes match, so the drawn distance is 0 |
| R2 the same runs, the report of F-1736: `mean_pressure` is `normal_force` over `area`; it is 110.9 MPa; `closed_area_share` is 1 | 1e-12; 0.5 %; 1e-9 | definition; the area of the cells against that of the arc |
| R3 interference 3e-4, without and with the key: `p_m` | 1 % | as C2 |
| R4 the same with 11 cells round the outer ring and 16 round the inner, `"ignore"`: `p_m` | 2 % | C2, doubled for cells that do not match; an estimate |
| R5 as R4 with 1.1e-4: pressure of R1 | 2 % | as R4 |
| R6 C4 with the key: hot and cold again, twice; verdict | 1 %; settled | as C4 |

A miss of R1 to R3 or R6 is a fault of the two together. A miss of R4 or R5 alone may be the cells that do not match, and is then looked at without yielding first.

## Amendment 5 (2026-12-31, the first hosted run)

- **Hosted run 53032627929** (Windows, 9f1ba81b8, 89 test files by name): green, all 431 tests that ran passed. That includes A1, E, F1 and every check of the two new files but F2, which is ignored as a known miss, and the existing tests of contact, ties, preload, heat, cut-outs, checkpoints and the default bits. The run keeps no printed values of tests that pass, so for A1, E, F1, B2 and B3 only "within the limit" is known. The other test files, Linux and the planted faults in the tests are not in this run.
- **F2, what is ruled out.** F1 holds: the tangent with contact, heat and yielding is the slope of the force to 1e-6. A program with a counter in it, which is not kept, gave the points that yield in each iteration. In the last load step of F2:

  | Iteration | Residual | Points that yield, of 8640 | Changed since the iteration before |
  | --- | --- | --- | --- |
  | 0 | 1.0 | 3309 | 5331 |
  | 1 | 0.246 | 8640 | 5331 |
  | 2 | 1.07e-2 | 8640 | 0 |
  | 3 | 4.9e-5 | 8640 | 0 |
  | 4 | 4.5e-9 | 8640 | 0 |
  | 5 | 2.3e-12 | 8640 | 0 |

  So all points change at the start of the step and none after iteration 1, while the order over iterations 1 to 4 is 1.72 twice. The five other cases that were counted are alike. The miss does not come from points that change between elastic and plastic, nor from contact points, nor from a wrong tangent. What is left is a smooth iteration whose constant still grows (0.18, 0.43, 1.9) when it meets the rounding. That is the likely reading and not a proof. F2 as registered stays missed.

## Amendment 6 (2026-12-31, before the runs it speaks of)

F-1699 (ADR 1784, on a branch on top of F-1736) cuts the faces of the first surface at the outline of the other surface, with small sliding and faces without nodes on their edges. It also keeps the undeformed gaps from the first evaluation on. By reading, D6 is not touched by that: the share of the overlap that is left out is added to the kept gap at each evaluation. The rings of R1 to R6 have 20-node cells and no outline of one surface inside the other, so F-1699 must not change them, but they do not show the cut either. For the cut, the same rings of 4-node tetrahedra, without `drawn_distance`:

| Check | Limit | Source |
| --- | --- | --- |
| R7 inner ring 0.4 mm high in 5 layers, outer ring 0.48 mm in 6, both on the plane z = 0, interference 3e-4: the contact force against that of the pair of equal height 0.4 mm in the same program | 1.2 to 2 % | the plastic outer ring bears p_m over its own height, whatever part of its bore is in contact |
| R8 the pair of equal height, 1.1e-4: contact force against the program of F-1738 alone | 2 % | the same body and overlap, another way to take the areas; an estimate |

Pressures are judged as force over area. `contact_pressure` at a point is a mean over the faces round it and is not used in any of these checks.

## Amendment 7 (2026-12-31, results on Linux and together with F-1736 and F-1699)

- **Hosted run 53044376884** (Linux, tree of 511e09be9, only the tests of this item, values printed): all checks met but F2. Both planted faults are caught, 2 of 2.

  | Check | Worst value | Limit |
  | --- | --- | --- |
  | F1 tangent against differences | 1.9e-9 | 1e-6 |
  | A1 uniform block over a load cycle | 2.2e-10 | 1e-8 |
  | A2 held bar | 6.9e-12 | 1e-8 |
  | E patch test: stress; friction over normal force | 7.4e-11; 3.4e-10 | 1e-6 |
  | B1 growth of the bore | 0.011 % | 1 % |
  | B2 hoop stress | 0.21 % | 1 % |
  | B3 rest stress | 0.17 % | 2 % |
  | C1, C2 pressure of the fit | 0.011 %, 0.0002 % | 1 % |
  | C4 cycles; C5 change by heat | 2e-6; 2.7e-5 | 1e-2 |
  | D, N, O | 9.6e-12 | 1e-8 |
  | G displacement; pressure | 2.0e-10; 7.4e-14 | 1e-8 |
  | F2 order of the iteration | 1.28, **missed** | at least 1.8 |

- **F2 differs between the machines**: 1.28 here and 0.82 on Windows, for one case. That speaks for the reading of amendment 5, that the last residual is rounding. The limit stays, and stays missed.
- **R1 to R8 are met**, with a local program of this branch merged with F-1736 and F-1699 (90e8ce915): R1 7e-13; R2 0, 1e-7 and 0; R3 1.7e-6; R4 8.9e-7; R5 1.3e-4; R6 1.9e-6 and settled; R7 1.1987 against 1.2 (0.11 %); R8 0.06 %. F-1737 was not in that program.
- **Seen with R7, not judged by a limit**: with 4-node cells and an outer ring plastic through, only 61 % of the contact area is closed at the end, and single points show 3.5 times the strength, while the force is within 0.9 % of p_m. These cells are too stiff where metal flows; the program warns of that. The pressure at a point is of no use there, the force is.
