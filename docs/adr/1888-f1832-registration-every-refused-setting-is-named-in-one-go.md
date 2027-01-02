# ADR 1888: F-1832 registration: `rcfd check` names every refused setting in one go

Status: **REGISTERED 2027-01-02, written before any code of F-1832 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under version 10 of the [agent rules](../process/agent-rules.md). The brief is the lead's message of 2027-01-02.

Size (agent): done; 0; 0; 0; 500000

## The complaint

A user changed a case to `fluid.density = "ideal_gas"` and needed several rounds to learn which settings that solver refuses.
`rcfd check` also said nothing about `solver.velocity_correction = "face_flux"` beside the others, so the user took it as accepted.

## Cause, read on main at 04f537b22

A case is looked at in three stages, and each stage starts only when the one before found nothing:

1. the schema (`Case::check_json`), which needs no more than the file;
2. the checks of the settings (`Case::semantic_errors`), which gather a list over about 50 `check(case)` functions;
3. the set-up (`Simulation::new`): the mesh, the solver and what belongs to it. It ends at its first refusal.

`solver.velocity_correction` is refused in stage 3, the keys of the gas in stage 2.

## Early ends of the set-up, counted

By reading, `return Err(...)` with a message or a list, without tests:

| Where | Ends | read the case only |
|---|---|---|
| `Simulation::new` and `from_geometry` | 36 | 29 |
| helpers for the gradient options and the pressure interpolation | 10 | 10, two with facts that the set-up finds |
| mesh of a generator | 11 | 8 |
| `initial.method`, `iteration_means` | 5 | 1 |
| what the set-up calls in other files (gas, compressible, solids, electric, scalars, chemistry, melting, zones, sources, components, moving mesh, turbulence, time step control, particles, mixing plane, conditions of patches) | 38 | 9 |

The others need the mesh (names of patches and zones, numbers of cells, periodic pairs, areas) or an object built on it (fields, a turbulence model, a level of the pressure).
Two ends of `Simulation::new` say that a case with `[solid]` or `[cosim]` is run by another command; they stay alone, because that command may take what a plain run refuses.

## Design

1. **One function, `setup_refusals::check(case)`**, returns in a list what the set-up refuses from the case alone. The conditions move there from `from_geometry`, with the same key and the same words. Which solver runs is derived from the case, as `from_geometry` derives it.
   Helpers that also use facts from the mesh stay where they are. The list asks them with the facts that lead to no refusal, so it may name less than the set-up, never something else.
2. **The set-up** asks that function once, where it returns its own first list. **When it ends anywhere**, the rest of the list is added behind what it found.
3. **When the checks of stage 2 refuse a case**, the same list is added behind theirs. `Case::semantic_errors` itself does not change, and a case that loads today loads afterwards.
4. **No follow-up errors.** Each entry of the list knows the settings that it rests on. If one of them is refused itself, the entry is left out: when `energy.enabled` is refused, "needs energy.enabled = true" says nothing new.
   The setting that selects the solver (`solver.algorithm`, `fluid.density` or `multiphase.enabled`) counts as such for every refusal that depends on the solver. A key that is already named is not named twice.
   A file that does not pass the schema has no settings to check, so it gives the errors of the schema alone.
5. **Silence is not acceptance.** After refusals, `rcfd check`, `rcfd run` and `rcfd validate` end with one line which says that the later checks have not run and may refuse more.
   In JSON (`rcfd check --json`, the `check` event, `validate_case`) the field `more_may_follow: true` says the same; it is absent when nothing was refused.

Not chosen: to gather in the places where the refusals stand today. The set-up would have to go on with a solver it has refused, and a case refused in stage 2 would still not get there, which is the user's case.

No default and no result changes: the function returns messages only.

## Checks

All are of the kind code verification, and exact. The source of each limit is the lead's brief, points 2 to 5.

| Row | Check | Limit |
|---|---|---|
| Q1 | a gas with five refused settings, two refused in stage 2 and three in stage 3, `solver.velocity_correction` among them | exactly the five keys |
| Q2 | a moving mesh with a turbulence model that it does not take, and one setting refused in stage 3 | the keys of stage 2 and that one |
| Q3 | no false entry: for every key named in Q1 and Q2, all others repaired | that key is still refused |
| Q4 | an unknown key beside a setting refused in stage 3 | the unknown key alone |
| Q5 | follow-ups: a gas without `energy.enabled` and with a temperature limit, which needs it | `energy.enabled`, not the limit |
| Q6 | each refusal that moves, in a case with that one fault | one diagnostic, key and words as before |
| Q7 | a mesh file that does not exist beside a setting refused in stage 3 | both |
| Q8 | the line and the field after refusals in `check`, `run`, `validate` and `validate_case`; a good case | there; absent |

Existing tests are not edited. If one fails because a list got longer, work stops and the lead is asked.

**Planted fault:** the rest of the list is not added. Q1 must fail.

## Not covered

Solid cases keep their own two stages; only the field in `validate_case` is the same. Refusals that need the mesh still come one stage at a time; the line of point 5 says so.
