# ADR 1536: registration: the UDF interpreter from wasmi 1.1.0 to wasmi 2.0.6 (every limit on user modules kept)

Status: **REGISTERED 2026-12-25, before any run of its checks.** A first draft of the port of `udf.rs` was type-checked before this
text (that is how the interface was found out); it was not committed and nothing of it was run. Results go in addenda; nothing
above them is changed. It answers the lead's brief of this day (Dependabot's pull request 53 does not compile) and follows
[docs/process/agent-rules.md](../process/agent-rules.md), version 8. It continues
[ADR 0782](0782-f856-registration-udf-interpreter-wasmi-1x.md) and has no roadmap item. Branch `wasmi-2` from main 34ac1badb.

## What was read

ADR 0782; `udf.rs`; the three UDF test files; `docs/udf-abi.md`. Of wasmi, from the published crates 1.1.0 and 2.0.6: the
configuration, the store limits, the fuel costs (`engine/costs.rs`, `wasmi_core/fuel.rs`), the translator's charges, the choice of
the dispatch (`build.rs`), `Module::validate`; its changelog, its guide from 1 to 2, its issue 2047 and its security advisories.

* Newest release 2.0.6 (2026-12-11), `MIT/Apache-2.0`, minimum Rust 1.86. 2.0.0 to 2.0.2 are yanked. wasmi's main branch
  has raised its minimum to 1.95 for the release after it.
* No package is new: wasmi, wasmi_core, wasmi_collections, wasmi_ir go to 2.0.6 and wasmparser from 0.239 to 0.228.
* No published advisory covers 1.1.0. GHSA-qrr7-2g7f-r9rg (high) covers 2.0.0 to 2.0.2 with SIMD and without `memory64`.

## Settings

| Setting | wasmi 1.1.0, today | wasmi 2.0.6 by default | Here |
| --- | --- | --- | --- |
| validation | always | the feature `validate` (without it `Module::new` does not exist) | on; asked for before translation (D3) |
| text format | feature `wat` off | on | off |
| several memories | switched off | on | switched off |
| 64-bit memory and table | switched off | on (feature `memory64`) | not compiled in |
| tail calls, extended constants | switched off | on | switched off |
| custom page sizes, wide arithmetic | off by default | off by default | switched off by name |
| SIMD, relaxed SIMD | not compiled in | not compiled in | not compiled in |
| threads, exceptions, typed function references, GC | not offered | not offered | tested |
| compilation | eager, set | lazy translation, charged to the first call | eager, set |
| start function | runs on the fuel of one call | the same; can be forbidden | the same |
| imports | refused by `udf.rs` | (ours) | the same |
| memory 16 MiB, 1 memory, 1 table of 10 000, 1 instance, a refused growth traps | set | not limited | the same |
| growth past the maximum the module itself declares | -1 to the module | asks the limiter: traps | traps (stricter) |
| recursion 1000, value stack 1 000 000 bytes | default | the same | the same |
| dispatch | a loop | tail calls where the compiler makes them | `portable-dispatch`, a loop |
| fuel | per instruction of the interpreter, block, return and copied values | per operator of the module; nothing for a block, a return or copied values | D4 |

## Design

D1. Features `std`, `validate`, `portable-dispatch`. Without `auto-dispatch` or `portable-dispatch` a build that does not
optimise uses calls that never return and overflows the host's stack; a loop does not rest on an optimisation.

D2. The accepted set is the one of ADR 0782 D2.

D3. `Module::validate` first, then `Module::new`. With eager compilation and fuel, the translator of 2.0.6 panics in a build
with debug assertions on an operator behind the end of a function (wasmi issue 2047, corrected after 2.0.6); `validate` alone
returns the error.

D4. Fuel. wasmi 2 charges each operator 1 (0 for `nop`, `drop`, `block`, `loop`, `else`, `end`, `return`). Two directions follow.
A usual module costs more than under 1.1.0, which fused operators (`local.get`, constants, comparison and branch). But a loop
that does little else than branch, call or move values costs less, so it could run longer than today: a `br` that moves 1000
values costs 1, where 1.1.0 charged 125. The second is a loosened limit and is closed by the operator table wasmi 2 offers
(`Config::operator_cost`). With A the largest number of parameters or results of a type of the module, 1.1.0 charged for one
branch at most: the branch and the inverted branch around it (2), the block entered (1) and the values moved, max(1, A/8) (8 bytes
each, 64 bytes a unit): at most 4 + A/8. One call: the call, the values passed, the block and the return of the callee: the same.
`br_table` one more for its own block; `loop` 1. So: `br`, `br_if`, `if`, `call`, `call_indirect` cost 4 + A/8, `br_table`
5 + A/8, `loop` 1, all others wasmi's default. A comes from the type section, read after validation (a validated type is 0x60 and two
vectors of one-byte types; anything else is refused). What stays uncharged is the block and the return of the exported function
itself, at most 2 a call.

The budget `fuel_per_call` and its default are not changed. A module that used more than about a quarter to a half of its budget
can now run out and stop its run with a message; the factor is measured (F1). A larger budget to make up for it would loosen the
limit, so it is not taken here.

## Checks

New file `crates/rcfd-api/tests/udf_limits_adr1536.rs`, through the public interface alone. Order: (1) the control, this file
with main's wasmi 1.1.0; (2) its costs are written into the table `TODAY` of the file; (3) the port. All on hosted runners.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| S1 | a module of each proposal of the table above that is off | refused with "not a valid WebAssembly module", on both versions | the brief; ADR 0782 A1 | refused | exact | code verification |
| S2 | a module of each proposal that is on (sign extension, saturating conversion, bulk memory, reference types, several values, mutable global) | loads and gives the value of the standard | ADR 0782 D2 | as stated | exact | code verification |
| S3 | an operator behind the end of a function, in a build with debug assertions too | refused, no panic | "nothing panics" of docs/udf-abi.md | refused | exact | code verification |
| S4 | a first call of a module with a large function not reached | costs at most 100 | ADR 0782 D3 | 10 | 10 | code verification |
| S5 | a table of 10 000, of 10 001, two tables, growth of a full table; growth past the module's own maximum; endless recursion with a fuel of 10^9 | loads; refused; refused; fails; no growth; fails without a crash | ADR 0782 D5 | as stated | exact | code verification |
| S6 | a start function that sets a global | runs, the global is set | ADR 0782 | as stated | exact | code verification |
| R1 | the modules with arithmetic of the committed tests, and one with the other floating-point operators, at 1000 points | the bits of the same expression in Rust | the brief (bit-identical) | equal | exact | unchanged default output |
| C1 | the modules of wasmi's corrections 2106, 2108, 2109 (a branch table, `if` and `loop` with parameters) | the value of the standard | the WebAssembly standard | as stated on 2.0.6 | exact | code verification |
| F1 | cost of one turn of 12 counted loops, two of them of the usual kind | not below `TODAY`; for `table.fill`, whose elements shrank from 8 to 4 bytes, not below half | the brief (as strict as today) | 2 to 4 times for the usual | exact | code verification |
| F2 | cost of the modules of R1 | at most 1/1000 of the default budget | the brief (still fits) | 60 | 16 | code verification |
| E1 | `udf`, `udf_hooks_w38a`, `udf_limits_adr0782`, `check_inputs_adr0739`, `periodic` users of a UDF, unedited; the crate's unit tests | pass | rule 3 | pass | exact | unchanged default output |
| B1 | `baseline_hashes` | unedited, passes | rule 3 | pass | exact | unchanged default output |
| Q1 | clippy, format, Rust 1.90, cargo deny | no finding | the checks of ci.yml | none | exact | code verification |

C1 on 1.1.0 is recorded without a limit. A run time is not measured.

Mutations, each with both limits files: every switch of the table turned on in turn (several memories, tail calls, extended
constants, custom page sizes, wide arithmetic; the features `memory64` and `simd`); lazy compilation; the default operator
costs; no validation first (debug build). The committed one, `udf_limits_adr1536.mutation.patch`: custom page sizes on, must fail
S1.

Size (agent): done; 0; 0; 1; 400000

## Decision rule

Ready to merge if every check holds. If a limit is looser than today and cannot be closed, the update waits and the reason is
stated. A wasmi 1.1.0 that fails C1 is a reason for the update; it does not change the rule.

## What is not covered

Speed. A proof that wasmi 2.0.6 is free of faults: its interpreter is new. The `python/rcfd-py` lock file is changed with
the same versions and checked by its own workflow only.

## Addendum 1: results (2026-12-25)

The brief is [docs/adr/briefs/adr1536-wasmi-2.md](briefs/adr1536-wasmi-2.md), written down after the registration (the lead gave it
as a message). Hosted runs, Rust 1.99.0, release unless stated: the control with wasmi 1.1.0 (51703439570, Ubuntu), the port and
the planted faults (51703945978, Ubuntu), the port on Windows (51705215650: ten test binaries,
65 passed, 0 failed, `f302_default_bits` and `f302_seam_diffusivity` among them). A dispatch before the last one,
51704433270, ran no test: it named a test binary that does not exist.

| Id | Measured with wasmi 2.0.6 | wasmi 1.1.0 | Met |
| --- | --- | --- | --- |
| S1 | 24 modules refused | 24 refused | yes |
| S2 | 6 modules, the values of the standard | the same | yes |
| S3 | refused, also with debug assertions on | refused | yes |
| S4 | first call 9 | 3 | yes |
| S5 | as registered; growth past the module's own maximum fails the call; recursion "call stack exhausted" | the same, but that growth gives the module -1 | yes |
| S6 | the global is set | the same | yes |
| R1 | the bits of Rust in 10 modules at 1000 points each | the same, so the two versions agree bit for bit | yes |
| C1 | the standard's values | the same: 1.1.0 does not have these three faults | yes |
| F1 | the table below | | yes |
| F2 | 2 to 39 a call, of 1 000 000 | 2 to 26 | yes |
| E1, B1 | `udf` 8, `udf_hooks_w38a` 9, `udf_limits_adr0782` 8, `check_inputs_adr0739` 3, `baseline_hashes` 3 passed, unedited | | yes |
| Q1 | clippy on rcfd-api and its new test file, format: nothing; the rest is run by the pull request | | open |

`f302_default_bits` fails on Ubuntu, in two cases without a user function; it is on the list of tests whose bits were recorded on
Windows (`docs/investigations/f1311-linux-gate/skip-list.tsv`). Its two cases with a user function have the recorded bits there.

F1, fuel a turn:

| Loop | 1.1.0 | 2.0.6 | Ratio |
| --- | --- | --- | --- |
| count down | 4 | 15 | 3.8 |
| polynomial | 6 | 21 | 3.5 |
| sum of products in memory | 10 | 27 | 2.7 |
| `br` that moves 1000 values | 129 | 266 | 2.1 |
| `br_if` that moves 1000 values | 130 | 137 | 1.05 |
| call that passes 1000 values | 7 | 2395 | 342 |
| 64 empty calls | 196 | 335 | 1.7 |
| 64 empty ifs | 68 | 335 | 4.9 |
| 64 branches out of a block | 68 | 271 | 4.0 |
| 64 branch tables | 68 | 399 | 5.9 |
| 64 empty loops | 68 | 143 | 2.1 |
| `table.fill` of 10 000 (4 bytes an element, before 8) | 1257 | 644 | 0.51 |

So the fuel limit is as strict or stricter in every loop measured, but filling a table, which costs the same by the byte. The price: a
loop costs 2.7 to 3.8 times what it did, and a module that used more than about a quarter of its budget can run out. Its run then
stops with a message, and a larger `fuel_per_call` in the case lets it run. The loop of ADR 0782 with 100 turns costs 1522 (407
under 1.1.0, 915 under 0.31).

Planted faults, each caught:

| Fault | Failing tests |
| --- | --- |
| several memories; tail calls; extended constants; the feature `memory64` | S1 and A1 of ADR 0782 |
| custom page sizes (the committed one); wide arithmetic; the feature `simd` | S1 |
| lazy translation | S4, F1 and L1 of ADR 0782 |
| the default operator costs | F1: the two loops that move 1000 values and the empty calls cost less than today |
| no validation first, debug build | S3: the translator panics |
| no `portable-dispatch`, debug build | the test process aborts with a stack overflow |

Deviations: none in the limits. `max_fuel_per_call` is in the new unit.

### Decision

By the registered rule the port can be merged once the checks of the pull request pass. That is a statement on the limits, not
on the need for it. For waiting: 2.0.6 is two weeks old; the six releases since 2.0.0 correct wrong translations and memory
faults of the new interpreter, and three of them are yanked; 1.1.0 has no published advisory and does not have the three translation
faults tried here; the next release asks for Rust 1.95, above the 1.90 of this workspace, so later corrections may not be
usable; and loops cost more fuel. For merging: 1.1.0 is the last release of its line, and corrections now go to 2.x.

### Open questions for the maintainer

1. When: (a) keep wasmi 1.1.0 and leave this pull request a draft until 2.x has been quiet for some months or 1.1.0 gets an
   advisory; (b) merge now. Recommendation: (a).
2. If merged, the fuel: (a) as here, no loop runs longer than before; (b) a larger default budget, so that modules near their
   budget still fit and short loops run longer. Recommendation: (a).
