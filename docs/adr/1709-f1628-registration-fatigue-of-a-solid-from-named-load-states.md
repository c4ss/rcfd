# ADR 1709: F-1628 registration: fatigue of a solid from named load states

Status: **REGISTERED 2026-12-28, written before any code of F-1628 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1628-fatigue-states](briefs/f1628-fatigue-states.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 7bb910426 (`f1619-surface-force`, pull request 1543).

Size (agent): done; 0; 0; 0; 250000

Read: the files of the brief's reading list, `solid_case.rs` (the analyses of ADR 0872: schema, checks, setup, run, report, `.vtu`), `solid_case/fatigue_fields.rs`, `solid_case/surface_force.rs`, the tests that hold digests of the solid schemas, and on the branch `bolt-preload` the setup of the preloads.

## Design

- **D1, the key.** `[fatigue.states]` holds one list of load names per state, `push = ["bolt", "pressure"]`. At least two states. It stands in the place of `mean_loads` and `alternating_loads`; either of these beside it is refused at its key. An empty list is a state without loads, for a load that comes and goes. A load may stand in several states. Refused: a name that is not a load, a name twice in one state, two states with the same loads, a load of the case in no state, and a state name with other characters than letters, digits, `_` and `-` (it becomes the name of an array).
- **D2, the states.** Every state is a static solve of the model with the loads of its list and all constraints, prescribed displacements included. Its stress is averaged at the nodes as today.
- **D3, a pair.** The mean of two states is half the sum of their stress tensors and the amplitude half the difference. The equivalent amplitude, the mean, the correction, the life and the safety factor come from these by the formulas of today with no imaginary part. Which state comes first does not matter. For two states this is the way by hand, `mean_loads` with half the sums and `alternating_loads` with half the differences at a frequency far below the first mode, within the rounding of the solves.
- **D4, the frequency.** `frequency` stays required and stays an angular frequency in rad/s: that of one pass through the states. It gives the damage per second only. The states are static, so it has no inertia effect, unlike the alternating case of today.
- **D5, more than two.** At every node each pair is judged. The pair with the largest amplitude after the mean-stress correction is the worst one: it has the shortest life on every curve, and it still orders the pairs where all lives are infinite. The first pair in the order of the names wins a tie. Life, amplitude, mean and damage are those of this pair. The safety factor is the smallest over all pairs, because a pair with a higher mean can be the first to fail when all loads grow, and its pair is given on its own.
- **D6, what it does not cover.** One pass through the states counts as one cycle of the worst pair. Smaller cycles inside a pass are not added, so with three or more states the damage can be too low. The stress on the way from one state to the next is not looked at. Where the principal axes turn between states, the difference of the tensors is still taken in full, but the mean is one signed equivalent stress and no critical plane is searched; for such a loading the result is an estimate. The report says this under `assumptions`.
- **D7, the report.** `analysis` = `fatigue` and `frequency_hz` as today. `states` lists per state `name`, `loads` and the largest `displacement`. `largest_damage` has the entries of today and `states`, the two names. With `design_life`, `smallest_safety_factor` gives `node`, `position`, `safety_factor` and `states`.
- **D8, the `.vtu`.** One array `displacement_<state>` per state in the place of `mean_displacement`, `re_1` and `im_1`. With `fields = true` the arrays `life`, `damage_rate` and `safety_factor` of today, then `state_1` and `state_2`: the worst pair at the node, as numbers from 1 in the order of `states` in the report.
- **D9, the library.** `FatigueSpec::evaluate_pair` judges one pair and `StatesFatigue::evaluate` a set of named stress fields. They take stresses and do not know where these come from.
- **D10, the second stage.** A state of a built case is a name and a model, and a solved state is a displacement and a nodal stress. Only one function goes from the first to the second. The follow-up lets it run the nonlinear solve of `[nonlinear]`, contacts, preloads and friction for each state from the same start, with the bolts tightened first; then `[nonlinear]` beside `[fatigue.states]` is no longer refused. Nothing in the file, the report or D3 to D8 changes for it: D3 takes the difference of whole states and never adds up single loads. Until then `[nonlinear]` beside `[fatigue]` is refused as today.
- **D11, with a random stress.** `states` beside `fatigue.method` is refused as the other keys of the load cases are.
- **D12, the schema.** `states` is an optional entry of `fatigue` in `intermediate_schema()`; the texts of `fatigue`, `mean_loads`, `alternating_loads` and `frequency` say when they are required. The defaults, and so the text and the hash of every case without the key, stay.

## Existing tests that move

The digest of `intermediate_schema()` stands in six test files of `crates/rcfd-api/tests`, one constant each. None is edited here; they need the maintainer:

| File | Constant | Value now |
| --- | --- | --- |
| `solid_case_nonlinear_default_bits_f973.rs` | `S0[1]` | 0xaeaf4948b34f74fa |
| `solid_case_nl_transient_f1142.rs` | `R0_SCHEMAS[1]` | 0xaeaf4948b34f74fa |
| `solid_node_set_selectors_f1028.rs` | `S0[1]` | 0xaeaf4948b34f74fa |
| `solid_rigid_modes_f1080.rs` | `R0[1]` | 0xaeaf4948b34f74fa |
| `solid_keys_in_schema_f1074.rs` | `G1[1]` | 0xa2522fa6b9efe42a |
| `solid_case_random_fatigue_f605.rs` | the limit of S1 | 0x0bb60c9a093c4d8c |

The digests of `schema()` that F-1619 moved do not move again. No golden holds these texts.

## Checks

New files `crates/rcfd-fem/tests/fatigue_states_f1628.rs`, `crates/rcfd-api/tests/solid_case_fatigue_states_f1628.rs` and `crates/rcfd-mcp/tests/solid_fatigue_states_f1628.rs`. Steel, E = 200 GPa; the curve is `sigma_f` = 900 MPa, `b` = -0.09, Goodman with 600 MPa.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A two states against the file by hand, a clamped bar under pull with bending, frequency 1e-3 rad/s, von Mises and largest principal: amplitude and mean of the report; safety factor at every node; life and damage rate at every node | 1e-9; 1e-8; 1e-7 relative | D3; inertia (1e-3 / 400)^2 and the rounding of the solves; the life goes with the power 11 of the stress | 1e-11; 1e-11; 1e-10 | 100; 1000; 1000 | code verification |
| B three states of a bar with uniform stress 0, 100 and -60 MPa: worst pair, amplitude 80, mean 20, life, damage rate, smallest safety factor over the three pairs by hand, at every node | the pair; 1e-9 relative | closed form | 1e-12 | 1000 | code verification |
| C tensors made up so that the pair with the largest amplitude is not the worst and the smallest safety factor belongs to a third pair | the pairs; 1e-12 relative to the formulas written out | D5 | 1e-15 | 1000 | code verification |
| D two states against `evaluate_harmonic` of half the sum and half the difference: von Mises; largest principal | the same bits; 1e-12 relative | D3 | 0; 1e-15 | exact; 1000 | code verification |
| E the states in another order | the same numbers bit for bit, the same pair of names | D3 | 0 | exact | code verification |
| F refusals: one state; `mean_loads`, `alternating_loads` beside the states; an unknown load; a load twice in a state; two equal states; a load in no state; a bad name; a wrong type; no frequency; `[nonlinear]`; `fatigue.method`; a mean above the strength, which names the two states | an error at the key | D1, D10, D11 | met | exact | input refusal |
| G the names of the report entries and of the arrays of the `.vtu`, with and without `fields` | as in D7, D8 | D7, D8 | met | exact | code verification |
| H a project run of a case with states through the tools | finished, with the files that `rcfd solid` writes | F-1472 | met | exact | code verification |
| I the schema less `states`, with the old texts | digest 0xaeaf4948b34f74fa | D12 | equal | exact | unchanged default output |
| J every other existing test, unedited but for the six constants above | 0 failed | D12 | 0 | exact | unchanged default output |

Mutation: the worst pair is that with the largest amplitude before the correction. C must fail. Committed as a patch.

## Decision rule

**done** when A to J hold in the pull request on every system it runs on and the mutation is caught; **partial** otherwise.

## Not covered

What D6 names. States from nonlinear solves (D10): a follow-up. Counts of cycles per state and a sequence with rainflow counting.

For the lead: roadmap entries

- F-1628: the proposal is `docs/roadmap/proposals/1709-F-1628.json`; its status holds only after A to J and the mutation have run.
- Proposed follow-up, no number taken: each state of `[fatigue.states]` from its own nonlinear solve, with contacts, preloads and friction (D10).

## Amendment 1 (2026-12-28, before any run of a check)

Check E asks for the same numbers bit for bit. That holds for von Mises, which takes squares of the amplitude. For the largest principal stress the closed form of the principal values takes a cosine and need not round a tensor and its negative alike. There the limit is 1e-12 relative for the amplitude, 1e-12 of the strength for the mean and 1e-11 for the safety factor (estimate 1e-15); the pairs stay the same.

The six digests on the new schema, computed from the exported schema by a small program that also gives the six old values once `states` and the new texts are taken back: 0x97a7a9f41773c9c4 in the place of 0xaeaf4948b34f74fa (four files), 0x64f24c118316fc6e in the place of 0xa2522fa6b9efe42a and 0x579a57de96076cc6 in the place of 0x0bb60c9a093c4d8c. The text and the hash of the defaults are those of before (0x8a43c41f597ce8e9, 0x9a6949ca431f3dfd).

## Amendment 2 (2026-12-28, before any run of a check)

As built, every state made a factor of its own, and `[solver]` was neither read nor refused. On a part of 49 thousand nodes that is 3.5 GB and about four minutes for each state by ADR 1713, against one minute for a static run with `method = "cg"`. By the lead's decision:

- **D13, one factor.** The states differ in their loads only. With the direct solver the first state makes the factor and the others use it. The factor is kept with its matrix and is used again only for a matrix with the same entries; for any other it is made anew. So the numbers are those of one factor per state, also where a load changes the matrix.
- **D14, the solver.** Every state is solved by `[solver]` as a static case is, with its defaults: `direct` or `cg` with the same keys and the same refusals. The report gives per state `solver`, `iterations` and `relative_residual`. No schema changes: `[solver]` is a key of every solid case.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| K states with one factor against a static solve of each: displacements, reactions, residual; on the plain path and with a rigid set; the count of factors | the same bits; one factor | D13 | equal | exact | code verification |
| L a state with another constraint among them | the same bits; a new factor | D13 | equal | exact | code verification |
| M `method = "cg"` at the tolerance 1e-12 against `direct`, two states and one without loads: amplitude, mean and safety factor; life and damage rate | 1e-8; 1e-7 relative | tolerance table, same discrete problem by two routes; the life goes with the power 11 of the stress | 1e-10; 1e-9 | 100; 100 | code verification |
| N the report names the solver of each state; `cg` with one iteration allowed is an error that names the state; a key of `cg` beside `direct` is refused | met | D14 | met | exact | input refusal |

They join the decision rule. Not covered: `cg` builds its preconditioner for every state, so it costs one static run per state.

## Results 1 (2026-12-28, Windows, hosted run 52203365466, only the new test files)

| Check | Measured | Limit | Holds |
| --- | --- | --- | --- |
| A | amplitude, mean and equivalent amplitude 6e-14; safety factor 5.4e-14; life and damage rate 1.5e-12 | 1e-9; 1e-8; 1e-7 | yes |
| B | the pair; amplitude and mean 2.4e-14; life and damage rate 2.5e-13; safety factor 2.2e-14 | the pair; 1e-9 | yes |
| C | equal in every printed digit | 1e-12 | yes |
| D, E | at most 5e-4 of the limit of each value | 1e-12; amendment 1 | yes |
| F | the refusals of the evaluation hold; in the case file a bad state name was refused without its key and line | an error at the key | **no** |
| G, H, I | met | exact | yes |
| K, L | the same bits | exact | yes |
| M | amplitude, mean and safety factor 1.6e-13; life and damage rate 2.4e-12 | 1e-8; 1e-7 | yes |
| N | the test stopped at the name of the solver, `cg-ic1, shift 4e-3 after 3 breakdown(s)`, where it expected `cg-ic1` alone; its refusals did not run | met | open |

J and the mutation have not run.

Two causes, two changes, no limit changed:

- **F was a fault of the code.** The settings tree refuses a name with other characters before the refusal of D1 is reached, and it names neither key nor line. The names are now looked at together with the errors of the schema, so the message of D1 comes with its key and line. The rows of F after that one have not run yet.
- **N was a fault of the test.** The report names the solver as a static run does, with the shift that its preconditioner needed. The test now takes `cg-ic1` with or without such a shift, and nothing else.

F and N need another run.

## Results 2 (2026-12-28, Windows, hosted run 52206634234, only `solid_case_fatigue_states_f1628`)

| Check | Measured | Limit | Holds |
| --- | --- | --- | --- |
| F | every refusal of the list at its key and line, the bad state name among them; a mean above the strength names the two states | an error at the key | yes |
| N | the solver, iterations and residual of each state; one iteration of `cg` ends with an error that names the state; `tolerance` beside `direct` is refused | met | yes |

A, B, G, I and M hold again; the numbers of M are those of the first run. So A to I and K to N hold on Windows. J, which needs the six constants, and the mutation have not run; until then the item is partial.

## Results 3 (2026-12-28, Windows, hosted run 52230854189, 88 test files by name)

The run took 72 older test files, those that a solid case can touch, and the 16 new ones of this and the neighbouring items, on a branch that holds all of them (F-1575, F-1628, F-1633, F-1632 and F-1640). Of the older files 332 tests passed, 54 are ignored in the source and 6 failed. All six are tests of the digests of the schemas, in the files named under "Existing tests that move" of ADR 1709. They give the values that were computed for them before the run: 0x97a7a9f41773c9c4 in four files, 0x64f24c118316fc6e in `solid_keys_in_schema_f1074.rs` and 0x579a57de96076cc6 in `solid_case_random_fatigue_f605.rs`. No other test failed.

| Check | Measured | Limit | Holds |
| --- | --- | --- | --- |
| J | 0 failed beside the six constants, in 72 files | 0 failed, every existing test | for these files; the others have not run |
| Mutation (`fatigue_states_f1628.mutation.patch`) | `c_the_worst_pair_is_not_that_of_the_largest_amplitude` fails | must fail | yes |

The item stays partial until the six constants are changed with approval and the whole list has run in the pull request.
