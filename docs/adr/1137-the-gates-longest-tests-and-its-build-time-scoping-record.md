# ADR 1137: The gate's longest tests and its build time (scoping record)

Status: RECORDED 2026-12-16, a scoping record. It registers no check. It states what two read-only scouts of the lead
found and the two items the lead entered from it (F-1189, F-1190); each item's own registration fixes its limits before
any code.

Written by the lead (Claude Fable 5.2, `claude-fable-5-2`) at main 3fd054ea0 from the reports of two background agents
(Claude Opus 5.5), which changed nothing, built nothing and dispatched nothing. Their full notes are not in the
repository; the numbers below are the ones the items rest on, unverified by the lead, and each item's registration
measures its own again. It follows ADR 1132, whose selection does not make a change in the solver's core crates cheaper.

## The maintainer's request

The lead asked (2026-12-16): "Do you want me to scope two more items: one for the 30 longest tests (shorten, or run on
the daily gate only), and one for build time on the gate shards?" The maintainer: "yes, scope both".

## The longest tests

- One full run has per-test times on disk (49646095945: 6,852 tests, 38,135 s). The 30 longest take 46.6 % of it, the 100
  over 60 s take 63.5 %. The spread between runs is known for 13 of the 60 longest only (largest over smallest 1.01 to
  1.74).
- Read from the sources, not run: `immersed_unsteady_force_f346::a2t_c1` (2,657 s) computes what
  `immersed_solid_f219::a3` (2,015 s) computes and asserts its printed digits; `wall_motion::d5c` (639 s) asserts nothing
  that `d5d` does not; the ADR 0060 Blasius test (459 s) has a successor of 103 s in the gate (ADR 1023, open question
  1); five tests (1,951 s) are printed records or diagnoses that assert nothing or only that a solver converged.
- The longest shard's test step was 64.8 minutes in that run and would be 53.0 with a split from current times: the
  split by an older run's times cost about 12 minutes. With the 2, 10 or 30 longest tests out of the run and a current
  split it would be 46.5, 36.5 or 28.3 minutes.
- No test is run "on a schedule only" today: `scripts/gate_test.py` has no tiers, a heavy record (`#[ignore]`) is run
  once by the agent that registers it, and ignoring long tests by default was considered and not taken
  (`docs/test-process.md`, option 15). A list file read by `gate_test.py`, as `scripts/gate_limits.tsv` of ADR 0740 is,
  would touch no test file (the scout's inference).

## The build

- Over 32 Windows shard jobs of 2026-12-16: the build (`cargo test --workspace --release --no-run`, 1,373 test binaries)
  takes a median of 28.2 minutes per shard (18 to 38); a shard spends a median of 33.3 of its 86.2 minutes not running
  tests. About 6.7 minutes go to dependencies and the 19 libraries, 21.5 to compiling and linking the test binaries.
- Every shard builds the whole workspace from an empty target folder; nothing is cached; clippy's build is not reused;
  debug information and incremental builds are already off.
- Options and what they could save (inference): build once and hand the binaries to the shards (about 28 minutes of
  each shard, 85 runner-minutes a run, little wall-clock since the build still comes first; 221 test files use `env!`
  and need the same checkout path); each shard builds only the binaries it runs (needs a split by binary); a dependency
  cache (the 6.7 minutes at most; a gate branch reads only caches saved from main); another linker on Windows (unknown);
  fewer and larger test binaries (the largest saving, and it renames every test: its own item, not entered).
- Linux has no current number: its gate stopped at clippy until today's fix.

## The items

1. F-1189: the gate's longest tests. A tier that runs on a schedule only, the split from current times, and a list of
   candidates with the evidence for each; no test moves, is retired or is shortened without the maintainer's word for
   that test.
2. F-1190: the gate's build time. Measured first (one run with build timings), then the option the measurement favours.

## Questions for the maintainer

1. May any test leave the dispatched and daily gate for a schedule-only tier at all: (a) yes, by a list the maintainer
   approves row by row, each row still run weekly (recommended); (b) no, only duplicates are retired; (c) no change.
2. The printed records and diagnoses that assert nothing: (a) to the schedule-only tier (recommended); (b) removed;
   (c) kept.
3. The three covered tests (a2t_c1 against a3, d5c against d5d, the ADR 0060 Blasius test): retire each after an
   agent has shown by a run that the pair is the same computation (recommended), or keep.

## The maintainer's answers (2026-12-16)

"yes to all three recommendations, swarm F-1189 and F-1190". So: (1) a test may leave the dispatched and daily gate for
the schedule-only tier by a list approved row by row, each row still run weekly; (2) the printed records and diagnoses
that assert nothing go to that tier; (3) each of the three covered tests (a2t_c1, d5c, the ADR 0060 Blasius test) is
retired after an agent has shown by a run that the pair is the same computation.
