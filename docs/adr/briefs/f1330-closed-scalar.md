# Brief: F-1330 (lead, 2026-12-23)

Branch: f1330-closed-scalar
Items: F-1330
ADR: 1401
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; not given

## Goal

/goal A steady scalar in a closed domain without a fixed value keeps its mean and converges, or is refused with the reason before it
starts.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1395-f1317-registration-restart-files-of-laminar-runs-that-hold-their-whole-state.md 40500

In ADR 1395 the finding is in addendum 1. The base is the final tip of f1317-laminar-restart-state.

## Task, in the lead's words

> Then F-1330, ADR 1401, your follow-up: "A steady scalar without a fixed value keeps its mean", acceptance as you wrote it, plus: `rcfd check` says it at the key; the energy equation with all walls adiabatic and the P1 and electric potential equations are looked at for the same drift and either shown sound or treated the same; an existing test or golden that would change is reported with its text. Branch f1330-closed-scalar off your final tip; brief and registration alone first; 2 jobs, 2 threads.

> The plan for F-1330 is agreed: stage 1 tests the cause against its rivals, then keep the mean where the sources balance, refuse a net source at its key, transient runs unchanged. If a uniform solution cannot meet its tolerance because the residual is divided by the variation, treat this as its own row: a run that has reached the answer must be able to say so, without moving the residual of any case that converges today.

The acceptance as proposed in `docs/roadmap/proposals/1395-F-1317.json`:

> A steady run with a passive scalar in a closed domain without any fixed value keeps the volume mean of its start to round-off and converges, or is refused with the reason before it starts; runs with a fixed value keep their bits.

## Standing limits

No edit of an existing test, golden or hash table; no re-recording of `baseline_hashes`; defaults keep their bits; no push,
no merge, no commit trailers.
