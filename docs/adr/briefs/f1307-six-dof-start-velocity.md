# Brief: F-1307 (lead, 2026-12-23)

Branch: f1307-six-dof-start-velocity
Items: F-1307
ADR: 1396
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 26720

Written down by the agent from the lead's message of 2026-12-23, which is the order.

## Goal

/goal The start velocity a case gives a six-dof body is used, or refused at its key with what to write instead; cases without the key keep their bits.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1330-f1278-registration-the-initial-angular-velocity-of-a-six-dof-body.md 10681

## Task

- The item is F-1307 in `docs/roadmap.json`; its acceptance there is the target.
- Follow the form and the error texts of F-1278 (ADR 1330), so that both can land together.
- For a hinge the velocity of the centre of mass follows from the rate about the pivot: a value that agrees within round-off is accepted, another is a located
  error that says what to write. A value without `angular_velocity` is refused, not guessed.
- List every tracked case and test that states such a value. If an existing test would change: stop, with the exact text.
- Brief and registration alone before code; 2 build jobs, 2 test threads; no builds while the lead announces a Studio phase. Nothing is pushed.
