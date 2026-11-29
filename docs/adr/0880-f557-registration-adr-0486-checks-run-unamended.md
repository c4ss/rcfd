# ADR 0880: F-557 registration: ADR 0486's checks of the mixed solid and structural pre-stress, run as registered with no amendment

Status: **REGISTERED 2026-11-29, written before any code of F-557 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0486's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f557-mixed-prestress-unamended.md`
([the brief](briefs/f557-mixed-prestress-unamended.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f557-mixed-prestress-unamended`, at the brief's commit
519cfb3c (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f557-mixed-prestress-unamended-scratch`. This is a further registration of roadmap item F-557;
its parent is [ADR 0486](0486-f557-registration-prestress-of-mixed-solid-and-structural-models.md), whose checks it runs
again. The file name follows rule 1 and the form of [ADR 0877](0877-f622-registration-adr-0557-checks-run-unamended.md)
and [ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md); the brief's pattern leaves the slug to the agent.

## The item and the lead's decision

The acceptance of F-557 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The refusal RF1 of ADR 0473 is lifted: the geometric stiffness of a static result on a model with solid, beam and shell elements is assembled from each element's stress; a solid block carrying a beam or a shell strip in tension has the tension frequencies of ADR 0473 within 1 percent, and the buckling load of a shell plate stiffened by a solid rib equals that of the same model in solid elements within 3 percent; models without mixed elements keep their bits.

Its gap: "Every registered limit is met. Hub checks were met only after amendment 1, written after the registered run
stopped, and mutations MU3 and MU6 are uncaught and proposed equivalent. The maintainer decides done."

The lead's decision of 2026-11-29 (in the brief): ADR 0486's checks are run again on main, with the hub checks as its
amendment 1 corrected them (8 modes) registered from the start, and MU3 and MU6 declared equivalent before any run with the
reason, outside the decision rule (as ADR 0877 did for MU1 and MU2), unless a check is found that tells them apart, and no
amendment, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Scope that
ADR 0486 names as not covered is not this work's.

ADR 0486's clauses and its readings of the acceptance are kept: **a0** every limit registered (here: ADR 0486's limits,
unchanged); **a1** RF1 lifted: `Prestress::from_static` takes a model with solid and structural elements and the geometric
stiffness is assembled from each element's own stress (read as the exact checks A1, M1 to M3); **a2** a solid block
carrying a beam in tension: the tension frequencies `n = 1, 2` within `1e-2` (T1); **a3** the same with a shell strip
(T2; T2b with Shell3 is supplementary); **a4** a shell plate stiffened by a solid rib: the lowest buckling factor against
the same model in solid elements within `3e-2` (T3; T3u, T3m supplementary); **a5** models without mixed elements keep
their bits (B0, B1b, B2, B3). The brief of ADR 0486 added **b1**, the rotating hub (H1 to H3), supplementary.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0486 in full (the acceptance and its clauses, the
readings, the joints, arithmetic 1 to 5, D1 to D6, the checks and controls, the mutations MU1 to MU6, the decision rule,
amendment 1, Addendum 1 with its numbers, its remaining questions and roadmap entries); ADR 0877 in full for the form; the
test files on main `crates/rcfd-fem/tests/sa_prestress_mixed.rs` (884 lines, last changed by da3502b1 of ADR 0486's work),
the test names and assertions of `sa_prestress_mixed_bits.rs` (377 lines) and `sa_geometric_struct_bits.rs` (304 lines),
the record `rf1_mixed_model_prestress_refused` of `sa_geometric_struct.rs` (line 920, ignored); the mutation sites on main:
`crates/rcfd-fem/src/recover.rs` `compute` (line 41, its call of `compute_with` at line 42), `compute_solids` (line 48)
and the skip of structural elements in `compute_with` (lines 85 to 89); `crates/rcfd-fem/src/geometric_struct.rs`
`prestress_from_displacement` (lines 129 to 206: the call of `compute_solids` at lines 141 to 148, the solid branch at
line 166, the structural push at line 202), `is_structural` (line 47), `has_structures` (line 52);
`crates/rcfd-fem/src/geometric.rs` `Prestress::from_static` (lines 106 to 113); `crates/rcfd-fem/src/element.rs`
`element_for` (line 463) and `Pending` (lines 349 to 375, whose `point` refuses with `NotYetSupported`);
the callers of `IntegrationPointField::compute` in `crates/rcfd-fem/src` (`harmonic.rs`, `harmonic_direct.rs`,
`random.rs`, `recover.rs` `from_result`) and of `compute_solids` (only `geometric_struct.rs` line 142); the tests of
`crates/rcfd-fem/tests` that call `IntegrationPointField::compute` on a model with structural elements (found by search:
`si_shell_thermal.rs`, row N3 of [ADR 0445](0445-f525-registration-shell-nodal-body-force-and-thermal-loads.md) at lines
419, 553, 698 and 841; the test of line 716, `th1_th3_n3_n5_free_plate_met_rows`, is not ignored); `verify_patch` of
`scripts/push_main.py`; the check of registrations in `scripts/process_report.py` (`sec_r`); the classes of
[the tolerance table](../process/tolerances.md); the list of committed `*.mutation.patch` files under
`crates/rcfd-fem/tests/` (none for `sa_prestress_mixed.rs`); the roadmap entry of F-557 (by a script).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0486's measured
number, or for a lower bound the measured number over the limit).

## Design

No design of its own. The design is ADR 0486 D1 to D3 (the solid elements of a mixed model take the stress of
`IntegrationPointField` at their rule points through `compute_solids`, each structural element its point of ADR 0473 D4,
`Prestress::masked`); the code is the library on main and the test files on main, none changed. No new test is written:
every clause has a test on main (the table gives the assertion of each).

### The tests of the run

All tests of `sa_prestress_mixed.rs` except the record that rule 2 holds:

- T-A `a1_rf1_model_prestress_after_f557` (line 258): A1.
- T-1 `t1_m1_m3_n1_beam_carried_by_a_block` (line 316): T1, N1 (T1), M1 to M3 (T1).
- T-2 `t2_t2b_m1_m3_n1_strip_carried_by_a_block` (line 475): T2, T2b, N1 (T2), M1 to M3 (T2).
- T-3 `t3_t3u_t3m_n2_n3_plate_stiffened_by_a_solid_rib` (line 667): T3, T3u, T3m, N2, N3.
- T-H `h1_h3_n4_hub_with_a_shell_blade_rotating_8_modes` (line 847): H1 to H3, N4, with 8 modes, the set-up of ADR 0486
  amendment 1, registered here from the start. The six-mode test `h1_h3_n4_hub_with_a_shell_blade_rotating` (line 795) is
  an ignored record (rule 2) and is not run.

Each row prints its number and `met` or `MISSED` (`Checks::at_most`, `above`, `holds`, lines 33 to 58) before the test's
one assertion (`Checks::finish`, line 59), so a miss of one row does not hide the others of its test. A non-finite
frequency is recorded as infinite and misses (lines 453, 863, 875).

The bit tests: T-B0 `b0_default_bits_of_models_without_mixed_elements` (`sa_prestress_mixed_bits.rs` line 367, the 22
digests of the base fb7c5d94, asserted at lines 372 to 375); T-B1 `b1b_default_paths_keep_their_bits`
(`sa_geometric_struct_bits.rs` line 290). The check S1 of the refusal of the default field: T-S
`th1_th3_n3_n5_free_plate_met_rows` (`si_shell_thermal.rs` line 716, row N3 at lines 834 to 843, asserted by
`Checks::finish` at line 854).

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

`cargo test -p rcfd-fem --release --test sa_prestress_mixed -- --test-threads=1 --nocapture`

then once each `cargo test -p rcfd-fem --release --test sa_prestress_mixed_bits --test sa_geometric_struct_bits -- --nocapture`
(B0, B1b), `cargo test -p rcfd-fem --release --test si_shell_thermal th1_th3_n3_n5_free_plate_met_rows -- --exact
--nocapture` (S1), `cargo test -p rcfd-fem --release --lib` (B2) and `cargo test -p rcfd-api --release --test
baseline_hashes` (B1b).

Every limit is ADR 0486's, unchanged (S1 is ADR 0445's N3, unchanged). Estimates are ADR 0486's measured numbers of its
registered run (H1 to H3 and N4: of its corrected run of amendment 1); margins are limit over estimate, or estimate over
limit for a lower bound. The line is that of the call that records the row.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | a1 | the RF1 model (a Hex8 and a Shell4 apart): pre-stress taken (T-A, line 273), `check_fits` (line 279), Hex8 part bit-equal to the Hex8 alone (line 291), Shell4 part to the Shell4 alone (line 296) | holds, equal | ADR 0486 A1 (the acceptance's "assembled from each element's stress") | holds, equal | 1 | code verification |
| T1 | a2 | beam carried by a Hex20 block: `abs(omega_n^2/formula - 1)`, `n = 1, 2` (T-1, line 377) | `<= 1e-2` each | the acceptance of F-557 ("within 1 percent"), ADR 0486 T1 | `2.44e-3`, `7.30e-4` | 4.1 | code verification |
| T2 | a3 | Shell4 strip carried by a block: the same, `n = 1, 2` (T-2, line 451) | `<= 1e-2` each | the acceptance of F-557, ADR 0486 T2 | `3.48e-3`, `6.12e-3` | 1.6 | code verification |
| T2b | a3 (supp.) | Shell3 strip: the same (T-2, line 451) | `<= 1e-2` each | ADR 0486 T2b | `3.35e-3`, `5.30e-3` | 1.9 | code verification |
| M1 | a1 | T1 and T2: every block element's pre-stress bit-equal to the block alone (line 234) | equal | ADR 0486 M1 (arithmetic 4) | equal | 1 | code verification |
| M2 | a1 | T1 and T2: every structural element's pre-stress bit-equal to the structural part alone (line 239) | equal | ADR 0486 M2 | equal | 1 | code verification |
| M3 | a1 | T1 and T2: assembled `K_sigma` bit-equal to the parts' at shifted indices, none missing (line 248) | 0 differ, 0 missing | ADR 0486 M3 | 0, 0 | 1 | code verification |
| T3 | a4 | stiffened plate: `abs(lambda_mixed/lambda_solid - 1)` of the lowest factor (T-3, line 678) | `<= 3e-2` | the acceptance of F-557 ("within 3 percent"), ADR 0486 T3 | `7.89e-3` | 3.8 | code verification |
| T3u | a4 (supp.) | both plate models: `max abs(sigma_ij/sigma_ref + delta_i1 delta_j1)` (line 650) | `<= 1e-8` | ADR 0486 T3u (arithmetic 5); tolerance table, "Same discrete problem by two routes" | `4.3e-12` | 2300 | code verification |
| T3m | a4 (supp.) | both plate models: rib `abs(u_z)` at least half the plate's largest in the lowest mode (line 658) | `>= 0.5` | ADR 0486 T3m | `0.997` | 2.0 | code verification |
| H1 | b1 (supp.) | hub with a Shell4 blade against all-Hex20, 8 modes, tracks 1 to 4, four speeds: `max abs(omega_mixed/omega_solid - 1)` (T-H, line 868) | `<= 2e-2` | ADR 0486 H1 (ADR 0473 E1) | `2.29e-3` | 8.7 | code verification |
| H2 | b1 (supp.) | stiffening increment of track 1 (T-H, line 873) | `<= 3e-2` | ADR 0486 H2 | `1.67e-3` | 18 | code verification |
| H3 | b1 (supp.) | both models: no loss, every MAC of tracks 1 to 4 `> 0.9` (line 782) | `> 0.9` | ADR 0486 H3 | `0.999692` | 1.1 | code verification |
| S1 | a5 | the default `IntegrationPointField::compute` of a shell model still refuses naming `shell::SOLID_ROUTINES` (T-S, row N3, line 841) | holds | ADR 0445 N3; ADR 0486 D1 (`compute` keeps its arithmetic) | holds | 1 | unchanged default output |
| B0 | a5 | the 22 digests of `sa_prestress_mixed_bits.rs` equal to the base's (lines 372 to 375) | equal | rule 3; ADR 0486 B0; tolerance table, "Bit-identity of default output" | equal | 1 | unchanged default output |
| B1b | a5 | `sa_geometric_struct_bits.rs` passes unchanged; `cargo test -p rcfd-api --release --test baseline_hashes` passes | passes | rule 3; ADR 0486 B1b | passes | 1 | unchanged default output |
| B2 | a5 | `cargo test -p rcfd-fem --release --lib`, unedited and passing | pass | rule 3 | pass | 1 | unchanged default output |
| B3 | a5 | `git diff 519cfb3c --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/sa_prestress_mixed.mutation.patch` | as stated | rule 3 (no library line changes) | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case (the references are the closed form of
the taut beam and the same models in solid elements).

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` (the batched `cargo fmt -p rcfd-fem --check`) and
`cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` (the crate whose `tests/` gets the patch file; no source
of it changes), `cargo test -p rcfd-cli --release --test docs_site` (this ADR is under `docs/`),
`python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py --check`. Each is
made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls, ADR 0486's, with its limits (the "Kind" of each is code verification; the estimate is ADR 0486's measured
number):

| Id | Check (test, line) | Expected | Estimate |
|---|---|---|---|
| N1 | T1 and T2 with a zero pre-stress: `abs(omega_1^2/formula - 1)` (lines 386, 465) | `> 5e-2` each | `0.500`, `0.499` |
| N2 | T3 mixed with the rib's pre-stress masked: `abs(lambda/lambda_solid - 1)` (line 688) | `> 3e-2` | `0.3755` |
| N3 | T3 mixed with the shells' pre-stress masked (line 688) | `> 3e-2` | `2.454` |
| N4 | H1 mixed with `stress_stiffening(false)` at 360 rad/s, track 1 (line 882) | `> 5e-2` | `0.556` |

The mutations are ADR 0486's MU1 to MU6, written now against main (line numbers of 519cfb3c). The catching rows are fixed
here from ADR 0486's measured table of mutations, except MU6, whose catching row S1 was found for this registration:

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| MU1 (committed, rule 16) | `geometric_struct.rs` line 166: each solid element of a mixed model given the zero stress at each of its points (the field not used) | A1, M1, M3, T3u, T3 |
| MU2 | `geometric_struct.rs` line 166: each solid element given the points of the previous element when that one is solid (the first its own) | M1, M3 |
| MU3 | `recover.rs` lines 86 to 89: `compute_solids` gives each structural element one dummy point (zero position, weight, strain and stress), the offsets of the elements after it shifted | none (declared equivalent, below) |
| MU4 | `geometric_struct.rs` lines 141 to 148: the RF1 refusal restored, a model with a non-empty solid block refused with `NotYetSupported` naming `FOLLOW_UP` | A1, T1, T2, T3, H1 |
| MU5 | `geometric_struct.rs` line 202: every structural element given the zero stress | T1, T2, T3, H1 |
| MU6 | `recover.rs` line 42: the default `compute` calls `compute_with` with the solids-only flag on | S1 |

**MU6 is told apart.** ADR 0486 found MU6 uncaught by its checks: the default `compute` is reached by `Prestress::from_static`
only for models of solid elements (`geometric.rs` lines 107 to 112), where the flag acts on nothing. But `compute` is public,
and on a model with a Beam2, Shell4 or Shell3 element it refuses, by `Pending::point` of the structural element
(`element.rs` lines 367 to 374). Under MU6 the structural elements are skipped and `compute` of a shell model returns a
field: row N3 of ADR 0445 in `si_shell_thermal.rs` (line 841), which requires that refusal, must then miss. S1 is that
row, registered here, and MU6 enters the decision rule.

**MU3 is declared equivalent for these tests now, before any run.** `compute_solids` is `pub(crate)` and has one caller,
`prestress_from_displacement` (`geometric_struct.rs` line 142), which reads the field only at the points of solid elements,
by `field.points_of(e)` (line 166); `points_of(e)` is `offsets[e]..offsets[e + 1]`, which a dummy point in a structural
element's slot does not change for any solid element. No public entry point exposes the field, so no test under
`crates/rcfd-fem/tests` can observe it, and a unit test inside the library would be a library change, which the brief
excludes. MU3 is run once as a record (expected: not caught) and is outside the decision rule.

MU1 is committed as `crates/rcfd-fem/tests/sa_prestress_mixed.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_prestress_mixed
a1_rf1_model_prestress_after_f557` (the test of A1, which must fail under it: the Hex8 part then differs from the Hex8
alone).

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next, all built in the copy's `target/mutation` (separate
from the worktree's target, so no mutant binary meets an unpatched run). For each, `cargo test -p rcfd-fem --release
--target-dir target/mutation --no-fail-fast --test sa_prestress_mixed --test sa_prestress_mixed_bits --test
sa_geometric_struct_bits --test si_shell_thermal -- --test-threads=1 --nocapture` is run once (the ignored records are not
run), and the rows that print `MISSED` or `NOT AS EXPECTED`, and the tests that fail, are recorded. MU1 is applied in the
copy by `git apply` of the committed patch, and its first line's command is run there as well. A mutation is caught if
any registered row it must be caught by misses (a refused solve or a panic misses the rows of its test). Separately, every
committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 0; 110000

(Expected done: the library and the test files are those of ADR 0486's runs, which met every row, and the hub test with 8
modes is registered from the start; MU6 is expected caught by S1. No further registration. No heavy run: four test
targets of ordinary release tests; the mutation builds rebuild `rcfd-fem` in one copy. No question for the maintainer
expected. Bytes to read: the brief's reading list 50597, the test files about 45000, the sites and ADR 0877.)

## Decision rule

- **done** for F-557: A1, T1, T2, M1 to M3, T3 and every supplementary row T2b, T3u, T3m, H1 to H3 hold in their single
  registered run, with no amendment of this registration; every control N1 to N4 as expected; the defaults are
  bit-identical (S1, B0, B1b, B2, B3); and each of MU1, MU2, MU4, MU5 and MU6 is caught by at least one of the rows it must
  be caught by.
- **partial**: otherwise, with the mixed pre-stress taken (A1 holds): a row missed (recorded as a miss with its number and
  cause; by rule 2 it would be held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item
  stays partial), a row met only after an amendment, a row not run, or a mutation not caught by a row it must be caught by.
- **todo**: the mixed pre-stress refused (A1 does not hold) or not reaching the buckling path (T3 does not run), or the test
  files could not be run.

The record MU3 does not enter the rule.

## What is not covered

- What ADR 0486 lists under "Limits (not covered)": the joints of ADR 0456 and ADR 0460 at `nu = 0` (T1 to T3) and
  `nu = 0.3` (H1 to H3), no shared nodes; the pre-stress of each element of its own kind; no geometric stiffness of a joint
  lever; the whirl and Coriolis analyses, the cyclic sector and the transient path with beams or shells; a mixed model
  with an orthotropic or tabulated solid or a temperature field.
- ADR 0486's ignored records (`h1_h3_n4_hub_with_a_shell_blade_rotating`, `rf1_mixed_model_prestress_refused`) are not
  run, as rule 2 holds them; nor are the ignored records of `si_shell_thermal.rs`.
