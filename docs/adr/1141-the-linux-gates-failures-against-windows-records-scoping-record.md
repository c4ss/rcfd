# ADR 1141: The Linux gate's failures against records taken on Windows (scoping record)

Status: RECORDED 2026-12-16, a scoping record. It registers no check. It states what the first Linux gate to reach its
tests in weeks showed, what a read-only scout of the lead found, and the item the lead entered from it (F-1191); the
item's own registration fixes its limits before any code.

Written by the lead (Claude Fable 5.2, `claude-fable-5-2`) at main c7d19d74a from the report of one background agent
(Claude Opus 5.5), which built, ran and changed nothing. Its full notes are not in the repository; the numbers below are
unverified by the lead except where said, and the item's registration measures its own again.

## The maintainer's request

The lead asked (2026-12-16): "Do you want me to scope an item for the Linux gate's bit-record failures, once I've
confirmed the cause from the logs?" The maintainer: "yes, scope an item for the Linux gate's bit-record failures".

## What happened

The Linux job of the gate had stopped at clippy (an unused import in `crates/rcfd-project/tests/write_new_f998.rs`).
With that fixed on the branch of ADR 1113, run 49811006578 (commit 0c0f3f895, ubuntu-24.04, four shards) ran its tests
and 122 failed (30, 30, 35 and 27 per shard: the lead's count from the shards' times files), while the same commit
passed the same tests on Windows in the shards finished when this was written.

## The 122, by the scout's reading of the logs and the tests' sources

- 105: a recorded hash or digest of bits differs; 62 of all 122 are in rcfd-fem.
- 6: a physically different result, none of them a matter of last digits.
  `naca0012_17_degrees_steady_f884` FT-G gives a lift coefficient of -7.23 against the recorded 0.0571 (tolerance
  0.018; the lead read this message in the log) and FT-T 0.643 against 0.685; `f885_kept_gradient_lag` 2.5e-4 relative
  against 1e-6; `f726` names line 3 where line 1 is recorded; `si_eas_local_update_f844` and `si_eas_hg7` expect a solve
  to fail and on Linux it converges.
- 10: bytes of an output file differ (numbers in text; one probably path separators, an inference).
- 1: a regenerated file differs from the committed one (`f1022_region_role_eval`).

The f884 test runs 600 steady iterations of a near-stall case that has not converged and compares one value recorded on
Windows: such a run amplifies a rounding difference. These six say something about the records themselves, on any
platform.

## The cause, as far as sources show

The C library's functions (sin, cos, exp, powf, atan2) differ in the last bit between the Windows and the Linux run
time; Rust documents them as platform-dependent; arithmetic and sqrt are exact, and rustc fuses no multiply-add by
default. `si_hex8x_bits` shows it: 25 of its 26 digests agree on Linux, and the one that differs is of the mesh built
with exp, sin and cos. No crate of the workspace routes its maths through one implementation.

## What the repository already says

Windows is the platform of record: ADR 0653 counts only the Windows job as a green gate, and ADR 0137 allows a Linux
value beside a Windows one under a rule of three conditions. Two patterns are in use in the tests: a pair of values
chosen by platform, and assert on Windows while printing elsewhere. The Linux record of
`sa_beam_opt_ins_default_f672_bits` exists and is stale.

## Options

1. A Linux record beside each Windows one (ADR 0137's rule): settles about 115; about 100 existing tests edited, the
   values taken from a dispatched Linux run.
2. One implementation of the maths on both platforms: settles about 115 and perhaps all; every Windows record and
   `baseline_hashes` would move.
3. Bits on Windows and a tolerance on Linux: about 116; needs numbers stored where only hashes are.
4. A list of tests the Linux gate does not run: all 122; Linux then checks none of those paths, and everything else
   again.

## The item

F-1191: the Linux gate reaches a state the maintainer has chosen, and the six physically different results are
explained. Its first part needs no decision: the classification made again from a run, and for each of the six what
makes the result depend on the platform and whether the same record is fragile on Windows too.

## Questions for the maintainer

1. The option. The lead recommends 4 for the 105 bit records, by a list as F-1189's (Windows is the platform of record,
   and the Linux gate, blind for weeks, then checks everything else again), with 1 under ADR 0137's rule where a Linux
   record is wanted; 2 moves every Windows record and is not recommended.
2. Whether a Linux gate must be green for anything (ADR 0653 says no today).
3. The six fragile records: kept, given a registered tolerance, or replaced by a converged case, after the item's first
   part has explained each.
4. F-857 and F-325 register Linux fingerprints: F-857's test is among the 122; whether they wait for this item.

## The maintainer's answer (2026-12-16)

"yes to the Linux skip list, swarm F-1191's first part". So question 1 is answered: option 4 for the bit records, a
list of tests the Linux gate does not run, each row approved; a Linux record under ADR 0137's rule where one is wanted.
The first part (the classification made again and the six physically different results explained) is issued now;
questions 2 to 4 stay open.
