# Brief: F-1344 (lead, 2026-12-23)

Branch: f1344-fan-mesh-independence
Items: F-1344
ADR: 1423
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal A pressure rise of the default 120 mm fan that does not depend on the mesh by more than 3 %, or the direction of the mesh that prevents it.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below. The base is ADR 1397 (F-1324) with both addenda.

## Task, in the lead's words

> Then F-1344 (a pressure rise that is mesh independent to 3 %): ADR 1423, registration only for now: use the family S1, S2, S3 of docs/meshing.md, the outlet in radial equilibrium and tvd_minmod, with a fourth finer mesh if F-1347 gives one; name what each hosted job costs. Send me the registration before anything runs.

The acceptance is taken from the follow-up of ADR 1397 (`docs/roadmap/proposals/1397-F-1324.json`, key `fan-mesh-independence`). The item is not in the roadmap of this tree yet; if the lead's text differs, the registration is amended before any run.

The standing rules are those of `docs/adr/briefs/f1271-wall-velocity-consumers.md`, section Task. Scratch folder: `E:/projects/cfd/w49i-work/f1344-fan-mesh-independence-scratch`.
