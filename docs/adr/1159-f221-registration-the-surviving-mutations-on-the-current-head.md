# ADR 1159: F-221 registration: the surviving mutations MU3 and MU6 on the current head

Status: **REGISTERED 2026-12-16, written before any code of F-221 and before any run of its checks.** What was done before
this text: reading (below) and `git log` of the files named. No test, patch, script or run of this work exists yet, and
nothing was built. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f221-wet-steam-surviving-mutations.md` ([the brief](briefs/f221-wet-steam-surviving-mutations.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f221-wet-steam-surviving-mutations`, at the brief's commit 4ef80ad17 (`4ef80ad17f400512e1d328424e651d674cb5ec5e`), the base B
of this work. Scratch folder `E:/projects/cfd/w49i-work/f221-wet-steam-surviving-mutations-scratch` (S below).

Size (agent): done; 0; 0; 2; 110000

## What was read

- `AGENTS.md`, the rules (version 6) and the brief, in full, before anything else.
- The entry of F-221 in `docs/roadmap.json` (by a script), and the entries of F-220, F-320 and F-316 to F-319.
- [ADR 0217](0217-f221-registration-non-equilibrium-condensing-steam-in-a-transonic-nozzle.md) in full (registration,
  amendment 1, addendum, gate line) and [ADR 0226](0226-f320-registration-wet-steam-checks-for-mu3-and-mu6.md) in full
  (registration, addendum 1, supplementary run, gate).
- `crates/rcfd-fv/src/wetsteam.rs`: `sound_speed` (lines 229-232), `rates` (lines 361-387) and the head of `hllc`
  (lines 917-936); the test list and header of `crates/rcfd-fv/tests/wetsteam.rs` and `crates/rcfd-fv/tests/wetsteam_f320.rs`.
- `scripts/push_main.py` (how a committed mutation patch is found and run), `scripts/process_report.py` (the registration
  lint), and the runs of `.github/workflows/gate.yml` on GitHub (`gh run list`, `gh run view`) for the base run.

## What the brief asks, and what the repository already holds

The acceptance of F-221, unchanged: "Condensing steam in a converging-diverging nozzle reproduces the published
wall-pressure trace and onset location within 5 percent".

The brief says F-221 is todo only because two mutations survived the fast checks of ADR 0217, and asks for new checks that
catch them. The repository shows that this was done on 2026-11-08 by F-320 (status done): ADR 0226 registered eight checks
in a new file `crates/rcfd-fv/tests/wetsteam_f320.rs` (R1, L2, A1, A2, U1, U2, NC3, NC4), and its addendum 1 records MU3
(the nucleated-mass term dropped from `rates`) caught by R1 and L2, and MU6 (`gamma_v` in place of `Gamma(y)` in
`sound_speed` and in the per-side `c_L`, `c_R` of `hllc`) caught by A1, A2, U1 and U2; MU6a (the `hllc` site alone) by U1,
U2 and MU6b (the `sound_speed` site alone) by A1, A2; the gate of e8e735951 passed with them. F-320's acceptance itself ends
"the F-221 decision rule is applied again and F-221 becomes partial", but F-221's entry was never changed and ADR 0226's
question Q1 (the unwritten case of ADR 0217's rule) has no answer in the repository.

`git log 253d25c75..B` touches neither `crates/rcfd-fv/src/wetsteam.rs`, `crates/rcfd-fv/tests/wetsteam.rs` nor
`crates/rcfd-fv/tests/wetsteam_f320.rs`; between them and B only `compressible.rs` changed (sponge layers, impedance and
spring walls of F-243, F-331, F-332, F-340, F-341, F-407), of which `wetsteam.rs` uses `ls_inverse` and `safe`.

A second set of checks that catches the same two mutations would add test code and gate time and show nothing the first
set does not. **This work therefore writes no new test.** What is still missing, and is this part:

1. MU3 and MU6 have not been applied to the code as it is at B (the earlier runs were on c201a770 and 253d25c7);
2. rule 16 (version 1, 2026-11-18) came after F-320: no mutation of the wet-steam module is committed as a patch, so
   `scripts/push_main.py` never checks at a merge that the checks still catch one;
3. the wet-steam tests have not been read in a GitHub gate log of a recent head;
4. F-221's status by ADR 0217's rule, applied again, is reported for the lead (a recommendation).

Not writing the new tests the brief names is a deviation from the brief, taken on the maintainer's standing instruction of
2026-11-11 (take the recommendation): it changes no default, golden or hash and no clause of the acceptance, and it
narrows nothing that is not already met.

**Does the acceptance ask for more than the library?** Its text names a nozzle, a published trace and an onset location,
not a case file, a CLI or the Studio. ADR 0217 read it at library level, met V1 (a) and (b) there (worst -4.932 percent,
onset +1.90 percent) and listed the case-file route as Q1, now F-316 (todo). This registration reads the acceptance the
same way: the case-file route is F-316's, not a clause of F-221. The roadmap note's "Needs an accurate real-gas steam
model first" is a prerequisite note, F-317 (todo); ADR 0217's own rule makes the best outcome partial with done the
maintainer's call (its Q7). Both are open questions below; neither is taken.

## The part registered here (clauses)

- **c1** MU3 applied to B's `wetsteam.rs` makes the target `wetsteam_f320` fail.
- **c2** MU6, MU6a and MU6b applied to B's `wetsteam.rs` each make the target `wetsteam_f320` fail.
- **c3** One mutation, MU3, is committed as `crates/rcfd-fv/tests/wetsteam_f320.mutation.patch` (made with `git diff`),
  first line `# expect-fail: cargo test -p rcfd-fv --release --target-dir target/mutation --test wetsteam_f320
  r1_rates_decomposition_matches_the_prototype_values`; the c1 run is that patch applied with `git apply` and that command.
- **c4** Unmutated, at this work's head: every test of `wetsteam_f320` passes, and the ten fast tests of `wetsteam`
  (the negative control of c1 and c2: a mutation counts only where the unmutated target passes).
- **c5** Defaults bit-identical: `git diff --stat B..head` names only this ADR, the patch of c3 and
  `docs/roadmap/proposals/1159-F-221.json`; no library or existing test file, no `baseline_hashes.rs`, case hash table or
  golden.
- **c6** The registered run: one full gate on GitHub on this work's head (below).

## Checks (registered)

The mutations (substitutions in `crates/rcfd-fv/src/wetsteam.rs`, written as ADR 0226 states them):

- **MU3**: line 374 `dy += nuc.rate * 4.0 / 3.0 * PI * ...` becomes `dy += 0.0 * nuc.rate * 4.0 / 3.0 * PI * ...` (the
  term dropped; the expression stays finite and the code compiles without a new warning).
- **MU6a**: line 923, `gl` and `gr` in the per-side sound speeds `cl`, `cr` become `model.gamma_v()`.
- **MU6b**: line 231, `self.gamma_mix(w.y)` in `sound_speed` becomes `self.gamma_v()`.
- **MU6**: MU6a and MU6b together.

| Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| c1 MU3: `wetsteam_f320` fails | at least one test of the target fails (assertion or panic) | rule 16; ADR 0226 decision rule | R1 state 1: `dy/dt` 0 against 1.2075e-2 /s; L2: `y` 0 against 3.0e-9 (ADR 0226 addendum 1, same library) | not a number | code verification |
| c2 MU6: `wetsteam_f320` fails | as c1 | rule 16; ADR 0226 | A1, A2, U1, U2 fail (ADR 0226: A1 410.862 against 408.225 m/s) | not a number | code verification |
| c2 MU6a: `wetsteam_f320` fails | as c1 | ADR 0226 | U1, U2 fail (upstream 9.0e-5 against 1e-12) | not a number | code verification |
| c2 MU6b: `wetsteam_f320` fails | as c1 | ADR 0226 | A1, A2 fail | not a number | code verification |
| c3 the patch applies to the head with `git apply --check` and its command fails | applies; exit code not 0 | rule 16; `scripts/push_main.py` | as c1 | not a number | code verification |
| c4 R1, L2, A1, A2, U1, U2, NC3, NC4 unmutated | the limits of ADR 0226, unchanged (R1 5e-6, L2 1e-6, A1 1e-7, A2 1e-7, U1 bit for bit, U2 1e-12, NC3 > 1e-9, NC4 > 1e-10) | ADR 0226 registration | ADR 0226's measured: 2e-8, 1.2e-12, 6.4e-13, 5.5e-13, 0, 2.2e-16, 1.8e-5, 2.0e-4 | 250 and more (R1); the others as ADR 0226 | code verification |
| c4 the ten fast tests of `wetsteam` unmutated | the limits of ADR 0217 (with amendment 1), unchanged | ADR 0217 registration | ADR 0217's measured | as ADR 0217 | code verification |
| c5 defaults | `git diff --stat B..head` as c5 says; nothing else | rule 3 | met by construction | not a number | unchanged default output |
| c6 the gate | every test of `wetsteam` and `wetsteam_f320` that is not ignored appears in the test log as `ok`; the failed set holds no test that is not failed in the base run | the brief, task 4 | base failed set empty; this work changes no compiled file | not a number | unchanged default output |

Local runs (rule 7, the brief's task 3): release, one at a time, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` in S; free commit
memory read before each build (at least 12 GB). c4: `cargo test --release -p rcfd-fv --test wetsteam_f320 --test wetsteam`
once in the worktree. c1, c2, c3: a `git archive` copy of the patch's commit in S; for each mutation the copy is restored,
the mutation applied (MU3 by `git apply` of the committed patch, the others by a scratch script) and
`cargo test --release -p rcfd-fv --test wetsteam_f320` run once; c3's `--target-dir target/mutation` is replaced by the S
target directory (the same build, a different folder). fmt: `cargo fmt -p rcfd-fv --check`; clippy:
`cargo clippy -p rcfd-fv --all-targets -- -D warnings` (no `.rs` file is changed, so both are of the crate the patch belongs
to). Then `python scripts/roadmap_proposals.py check --start 1204` and `python scripts/process_report.py --check`.

MU1, MU2, MU4 and MU5 are not run again: the library is unchanged since ADR 0226 caught each of them with the F-221 and F-320
checks.

## The registered run

One full gate on GitHub, on this work's head after addendum 1 (local results and the proposal file):
`git push origin HEAD:refs/heads/gate/f221-wet-steam-surviving-mutations`, then
`gh workflow run gate.yml --ref gate/f221-wet-steam-surviving-mutations -f os=windows-latest -f shards=4`, waited for in the
background. Its jobs, `gate-*` artifacts and logs are read; then `git push origin --delete
gate/f221-wet-steam-surviving-mutations`. Addendum 2, text only, records it; the head then differs from the gated commit by
that text alone.

**Base run:** 49811001639 (Windows, four shards, all success; commit 0c0f3f895, an ancestor of B, merged into main as
fa6103d5d), the latest completed Windows gate at a commit at or before B: its failed set is empty. The brief's task 4 also
names 49646095945 at c7260ba40 (three shards failed); the brief's own rule ("the latest completed Windows gate of main at or
before your brief's commit ... 49811001639 had none") gives 49811001639, which is newer, has a commit nearer B and is the
stricter base, and is used. **Rule:** the run is met when every test of c6 is in its test log as `ok` and its failed set holds
no test that is not failed in the base run; a failed test outside the base's is this work's miss until shown otherwise, with
the evidence.

## Decision rule (registered)

This part is **done** if c1 to c6 all hold in their registered runs with no amendment, the defaults are bit-identical (c5)
and each mutation is caught; **partial** otherwise, the miss named with its number.

F-221 itself (a recommendation, by ADR 0217's rule applied again with ADR 0226's K'): K' met (c4 and the gate stand for its
fast part), every mutation caught (c1, c2 here; MU1, MU2, MU4, MU5 by ADR 0226), F missed only in part (S1n on the coarse
run, ADR 0217), V1 (a) and (b) met (ADR 0217; not run again, the library is unchanged): **partial**, by ADR 0226's reading of
the unwritten case. F-221 is done only when its whole acceptance is met and the maintainer says so (ADR 0217 Q7).

## Not covered

No heavy run (V1, Q1, N1, S1n, G1g are `#[ignore]`d; the brief forbids registering them, and the library they ran on is
unchanged); no case keys (F-316), real-gas vapour (F-317), viscous terms (F-318), polydispersion (F-319) or the coarse-grid
unsteadiness (ADR 0217 Q10); no change to the library.

## Open questions for the maintainer

- **Q1. F-221's status.** ADR 0226 Q1 (the case "K met, F missed in part, V1 met" of ADR 0217's rule) has no answer, and
  F-320's acceptance says F-221 becomes partial. Options: (a) partial now; (b) todo until S1n is met on the coarse grid;
  (c) done, the acceptance being met at library level. Recommendation (a): the rule's second case already gives partial with
  V1 missed; done waits for Q2.
- **Q2. What done needs.** Options: (a) the acceptance as written (library level, met) plus the real-gas vapour of F-317,
  as the note says; (b) also the case-file route of F-316; (c) the acceptance as written alone. Recommendation (a): the
  note names the real-gas model as a prerequisite; the case-file route has its own item.

## Addendum 1: local results (2026-12-16; the registered text above is unchanged)

Commits: 37986c783 the registration, alone; d0daa9345 the patch of c3 (`crates/rcfd-fv/tests/wetsteam_f320.mutation.patch`,
made with `git diff` from the MU3 substitution, then the library restored); this addendum with
`docs/roadmap/proposals/1159-F-221.json`. No library file, existing test file, hash table or golden was touched. Each run
below was made once (release, `CARGO_BUILD_JOBS=2`, target directory in S; free commit memory 35.8 to 38.3 GB before each
build). Logs in S: `c4.log`, `mut.log`, `lint.log`.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| c4 `wetsteam_f320` unmutated (worktree at d0daa9345) | ADR 0226's limits | 8 passed, 0 failed | met |
| c4 `wetsteam` fast tests unmutated | ADR 0217's limits | 10 passed, 0 failed, 10 ignored (the heavy runs and the two known-miss records) | met |
| c1 MU3 (the committed patch, `git apply` on a `git archive` copy of d0daa9345) | at least one test fails | R1 (`dy/dt` at 285 K: 0 against 1.2074962422e-2 /s) and L2 (`y` at 2.5e-7 s: 0 against 3.0187e-9) fail; 6 pass | met (caught) |
| c2 MU6 | as c1 | A1 (`y` 0.02: 410.8621 against 408.2247 m/s), A2 (2.79215e-7 against 2.80766e-7 s), U1 ((a) mass flux 63.93239 against 63.93337), U2 (upstream 8.94e-5) fail | met (caught) |
| c2 MU6a | as c1 | U1, U2 (upstream 9.01e-5) fail; A1, A2 pass | met (caught) |
| c2 MU6b | as c1 | A1, A2 fail; U1, U2 pass | met (caught) |
| c3 the patch | applies; its command fails | `git apply --check` clean on the head; the c1 run is that patch, exit 101 with R1 failed | met |
| c5 defaults | `git diff --stat B..head` names only this ADR, the patch, the proposal file | as stated (checked again on the gated head in addendum 2) | met |

Every measured number equals ADR 0226's to the printed digits: the library and the test file are the ones it ran.
fmt: `cargo fmt -p rcfd-fv --check` exit 0. clippy: `cargo clippy -p rcfd-fv --all-targets -- -D warnings` exit 0.
`python scripts/roadmap_proposals.py check --start 1204 docs/roadmap/proposals/1159-F-221.json`: "F-221: todo -> partial;
gap set; note + 404 characters", exit 0. `python scripts/process_report.py --check`: one failure, "generated file is not
current: docs/adr/index.md" (rule 7's exception: left to the lead, rule 9).

Actual size (before the gate): done for the part so far; 0 further registrations; 0 heavy runs; 2 questions; about 110000
bytes read.

### For the lead: roadmap entries

> status: partial

> ADR 1159, 2026-12-16, partial: on the current library the surviving mutations of ADR 0217 are caught by the F-320 checks of ADR 0226 (MU3 by R1 and L2, MU6 by A1, A2, U1 and U2, MU6a by U1 and U2, MU6b by A1 and A2), MU3 is committed as wetsteam_f320.mutation.patch, no library or test code changed, so by ADR 0217's rule applied again (ADR 0226's reading) F-221 is partial with V1 met at library level.

> gap: Missing after ADR 1159: the real-gas vapour model the note asks for first (F-317); the case-file route (F-316); viscous terms (F-318) and polydisperse droplets (F-319); the coarse 230 x 10 run is not steady at its cap (ADR 0217 Q10); the maintainer's word on done (ADR 0217 Q7, ADR 1159 Q1 and Q2).

No follow-up item: F-316 to F-319 exist.

## Addendum 2: the gate run (2026-12-16; text only, the registered text above is unchanged)

Registered run: GitHub run 49884026389 (`gate.yml`, `os=windows-latest`, `shards=4`), on 65a2acd39 (addendum 1), dispatched
once from `gate/f221-wet-steam-surviving-mutations`; the branch was deleted from origin after the run was read. Conclusion
success: the four shard jobs succeeded (1728, 1731, 1734 and 1734 of 6927 tests; no line `FAILED` in any `test.log` of the
`gate-*` artifacts). Failed set: empty, the same as base run 49811001639's. The 18 tests of c6 (P1, P2, M1, L1b, E1, C1,
C1b, S1, D1a, D1b of `wetsteam`; R1, L2, A1, A2, U1, NC3, U2, NC4 of `wetsteam_f320`) each appear in the test logs as `ok`.
c5: `git diff --stat 4ef80ad17 65a2acd39` names only this ADR, `crates/rcfd-fv/tests/wetsteam_f320.mutation.patch` and
`docs/roadmap/proposals/1159-F-221.json` (3 files, 216 insertions): no library file, existing test, hash table or golden.
c6 met.

**Decision by the registered rule:** c1 to c6 hold in their registered runs with no amendment, the defaults are
bit-identical, and every registered mutation (MU3, MU6, MU6a, MU6b) is caught: this part is **done**. F-221 itself:
**partial** (recommendation, by ADR 0217's rule applied again with ADR 0226's reading); the gap and the questions Q1 and Q2
stand as written above.

Actual size: done; 0; 0; 2; about 120000 bytes read.
