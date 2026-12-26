# Brief: the field store says the unit of the pressure (F-1435, ADR 1561)

From the lead, 2026-12-25. The lead gave no size: the Size (lead) line is the agent's, from its registration, and its last value is
the sum of the reading list.

Size (lead): done; 0; 0; 0; 133709

**Goal.** A probe, a curve and the legend in the window of a new run show the right unit for pressure and every other field whose
unit the engine knows, never a guessed one, in a draft pull request with green hosted checks.

1. The unit comes from the engine at the time of storing (kinematic or static pressure, turbulence quantities, temperature), not from
   a name in the Studio. Where it does not know, "unknown" stays.
2. An older store without the unit opens as before and says "unknown". If the unit changes bytes of a stored file that a test or a
   recorded hash pins, find the additive way; no existing test, golden entry or planted fault edited, `baseline_hashes` untouched.
3. The row of step 3 in `docs/windows-trial.md` is corrected in the same pull request.
4. Branch `f1435-field-units` from `origin/f1423-one-clock`; the pull request only after 1357 has merged. At most 2 hosted jobs.
   `docs/adr/index.md` left alone.

## Reading list

- docs/process/agent-rules.md 15042
- docs/run-control.md 41117
- crates/rcfd-api/src/fieldstore.rs 6463
- crates/rcfd-tsstore/src/lib.rs 41856
- crates/rcfd-api/tests/fieldstore_w47c.rs 7680
- crates/rcfd-api/tests/fieldstore_w48d.rs 5587
- crates/rcfd-cli/tests/run_flags_w48a.rs 7381
- crates/rcfd-workspace/tests/shipped_store_f834.rs 8583
