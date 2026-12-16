# ADR 1143: F-1191 registration: the classes of the Linux gate's failures, and why three outcomes flip

Status: **REGISTERED 2026-12-16, written before any code of F-1191 and before any run of its checks.** What was done
before this text: reading (below) and listing, with `grep`/`awk` in a shell, which shard logs of run 49811006578 hold
the three tests of part C and their printed lines. No script, test or job of this registration is written and no check
was run. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1191-linux-classes-and-solid-results.md` ([the brief](briefs/f1191-linux-classes-and-solid-results.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1191-linux-classes-and-solid-results`, at the brief's commit aa02d0922 (`aa02d0922693083955082d17e06948f0acf346e3`),
the base B of every comparison below. Scratch folder `E:/projects/cfd/w49i-work/f1191-linux-classes-and-solid-results-scratch`
(S below).

Size (agent): done; 0; 1; 4; 160000

## The item and this part

The acceptance of F-1191 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. From one dispatched Linux gate, every failed test is listed with its class (a recorded hash differs, a result differs beyond its tolerance, output bytes differ, a regenerated file differs, other) and the classes add up to the failed set. For each test whose result differs physically (six in ADR 1141) the registration's table states what makes it depend on the platform, shown by a run and not read from the source, and whether the same record moves on Windows under a registered perturbation. Then, by the option the maintainer has named in ADR 1141 and with no existing test edited beyond what that word allows, a dispatched Linux gate fails no test outside a list the maintainer has approved row by row, and the Windows gate's failed set, every Windows record and baseline_hashes are unchanged.

Clauses: **c1** from one dispatched Linux gate, every failed test listed with its class, the classes adding up to the
failed set; **c2** for each of the six physically different results, what makes it depend on the platform, shown by a
run, and whether the record moves on Windows under a registered perturbation; **c3** by the maintainer's option, a
Linux gate that fails no test outside an approved list, the Windows failed set, records and `baseline_hashes`
unchanged.

This part (the brief): **c1** in full; **c2** for three of the six (`f726_cgrid_staggered::nc1_camber_seam_h_refuses_the_reference`,
`si_eas_local_update_f844::setups::f844_setups_blocks` row RB0, `si_eas_hg7::r_and_s_on_the_four_blocks` row NCB); the
other three (`naca0012_17_degrees_steady_f884` FT-G and FT-T, `f885_kept_gradient_lag`) are the brief
`f1191-linux-flow-results`'s; **c3** is the item's second part and not this one's: this part proposes the list's rows
for the hash records as a table in an addendum and commits no list. For the ten tests whose output bytes differ it says
what a Linux run must print to tell a number from a path separator or a line ending, and makes that run for two of
them (below, B).

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work. ADR 1141 in full (with the
maintainer's answer). `E:/projects/cfd/w49i-work/gatefix-linux/linux-failures-scoping.md` in full (the scout's notes and
its table of 122 failures; its counts are the scout's, unverified, and are measured again here). Of the run's artifacts
(`gatefix-linux/s1..s4`): the layout of `times.tsv` and `test.log`, one failure block of `s4/test.log` (lines 680 to
735), the Linux output of `si_eas_local_update_f844` (`s1/test.log` from line 6861), of `si_eas_hg7`'s NCB rows
(`s2/test.log`, from line 5059) and of `solid_nl_transient_f1144`'s D1 rows (`s1/test.log`). `gh run view 49811006578`:
event `workflow_dispatch`, workflow "Full gate", branch `gate/gate-red-four-test-fixes`, head
`0c0f3f895e5698fc8b64e9aa88aacee6e30403df`, four jobs `full gate, ubuntu-24.04, shard k/4`, all failed; job `issues`
skipped. This is the dispatched Linux gate this registration uses (clause c1's "one dispatched Linux gate"); its commit
is an ancestor of B. The tests in full: `crates/rcfd-mesh/tests/f726_cgrid_staggered.rs` (535 lines);
of `crates/rcfd-fem/tests/si_eas_local_update_f844.rs` (3151 lines) lines 1 to 750 (the module `setups` with
`f844_setups_blocks`) and 983 to 1262 (the observer of module `trace`); of `crates/rcfd-fem/tests/si_eas_hg7.rs`
(1138 lines) lines 1 to 30 and 255 to 704 (the options, helpers and `r_and_s_on_the_four_blocks`). Library sources:
`crates/rcfd-mesh/src/fan_cgrid.rs` lines 1800 to 1910 (`radial_filter`, `folded_quad`) and 2080 to 2210 (the layer
loop and the NC1 message), 602 to 641 (the constructions); `crates/rcfd-fem/src/mat_hyper.rs` lines 132 to 257 (the
`ln_1p` and `exp` of the neo-Hookean evaluation, grep); `crates/rcfd-fem/src/nonlinear.rs` lines 1199, 1256 to 1262
(`max_halvings` 5), 1446 to 1468 (`LoadStep`), 1619 to 1630 (`StepControl`), 2861 and 2875 to 2883 (`solve_with`), 3037.
The output-bytes tests: `crates/rcfd-post/tests/si_beam_output_bytes.rs` in full (114 lines); of
`crates/rcfd-mcp/tests/solid_nl_transient_f1144.rs` lines 1 to 170 and 523 to 621. `.github/workflows/gate.yml` lines 1
to 182 and the `issues` and `complete` jobs (lines 268 to 310, by grep). ADRs 0137 and 0653 by the scout's quotes in
ADR 1141 (not opened again). `docs/process/tolerances.md` line 16. A recent registration (ADR 1101, lines 1 to 60) and
its proposal file, for the form. Bytes read: about 160 000.

**Sources on the platform's maths (rule 4), read here.** The Rust standard library's source of the toolchain the gate
uses (rustc 1.99.0, `~/.rustup/toolchains/stable-x86_64-pc-windows-msvc/lib/rustlib/src/rust/library`):
`std/src/num/f64.rs` lines 386 to 415: `exp` calls `intrinsics::expf64`, under the heading "Unspecified precision":
"The precision of this function is non-deterministic. This means it varies by platform, Rust version, and can even
differ within the same execution from one invocation to the next." The same paragraph stands under `ln`, `powf`, `sin`,
`cos`, `atan2` and the others (lines 303 to 790, by grep). Lines 980 to 982: `ln_1p` calls `cmath::log1p`;
`std/src/sys/cmath.rs` lines 5 and 19 declare it in `unsafe extern "C"`, a call into the platform's C library (the
Microsoft CRT on Windows, glibc on Linux). Lines 364 to 367: `sqrt` "is guaranteed to be the rounded infinite-precision
result", as IEEE 754 `squareRoot`. Nothing here relies on how a thread pool behaves: where threads could matter, a run
measures it (C3d).

## What the reading shows, before any code

1. **NC1 of F-726.** `folded_quad` (fan_cgrid.rs 1850 to 1902) scans every layer `k`, every row `j`, every line `i` of
   the C block in that order and returns the first quad whose area in the unrolled plane (`z`, `r atan2(y, x)`; the
   shoelace sum) is not positive. The message names that `(k, i, j)`. Windows names line 1 of row 2, Linux line 3: on
   Linux the quad at line 1 has a positive area, so the outcome is the sign of one sum of products of coordinates built
   with `sin`, `cos` and `atan2`. Whether that area is near zero (a rounding) or not (the geometry differs more) is not
   in any log; the C-block grid is not public on a refusal, so only a print inside `folded_quad` shows it. That print
   is a temporary commit of the gate branch only (below), never on this branch.
2. **RB0 of F-844 and NCB of F-739 are one solve.** Both run the stabilised incompatible Hex8 (rule L) with the
   backtracking of the mode update alone (`set_incompatible_mode_backtracking(true)`, warm start, trust region and
   decrease off), neo-Hookean `mu = 1e6`, `nu = 0.49`, on DB4 (`8^3` block, amplitude 0.25, seed `0xF719_0008`, 343 moved
   nodes, the mesh by SplitMix64 and arithmetic only), the punch at `0.1`, `NewtonOptions::new(10).threads(4)`, no line
   search. Windows records a failure (F-844 names element 475); on Linux it converges (14 increments, 6 halved, 11
   halvings, 57 Newton iterations; both logs). The driver halves a step up to `max_halvings = 5` and fails at the sixth
   failure of one step (nonlinear.rs 3037). So the outcome is whether some step reaches its fifth halving and fails
   again, a discrete count over the attempts. The default P on DB4 fails on both platforms with the same text (element
   476, `det F = -8.04520202085579e-2`, load step 7 after 5 halvings), so not every path of DB4 moves. The neo-Hookean
   evaluation calls `ln_1p` and `exp` at every point (mat_hyper.rs 132, 155, 166 to 257).
3. **The output-bytes tests.** `si_beam_output_bytes` hashes `solid_vtu_string` of six fixtures; on Linux the Hex8
   pair is equal and the Tet4 and Tet10 pairs differ in length (the scout). `solid_nl_transient_f1144` D1 hashes CLI
   output and the MCP `solid_check`/`solid_run` results with the root replaced by `<root>` (its `scrub`, lines 523 to
   533); on Linux 2 of 68 digests are equal, those of the refused `cantilever_tet10_amg`. A path written with `\` on
   Windows and `/` on Linux would change every digest of a case that writes files, which fits; numbers that differ
   would too. Only the text tells.
4. **The gate's workflow.** `gate.yml` has jobs `decide`, `gate`, `issues` (opens issues only when a dispatch sets
   `open_issues`) and `complete`. The last green gate is read only from runs on `main` whose job is named
   `full gate, windows-latest`. A dispatch of `gate.yml` on a branch runs that branch's copy of the file.

## Design

### A. The classification (clause c1)

A committed script `scripts/f1191_linux_classes.py`, standard library only, run with `python -I`, reads the four
shards' `times.tsv` and `test.log` (paths given as arguments, read as data) and the test sources of the run's commit
(a `git archive` of 0c0f3f895's `crates/` in S, path given as an argument). For every row with outcome `FAILED` of the
four `times.tsv` it finds the test's block in its shard's `test.log` (the section of `Running tests/<binary>.rs`, the
`---- <test> stdout ----` lines O and the panic `thread '<test>' ... panicked at <file>:<line>:<col>:` with its
message M up to `note: run with`), reads the source line S at the panic location, and assigns one class by the first
rule that matches, in this order (T is the test name with its module path):

1. **regenerated file**: T matches `regenerat`.
2. **output bytes**: T matches `bytes|report_and_vtu|report_vtu|case_files`, or M matches `digests differ`.
3. **result beyond its tolerance, number**: M matches `by more than`; or S holds `assert!(` with one of `<=`, `<`,
   `>=`, `>` and M is a label followed by one decimal number.
4. **result beyond its tolerance, discrete** (an expected outcome with tolerance zero: which line, whether a solve
   fails): M matches `(1 = yes)`, or M has a `left: "` whose text is neither hex nor a number.
5. **recorded hash differs**: T, M or O matches `0x[0-9a-f]{8,}`, `digest`, `hash`, `fingerprint`, `bits`,
   `bit_identical` or a decimal integer of 12 or more digits.
6. **other**.

The five classes of the acceptance are 1, 2, 3+4 (one class with two kinds), 5 and 6. For each test of class 5 the
script states, from the test's source file at 0c0f3f895: **platform pattern** `pair` (the file holds a Linux value:
`RECORD_LINUX`, `target_os = "linux"` or `cfg!(target_os` beside a value), `windows-only` (`cfg!(windows)`,
`cfg(windows)` or `cfg(not(windows))` without a Linux value), or `none`; whether the pattern is inside the failing
test's own function (brace-matched from `fn <name>`) or only elsewhere in the file; and **Linux value stale**: `yes`
where the test has a Linux value in its own function and failed on Linux, `n.a.` where it has none. Output: a TSV of
every failed test (shard, crate from the panic path, binary, test, class, kind, rule, pattern, stale, the first 160
characters of M) and the counts; with `--rows`, the proposed rows of the Linux list (binary, test, class) as a
Markdown table. A second subcommand `textdiff A B` compares two texts by a fixed rule: `equal`; `line endings` if
equal after `\r\n` -> `\n`; `path separators` if equal after `\\` and `\` -> `/` (after the line-ending step);
`numbers` if, after both steps, every differing token (split on whitespace and `,;:[](){}"=<>`) parses as a number on
both sides; `other` otherwise; it prints the first five differing lines of each side.

Its test `scripts/test_f1191_linux_classes.py` (unittest) builds a temporary tree with two shards' `times.tsv` and
`test.log` and a test source per class, and checks every rule, the order (a test that matches rules 2 and 5 is class
2), the sum, the pattern and stale fields (a `pair` file whose test failed is stale; a `windows-only` file is not), a
FAILED row without a log block (an error, exit status 1), and each `textdiff` verdict.

### B. The output-bytes prints (what a run must print; two made)

To tell a number from a path separator or a line ending, a run must print the text that is hashed, on both platforms,
from one commit, and compare it by `textdiff`. Made for two of the ten, new test files that print and assert only that
the text is not empty:

- **B1** `crates/rcfd-post/tests/f1191_beam_vtu_text.rs`: `solid_vtu_string` of the Tet4 fixture with reactions of
  `si_beam_output_bytes` (the fixture copied), printed between marker lines, with its FNV-1a hash and length (the
  Windows pair must equal the record `0xe741f54ce312ad4d`, 20588).
- **B2** `crates/rcfd-mcp/tests/f1191_solid_run_text.rs`: for `solid_cases/bar_hex8` and
  `solid_cases_si/direct_harmonic_bar`, copied into a scratch root as D1 does, the `solid_run` tool result scrubbed as
  D1 scrubs it, printed between marker lines, with D1's tool digest of the same case (`solid_check` and `solid_run`).
  The CLI half of D1 is not printed (it needs the `rcfd` binary of rcfd-cli).

The other eight (seven solid case-file tests of rcfd-api and `si_solid_case_default_bits`) would need the report, vtu
and csv text of one differing case each; not made (each a further rcfd-api test binary on both platforms).

### C. The three flips (clause c2)

New test files, each printing every value with its bits; they assert only what holds on every platform (the mesh is
built, the solve returns), so they pass on Windows and on Linux:

- **C-f726** `crates/rcfd-mesh/tests/f1191_cgrid_nc1_flip.rs`: NC1's call (`build_cgrid_mesh_with` of
  `ComputerFan::rom_reference().axial_fan(0, 0.03, 0.04)` with the s4 specs and `camber_seam_h_construction`), printing
  the error; then four perturbed calls of one unit in the last place each, one at a time: `front_gap` to
  `0.3f64.next_up()` and `.next_down()`, and `stations[0].stagger` of the fan to its `next_up()` and `next_down()`.
- **C-eas** `crates/rcfd-fem/tests/f1191_eas_db4_bt_flip.rs`: DB4 built as in both tests (copied), its node digest
  (FNV-1a of the coordinate bits); the BT solve of RB0/NCB through `solve_with` with a step control and a contribution
  that log every attempt: committed and attempted load factor, outcome, the number of iterates, the FNV digest of each
  iterate's bits, and for a converged increment its relative residuals; the error text. Runs: BT at 4 threads; BT at 1
  thread; P (the default) at 4 threads; BT with `delta` 0.1 to `next_up()` and `next_down()`; BT with `nu` 0.49 to
  `next_up()` and `next_down()`. Split in three `#[test]` functions so no one runs over two minutes.
- **The print of the gate branch only.** One commit on `gate/f1191-linux-classes-and-solid-results`, never on this
  branch, adds to `folded_quad` an `eprintln!` under the environment variable `F1191_PRINT_FOLD`: for layer 0, rows 0
  to 3 and lines 0 to 5 of the C block, the area with 17 digits and its bits. The Windows values come from the same
  commit (a `git archive` of the gate commit in S), so both platforms run the same code.

### D. The runs

- **R1, local, Windows.** Script tests: `python -I scripts/test_f1191_linux_classes.py`. The classification:
  `python -I scripts/f1191_linux_classes.py classify <gatefix-linux> <archive of 0c0f3f895>` and `--rows`. Mutations on
  copies in S. Then, in a `git archive` of the gate commit in S, release, `CARGO_BUILD_JOBS=2`, own
  `CARGO_TARGET_DIR` in S, with `F1191_PRINT_FOLD=1`: `cargo test --release -p rcfd-mesh --test f1191_cgrid_nc1_flip
  -- --nocapture --test-threads 1`, the same for `rcfd-fem --test f1191_eas_db4_bt_flip`, `rcfd-post --test
  f1191_beam_vtu_text`, `rcfd-mcp --test f1191_solid_run_text`, one at a time, each once. Before each, the free commit
  memory is read; below 12 GB it waits.
- **R2, Linux.** One dispatch of `gate.yml` on `gate/f1191-linux-classes-and-solid-results`, whose copy of `gate.yml`
  is replaced by one job `f1191 linux prints` on `ubuntu-24.04` (toolchain 1.99.0 as the gate's `RUST_GATE_TOOLCHAIN`)
  that prints `nproc`, `ldd --version` and then runs the same four commands with `F1191_PRINT_FOLD=1`. That copy has no
  `issues` job, no `decide`/`gate`/`complete` job, no `schedule` trigger, writes nothing (permissions `contents:
  read`), and is not named `full gate, windows-latest`; this is checked in the file before the dispatch. The run is
  read by `gh run view --log`; the branch is deleted from origin after.
- **A full gate run is not needed** (the lead's decision in the brief): nothing an existing test runs is changed; the
  four new test files are new binaries, and the library print is on the gate branch only.

### Table of checks

Kinds (rule 14): CV code verification, UD unchanged default output. "Reported" rows carry no limit; they are the
measurement the acceptance asks for and are listed with what they measure.

| row | clause | check | limit | source of the limit | estimate | margin | kind |
|---|---|---|---|---|---|---|---|
| A1 | c1 | the script lists every FAILED row of the four `times.tsv`, once each, with one class | listed = FAILED rows; sum of the class counts = listed | F-1191 acceptance ("the classes add up to the failed set") | 122 = 122 | 1 | CV |
| A2 | c1 | every listed test has its panic block and message in its shard's `test.log` | 0 missing | F-1191 acceptance ("from one dispatched Linux gate") | 0 | n.a. | CV |
| A3 | c1 | every listed test's panic location is read in its source at 0c0f3f895 | 0 missing | F-1191 acceptance (a class from "the tests' sources", the brief) | 0 | n.a. | CV |
| A4 | c1 | class counts against the scout's (ADR 1141: 105, 6, 10, 1, 0), every difference listed | reported | n.a. | equal | n.a. | CV |
| A5 | c1 | `sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main` is `pair`, in the test, stale `yes` | that value | the brief and ADR 1141 ("its Linux record ... is stale") | met | n.a. | CV |
| A6 | c1 | pattern and stale for every class-5 test | reported (a table) | n.a. | n.a. | n.a. | CV |
| A7 | rule 16 | the script's tests pass | 0 failures | rules 7 and 16 | 0 | n.a. | CV |
| B1 | (c), brief | `textdiff` of B1's Tet4 text, Windows against Linux; the Windows hash and length equal the record | verdict reported; hash and length equal `0xe741f54ce312ad4d`, 20588 | `si_beam_output_bytes` B1 (ADR 0423) | numbers | n.a. | UD |
| B2 | (c), brief | `textdiff` of B2's two `solid_run` texts, Windows against Linux | reported | n.a. | path separators | n.a. | CV |
| C0a | c2 | C-f726 unperturbed on Windows gives NC1's recorded message (line 1); on Linux the run 49811006578's (line 3) | equal texts | ADR 0692 NC1 (the test's literal); run 49811006578 `s3/test.log` | met | n.a. | UD |
| C0b | c2 | C-eas BT at 4 threads on Windows fails naming element 475; on Linux converges in 14 increments, 6 halved | as stated | ADR 0725 RB0 (the test's 475); run 49811006578 `s1`/`s2` logs | met | n.a. | UD |
| C0c | c2 | the DB4 node digest is equal on both platforms | equal | first principles: the mesh uses only `+ - * /` (f64.rs 364 to 367 for the correctly rounded operations) | equal | n.a. | CV |
| C1 | c2 | f726: the areas of layer 0, row 2, lines 0 to 5 on both platforms; the area of line 1 against the largest of the six in magnitude | reported; the reading "a comparison of nearly equal numbers" if `abs(a_1) <= 1e-12 max abs(a_i)` on Windows | `docs/process/tolerances.md` line 16 (`<= 1e-12` where only rounding separates two) | near zero | n.a. | CV |
| C2 | c2 | f726: the four perturbed outcomes on Windows (and Linux), each against the unperturbed one | reported: flips k of 4 | n.a. | 0 to 2 | n.a. | CV |
| C3a | c2 | EAS: the attempt logs of BT on both platforms: the first attempt whose iterate digests differ, the first whose outcome differs | reported | n.a. | first attempt; a late step | n.a. | CV |
| C3b | c2 | EAS: P's attempt logs on both platforms (the failure that does not move) | reported | n.a. | digests differ, outcome equal | n.a. | CV |
| C3c | c2 | EAS: the BT failure on Windows: its last step's halvings and the error text | reported | n.a. | 5 halvings | n.a. | CV |
| C3d | c2 | EAS: BT at 1 thread against 4 threads on each platform: the attempt digests | reported (equal or not) | n.a. | equal | n.a. | CV |
| C4 | c2 | EAS: the four perturbed BT outcomes on Windows (and Linux) against the unperturbed | reported: flips k of 4 | n.a. | 1 to 4 | n.a. | CV |
| D1 | rule 3 | the defaults' bits: no library file, existing test, golden, hash table or `baseline_hashes.rs` changed between B and the head | `git diff --stat B..head` lists only new files, this ADR and the proposal | rule 3 | met | n.a. | UD |
| D2 | rule 7 | fmt of rcfd-mesh, rcfd-fem, rcfd-post, rcfd-mcp; clippy `--all-targets -D warnings` of the four | clean | rule 7 | clean | n.a. | CV |
| D3 | rule 7 | `python scripts/roadmap_proposals.py check --start 1196` and `python scripts/process_report.py --check` | pass, except a generated file only not current | rules 7 and 9 | pass | n.a. | CV |

Reading of C2 and C4, fixed now: a perturbed outcome **flips** if its text (f726: the error, or a build) or its
outcome (EAS: passes, or fails naming a different element) differs from the unperturbed run's on the same platform.
An outcome that one of these last-bit changes flips is reported as a record of rounding, a finding about the test on
every platform. None flipping is reported as "not shown fragile to these four perturbations", not as robust.

### Negative controls and mutations (rule 16)

The classification script has the mutations; the C and B prints have none (they print and decide nothing; their
negative controls are C0a to C0c and B1's record, which tie each print to the existing test it stands for). Run on
copies in S against `scripts/test_f1191_linux_classes.py`:

- **M1** rule 1 removed (the regenerated class never assigned).
- **M2** rules 2 and 5 swapped in order.
- **M3** the `left: "` branch of rule 4 removed.
- **M4** stale inverted (`yes` where the test has no Linux value).
- **M5** `textdiff` without the path-separator step.
- **M6** a FAILED row without a log block skipped silently instead of an error.

Committed: M2, as `scripts/test_f1191_linux_classes.mutation.patch`, first line
`# expect-fail: python -m unittest scripts/test_f1191_linux_classes.py`.

## Decision rule

Done for this part if A1 to A3, A5, A7, B1's record, C0a to C0c and D1 to D3 hold as registered with no amendment, every
reported row (A4, A6, B1's and B2's verdicts, C1 to C4) is measured and in the addendum, and each of M1 to M6 is caught.
Partial otherwise, with the rows that missed or were not run. F-1191 itself stays todo (or partial at the lead's word):
c2 for the three flow results is the other brief's, c3 is the second part.

## What is not covered

c3 (the list and its runs); the three flow results; the CLI half of f1144's D1; the text of the eight other
output-bytes tests; any edit of an existing test, record or library file (none is made: this part explains); a Linux
value under ADR 0137's rule (none is recorded); whether a Linux gate must be green (ADR 1141 question 2).
