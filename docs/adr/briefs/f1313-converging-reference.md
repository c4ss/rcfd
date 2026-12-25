# Brief: F-1313 (lead, 2026-12-23)

Branch: f1313-time-order
Items: F-1313
ADR: 1382
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): partial; 1; 1; 0; 116646

The lead gave this work in two messages; the agent filed them here, word for word, because no brief file was issued. The lead gave no goal line and no size: the goal is put together from the first message, and the Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

/goal Stage 1 of F-1313: it is known, from runs that tell the rival causes apart, whether the first order in time of the reference of ADR 1356 is a fault of the solver or of two outer iterations; stage 2 only after the lead has seen stage 1.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/0822-f885-registration-the-order-floor-of-the-pimple-step-a-finer-order-case-and-check-h.md 31922
- docs/adr/0073-wave34b-transient-floor-pimple-lag.md 41565
- docs/adr/1356-f1289-registration-case-key-of-the-carried-interface-defect.md 24142

## Task

First message:

After the two rows of F-1268: your follow-up is F-1313, ADR 1382 (enter it with that id; the clashing F-1308 in the dry run is renumbered). Split it in two stages. Stage 1 first and alone: is the first order in time a fault of the solver or of two outer iterations? Smallest case that shows it: the conformal block of your reference, and an exact unsteady solution if one fits (Taylor-Green on a fixed and on a turning block), pimple with 2, 4, 8 and converged outer iterations, BDF2 and Euler, three time steps; the start of BDF2 (the first step) separated from the rest. Name the rival causes and the run that tells them apart before you register. If the solver's documented second order does not hold for a user's normal settings, tell me at once: that concerns every transient run, not only the turning ones. Stage 2, the converging reference and check A, only after I have seen stage 1. Small cases, minutes each, 2 build jobs and 2 threads here, or hosted as a matrix (at most 4 jobs). Brief and registration alone, before code.

Second message:

F-1313: the record (ADR 0822, 0073) and your four rivals are accepted for stage 1; put F-885 in the deps. Two additions. (1) Whatever the result, the item gives the users a short passage where time schemes are chosen (docs/case-schema.md at the time scheme and the page on transient runs): when BDF2 reads first order with the default face flux, how to see it, and that solver.rhie_chow.step_consistent = true restores it, with the numbers of ADR 0822; as docs only, checked by docs_site. (2) Measure what step_consistent costs (time, iterations) and whether it is stable at small and large steps on your cases, so that the maintainer could one day judge the default; no change of a default now, just the facts, and the list of recorded results that would move if it is cheap to get.

Third message (stage 2):

Stage 1 at bd3169a36 is accepted: F-1313 partial, Q and U stay missed. F-1310 and yours go into batch 18. Stage 2 is yours: a reference for ADR 1356's check A with component_diagonal = "corrected" in every run, reference and pair, time step and mesh chosen from your measured orders; register the reference's own error bound (Richardson from two steps and two meshes, at least 5 times below the limit of check A, otherwise stop and tell me) and the limit of check A unchanged; then check A once. Commit the registration alone. Before the long runs give me their expected duration on 2 threads; if it is over 2 hours, use hosted runs on a gate branch (fmt_check over all crates first). Base: lead-batch18-1223.
