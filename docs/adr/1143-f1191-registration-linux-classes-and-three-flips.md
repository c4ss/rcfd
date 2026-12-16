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

## Addendum 1: results (2026-12-16)

Head of the work before this addendum: bbd3c41a2. Gate commit (temporary, on `gate/f1191-linux-classes-and-solid-results`
only, deleted from origin after it was read): 8935dbee7 = bbd3c41a2 plus the one-job `gate.yml` and the print in
`folded_quad`. Linux run **49854334662** (job `f1191 linux prints`, success; ubuntu-24.04, `nproc` 4, glibc 2.39
(`Ubuntu GLIBC 2.39-0ubuntu8.12`), rustc 1.99.0). Windows: the same commit from a `git archive` in S, release,
`CARGO_BUILD_JOBS=2`, each binary once (free commit memory 38 to 40 GB before each). All four binaries passed on both.

### Results

| row | limit | measured | met |
|---|---|---|---|
| A1 | listed = FAILED rows; sum = listed | 122 FAILED rows, 122 listed, sum of classes 122 | met |
| A2 | 0 missing | 0 | met |
| A3 | 0 missing | 0 | met |
| A4 | reported | hash 104, output bytes 10, regenerated 1, beyond tolerance 6 (number 3, discrete 3), other 1; the scout: 105, 10, 1, 6, 0. The one difference: `f735_gp_zero_mean::z5_existing_modes_equal_main` is `other` (its message holds 16-digit hex strings without `0x`, which rule 5 does not match; by reading it compares digests, a hash record) | reported |
| A5 | f672 `pair`, in the test, stale `yes` | `pair`, **elsewhere in the file**, stale `n.a.`: the Linux value is in the helper `record()` the test calls, outside the test's own function, so the registered stale rule does not see it | **missed** |
| A6 | reported | of the 104 hash tests: 91 `none`, 12 `windows-only` elsewhere in the file (all 12 in `overset_fingerprints_adr0748`, whose other modules assert on Windows only), 1 `pair` (f672, elsewhere in the file); no failed test has a platform pattern in its own function | reported |
| A7 | 0 failures | 6 of 6 script tests pass | met |
| B1 | Windows hash and length = record; verdict reported | Windows `0xe741f54ce312ad4d`, 20588 = record; Linux `0x9eb34b5885a2b340`, 20587; `textdiff`: **numbers** (no backslash on either side) | met |
| B2 | reported | `solid_check` of both cases: **equal**. `solid_run`: **other** for both by the registered rule (the paths sit in a JSON string inside a JSON string: a Windows separator is four backslashes, the rule's two replacements leave `//` against `/`). Reading, not a rule: with runs of `/` collapsed, `bar_hex8` differs by **path separators only** (160 tokens, 0 differ; `<root>\\\\out\\\\bar_hex8.json` against `<root>/out/bar_hex8.json`), `direct_harmonic_bar` by separators and 2 numbers in the last digit (`1.2667155770062073e-7` against `1.266715577006207e-7`). Windows tool digests equal D1's records (`0xa01032e02a6a5b6b`, `0x930cc34a762c5705`); Linux digests equal run 49811006578's (`0x778c18efc0d79beb`, `0xe425cda587dba8e1`) | reported |
| C0a | NC1 texts | Windows: line 1 (equals ADR 0692's literal); Linux: line 3 (equals run 49811006578) | met |
| C0b | BT fails naming 475 on Windows; Linux 14 increments, 6 halved | Windows fails, element 475; Linux passes, 14 increments, 6 halved, 11 halvings, 57 Newton iterations; the plain `solve` gives the observed solve's text on both | met |
| C0c | node digest equal | `0x035d881a9e4a9804` on both | met |
| C1 | reported; "nearly equal numbers" if `abs(a_1) <= 1e-12 max abs(a_i)` | not met as a reading: at the deciding print the layer-0 grid has diverged, its coordinates are about 1e93 (Windows max area 1.25e93, Linux 3.54e92) and line 1's area is 5.05e-2 (Windows, negative) and 3.58e-2 (Linux, positive) of the largest. Row 2's signs: Windows `+ - - + - -`, Linux `+ + + - + -`. The sign pattern of a grid blown up to 1e93 is rounding noise; the first non-positive quad is whichever the noise makes it | reported |
| C2 | reported | Windows flips **2 of 4** (`front_gap` up: line 0, down: line 2; stagger up and down: line 1); Linux flips **4 of 4** (lines 2, 0, 2, 0 against 3) | reported |
| C3a | reported | iterate digests differ from attempt 0 (step 1, the third of five iterates; the first two equal); outcomes and load factors are equal up to attempt 15 (step 9, 3 halvings, residuals `1.81745878947544983e-6`, `4.47279406961758089e-12` against `1.81745878810666471e-6`, `4.47135089521603530e-12`); attempt 16 (step 9, 3 halvings, 0.8875 to 0.9) fails on Windows after 3 iterates and converges on Linux in 4 | reported |
| C3b | reported | P: 14 attempts on both, iterate digests differ from attempt 0, every outcome equal; the error differs only in det F's last digits (`-8.045202021119935e-2` against `-8.04520202085579e-2`) | reported |
| C3c | reported | Windows BT fails at load step 9 after 5 halvings (0.890625 to 0.89375): element 475, "the modes of an Incompatible Hex8 did not converge in 25 local iterations (relative mode residual 1.0658445986382566e-1)" | reported |
| C3d | reported | 1 thread and 4 threads give the same digest of all iterates on each platform (Windows `0x8240e048dbdabb81`, Linux `0xa473c5b5ca080dcf`) | reported |
| C4 | reported | Windows flips **2 of 4** (`delta` up and `nu` down pass: 11 increments, 2 halved); Linux flips **2 of 4** (`delta` up and down fail at element 475, step 9, 5 halvings; relative mode residuals 9.64e-4 and 2.12e-1) | reported |
| D1 | only new files, this ADR and the proposal | see the check below this table | met |
| D2 | fmt and clippy clean | `cargo fmt -p` rcfd-mesh, rcfd-post, rcfd-mcp `--check`: clean; `cargo fmt -p rcfd-fem --check` **did not run** on Windows (os error 206, the command line limit gate.yml names); `rustfmt --edition 2021 --check` of the one file rcfd-fem gained: clean; `cargo clippy -p rcfd-mesh -p rcfd-fem -p rcfd-post -p rcfd-mcp --all-targets -- -D warnings`: clean | not run as registered for rcfd-fem |
| D3 | pass, except a generated file | see the checks below this table | see below |

Mutations, run on copies in S against `scripts/test_f1191_linux_classes.py`: M1 caught (`test_rules`,
`test_rows_hold_hash_bytes_and_regenerated_only`), M2 caught (`test_rules`; committed as
`scripts/test_f1191_linux_classes.mutation.patch`, checked to apply and fail that test), M3 caught (`test_rules`), M4
caught (`test_platform_pattern_and_stale`), M5 caught (`TextDiff.test_verdicts`), M6 caught
(`test_a_failed_row_without_its_block_is_an_error`). 6 of 6.

### What decides each flip (clause c2 for the three)

- **f726 NC1.** Not a comparison of two nearly equal numbers: the C-block grid of layer 0 has diverged to coordinates
  near 1e93 before `folded_quad` reads it (shown by the print on both platforms from one commit), and the first quad of
  non-positive area in that blown-up grid is decided by rounding. The refusal itself holds in all ten runs; the line
  it names moves with one ulp of `front_gap` or of the stagger, on both platforms. **A record of rounding**, on every
  platform.
- **F-844 RB0 and F-739 NCB (one solve).** An iteration at the edge of convergence: the global states differ by
  rounding from the first increment (C3a), the attempts agree to about nine digits for fifteen attempts, and at step 9
  the local mode iteration of element 475 converges on one platform and does not in 25 iterations on the other; the
  driver then exhausts its five halvings or not. The threads do not matter (C3d). One ulp of the punch depth or of
  Poisson's ratio turns the Windows failure into a pass (2 of 4) and the Linux pass into a failure (2 of 4). **A record
  of rounding**, on every platform. The default P fails the same way on both (its outcome does not move).

### The output-bytes tests (brief)

What a run must print to tell a number from a path separator or a line ending: the hashed text itself, from one commit
on both platforms, compared with separators and line endings normalised at every level of string escaping. Made for
two: `si_beam_output_bytes` differs by numbers (B1); `solid_nl_transient_f1144` D1's tool half differs by path
separators, and by numbers where the case's numbers differ (B2, reading). No line ending differs in either. Not made:
the CLI half of D1 and the eight solid case-file tests (their report, vtu and csv text).

### Deviations

1. The brief's goal line and its task 4 name one full gate as the registered run; its "What the lead decided" section
   and the lead's /goal for this work register a full gate as not needed and a temporary Linux job instead. This work
   followed the latter (as registered). No full gate was run.
2. D2: `cargo fmt -p rcfd-fem --check` cannot run on this machine (os error 206); the file rcfd-fem gained was checked
   with `rustfmt --check`.
3. The C-eas test prints one solve the registration does not list: the plain `solve` of BT at 4 threads (to tie the
   observed solve to the tests' own call). It decides nothing.
4. The script reads `times.tsv`'s binary column for `Running tests/<binary>.rs` sections only; no unit-test binary
   failed in the run.

### Size

Size (agent, actual): partial; 0; 1; 3; 190000.

### Decision

**Partial** by the registered rule: A5 missed and D2 was not run as registered for rcfd-fem; every other limited row
met, every reported row measured, 6 of 6 mutations caught. F-1191 stays open: c2 for the three flow results is the
other brief's, c3 is the second part.

### The proposed rows of the Linux list (c3; not committed as a list)

By the maintainer's option 4 (ADR 1141): the 115 tests of classes hash, output bytes and regenerated file, from the
script's `--rows`, with their platform pattern. Not proposed: the six beyond tolerance (three are this work's; see the
questions), and `f735_gp_zero_mean::z5_existing_modes_equal_main` (class `other` by the script, a hash record by
reading: a 116th row if the maintainer wants it).

| # | crate | binary | test | class | platform pattern |
|---|---|---|---|---|---|
| 1 | rcfd-api | `f249_default_bits` | `v0b_default_maps` | hash | none |
| 2 | rcfd-api | `f286_default_bits` | `v0b_default_paths_are_bit_identical_to_main` | hash | none |
| 3 | rcfd-api | `f294_default_bits` | `v0b_default_paths_are_bit_identical_to_main` | hash | none |
| 4 | rcfd-api | `f295_default_bits` | `v0b_default_paths_are_bit_identical_to_main` | hash | none |
| 5 | rcfd-api | `f295_seam_diffusivity` | `v0c_explicit_owner_and_no_seam` | hash | none |
| 6 | rcfd-api | `f296_default_bits` | `v0b_default_paths_are_bit_identical_to_main` | hash | none |
| 7 | rcfd-api | `f296_seam_diffusivity` | `v0c_explicit_owner_and_no_seam` | hash | none |
| 8 | rcfd-api | `f297_default_bits` | `v0b_library_runs` | hash | none |
| 9 | rcfd-api | `f297_default_bits` | `v0b_proposals` | hash | none |
| 10 | rcfd-api | `f297_default_bits` | `v0b_study_records` | hash | none |
| 11 | rcfd-api | `f300_default_bits` | `v0b_default_paths_are_bit_identical_to_main` | hash | none |
| 12 | rcfd-api | `f302_default_bits` | `v0b_default_paths_are_bit_identical_to_main` | hash | none |
| 13 | rcfd-api | `f302_seam_diffusivity` | `v0c_explicit_owner` | hash | none |
| 14 | rcfd-api | `f616_superelement_case_default_bits` | `d1_case_files_without_the_keys` | bytes |  |
| 15 | rcfd-api | `f716_stall_precheck` | `b1_default_run_bits` | hash | none |
| 16 | rcfd-api | `f727_rerun_sample` | `c2_old_records_bit_identical` | hash | none |
| 17 | rcfd-api | `f733_restart_second_function` | `h1_default_o1_points_hash` | hash | none |
| 18 | rcfd-api | `f735_gp_zero_mean` | `z2_r3_fits_equal_main` | hash | none |
| 19 | rcfd-api | `f758_repetition_trigger` | `h1_default_o1_points_hash_unchanged` | hash | none |
| 20 | rcfd-api | `f758_repetition_trigger` | `hr_acquisition_restart_hash_unchanged` | hash | none |
| 21 | rcfd-api | `fan01_hub_mesh_w49r` | `w49r_default_meshes_are_bit_identical` | hash | none |
| 22 | rcfd-api | `si_solid_case_default_bits` | `s1_basic_files_give_the_same_report_and_vtu` | bytes |  |
| 23 | rcfd-api | `si_solid_case_dynamic_default_bits` | `d1_existing_files_give_the_same_report_vtu_and_csv` | bytes |  |
| 24 | rcfd-api | `solid_case_advanced_default_bits_f435` | `d1_existing_files_give_the_same_report_vtu_and_csv` | bytes |  |
| 25 | rcfd-api | `solid_case_hyperelastic_default_bits_f621` | `b0_case_files_without_the_key` | bytes |  |
| 26 | rcfd-api | `solid_case_nl_transient_f1142` | `b1_case_files_keep_their_bits` | bytes |  |
| 27 | rcfd-api | `solid_case_nonlinear_default_bits_f973` | `b0_case_files_without_the_table` | bytes |  |
| 28 | rcfd-api | `solid_case_part2_default_bits_f435` | `d1_part1_files_give_the_same_report_and_vtu` | bytes |  |
| 29 | rcfd-fem | `sa_beam_opt_ins_default_f672_bits` | `b_m_the_record_of_main` | hash | pair (elsewhere in the file) |
| 30 | rcfd-fem | `sa_broadband_default_bits` | `b1_default_paths_unchanged` | hash | none |
| 31 | rcfd-fem | `sa_cms_residual_default_bits` | `d2_default_paths_unchanged` | hash | none |
| 32 | rcfd-fem | `sa_contact_f601_default_bits` | `b_contact_default_bits_f601` | hash | none |
| 33 | rcfd-fem | `sa_contact_f615_default_bits` | `b_contact_default_bits_f615` | hash | none |
| 34 | rcfd-fem | `sa_contact_project_f604_default_bits` | `b1_contact_default_bits` | hash | none |
| 35 | rcfd-fem | `sa_creep_default_bits` | `n1_default_bits_of_the_base` | hash | none |
| 36 | rcfd-fem | `sa_cyclic_shell_two_sided` | `b4_i1_and_i2a_keep_their_bits` | hash | none |
| 37 | rcfd-fem | `sa_damped_flag_default_bits` | `d1_default_results_bit_identical_to_f414` | hash | none |
| 38 | rcfd-fem | `sa_damped_flag_default_bits` | `d3b_option_on_numbers_unchanged` | hash | none |
| 39 | rcfd-fem | `sa_damped_residual_default_bits` | `d1_default_results_bit_identical_to_f414` | hash | none |
| 40 | rcfd-fem | `sa_damped_visco_default_bits` | `n1_default_bits_of_the_base` | hash | none |
| 41 | rcfd-fem | `sa_damped_visco_own_default_bits` | `n1_f582_path_bits_of_the_base` | hash | none |
| 42 | rcfd-fem | `sa_damped_visco_own_pseudo_default_bits` | `n1_f586_own_frequency_bits_of_the_base` | hash | none |
| 43 | rcfd-fem | `sa_density_bits` | `b1_estimate_bits_unchanged` | hash | none |
| 44 | rcfd-fem | `sa_dgm_default_bits` | `b1_paths_of_the_energy_momentum_step_keep_the_bits_of_the_base` | hash | none |
| 45 | rcfd-fem | `sa_estimate_default_bits` | `d1_default_paths_unchanged` | hash | none |
| 46 | rcfd-fem | `sa_f572_default_bits` | `n1_symmetric_and_default_arc_length_paths_keep_their_bits` | hash | none |
| 47 | rcfd-fem | `sa_f664_default_bits` | `n4_adr0580_bits` | hash | none |
| 48 | rcfd-fem | `sa_gyro_default_bits` | `b2_default_rotating_paths_unchanged` | hash | none |
| 49 | rcfd-fem | `sa_gyro_sector_correction_default_bits` | `b1_sector_split_paths_without_the_option_unchanged` | hash | none |
| 50 | rcfd-fem | `sa_gyro_sector_default_bits` | `b2_default_paths_unchanged` | hash | none |
| 51 | rcfd-fem | `sa_gyro_sector_schur_default_bits` | `f5_corrected_sector_split_paths_unchanged` | hash | none |
| 52 | rcfd-fem | `sa_gyro_sector_split_schur_checked_default_bits` | `j7_perturbation_and_dense_paths_unchanged` | hash | none |
| 53 | rcfd-fem | `sa_gyro_sector_split_schur_default_bits` | `g11_split_schur_paths_unchanged` | hash | none |
| 54 | rcfd-fem | `sa_harmonic_visco_default_bits` | `n1_default_bits_of_the_base` | hash | none |
| 55 | rcfd-fem | `sa_hyper_default_bits` | `b0_default_bits_of_the_paths_f425_touches` | hash | none |
| 56 | rcfd-fem | `sa_hyper_paths_default_bits` | `b0_default_paths_bits` | hash | none |
| 57 | rcfd-fem | `sa_layup_orientation_f1038_bits` | `db1_layup_defaults_keep_their_bits` | hash | none |
| 58 | rcfd-fem | `sa_newton_f618_default_bits` | `b_newton_default_bits_f618` | hash | none |
| 59 | rcfd-fem | `sa_newton_f624_bits` | `f624_b_g3_to_g8_newton_bits` | hash | none |
| 60 | rcfd-fem | `sa_newton_reuse_f624` | `f624_v0_tl_hub_n4_adr0542_bits` | hash | none |
| 61 | rcfd-fem | `sa_ortho_cyclic_default_bits` | `b1_default_paths_bits` | hash | none |
| 62 | rcfd-fem | `sa_ortho_default_bits` | `b1_default_paths_bits` | hash | none |
| 63 | rcfd-fem | `sa_ortho_rotating_default_bits` | `b1_default_paths_bits` | hash | none |
| 64 | rcfd-fem | `sa_qs_visco_default_bits` | `n1_default_bits_of_the_base` | hash | none |
| 65 | rcfd-fem | `sa_random_cross_default_bits` | `b6_default_bits_of_the_f417_paths` | hash | none |
| 66 | rcfd-fem | `sa_random_stress_default_bits` | `b1_default_bits_of_the_existing_stress_and_channel_fields` | hash | none |
| 67 | rcfd-fem | `sa_rotating_cyclic_shells_default_bits` | `b4_solid_twin_rotating_and_full_rotor_default_bits_recorded` | hash | none |
| 68 | rcfd-fem | `sa_rotor_massless_default_bits` | `b1_default_whirl_paths_unchanged` | hash | none |
| 69 | rcfd-fem | `sa_rotor_peaks_default_bits` | `b1_default_rotor_paths_unchanged` | hash | none |
| 70 | rcfd-fem | `sa_rotor_speed_default_bits` | `b1_default_rotor_paths_unchanged` | hash | none |
| 71 | rcfd-fem | `sa_shell3_bits` | `b1_models_without_shell3_give_their_former_bits` | hash | none |
| 72 | rcfd-fem | `sa_shell3_membrane_bits` | `b1_default_shell3_and_shell4_give_their_former_bits` | hash | none |
| 73 | rcfd-fem | `sa_shell3_twist_bits` | `b1_twisted_strip_defaults_keep_their_bits` | hash | none |
| 74 | rcfd-fem | `sa_shell3_warp_bits` | `b1_shell3_defaults_and_messages_keep_their_bits` | hash | none |
| 75 | rcfd-fem | `sa_shell4_membrane_bits` | `b1_default_shell4_and_the_andes_shell3_give_their_former_bits` | hash | none |
| 76 | rcfd-fem | `sa_shell_follower_default_bits` | `n1_default_bits` | hash | none |
| 77 | rcfd-fem | `sa_shell_pressure_bits` | `b1_default_shell_pressure_bits` | hash | none |
| 78 | rcfd-fem | `sa_shell_pressure_curvature_torus` | `boundary_jet_keeps_the_quadric_bits` | hash | none |
| 79 | rcfd-fem | `sa_temp_field_default_bits` | `n1_default_bits_of_the_base` | hash | none |
| 80 | rcfd-fem | `sa_temp_history_default_bits` | `n1_default_bits_of_the_base` | hash | none |
| 81 | rcfd-fem | `sa_tie_default_bits` | `b1_default_bits` | hash | none |
| 82 | rcfd-fem | `sa_visco_default_bits` | `n1_default_bits_of_the_base` | hash | none |
| 83 | rcfd-fem | `si_eas_default_bits` | `b0_default_paths_keep_their_bits` | hash | none |
| 84 | rcfd-fem | `si_eas_hg3_bits` | `b3_the_adr_0614_coefficient_keeps_its_bits` | hash | none |
| 85 | rcfd-fem | `si_eas_hg_default_bits` | `b1_incompatible_paths_without_the_opt_in_keep_their_bits` | hash | none |
| 86 | rcfd-fem | `si_eas_warm_default_f846` | `f846_default_records_with_the_warm_start` | hash | none |
| 87 | rcfd-fem | `si_fbar_default_bits` | `b0_full_nonlinear_paths_keep_their_bits` | hash | none |
| 88 | rcfd-fem | `si_hex8x_bits` | `b1_default_hex8_paths_give_their_former_bits` | hash | none |
| 89 | rcfd-fv | `consistent_periodic_defaults_f367` | `nf_fingerprints_of_the_runs_left_bit_for_bit` | hash | none |
| 90 | rcfd-fv | `immersed_single_corrector_fp_adr0747` | `f1_fingerprints_of_the_defaults_restated` | hash | none |
| 91 | rcfd-fv | `immersed_single_corrector_fp_adr0747` | `f2_old_order_gives_the_registered_fingerprints` | hash | none |
| 92 | rcfd-fv | `immersed_single_corrector_fp_adr0747` | `f3_one_factorisation_takes_the_other_interchange` | hash | none |
| 93 | rcfd-fv | `overset_f445` | `b1_without_the_opt_in_every_bit_is_kept` | hash | none |
| 94 | rcfd-fv | `overset_fingerprints_adr0748` | `f368::t8_d1_default` | hash | windows-only (elsewhere in the file) |
| 95 | rcfd-fv | `overset_fingerprints_adr0748` | `f368::t8_d1_old_order` | hash | windows-only (elsewhere in the file) |
| 96 | rcfd-fv | `overset_fingerprints_adr0748` | `f442::t5_f0_default` | hash | windows-only (elsewhere in the file) |
| 97 | rcfd-fv | `overset_fingerprints_adr0748` | `f442::t5_f0_old_order` | hash | windows-only (elsewhere in the file) |
| 98 | rcfd-fv | `overset_fingerprints_adr0748` | `f450::t7_b1_default_amended` | hash | windows-only (elsewhere in the file) |
| 99 | rcfd-fv | `overset_fingerprints_adr0748` | `f450::t7_b1_old_order` | hash | windows-only (elsewhere in the file) |
| 100 | rcfd-fv | `overset_fingerprints_adr0748` | `f472::t2_d1b_default` | hash | windows-only (elsewhere in the file) |
| 101 | rcfd-fv | `overset_fingerprints_adr0748` | `f472::t2_d1b_old_order` | hash | windows-only (elsewhere in the file) |
| 102 | rcfd-fv | `overset_fingerprints_adr0748` | `f479::t9_a6_default_amended` | hash | windows-only (elsewhere in the file) |
| 103 | rcfd-fv | `overset_fingerprints_adr0748` | `f479::t9_a6_old_order` | hash | windows-only (elsewhere in the file) |
| 104 | rcfd-fv | `overset_fingerprints_adr0748` | `f487::t1_d1c_default` | hash | windows-only (elsewhere in the file) |
| 105 | rcfd-fv | `overset_fingerprints_adr0748` | `f487::t1_d1c_old_order` | hash | windows-only (elsewhere in the file) |
| 106 | rcfd-io | `f1022_region_role_eval` | `eval_set_files_regenerate_from_rcfd_code` | regenerated |  |
| 107 | rcfd-linalg | `sa_supernodal_f624_bits` | `f624_b_g1_g2_supernodal_bits` | hash | none |
| 108 | rcfd-mcp | `solid_nl_transient_f1144` | `d1_other_cases_keep_their_output_bytes` | bytes |  |
| 109 | rcfd-post | `sa_impedance_matrix_default_bits` | `db1_f551_results_unchanged` | hash | none |
| 110 | rcfd-post | `sa_radiation_impedance_default_bits` | `db1_solid_acoustic_results_unchanged` | hash | none |
| 111 | rcfd-post | `sa_solid_acoustic_default_bits` | `db1_acoustics_paths_unchanged` | hash | none |
| 112 | rcfd-post | `sa_solid_rotor_default_bits` | `b2_rigid_rotor_unchanged` | hash | none |
| 113 | rcfd-post | `si_beam_output_bytes` | `b1_no_beam_bytes_unchanged` | bytes |  |
| 114 | rcfd-workspace | `shipped_store_adr0748` | `d1_axial_fan_cgrid_under_the_old_order` | hash | none |
| 115 | rcfd-workspace | `shipped_store_adr0748` | `d1_restated_under_the_default` | hash | none |

## Open questions for the maintainer

1. **f726 NC1** (line 1 recorded, line 3 on Linux; flips under one ulp on both platforms). Options: (a) a row of the
   Linux list; (b) restate NC1 to assert the refusal and its path `front_gap` without the line number (an edit of an
   existing test); (c) keep as is. Recommendation: (b), with (a) until it is made: the line is a record of rounding on
   every platform, the refusal is not.
2. **F-844 RB0 and F-739 NCB** (BT on DB4 fails on Windows, passes on Linux; flips under one ulp on both). Options: (a)
   rows of the Linux list; (b) drop the outcome assertion of these two rows and keep printing it (an edit of two
   existing tests), or move the negative control to a set-up whose failure does not flip; (c) keep. Recommendation: (a)
   now and (b) as the follow-up proposed below.
3. **f1144 D1** (output bytes; its tool half differs by path separators, B2). Options: (a) a row of the list; (b) make
   D1's text platform-neutral (separators written `/` before hashing; an edit of an existing test and its records);
   (c) both, (a) first. Recommendation: (c).

## For the lead: roadmap entries

> F-1191: status partial.

> ADR 1143, 2026-12-16, partial: run 49811006578's 122 Linux failures classed by a committed script (104 hash, 10 output bytes, 1 regenerated, 6 beyond tolerance, 1 other), and f726 NC1, f844 RB0 and hg7 NCB shown to be records of rounding by runs 49854334662 (Linux) and Windows of one commit (one-ulp inputs flip them on both platforms); A5 missed (a Linux value in a helper is not seen by the stale rule).

> Gap: Missing: c2 for the three flow results (f884 FT-G, FT-T, f885 SR; the other brief of the first part); c3: the Linux list the maintainer approves row by row (115 rows proposed in ADR 1143) and a Linux gate failing nothing outside it, with the Windows failed set, records and baseline_hashes unchanged. Open: whether NC1, RB0/NCB and f1144 D1 are listed or restated (ADR 1143 Q1 to Q3).

> Follow-up (new): The records decided by rounding restated: f726 NC1's line and the BT failure of F-844 RB0 and F-739 NCB on DB4. Deps: F-1191. Acceptance: Every limit not stated here is registered in the ADR before the run. With the maintainer's word on editing the three existing tests (rule 2), f726_cgrid_staggered NC1 asserts the refusal of construction H on the reference without the line number, and the BT rows of si_eas_local_update_f844 (RB0) and si_eas_hg7 (NCB) no longer assert an outcome that ADR 1143's one-ulp perturbations flip; each restated row holds on Windows and on a dispatched Linux job, and under the four perturbations of ADR 1143 on both.

> Follow-up (new): f1144 D1 hashes the tool text with platform-neutral path separators. Deps: F-1191. Acceptance: Every limit not stated here is registered in the ADR before the run. With the maintainer's word on the existing test (rule 2), solid_nl_transient_f1144 D1 hashes the solid_run and solid_check text with every path separator written as '/', its record taken again on Windows under the rule the ADR registers; on a dispatched Linux job the bar_hex8 tool digest equals the Windows one (ADR 1143 B2 shows its text differs there only by separators).

The same entries are in `docs/roadmap/proposals/1143-F-1191.json`.

## Amendment 1: the kinds of the table of checks written in full (2026-12-16)

Written after addendum 1, it changes no limit, row or result. `python scripts/process_report.py --check` refuses the
abbreviations of the registration's column "kind" (CV, UD): rule 14 names the kinds in full. They are, row by row:

| Id | Kind |
|---|---|
| A1 | code verification |
| A2 | code verification |
| A3 | code verification |
| A4 | code verification |
| A5 | code verification |
| A6 | code verification |
| A7 | code verification |
| B1 | unchanged default output |
| B2 | code verification |
| C0a | unchanged default output |
| C0b | unchanged default output |
| C0c | code verification |
| C1 | code verification |
| C2 | code verification |
| C3a | code verification |
| C3b | code verification |
| C3c | code verification |
| C3d | code verification |
| C4 | code verification |
| D1 | unchanged default output |
| D2 | code verification |
| D3 | code verification |

The process report reads such a table only for a registration whose table of checks has no column "kind"; this one has
the column, so its 22 rows stay listed there until the lead decides (an entry in `exceptions/registration-kind.txt`, or
a change of the report). The registration itself is not edited (rule 18).

## Addendum 2: the checks after addendum 1 (2026-12-16)

- D1: `git diff --stat aa02d0922..<head>` lists 9 files, all added: the four test files, the script, its test and its
  patch, this ADR and the proposal; no library file, existing test, golden, hash table or `baseline_hashes.rs`. Met.
- D3: `python scripts/roadmap_proposals.py check --start 1196 docs/roadmap/proposals/1143-F-1191.json`: exit 0
  (F-1191 todo to partial, gap set; F-1196 and F-1197 new). `python scripts/process_report.py --check`: exit 1, 23
  failures: the 22 rows "kind ... is not one of the four" of this registration (amendment 1) and `docs/adr/index.md`
  not current (generated, left to the lead by rule 9). **Missed** for the 22 rows: they are not a generated file.
