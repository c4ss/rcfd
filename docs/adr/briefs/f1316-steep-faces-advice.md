# Brief: F-1316 (lead, 2026-12-23)

Branch: f1316-steep-faces-advice
Items: F-1316
ADR: 1393
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal Meet the item's acceptance: a user whose steady `simplec` case will run away on steep faces is told the cure before the run, and the guard no longer advises what makes it worse.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then ADR 0084, ADR 1377 with its addendum 2, ADR 1387, ADR 0172 (the computed set-up rules), `crates/rcfd-api/src/rules.rs`, the guard's message in `sim.rs`.

## Task, in the lead's words

> F-1316, without the default (that is the maintainer's), ADR 1393. Title: "simplec on steep faces: face_flux is advised before the run, and the guard no longer advises what makes the growth faster".
>
> Acceptance (mine, not on main): (1) a set-up rule with a code of its own (the SV300 series; SV304 and SV305 are taken by F-1293 and F-1223, not on main yet, so SV306) warns in validate_case, rcfd check and at the start of a run when a steady simplec case with the gradient correction has faces above a registered angle, names the count and the steepest face and gives the fix velocity_correction = "face_flux"; silent on every shipped case that settles, or, where a shipped case has such faces and settles, a measured reason for the threshold;
> (2) the existing divergence guard's text no longer advises lower relaxation factors for this pattern; ADR 1377 measured that this makes the growth faster: state for which patterns the old advice holds, with a run each;
> (3) results, exit codes, hashes and files of runs without the warning unchanged;
> (4) face_flux itself measured on at least three shipped steady cases: same answer within a registered distance and its cost in iterations, so the advice is safe.
>
> If an existing test or golden pins the guard's text or the list of diagnostics of a case that would get SV306, stop with the exact text. Base lead-batch18-1223, new branch f1316-steep-faces-advice; brief and registration alone before code; hosted runs as before, at most three jobs at a time, many other runs are queued. Report by final message.

The standing rules are those of `docs/adr/briefs/f1271-wall-velocity-consumers.md`, section Task. Scratch folder: `E:/projects/cfd/w49i-work/f1316-steep-faces-advice-scratch`.
