# Brief: F-1291 (lead, 2026-12-22)

Branch: f1291-sst-solved-motion-case
Items: F-1291
ADR: 1354
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): partial; 0; 1; 1; 16039

## Goal

/goal k-omega SST with a solved motion or a six-DOF body from the case file: ADR 1309 D1's refusal, the registry condition dm_turbulence and the schema text of dynamic_mesh lifted; the case-file run has the bits of the library run; the combinations that stay refused are named at their key.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, ADR 1295, 1309 and 1351.

## Task

The lead's words of 2026-12-22, filed by the agent:

- F-1260 is accepted as written, including the split into a library branch and a held branch, the second gap (the lent turbulence state in the strong coupling), and no opt-in, since no existing run changes. State in the ADR that "no existing run changes" is by reading until the unedited suites have run.
- Next, write only: F-1291 "SST with a solved motion or a six-DOF body from the case file", phase 9, deps F-1259, F-1260, ADR 1354, branch f1291-sst-solved-motion-case on top of f1260-lift-refusals. Lift ADR 1309 D1's refusal, the registry condition dm_turbulence and the schema text of dynamic_mesh, and register checks: the case-file run has the bits of the library run, and the combinations that stay refused are named at their key. Keep every edit of an existing test or golden out of the branch as a patch in your scratch folder with exact old and new text; I ask the maintainer for F-1260's two rows and these together once your runs have proven them in a scratch copy.
- Do not compile or run: you are fifth in the build queue, behind F-1284. Report when written.

The item is not yet in `docs/roadmap.json` of this branch; the Goal above is made of the lead's words. The standing rules are those of `docs/adr/briefs/f1271-wall-velocity-consumers.md`
([that brief](f1271-wall-velocity-consumers.md)), section Task. Scratch folder: `E:/projects/cfd/w49i-work/f1291-sst-solved-motion-case-scratch`.
