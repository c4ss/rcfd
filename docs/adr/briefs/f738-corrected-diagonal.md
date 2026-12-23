# Brief: F-738 (lead, 2026-12-23)

Branch: f738-corrected-diagonal
Items: F-738
ADR: 1386
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): partial; 1; 0; 1; 109152

## Goal

/goal `solver.component_diagonal = "corrected"` is ready to become the default: guard, library support and tests are on the branch with the default unchanged, the flip is a patch measured in a hosted gate, and the lead has the full list of what moves, with sizes, and what users have to do.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- docs/process/agent-rules.md 14341
- docs/component-diagonal-default.md 18629
- docs/adr/0650-f712-registration-symmetry-planes-and-a-uniform-in-plane-flow-on-the-annulus-interface-pair.md 29871
- docs/process/lead-process.md 19382
- docs/adr/1368-f1300-registration-fan-passage-seams-that-match-with-an-offset.md 26929

## Task

Shortened by the agent from the lead's message.

1. Branch and worktree f738-corrected-diagonal off a018fda6e. Brief and registration alone in the first commit.
2. Register predictions (which hashes, tests and shipped cases move, by how much) and limits: exact half-channel and plug
   solutions, packed_bed, bit identity for cases without such planes (steady, transient, variable density, adapted, moving
   mesh, MRF), old case files that write "averaged" keep their bits.
3. Decide what happens where "corrected" is refused today (consistent correctors, mesh adaptation): no case that worked
   without the key may be refused, none may silently get the drag. Also restart files of older versions, the lag estimate,
   the library defaults, the design loop, generators and recipes, the settings hash; an old and a new run never look identical.
4. New tests and at least four committed mutation patches.
5. Full enumeration of what moves by hosted runs on branches `gate/f738-<date>`, compared with the gate of the base (run
   51248597236), with the transient_sources t3d test that ADR 0650 did not run.
6. Docs: component-diagonal-default.md, case-schema.md, a changelog passage: what changes, by how much, how to get the old
   results.

## Correction by the lead, the same day, before the registration

The flip of the default and every re-recorded value (the packed_bed row, hash tables, goldens, the 11 tests) stay out of
the branch's commits. They are patches in the scratch folder, applied only on the hosted gate branch, whose name and commit
message say that it is a measurement. The guard of the transient split is committed on its own with the default unchanged,
provided no recorded result moves by it. The lead asks the maintainer again; the outcome needed for that question is the full
list of what moves, with sizes, and what users have to do.
