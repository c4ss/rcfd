# Brief: F-1317 (lead, 2026-12-23)

Branch: f1317-laminar-restart-state
Items: F-1317
ADR: 1395
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 36298

## Goal

/goal A laminar run that is stopped and continued gives the bits of the uninterrupted run, or writes no restart file and
says what the file would lack.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1383-f1314-registration-checkpoint-and-restart-of-the-two-equation-turbulence-state.md 20259

Then `docs/run-control.md`, section Checkpoints. The base is d73ce1749, the tip of lead-batch18-1223.

## Task, in the lead's words

> Next: F-1317, "Restart files of laminar runs that hold their whole state", ADR 1395. Acceptance (follow-up in docs/roadmap/proposals/1383-F-1314.json on lead-batch18-1223): a steady simplec run in a rotating frame, and one with solver.bulk_velocity, stopped and continued gives the bits of the uninterrupted run; a steady run with scalars, chemistry, radiation or another state that the file does not hold writes none and says which; files written before stay readable. Read ADR 1383 (F-1314 has just added the turbulent state; reader, refusals, the list by run type) and docs/run-control.md first.
>
> Add: (1) a table by run type of every piece of state the solver carries between iterations, from the source, with file / not in file / rebuilt exactly, steady and transient; (2) the size of today's silent difference for each gap you find, on one run each, so that a user can judge old continued runs; (3) an old file (without the new state) is continued as today but says in words that the state is missing and the run will differ slightly; whether files of runs without the gap keep their bytes is a row; (4) what an older program says to a new file.
>
> If an existing test asserts today's behaviour (runctl.rs around 98 to 112 is one that asserts a refusal), stop with the exact text. Base lead-batch18-1223, new branch f1317-laminar-restart-state; brief and registration alone before code; 2 jobs, 2 threads; no builds in a Studio phase that I announce.

## Standing limits

No edit of an existing test, golden or hash table; no re-recording of `baseline_hashes`; defaults keep their bits; no push,
no merge, no commit trailers.
