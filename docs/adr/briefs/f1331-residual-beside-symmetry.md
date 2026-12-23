# Brief: F-1331 (lead, 2026-12-23)

Branch: f1331-residual-beside-symmetry
Items: F-1331
ADR: 1403
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 1; 1; 0; 16039

## Goal

/goal Meet the item's acceptance: it is known why the velocity residual of a settled steady flow stands still beside a symmetry plane, and whether the solution or only the residual is at fault; the user finds the answer on the page of the key.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then ADR 0010, `docs/component-diagonal-default.md`, ADR 1393 with its addendum, `SimpleSolver::iterate` in `crates/rcfd-fv/src/simple.rs`.

## Task, in the lead's words

> Next: F-1331, ADR 1403, your follow-up "The velocity residual stands still beside a symmetry plane in a settled flow", acceptance as you wrote it. It matters because a good run then ends with exit code 5 and looks failed.
> Test this rival first: solver.component_diagonal. The default "averaged" brakes the flow along symmetry planes (F-1313, ADR 1382; F-738, ADR 1386, branch f738-corrected-diagonal, which makes "corrected" ready as a default; F-1223, rule SV305). Run your ramp with "averaged" and "corrected", and with the plane aligned with an axis and turned, before anything else. If "corrected" cures it, say so, measure it on two meshes and three ramps, add it to the text of the page and name it to F-738 as evidence; then only the residual's definition remains to be judged: is the solution with "averaged" wrong, and by how much against "corrected" and a mesh refined twice?
> Other rivals to register: the residual's normalisation, the wall-normal component on the plane, the relaxation, face_flux itself, the convection scheme.
> A correction only behind an opt-in or as a proposal with a list of what moves; baseline_hashes stay.
> Hosted runs for whatever takes more than a minute; there are many hosted jobs now, so at most two at a time. The local machine is paused for builds until I write "resume": registration and brief now. Base lead-batch19-1223, new branch f1331-residual-beside-symmetry.

The acceptance (ADR 1393, roadmap entries):

> Every limit not stated here is registered in the ADR before the run. Seen in ADR 1393: a 2D ramp of 58 or 60 degrees under a symmetry plane, steady simplec with face_flux, 800 cells: the pressure residual falls to 3e-14, the normalised velocity residual stands at 1.0e-2 to 2.0e-2 from iteration 60 to 600, so the run ends with exit code 5. The cause is named by runs that change one thing each (the symmetry plane, the ramp, the correction, the algorithm), and it is said whether the solution or only the residual is at fault. If it is the residual, it is corrected behind an opt-in or proposed to the maintainer with what would move; baseline_hashes stay.

The standing rules are those of `docs/adr/briefs/f1271-wall-velocity-consumers.md`, section Task. Scratch folder: `E:/projects/cfd/w49i-work/f1331-residual-beside-symmetry-scratch`.
