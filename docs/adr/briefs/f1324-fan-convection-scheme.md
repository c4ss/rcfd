# Brief: F-1324 (lead, 2026-12-23)

Branch: f1324-fan-convection-scheme
Items: F-1324
ADR: 1397
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal A convection scheme with which the torque of the walls of the 120 mm fan and the angular momentum of the air agree, or the cause why none does, and the numbers of the fan that can then be trusted.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below. The base is ADR 1381 (F-1312).

## Task, in the lead's words

> Next: F-1324, ADR 1397, "A convection scheme with which the 120 mm fan's torque balance closes". One question for the maintainer behind it: which number for pressure rise, torque and efficiency of the default fan can be trusted.
>
> Register before any run: tvd_minmod and, as a second arm, one more bounded or limited scheme of higher order than the solver offers for steady simplec in the rotating frame (say from the source which exist and which hold on the offset seam); design point, meshes C and M and a third mesh of the same kind with a constant ratio (the finest that fits a hosted runner's memory and six hours; if none fits, say so and register a coarser third one). Limits: balance torque against wall torque within 2 % on M; the false part falls with refinement at the order registered; pressure rise, wall torque and efficiency with a grid convergence index of at most 3 %; the flow settles (F-1315's message absent, monitors steady). Rows also for y+ and for the wall treatment, because the wall torque depends on them. Start from the upwind solution, and show on C that a start from rest gives the same answer.
>
> If it settles only with other relaxation, that is a row with one change at a time, not a silent setting. If no scheme settles, report that as missed and give the cause by F-1310's method; no blending factor tuned after the result.
>
> The static rise at 0.065 m3/s is about 4 Pa, so also run two lower flow rates on M with the winning scheme and give the three points as a small curve; say which quantity (total to static, total to total) a data sheet would call pressure, from open literature.
>
> Hosted runs, at most four jobs at a time, gate branch deleted afterwards, checkbatch before each push (format, patches, counts). Base lead-batch19-1223, new branch f1324-fan-convection-scheme; brief and registration alone first.

"Higher order than the solver offers" is read as "of higher order, that the solver offers": the next words ask which exist in the source.

The standing rules are those of `docs/adr/briefs/f1271-wall-velocity-consumers.md`, section Task. Scratch folder: `E:/projects/cfd/w49i-work/f1324-fan-convection-scheme-scratch`.
