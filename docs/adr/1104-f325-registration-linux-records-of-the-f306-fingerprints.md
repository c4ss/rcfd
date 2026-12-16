# ADR 1104: F-325 registration: Linux records of the F-306 fold-free fingerprints, from dispatched Linux gates

Status: **REGISTERED 2026-12-16, written before any code of F-325 and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f325-tet-linux-fingerprints.md` ([the brief](briefs/f325-tet-linux-fingerprints.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f325-tet-linux-fingerprints`
from f8e778cf3 (the commit that adds the brief), worktree `E:/projects/cfd/rcfd/.claude/worktrees/f325-tet-linux-fingerprints`,
scratch folder `E:/projects/cfd/w49i-work/f325-tet-linux-fingerprints-scratch`. Parents:
[ADR 0228](0228-f306-registration-tetmesh-neighbour-link-panic-on-a-thin-box.md) (F-306, its sweep, N1, N1s and question
Q6), [ADR 0137](0137-linux-gate-platform-values.md) (the rule for a Linux expected value),
[ADR 0231](0231-f324-registration-tet-output-check.md) (F-324, the output check inside `tetrahedralize`).

Size (agent): partial; 0; 0; 1; 170000

(Expected partial at the end of this conversation, done only after the three dispatched Linux gates below, which need the
maintainer's word; no further registration expected; no heavy run on the shared machine; one question; about 170 000 bytes
read.)

## What F-325 asks

The acceptance in `docs/roadmap.json`, read with a script: "Fingerprints for the 118 fold-free inputs of the F-306 sweep are
recorded on Linux by the ADR 0137 procedure at the next Linux gate, and the F-306 N1 checks compare them." Note: "From ADR
0228 question 6, recommendation taken. Needs a Linux gate run." Two clauses: (1) the 118 Linux records, made by the ADR 0137
procedure; (2) the N1 checks compare them.

## What was read and found before this text

Read in full: `AGENTS.md`, the rules (version 6), the brief, ADR 0137, ADR 0228, ADR 0231, the two F-306 test files
`crates/rcfd-mesh/tests/tetmesh_fold_f306.rs` (R1, R2, N1 with the 111 records) and `crates/rcfd-io/tests/tet_fold_f306.rs`
(R3, N1s with the 7 records), `.github/workflows/gate.yml`, and the head and option handling of `scripts/gate_test.py`. No
source outside the repository was read; the work adds no algorithm (it records and compares values of existing code).

Found, and the design rests on it:

- **A passing test prints nothing into the gate's log.** `gate_test.py` runs each test without `--show-output` unless
  `--skip-pattern` is given, and `gate.yml` does not give it; libtest prints a test's output only when it fails. N1 and N1s
  print their record lines on Linux and pass (V only), so no Linux gate so far holds the values. A Linux value reaches the
  CI log only in a failure message.
- **The reference library can be rebuilt at HEAD.** N1's records are "printed by the library of main 9f95fb12". Since then
  `crates/rcfd-mesh/src/tetmesh.rs` changed in three commits only (`git log 9f95fb12..f8e778cf3`): 501904dbb (the F-306 fix,
  one hunk in `try_edge_removal`), e8a4789cf (F-324: `check_output` at the end of `tetrahedralize`, which reads the mesh and
  returns it unchanged when accepted; ADR 0231 C1 showed it accepts all 118 fold-free outputs) and 351f6fd93 (F-327: a
  `pub(crate)` helper for the remesher, not called by `tetrahedralize`). `predicates.rs`, `surface.rs`, `surface_remesh.rs`,
  `rcfd-io`'s `stl.rs` and `rcfd-core`'s `vec3.rs` did not change. `git show 501904dbb -- crates/rcfd-mesh/src/tetmesh.rs |
  git apply -R --check` succeeds at f8e778cf3. So the tree "HEAD with 501904dbb's `tetmesh.rs` hunk reversed" (call it REF)
  computes, for every input whose run accepts its output, what the library of 9f95fb12 computes (on Windows this is control C6).
- **Platform dependence.** On the paths of N1 and N1s, the only libm calls are `sin` and `cos` of `surface::torus` and
  `surface::cylinder` (also the STL cylinder of N1s); the mesher's one `acos` is in `tet_quality`, a diagnostic. The boxes,
  `cube` and `icosphere` (square roots and divisions only, exact by IEEE 754) should give the Windows values on Linux; the
  torus, the cylinder and the seven STL inputs may not (prediction PR1, not a limit).
- Arithmetic: 118 = 111 (N1: 80 + 30 + 14 inputs less the 13 folded F1 to F13) + 7 (N1s: the 8 STL candidates less F14).

## Design (registered)

**Reading of clause (2), taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).** The N1 and
N1s tests are existing tests and are not edited (rule 2; the lead cannot approve such an edit). "The F-306 N1 checks compare
them" is met by two new tests over exactly N1's and N1s's inputs, with the same fingerprint and the same validity V (copied
helpers, as ADR 0231 copied them), which compare against the record of the platform they run on. Whether N1 itself should
also read the Linux record is question Q1.

New files:

- `crates/rcfd-mesh/tests/tetmesh_linux_f325.rs`, test **L1** `l1_n1_fold_free_fingerprints_against_the_platform_record`:
  the 111 fold-free inputs of N-A, N-B and N-C (the sweep and the folded list copied from `tetmesh_fold_f306.rs`), each run
  under `catch_unwind`; each `Ok` must pass V; each fingerprint is formatted as N1's record line.
- `crates/rcfd-io/tests/tet_linux_f325.rs`, test **L1s** `l1s_n1s_fold_free_stl_fingerprints_against_the_platform_record`:
  the 7 fold-free STL inputs of N1s, the same way, formatted as N1s's record line.

The record of the platform: on Windows (`cfg!(windows)`, as N1) the `RECORD` block of the unedited F-306 file, read with
`include_str!`; on Linux x86_64 a record string in the new file, **empty at the first code commit**; anywhere else none (the
lines are printed and only V is asserted, as ADR 0137 does for other platforms). Comparison: the record block and each
computed line are compared with all white space removed and a comma before a closing bracket dropped (so rustfmt's layout of
the F-306 block does not matter); every computed line must occur in the record, and the record must hold exactly as many
entries as there are inputs (one hash `0x` or one `Err(` per entry). An input that is not found, an extra entry, a failed V,
an error not in the record or a panic is a failure. **An empty record is a failure whose message holds every computed line**,
ready to paste: this is how the values reach the CI log.

No library file, no existing test, no golden, no hash table and no case is changed; `baseline_hashes` cannot be affected (no
solver or mesh source changes).

### The ADR 0137 procedure, as run here

ADR 0137 runs its three conditions in one Linux container. The brief forbids a Docker or WSL build on this machine, and the
values must come from a dispatched Linux gate, so the environment is the gate's runner `ubuntu-24.04` (the CI image whose
glibc ADR 0137's condition 3 was about):

1. **D0, the reference run:** the gate on a branch `f325-linux-ref` = H1 (this branch's head with the empty Linux records)
   plus one commit that reverses 501904dbb's `tetmesh.rs` hunk (REF). L1 and L1s fail and print the reference values
   (condition 1).
2. **D1, the head run:** the gate on this branch at H1. L1 and L1s fail and print the head values (condition 2; condition 3
   holds by construction, the values are the CI values).
3. **Record (by this agent, continued by the lead with the run numbers):** for each of the 118 inputs whose D1 line equals
   its D0 line, the D1 line goes into the Linux record; a commit H2 that changes only the two record strings (an additive
   edit, reported with its diff). An input whose lines differ, or whose run fails V or panics, gets no Linux value; it is
   listed with both lines in the addendum and reported for the maintainer, as ADR 0137 says ("Otherwise the test stays as it
   is and is reported"), and the record then has fewer entries than inputs, so L1 or L1s fails on Linux: a miss.
4. **D2, the comparing run:** the gate on this branch at H2. L1 and L1s pass on Linux.

Commands (the lead runs them; nothing leaves this machine without the lead):

    git push origin f325-tet-linux-fingerprints                      # at H1
    git branch f325-linux-ref H1
    git switch f325-linux-ref                                         # in a worktree of the lead's choice
    git show 501904dbb -- crates/rcfd-mesh/src/tetmesh.rs | git apply -R
    git commit -am "F-325 (ADR 1104): reference tree for D0, the F-306 edge removal reversed (not for merge)"
    git push origin f325-linux-ref
    gh workflow run gate.yml --ref f325-linux-ref -f os=ubuntu-24.04 -f shards=4               # D0
    gh workflow run gate.yml --ref f325-tet-linux-fingerprints -f os=ubuntu-24.04 -f shards=4  # D1
    gh run download <run> -p "gate-ubuntu-24.04-*" -D <scratch>/d<k>                           # each of D0, D1, D2

Read from each run: in the `test.log` of every shard, the failure messages (D0, D1) or the `ok` lines (D2) of
`tetmesh_linux_f325::l1_...` and `tet_linux_f325::l1s_...`. Other tests of D0 fail by design (REF has the fold back:
R1, R2, R3 of F-306 and C4b, C6 of F-324) and are not read. After H2: `git push origin f325-tet-linux-fingerprints` and
`gh workflow run gate.yml --ref f325-tet-linux-fingerprints -f os=ubuntu-24.04 -f shards=4` (D2). The branch is merged only
after D2 (an empty Linux record makes L1 fail on every Linux gate).

## Registered checks

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| C1 (clause 1) | D0 and D1 (above): for each of the 118 inputs, the line of D1 against the line of D0, both read from the failure messages of L1 and L1s; V on Linux | all 118 lines equal (0 bits; the `(0.12, 0.025, 0.25)` input may be an error text, equal as text) and V holds for every `Ok` | ADR 0137, "Rule for a Linux expected value", conditions 1 to 3; ADR 0228 N1, N1s (fingerprint equal) and V | all equal | n/a (exact) | code verification |
| C2 (clause 2) | D2: L1 and L1s on `ubuntu-24.04` at H2 | both pass, 111 and 7 inputs compared with the Linux record | ADR 0228 N1, N1s; the acceptance of F-325 | pass | n/a (exact) | code verification |
| C3 | L1 and L1s on this machine (Windows, release) at H1 | both pass: 111 and 7 lines equal to the N1 and N1s records read from the F-306 files; V | ADR 0228 N1, N1s | pass | n/a (exact) | unchanged default output |
| C4 | `git diff --stat f8e778cf3 HEAD -- crates/*/src Cargo.toml Cargo.lock crates/*/Cargo.toml`, and `git diff --diff-filter=MDR --stat f8e778cf3 HEAD -- crates apps docs/roadmap.json docs/process/ledger.tsv` | both empty (only new files under `crates`) | rule 3; the brief's list of owned files | empty | n/a (exact) | unchanged default output |
| C5 (NC1) | MU3 below on a scratch copy: L1 and L1s on Windows read the empty Linux record | both fail; the messages hold 111 and 7 record lines equal to the N1 and N1s records | ADR 0137 condition 3 (the value must be in the CI log); rule 16 | fail | n/a | code verification |
| C6 (PC) | MU1 below (REF) on a scratch copy, Windows: L1 and L1s; `cargo clippy -p rcfd-mesh --all-targets -- -D warnings` and `cargo fmt -p rcfd-mesh -- --check` on it | L1 and L1s pass (REF gives the records of the library of 9f95fb12 on Windows); clippy and fmt clean (so D0 is not stopped before its tests) | ADR 0228 N1, N1s (records of 9f95fb12); gate.yml (fmt and clippy run first) | pass | n/a (exact) | code verification |
| C7 | MU2 below on a scratch copy, Windows: L1 and L1s | L1 fails | ADR 0228 MU2 (102 of 111 fingerprints changed) | fail | n/a | code verification |
| C8 | rule 7: `cargo fmt -p rcfd-mesh -p rcfd-io -- --check`, `cargo clippy -p rcfd-mesh -p rcfd-io --all-targets -- -D warnings`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check --start 1184`, `python scripts/process_report.py --check` | clean, pass, pass, pass, no failure but a generated file not current | rules 7 and 9 | pass | n/a | code verification |

C3, C5 to C8 run on this machine (CARGO_TARGET_DIR under the scratch folder, CARGO_BUILD_JOBS=2, release), each once. C1
and C2 need the dispatches; until they are run they are not met.

### Mutations (rule 16)

Each is applied alone to a `git archive` copy of the code commit in the scratch folder by an exact text replacement (the
pattern found exactly once), the named tests run once in release, and the copy is discarded.

| Id | Mutation | Must |
| --- | --- | --- |
| MU1 | REF: `git show 501904dbb -- crates/rcfd-mesh/src/tetmesh.rs \| git apply -R` (the edge removal of 9f95fb12) | L1 and L1s pass (C6; a positive control, the reference tree of D0) |
| MU2 | the required signs swapped in `try_edge_removal`: `if od != -s \|\| oe != s {` to `if od != s \|\| oe != -s {` | L1 fails (C7); L1s recorded. Committed as `crates/rcfd-mesh/tests/tetmesh_linux_f325.mutation.patch` with `# expect-fail: cargo test -p rcfd-mesh --release --test tetmesh_linux_f325` |
| MU3 | in both new files, the Windows branch of the record choice returns the Linux record instead | L1 and L1s fail, listing every computed line (C5) |

### Predictions (mine, not limits)

| Id | Prediction |
| --- | --- |
| PR1 | On Linux the 97 boxes, `cube` and `icosphere` (104 inputs) give the Windows values; some of the 6 torus and cylinder inputs and of the 7 STL inputs do not |
| PR2 | C1: all 118 D0 lines equal the D1 lines (the derivation of ADR 0228: a fold-free run is the same with and without the fix) |
| PR3 | L1 and L1s take under 60 s together in release on this machine |

## Decision rule (registered)

- **done**: C1 and C2 met for all 118 inputs, C3, C4 and C8 met, MU2 and MU3 caught (C7, C5), C6 holds, no amendment.
- **partial**: otherwise, including when a dispatch was not made (a clause whose run was not made is not met).

## What is not covered

The N1 and N1s tests themselves (unchanged; Q1); macOS and Linux on other architectures (printed only); the R tests'
fingerprints (not asked); any Linux value from a container (the brief forbids the build).

## Open questions for the maintainer

- **Q1. N1 itself.** Options: (a) the new tests L1 and L1s compare the Linux record, N1 and N1s stay as they are (Windows
  record, V elsewhere); (b) also edit N1 and N1s to read the Linux record (an existing-test edit, which needs your word).
  Recommendation: (a), taken for this branch; (b) would only remove a duplicate run of about 40 s per gate.
- **Q2. The dispatches.** D0, D1 and D2 are three Linux gates (shards 4) and one pushed reference branch that is never
  merged. Options: (a) allow them as registered; (b) leave F-325 partial. Recommendation: (a).

## Amendment 1 (2026-12-16, after the first mutation runs, before the corrected runs)

A defect of the mutation set-up, found in the registered runs of MU1 to MU3 (scratch copies `mu1`, `mu2`, `mu3`, each a
`git archive` of the code commit 9f866b011 with its mutation, run in that order with one shared target dir `target-mut`):
only the `mu1` runs compiled (`Compiling rcfd-mesh ... mu1`, `Compiling rcfd-io ... mu1`). The `mu2` and `mu3` runs printed
no `Compiling` line, finished their build in 0.12 to 0.20 s and ran the same executables as `mu1`
(`tetmesh_linux_f325-c630addb8bd9a322.exe`, `tet_linux_f325-d9a752c985793f90.exe`): the files of a `git archive` carry the
commit's time, older than the `mu1` artifacts, so cargo took them as fresh. The four `mu2` and `mu3` runs therefore ran
MU1's code and passed; they say nothing about MU2 or MU3 (the mutated text was checked in place: `if od != s || oe != -s {`
in `mu2`, the Windows branch returning `LINUX_X86_64` in `mu3`). The `mu1` runs and the fmt and clippy of C6 are valid and
stand.

Correction, limits unchanged: MU2 and MU3 are run again, each once, each in a new copy (`mu2b`, `mu3b`, made the same way)
with its own new, empty target dir (`target-mu2b`, `target-mu3b`), and each log must show the `Compiling` line of the mutated
crate from that copy; a log without it is a defective run again. The first `mu2` and `mu3` logs are kept in the scratch
folder as records. By the decision rule this amendment rules out done.

## Addendum 1: results of the part that needs no push or dispatch (2026-12-16)

Commits on `f325-tet-linux-fingerprints` from f8e778cf3: the registration 807378814; the code 9f866b011 (H1: the new files
`crates/rcfd-mesh/tests/tetmesh_linux_f325.rs`, `crates/rcfd-io/tests/tet_linux_f325.rs` with empty Linux records, and
`crates/rcfd-mesh/tests/tetmesh_linux_f325.mutation.patch`); amendment 1 3cc691d70; this addendum and the proposal file.
No library file, existing test, golden, hash table, `Cargo.lock`, roadmap or ledger changed. All runs on this machine
(Windows, release, CARGO_BUILD_JOBS=2, target dirs under the scratch folder), each once.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| C1 (clause 1) | D0 and D1 lines equal for all 118, V on Linux | not run: D0 and D1 wait for a push and two dispatches (Q2) | not met (not run) |
| C2 (clause 2) | L1 and L1s pass on `ubuntu-24.04` at H2 | not run: needs C1's record and D2 | not met (not run) |
| C3 | L1 and L1s pass on Windows at H1 | both passed: 111 and 7 lines equal to the N1 and N1s records, V on every `Ok`; 42.1 s and 6.9 s | met |
| C4 | both diffs empty | both empty; added files only: the two tests, the patch, this ADR | met |
| C5 (NC1, MU3) | L1 and L1s fail, messages hold 111 and 7 lines equal to the records | corrected run (`mu3b`): both failed with "the record is empty"; the messages hold 111 and 7 lines, all equal to the records (checked by a script with the test's normalisation) | met |
| C6 (PC, MU1 = REF) | L1, L1s pass; fmt and clippy of `rcfd-mesh` clean | `mu1`: L1 passed (37.0 s), L1s passed (7.1 s); fmt exit 0, clippy exit 0 | met |
| C7 (MU2) | L1 fails | corrected run (`mu2b`): L1 failed, 110 failures (102 fingerprints not in the record, 8 outputs failing V); L1s failed too, 6 of 7 lines not in the record | met |
| C8 | fmt, clippy clean; docs_site, proposals, process report pass | `cargo fmt -p rcfd-mesh -p rcfd-io -- --check` exit 0; `cargo clippy -p rcfd-mesh -p rcfd-io --all-targets -- -D warnings` exit 0; docs_site, `roadmap_proposals.py check` and `process_report.py --check` are run on the commit that adds this addendum and reported to the lead | fmt and clippy met |

Mutations: MU1 passed as it must (positive control); MU2 caught by L1 (and L1s); MU3 caught by L1 and L1s. The first `mu2`
and `mu3` runs were a defective set-up (amendment 1) and are not counted.

Predictions: PR3 held (49 s together). PR1 and PR2 wait for D0 and D1.

Size (actual): partial; 0 further registrations (one amendment); 0 heavy runs; 2 questions; about 180 000 bytes read.

### Decision by the registered rule

**partial**: C1 and C2 were not run (they need the push of H1, the reference branch and the dispatches D0, D1 and D2,
which wait for the maintainer's word, Q2), and amendment 1 rules out done for this registration. Everything that needs
neither a push nor a dispatch is met. When D0 and D1 have run, the record commit H2 and D2 follow as registered; their
results go in a further addendum, and done remains out of reach for this registration because of amendment 1, so a
successful D2 would make the clauses met with F-325's status for the lead to decide.

### For the lead: roadmap entries

> F-325: status partial. Note: "ADR 1104, 2026-12-16, partial: new tests L1 and L1s compare the 111 + 7 fold-free F-306 fingerprints with the record of the platform (on Windows the unedited N1 and N1s records, met; on Linux x86_64 a record that is empty until the dispatched Linux gates D0, D1 and D2 of the ADR 0137 procedure are run, which wait for the maintainer's word); three mutations caught as registered after amendment 1 (a stale-binary set-up defect of two mutation runs)."

> F-325 gap: "No Linux values yet: the reference gate D0 (F-306 edge removal reversed) and the head gate D1 on ubuntu-24.04 must print the 118 lines, the equal ones go into the Linux record, and the gate D2 must show L1 and L1s passing on Linux (ADR 1104 Q2)."
