# Brief: F-1438, why the steady room around a free-standing fan diverges (lead, 2026-12-26)

Branch: f1438-steady-room
Items: F-1438
ADR: 1570
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): done; 0; 15; 0; 136040

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave a ceiling of 15 job hours and no other size: the rest of the Size (lead) line is the agent's, and its last value is the sum of the reading list.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/0102-wave41b-simplec-boundary-compensation-forward-vent.md 26011
- docs/adr/1421-f1346-registration-the-pressure-mode-near-the-steep-faces-and-a-notice-during-the-run.md 24947
- docs/adr/1548-f1427-registration-the-static-rise-of-a-fan-that-stands-free-in-time.md 29369
- crates/rcfd-api/src/bc_cat.rs 40671

## Task (the lead's message)

> Next: F-1438 (why the steady room around a free-standing fan diverges), ADR 1570, acceptance as in your proposal. It comes before the long mean, because a fault in the program would touch every user's open room.
>
> 1. Look for the small case first: an open box with a jet and an opening whose pressure follows the speed of the last iteration costs minutes, the fan's room hours. A swing that changes sign every iteration points to an explicit coupling; an estimate of its gain by hand (relaxation, speed, opening area) belongs into the registration as a prediction.
> 2. Register limits, controls and the table of what each outcome means before the runs; one planted fault if code or a test is added, caught on Windows and Linux.
> 3. A repair is opt-in or leaves every converged result bit for bit as it is; otherwise propose it only. If users can run into this today, say which warning would help them and whether one exists.
> 4. No existing test, golden entry or planted fault edited. Branch f1438-steady-room from origin/main. At most 2 hosted jobs at a time, 15 job hours of your own.

The acceptance:

> Every limit not stated here is registered in the ADR before the run. The steady run body/s1 of ADR 1548 goes on from the saved file of body/0 and diverges at iteration 4531, with a pressure level that swings from iteration to iteration. The cell and the patch where the growth starts are recorded, and the first iteration at which the pressure there leaves its range of before. The run is made again with each of the three openings in turn as a plain fixed pressure, to say whether an opening whose pressure follows the speed of the iteration before is the cause. The result says program or set-up. If it is the program, a small case shows the same growth and a repair is proposed that changes no default.

## Goal

/goal The cell, the patch and the iteration where the growth starts are recorded, each of the three openings has been replaced in turn, and the result says program or set-up; if it is the program, a small case shows the same growth and a repair without a changed default is proposed or made; in a draft pull request with green hosted checks.
