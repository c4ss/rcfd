# Brief: F-1278 (lead, 2026-12-23)

Branch: f1278-held-start-rate
Items: F-1278
ADR: 1330
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 26720

Written down by the agent from the lead's message of 2026-12-23, which is the order.

## Goal

/goal The code of F-1278 stands ready on a branch, checked, so that it lands the day the maintainer allows one line of motion_mesh_bits_f1065.rs to go.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1330-f1278-registration-the-initial-angular-velocity-of-a-six-dof-body.md 10681

## Task

- Acceptance as in `docs/roadmap.json`. ADR 1330 is the registration; what is missing goes into an addendum committed before the code: the start rate against an exact solution (no torque, a constant torque), the
  velocity of the centre of mass of a hinge, restart if such a run can be written, solved motions coupled implicitly, the tracked cases that state the key.
- Do not edit `motion_mesh_bits_f1065.rs`. The one-line deletion stays a patch file beside the logs; a throwaway copy shows that the recorded hash D4 holds with it and what fails without it. K1, K2 and K2b of
  `numbering_case_f1268.rs` run again in the same copy.
- Branch from f1307-six-dof-start-velocity; its test `r1_a_hinge` changes with this item. At least two mutations. 2 jobs, 2 threads; no builds in a Studio phase that the lead announces. Nothing is pushed.
