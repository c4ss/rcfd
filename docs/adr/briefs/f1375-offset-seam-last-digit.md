# Brief: F-1375, an offset-seam fan mesh does not depend on the last digit of its inputs (lead, 2026-12-24)

Branch: f1375-offset-seam-last-digit
Items: F-1375
ADR: 1466
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 1; 145416

Written down by the agent from the lead's message, which gave the task as text and not as a file. The size line and the reading list are the agent's.

## Goal

/goal The step at which offset_seam amplifies a last digit is found and shown by a test that switches it alone, and an opt-in form of the construction gives the same mesh on Windows and Linux to 1e-9 of its size, or ADR 1466 shows why not.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1422-f1347-registration-an-offset-seam-angle-that-does-not-grow.md 21693
- docs/adr/1424-f1348-registration-the-fallback-chain-and-the-last-digit.md 14914
- docs/adr/1431-f1353-registration-a-restart-file-goes-from-one-system-to-the-other.md 14045
- crates/rcfd-mesh/src/fan_offset.rs 45212
- crates/rcfd-api/tests/offset_seam_refinable_f1347.rs 21510
- crates/rcfd-mesh/tests/c_grid_last_digit_f1348.rs 13701

## Task (the lead's message)

> F-1375, ADR 1466: "An offset-seam fan mesh does not depend on the last digit of its inputs". Why: your F-1348 control showed a spread of 5.5 degrees for offset_seam on S1; F-1353 (ADR 1431) found that of 101 generated meshes only the 12 fans with offset_seam or offset_seam_refinable really differ between Windows and Linux (5.9e-5 to 2.8e-2 R); and offset_seam_counts_f1319 q_the_study_family_keeps_the_limits gives 63.7 degrees on hosted ubuntu where 60 is the limit (run 51486117831, "P1 S1 default"). The maintainer's 120 mm fan uses this construction. Acceptance, every other limit registered before the run: the step at which a last-digit change is amplified is found and shown by a test that switches it alone; then either an opt-in form of the construction gives, over at least 25 last-digit changes on known and at least two held-out blades, a spread of the worst angle of at most 0.1 degree and on Windows and Linux meshes that differ by at most 1e-9 R, with worst angles no worse than today's by more than a registered margin, or it is shown why that cannot be had; every present construction keeps its bits. If the opt-in form should replace the present one, that is a question for the maintainer (it moves results). New branch f1375-offset-seam-last-digit in a new worktree from lead-batch20-1223. Rules as before; Linux locally in WSL (in your own folder, never shut WSL down: the maintainer's programs run there) or on a hosted gate branch of your own. At most 2 build jobs and 2 test threads, one cargo command at a time. When F-1351's runs end, finish that first.
