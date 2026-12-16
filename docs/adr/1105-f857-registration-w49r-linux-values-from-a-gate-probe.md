# ADR 1105: F-857 registration: Linux values of `w49r_default_meshes_are_bit_identical`, from a probe in a dispatched Linux gate

Status: **REGISTERED 2026-12-16, written before any code of F-857 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f857-fan01-hub-mesh-linux-values.md` ([the brief](briefs/f857-fan01-hub-mesh-linux-values.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f857-fan01-hub-mesh-linux-values`,
made by the lead at the brief's commit f8e778cf32f4e02e5206634c5d57513c76e8d120; worktree
`E:/projects/cfd/rcfd/.claude/worktrees/f857-fan01-hub-mesh-linux-values`; scratch folder
`E:/projects/cfd/w49i-work/f857-fan01-hub-mesh-linux-values-scratch`.

Size (agent): partial; 0; 2; 1; 80000

(Expected partial: the edit of the existing test waits for the maintainer's word (rule 3, the brief), and the gates of
clause A4 need it first. No further registration expected. Two heavy runs on this machine: the Windows run of the probe,
which builds `rcfd-api` twice in archives, and the release build of `rcfd-api`'s tests for the mutations. One question. About
80 000 bytes read.)

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, first. [ADR 0137](0137-linux-gate-platform-values.md) in full: its
rule for a Linux expected value (conditions 1 to 3) is the rule here. `crates/rcfd-api/tests/fan01_hub_mesh_w49r.rs`, the head
comment and `w49r_default_meshes_are_bit_identical` (lines 612 to 631 at c7260ba40). The maintainer's draft (local branch
`hash-tables`, pull request 19): `git diff origin/main...hash-tables --stat` (39 files) and its diff of the w49r test, its
table `fan01_hub_mesh_w49r.tsv` and its ADR file (numbered 0190 on that branch), read with `git show`, never checked out.
`.github/workflows/gate.yml` in full, `.github/workflows/ci.yml` lines 1 to 125, `scripts/gate_test.py` lines 225 to 440 (a
passing test's output is not written to `test.log`; only a failed test's is, at line 433; the job uploads the folder
`gate-out/`), the head of `scripts/gate_limits.tsv` (a test with no row has 3600 s in the gate), and
`crates/rcfd-mesh/src/fan_cgrid.rs` lines 262 to 301 and 448 to 453 (`capped_cells`, `CAP_FACTOR`), for the mutation.
The roadmap's F-857 entry, read by a script.

Checked in this conversation with git, before this file was written:

* `crates/rcfd-api/tests/fan01_hub_mesh_w49r.rs` was added by 776d2e071 (2026-10-31). `git diff --stat 776d2e0 f556d86`
  shows one file, the ADR 0181 text. dd73d0cd6, the next commit that touches `crates/`, changes the generator (opt-in
  `c_grid_grading`, default `capped`). So f556d86bd91979562e9057b9ea4346a311dfc977 is the last commit with the unchanged
  generator and the test's own text, as the draft says; its test asserts the same two Windows values with the case without
  the key (`git show f556d86:...`, lines 611 to 625).
* `git diff --stat c7260ba40 f8e778cf3 -- crates Cargo.lock` is empty: the brief's commit has main's code.
* `validation-data/reference/w34d_fan01_cad_sections.csv`, which the test reads, is a text file with `eol=lf`, not an LFS
  pointer, so a `git archive` holds it whole.
* No Docker or WSL build may run on this machine (the brief), so no Linux value can be made here. The Windows scheduled
  gates on main fail in the test step since 2026-11-30 (run 49646095945 at c7260ba40: shards 1, 3 and 4), so the
  outcome of a whole gate run is not the measure of a single test (A4 below).

No arithmetic was needed.

## Design

### The Linux environment and the probe (clauses A2, A3)

ADR 0137's rule asks for one Linux container in which the test's computation, appended verbatim to a `git archive` of the
reference commit, gives the value, the same computation at HEAD gives the same value, and the value equals the CI value
where the CI log prints it. Here the one Linux environment is **one job of one dispatched `Full gate` run with the input
`os: ubuntu-24.04`** (the GitHub runner, toolchain 1.99.0 set by the workflow): `gate.yml` offers `windows-latest` and
`ubuntu-24.04`, and the acceptance's "ubuntu-latest" is read as that Linux option, taken on the maintainer's standing
instruction of 2026-11-11 (take the recommendation). The environment is identified by the runner image line of the job's
set-up log and by what the probe prints (`uname -srm`, `PRETTY_NAME` of `/etc/os-release`, the first line of
`ldd --version`, `rustc -V`).

The probe is a new test file `crates/rcfd-api/tests/f857_w49r_linux_probe.rs`, one non-ignored test
`f857_w49r_rule_of_adr_0137`, committed alone as the second commit of this work and deleted by the third, so that it is
never in the tree that is merged. The lead pushes the second commit to a probe branch and dispatches the gate on it. In the
gate the test:

1. writes `git archive` of f556d86bd91979562e9057b9ea4346a311dfc977 (the reference) and of
   c7260ba40857bd60d4c9efaee331f4a3ce207dfe (main, the code of the brief's commit) into two folders, from the job's own
   checkout (the gate fetches the whole history);
2. appends to each copy of `fan01_hub_mesh_w49r.rs` the test `f857_probe`, which builds B3 (`F3`) and B2 (`F2`) from the
   file's own `case_toml(c)` with `rcfd_api::sim::build_mesh` and prints `F857 <id> absent <cells> <hash>`; at main it also
   appends `f857_probe_capped`, the same with `case_toml_g(c, Some("capped"))` (the key does not parse at the reference);
3. runs, in each folder in turn, `cargo test --release --locked -p rcfd-api --test fan01_hub_mesh_w49r f857_probe --
   --nocapture --test-threads=1`, both with one `CARGO_TARGET_DIR` under the system's temporary folder (or `F857_PROBE_DIR`
   when set);
4. prints the environment lines and every `F857` line with the commit it came from, writes them to
   `gate-out/f857_probe.txt` when the folder `gate-out` exists at the repository root (the gate uploads it; the output of a
   passing test is not in `test.log`), and then
5. asserts conditions 1 and 2 of the rule: for B3 and for B2, the three lines (reference absent, main absent, main capped)
   give one value of (cells, hash). A failure prints everything first.

The gate's own run of the unchanged `w49r_default_meshes_are_bit_identical` in the same job fails on Linux at B3 and prints
`W49R B3 cells <n> hash <h>` in `test.log` (condition 3, for B3; it stops before B2, so B2 has no CI value, as in ADR 0137's
"where the CI log prints it").

The test takes the gate's limit for a test with no row, 3600 s (`gate_test.py`); it is not given a row in
`scripts/gate_limits.tsv`. Run on this machine once (check W1), the same probe must give the registered Windows values,
which shows that it computes what the test computes.

### The edit of the existing test (clauses A2, A5, A8), registered here as a diff, not committed

The brief: the Linux values beside the Windows ones are an edit of an existing test and of expected hashes, which needs the
maintainer's word; it is left as this registered diff, and reported as the step that waits. `<B3L>` and `<B2L>` are the B3
and B2 values of check L1, written as `0x` and 16 lowercase hex digits; nothing else of the diff depends on a run.

```diff
-/// Content hashes of the default B3 and B2 meshes recorded on the unchanged generator (ADR 0181 bit-identity check).
+/// Content hashes of the default B3 and B2 meshes recorded on the unchanged generator (ADR 0181 bit-identity check), on
+/// Windows and, by the rule of ADR 0137, on x86_64 Linux (ADR 1105). Any other platform prints its values and fails.
 #[test]
 fn w49r_default_meshes_are_bit_identical() {
-    for (id, c, cells, hash) in [
-        ("B3", F3, 4920, 0xbe64f588a252d0b4u64),
-        ("B2", F2, 13627, 0xcae52c4997c9463fu64),
+    for (id, c, cells, windows, linux) in [
+        ("B3", F3, 4920, 0xbe64f588a252d0b4u64, <B3L>u64),
+        ("B2", F2, 13627, 0xcae52c4997c9463fu64, <B2L>u64),
     ] {
         // the case without the key and with the explicit default value
         for text in [case_toml(c), case_toml_g(c, Some("capped"))] {
             let case = Case::parse_toml(&text).unwrap();
             let m = rcfd_api::sim::build_mesh(&case).unwrap();
             println!("W49R {id} cells {} hash {:#018x}", m.n_cells(), m.content_hash());
+            let hash = if cfg!(windows) {
+                windows
+            } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
+                linux
+            } else {
+                panic!("{id}: no recorded hash for this platform (the computed value is printed above)")
+            };
             assert_eq!(
```

### The three points the acceptance leaves to the registration

* **Table files: no.** The expected hashes of the other test files stay in their test sources. Reasons: the acceptance asks
  for the Linux values of one test, and the table files are not needed for them; the draft's move edits about twenty existing
  test files, several of other items and some of other agents running now (F-325 records Linux values of the tet mesher at
  the same time), and each such edit needs the maintainer's word (rules 2 and 3); it also moves the values of
  `crates/rcfd-api/tests/baseline_hashes.rs`, which is never edited (rule 3); and ADR 0137's per-platform values in the
  source are the precedent the tests already follow. So no script of the move is needed and no assertion is dropped.
* **The name-order assertion of `w33b_default_bits`: kept.** The draft dropped it as part of the move; with no move,
  `crates/rcfd-fv/tests/w33b_default_bits.rs` is not touched.
* **A platform with no value: fails**, after printing its computed values, as the acceptance says unless justified
  otherwise. Before this work the test asserted the Windows values on every platform, so it already failed on any
  platform but Windows; the draft's print-and-skip is not taken, because a skipped check proves nothing on that platform and
  no reason is known to prefer it.

### The defaults

No production code, no golden, no hash table and no existing test is changed by a commit of this work;
`crates/rcfd-api/tests/baseline_hashes.rs` is not touched, and `baseline_hashes` is not run (rule 3: no shared solver file
is changed). The committed mutation patch is a new file.

## Checks (rule 14)

Clauses of the acceptance: A1 every limit not stated in the acceptance is registered before the run; A2 the test has x86_64
Linux expected values beside its Windows values, on current main; A3 each Linux value produced under ADR 0137's rule and
shown twice (the reference build and the build of main) in one registered Linux environment; A4 the test passes in a
dispatched full gate on ubuntu-latest and on windows-latest; A5 no Windows value changes; A6 `baseline_hashes` unchanged; A7
the registration decides the table files, with reasons (and the script and the named assertions if they move); A8 the test
asserts on both platforms and fails on a platform with no value.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R | A1 | `git log --reverse --stat f8e778cf3..HEAD`: this file is the first commit, alone | first and alone | rule 1; A1 | as stated | exact | code verification |
| A7 | A7 | the section "The three points" above | decided with reasons before any code | A7 | as stated | exact | code verification |
| P0 | A3 | at the probe commit: `git diff --name-only c7260ba40 <probe> -- crates Cargo.lock Cargo.toml` | the probe file only | ADR 0137 condition 2 (the gate's build is main's code) | as stated | exact | unchanged default output |
| W1 | A3 | the probe run once on this machine (Windows, release, `F857_PROBE_DIR` in the scratch folder) | passes; B3 (4920, 0xbe64f588a252d0b4) and B2 (13627, 0xcae52c4997c9463f) in all three lines | the registered Windows values of the test (ADR 0181) | as stated | exact (0 bits) | code verification |
| L1 | A3 | dispatch D1 below: in the probe's job, `f857_w49r_rule_of_adr_0137` ok, and `gate-out/f857_probe.txt` | for B3 and for B2, one (cells, hash) at f556d86 (absent), c7260ba40 (absent) and c7260ba40 (capped); cells 4920 and 13627 | ADR 0137 conditions 1 and 2; 0 bits | B3 0xb2563dff49086f53, B2 0xb9ff46541fae1983 (the draft's, which are not copied) | exact | solution verification |
| L2 | A3 | in the same run's `test.log`: the line `W49R B3 cells ... hash ...` of `w49r_default_meshes_are_bit_identical` | equals L1's B3 | ADR 0137 condition 3 | equal | exact | solution verification |
| L3 | (record) | L1's values against the draft's two values | recorded, not a limit | the brief ("to be reproduced, not copied") | equal | n/a | solution verification |
| E | A2, A5, A8 | the registered diff above, with L1's values, committed on this branch after the maintainer's word; then `git diff c7260ba40 <that commit> -- crates/rcfd-api/tests/fan01_hub_mesh_w49r.rs` | exactly the diff above; each Windows literal once, unchanged | rule 3; A5 | as stated | exact | unchanged default output |
| W3 | A5, A8 | on this machine, a scratch copy of HEAD with the diff applied (the draft's two values in place of `<B3L>`, `<B2L>`, which Windows does not read): `cargo test -p rcfd-api --release --test fan01_hub_mesh_w49r w49r_default_meshes_are_bit_identical` | passes | ADR 0181's Windows values | pass | exact | unchanged default output |
| N1 | A8 | as W3 with `cfg!(windows)` replaced by `false` in the copy (this machine then has no value) | fails with `no recorded hash for this platform` after printing | A8 | fails | exact | code verification |
| G1 | A4 | dispatch D2 below (ubuntu-24.04) at the commit of E: `test w49r_default_meshes_are_bit_identical ... ok` in the `test.log` of the shard that ran it | ok | A4 | ok | exact | solution verification |
| G2 | A4, A6 | dispatch D3 below (windows-latest) at the commit of E: the same line ok; and no `FAILED` among the tests of the `baseline_hashes` binary | ok; none | A4; A6; rule 3 | ok | exact | unchanged default output |
| C0 | A6 | at every commit of this work: `git diff --name-only f8e778cf3 HEAD -- crates Cargo.lock Cargo.toml` | at the tip only `crates/rcfd-api/tests/fan01_hub_mesh_w49r.mutation.patch` (and, after E, `fan01_hub_mesh_w49r.rs`); `baseline_hashes.rs` never | rule 3; A6 | as stated | exact | unchanged default output |
| F | rule 7 | at the probe commit: `cargo fmt -p rcfd-api --check`; `cargo clippy -p rcfd-api --all-targets -- -D warnings` (the gate stops at clippy); at the tip: `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1184`; `python scripts/process_report.py --check` | pass (process_report: only a generated file not current may fail) | rule 7; the brief | pass | exact | code verification |

A4 is read as the test's own result inside each gate run, not the run's overall conclusion, which other items' failures
decide (the scheduled gates on main fail since 2026-11-30).

## Negative controls and mutations (rule 16)

Run on scratch copies (`git archive` of HEAD into the scratch folder), release, this machine:

* **M1, committed** as `crates/rcfd-api/tests/fan01_hub_mesh_w49r.mutation.patch`: in `capped_cells`
  (`crates/rcfd-mesh/src/fan_cgrid.rs`), the scaled cell sizes multiplied by 0.999 (`v * sc * 0.999`); the last offset is
  still set to `len`, so only interior nodes move. Must fail `w49r_default_meshes_are_bit_identical` on Windows (at HEAD, and
  with the diff of E). First line: `# expect-fail: cargo test -p rcfd-api --release --target-dir target/mutation --test
  fan01_hub_mesh_w49r w49r_default_meshes_are_bit_identical`.
* **M2**: the diff of E with the two branches swapped (Windows reads `linux`). Must fail W3's test on Windows.
* **N1** (above): the no-value branch taken on purpose; must fail with its message.
* Not run: the Linux branch's selection on another architecture (no such runner); the probe's comparison mutated (it would
  need a third nested build; the probe is a one-off record whose lines are read by hand as well).

## Dispatches (the lead's; nothing leaves this machine without the lead)

* **D1, the probe.** `git push origin <probe commit>:refs/heads/f857-w49r-linux-probe`, then
  `gh workflow run gate.yml --ref f857-w49r-linux-probe -f os=ubuntu-24.04 -f shards=4 -f bisect=false -f open_issues=false`.
  Read: the artifacts `gate-ubuntu-24.04-<probe sha>-shard-*`: `f857_probe.txt` and, in `test.log`, the lines of
  `f857_w49r_rule_of_adr_0137` and `w49r_default_meshes_are_bit_identical`; the runner image of the job that ran the probe.
  The branch `f857-w49r-linux-probe` is deleted after the run (by the lead).
* **D2, D3, after E.** `gh workflow run gate.yml --ref <the branch with E> -f os=ubuntu-24.04 -f shards=4 -f bisect=false
  -f open_issues=false` and the same with `-f os=windows-latest`. Read: `test.log` of each shard for the lines of G1 and G2.

## Decision rule

Done for F-857 if every clause A1 to A8 holds in its registered check (R, A7, P0, W1, L1, L2, E, W3, N1, G1, G2, C0) with
no amendment and the defaults are bit-identical; partial otherwise. A clause whose run was not made is not met.

## Not covered

macOS and Linux on other architectures (no value; the test fails there by design, A8). The glibc of later runner images: a
new image may change the Linux values, as ADR 0137 says for its own values. The other tests' Linux values (F-325 and ADR
0137's own). The draft's table files (decided above).

## Amendment 1 (2026-12-16): W1 missed by a defect of the probe; corrected probe W1', before its run

Written after the one run of W1 and before any other run. Clippy and fmt of the probe commit c5a484540 passed (check F).

**W1, missed.** The probe ran once on this machine (release, 448 s, `F857_PROBE_DIR` in the scratch folder) and failed:
`B3: expected three lines`, left 0, right 3. It printed `platform windows x86_64`, `rustc 1.99.0 (b940084d7 2026-09-28)` and
`f556d86bd B2 absent 13627 0xcae52c4997c9463f`, `c7260ba40 B2 absent 13627 0xcae52c4997c9463f`, `c7260ba40 B2 capped
13627 0xcae52c4997c9463f`: B2 meets the registered Windows value in all three lines, and no B3 line was read.

**Cause (diagnosed from the code, not by another run).** With `--nocapture`, libtest writes `test f857_probe ... ` with no
line end before the test runs, so the test's first `println!`, B3's, is on that line: `test f857_probe ... F857 B3 ...`.
`run_at` kept only lines that start with `F857 ` (`strip_prefix`), so it dropped B3 at both commits. The defect is in the
reading of the output, not in the computation.

**Correction.** The registered test `f857_w49r_rule_of_adr_0137` stays in the probe file as an ignored record. A new test
`f857_w49r_rule_of_adr_0137_amended` does the same, reading an `F857 ` line wherever it starts in a line of the output
(`find` in place of `strip_prefix`); nothing else changes (commits, forms, limits, report file, assertions). It replaces
the old test in W1 and L1:

* **W1'**: the amended test, run once on this machine as W1 was; limit as W1's.
* **L1'**: in dispatch D1, `f857_w49r_rule_of_adr_0137_amended` ok and `gate-out/f857_probe.txt`; limit as L1's.

D1 is made at the commit of the corrected probe, which the next commit deletes as before. The decision rule is unchanged;
under it, F-857 can no longer be done with this amendment, only partial.
