# ADR 0855: F-683 registration: ADR 0611's checks of the free-sector pre-stress on solid and shell sectors, run as registered with no amendment

Status: **REGISTERED 2026-11-29, written before any code of F-683 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0611's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f683-free-sector-prestress-unamended.md` ([the brief](briefs/f683-free-sector-prestress-unamended.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 5. Branch
`f683-free-sector-prestress-unamended`, at the brief's commit 5f330d8a (equal to `origin/main` when this was written).
Scratch folder `E:/projects/cfd/w49i-work/f683-free-sector-prestress-unamended-scratch`. This is a further registration
of roadmap item F-683; its parent is
[ADR 0611](0611-f683-registration-the-free-sector-prestress-on-solid-and-shell-sectors.md), whose checks it runs again.

## The item and the lead's decision

The acceptance of F-683 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. RotatingSector::new with free_sector_prestress on a free solid sector and a free shell sector gives the pre-stress of a constrained-copy route within 1e-10 and a residual at the interior nodes within 1e-10 of the load; with stress stiffening off, the opt-in leaves unit_prestress, the whirl frequencies and the refusals bit-identical to the run without it; the defaults bit-identical.

Its gap: "Partial by the registered rule only: the checks were met after an amendment that fixed a test set-up. Not
covered: tetrahedra, wedges, ANDES membranes, layups, orthotropic sectors, sectors touching the axis (F-686)."

The lead's decision of 2026-11-29 (in the brief): ADR 0611's checks are run again on main as written, with no amendment,
on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). ADR 0611's amendment 1
fixed the set-up of the Hex8 sector S8 (its mesh lacked the surface sets that a solid sector's cyclic constraint reads)
before any number of FS to NS3 was computed, and the checks were then met in its run 2; by its own rule that gives
partial. Here the corrected set-up is the set-up, named before the run, and the run is made once with nothing amended.
The scope ADR 0611 lists as not covered went to F-686
([ADR 0633](0633-f686-registration-the-free-sector-prestress-on-tetrahedral-layered-shell-and-orthotropic-sectors.md),
done) and is not this work's.

## What was read

AGENTS.md; the rules (version 5, in full); the brief (in full); ADR 0611 in full (the acceptance and its clauses a0 to a4,
D1 to D3, the arithmetic, the checks, the mutations, the decision rule, amendment 1, Addendum 1 with its remaining
questions and roadmap entries); the test file on main
`crates/rcfd-fem/tests/sa_free_sector_prestress_solids_shells_f683.rs` in full (624 lines); `crates/rcfd-fem/src/rotating.rs` at the sites of the mutations (`RotatingOptions::new`, lines 211 to
226; `RotatingPart::new`, lines 383 to 394; `free_sector_unit_static`, lines 983 to 1083; `RotatingSector::new`, lines 1244
to 1264); [the tolerance table](../process/tolerances.md); ADR 0849 (for the form of a registration); the head and the
patch application of `scripts/push_main.py` (`verify_patch`); the list of committed `*.mutation.patch` files under
`crates/rcfd-fem/tests/` (none for this test file); the roadmap entry of F-683 (by a script). ADR 0606
([the free-sector pre-stress](0606-f680-registration-the-centrifugal-pre-stress-of-a-free-cyclic-sector.md)) was not read
again: ADR 0611 D1 to D3 restate what this run needs of it (the gauge and the branch with stress stiffening).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0611's measured number).

## Design

No design of its own. The design is ADR 0611 D1 to D3 (the two cyclic rigid motions of solids and shells, the load
orthogonal to them, the library's gauge on the three translations of one interior node, the scope without stress
stiffening); the code is the library on main and the test file on main, neither changed. No new test is written: every
clause of the acceptance has a test on main (the table below gives the assertion of each).

### The models (named before the run)

All in the oblique frame of ADR 0611 D2 (axis `a = (1, 2, 2) / 3` through `O = (0.3, -0.2, 0.5)`), steel `E = 2e11`,
`nu = 0.3`, `rho = 7850`, as the test file builds them:

- **S20**: `s20()` (line 98), the Hex20 disc sector, `N = 12`, free.
- **S8**: `s8_a1()` (line 205), the Hex8 disc sector **with the surface sets of its `hex_box` mesh** (lines 215 to 218),
  free: the set-up of ADR 0611 amendment 1. The defective `s8()` (line 112) and `free_cases()` (line 200) are not used by
  this run.
- **SH4**, **SH3**: `shell(ElementKind::Shell4)`, `shell(ElementKind::Shell3)` (line 151), the frustum sector of ADR 0561
  D3, `N = 6`, free.
- The free set is `free_cases_a1()` (line 229): S20, S8 (`s8_a1`), SH4, SH3.
- The clamped twins `clamped_cases()` (line 234): S20 with `xmin` held in components 0 to 2, SH4 with `clamp` held in 0
  to 5. The sprung S20 (line 568: `ElasticSupport::nodal_spring("xmin", 0, 1e6)`), the moved S20 (line 588:
  `Constraint::displacement("xmin", 0, 1e-3)`).

### The tests of the run

The three tests of the file that are not ignored:

- T1 `fs_rx_rxc_or_gn_ws_the_free_solid_and_shell_sectors_against_the_constrained_copy_amended` (line 396), which calls
  `fs_run(free_cases_a1())`: FS, GN, RX, RXc, OR, WS; it asserts at line 473 that every one was met.
- T2 `nc0s_without_the_opt_in_the_free_solid_and_shell_sectors_are_refused` (line 477): NC0s; assertion at line 485.
- T3 `ns1_ns2_ns3_df_the_opt_in_without_stress_stiffening_changes_no_bit_amended` (line 497), which calls
  `ns_run(free_cases_a1)`: DF, NS1, NS2, NS3 (a) to (d); assertion at line 623.

The two ignored tests of the file (lines 388 to 392 and 489 to 493) are ADR 0611's records of its run 1 on the defective
set-up (rule 2); they are not run, not edited and not part of this registration's checks. Each check prints its number
and `met` or `MISSED` before the test's one assertion, so a miss of one row does not hide the others of its test.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

`cargo test -p rcfd-fem --release --test sa_free_sector_prestress_solids_shells_f683 -- --test-threads=1 --nocapture`

Every limit is ADR 0611's, unchanged. Estimates are ADR 0611's measured numbers of its run 2 (largest over the models);
margins are limit over estimate. The line is that of the assertion that decides the row (`ok &= ...`) in the test file.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| FS | a1 | S20, S8, SH4, SH3: `max abs(S_new - S_copy) / max abs(S_copy)` of the opt-in `unit_prestress` against the constrained-copy route (T1, line 414) | `<= 1e-10` each | the acceptance of F-683 | `1.03e-13` (S20) | 970 | code verification |
| RX | a2 | the same models: `max abs(K u - f)` over every equation of the interior nodes of the library's free-sector solve over `max abs(f)` (T1, line 435) | `<= 1e-10` each | the acceptance of F-683 | `1.59e-14` (S20) | 6300 | code verification |
| RXc | a2 | the same residual of the copy route's solution (T1, line 441) | `<= 1e-10` each | the acceptance of F-683 | `3.03e-14` (S20) | 3300 | code verification |
| OR | a1 (D1) | `abs(r_i^T f) / (abs(r_i) abs(f))` for both cyclic rigid motions, four models (T1, line 451) | `<= 1e-13` each | tolerance table, "Same discrete problem by two routes" (tighter, as ADR 0611 fixed it: zero pointwise, rounding only) | `8.8e-17` | 1100 | code verification |
| GN | a1 (D1) | the library's gauge node is interior and `abs(rho_g / r_max - 1)` (T1, line 427) | interior; `<= 1e-12` | tolerance table, "Same discrete problem by two routes" (`<= 1e-12` where only rounding separates) | interior; `2.2e-16` | 4500 | code verification |
| WS | supplementary | S20, SH4: `whirl_modes(2, Omega)` of the opt-in sector against the copy route's pre-stress, `max abs(omega_new / omega_copy - 1)`; counts and directions equal (T1, line 470) | `<= 1e-8`; equal | tolerance table, "Same discrete problem by two routes" (`<= 1e-8`) | `4.26e-14`; equal | 2.3e5 | code verification |
| NC0s | a4 (negative control) | S20, SH4 free, stress stiffening on, no opt-in: refused `FemError::SingularStiffness` (T2, line 483) | refused | ADR 0611 NC0s (the free sector is singular without the opt-in) | refused | 1 | code verification |
| DF | a4 | `RotatingOptions::new(3).free_sector_prestress` (T3, line 508) | `false` | the acceptance of F-683 (the defaults bit-identical); tolerance table, "Bit-identity of default output" | `false` | 1 | unchanged default output |
| NS1 | a3 | the four free models and the two clamped twins, stress stiffening off, with and without the opt-in: `unit_prestress` element by element, point by point, component by component (T3, line 532) | bit-identical (`to_bits`) | the acceptance of F-683; tolerance table, "Bit-identity of default output" | bit-identical | 1 | unchanged default output |
| NS2 | a3 | the same six models: `whirl_modes(2, Omega)` at `omega_1 / 2`; every mode's `omega` and `frequencies_all` bit-identical, the directions equal (T3, line 553) | bit-identical | as NS1 | bit-identical | 1 | unchanged default output |
| NS3 (a) | a3 | the clamped twins (T3, lines 517 to 527 and 565) and the sprung S20 (line 586) accepted both ways (and the sprung `unit_prestress` bit-identical) | both `Ok` | as NS1 | `Ok` | 1 | unchanged default output |
| NS3 (b) | a3 | the moved S20 refused both ways with equal `format!("{:?}")` (T3, line 602) | equal | as NS1 | equal | 1 | unchanged default output |
| NS3 (c) | a3 | `whirl_modes(N / 2 + 1, Omega)` of S20 free refused both ways, equal (T3, line 563) | equal | as NS1 | equal | 1 | unchanged default output |
| NS3 (d) | a3 (negative control) | stress stiffening on with the opt-in: the clamped and the sprung S20 refused `InvalidValue { key: "free_sector_prestress" }` (T3, line 621) | refused | ADR 0611 NS3 (d); ADR 0606 NC2 | refused | 1 | code verification |
| B1 | a4 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B2 | a4 | the existing tests unedited: `cargo test -p rcfd-fem --release --test sa_free_sector_prestress_f680`, `--test sa_ring_whirl_beams_f679`, and `cargo test -p rcfd-fem --release --lib` | pass | ADR 0611 B2 (no library change) | pass | 1 | unchanged default output |
| B3 | a4 | `git diff 5f330d8a --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/sa_free_sector_prestress_solids_shells_f683.mutation.patch` | as stated | ADR 0611 B3; rule 3 | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `cargo fmt -p rcfd-fem --check` and `cargo clippy -p rcfd-fem --release --all-targets -- -D
warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and
`python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls: NC0s (without the opt-in the free sectors are refused, so FS tests a real branch) and NS3 (d) (with stress
stiffening on the opt-in refuses the clamped and sprung sectors, so NS3 (a) tests a real branch).

The mutations are ADR 0611's five, at the same sites of `crates/rcfd-fem/src/rotating.rs`, written now against the
source on main:

| Id | Mutation | Must be caught by |
|---|---|---|
| M1 | `free_sector_unit_static`: `for c in [t, a]` -> `for c in [t]` (the axial gauge constraint not added) | T1 (FS: the opt-in `RotatingSector::new` refused `SingularStiffness`, the `unwrap` at line 406 panics) |
| M2 | the same line -> `for c in [a]` (the tangential gauge constraint not added) | as M1 |
| M5 | the same line -> `for c in [t, a, [d[0] / rho, d[1] / rho, d[2] / rho]]` (a third, radial gauge constraint: over-constraint) | T1 (FS, RX, WS) |
| M6 | `RotatingOptions::new`: `free_sector_prestress: false` -> `true` | T3 (DF), T2 (NC0s) |
| M9 (committed, rule 16) | `RotatingSector::new`: `if options.stress_stiffening && options.free_sector_prestress` -> `if options.free_sector_prestress` (the branch taken without stress stiffening) | T3 (NS1 on the free models, NS3 (a) on the clamped and sprung sectors) |

M9 is committed as `crates/rcfd-fem/tests/sa_free_sector_prestress_solids_shells_f683.mutation.patch` (made with `git
diff` on a scratch copy), first line `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test
sa_free_sector_prestress_solids_shells_f683 ns1_ns2_ns3_df_the_opt_in_without_stress_stiffening_changes_no_bit_amended`.
It is the escape of ADR 0606 that ADR 0611 closed; committing it keeps that gap watched by the push script.

Each mutation is applied by a script to its own `git archive` copy of the branch head (after the patch commit) in the
scratch folder, each copy with its own target directory (M9's copy: the committed patch applied by `git apply` and its
first line's command run in the copy, so its target is the copy's `target/mutation`), and the test file run once per
mutation with `--no-fail-fast -- --test-threads=1 --nocapture`. Under M9 `sa_free_sector_prestress_f680` is run as well,
to record whether ADR 0606's NC3 still misses it (a record, not a check). Separately, every committed
`crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`), as the lead asked.

## Size

Size (agent): done; 0; 0; 0; 110000

(Expected done: the library and the test file are those of ADR 0611's run 2, which met every row; no amendment is
expected. No further registration. No heavy run: the test file ran in 1.9 s; the five mutation builds are ordinary
release builds of `rcfd-fem`. No question for the maintainer expected. Bytes to read: the brief's 42522 plus the test file
(about 22000), the sites of `rotating.rs`, ADR 0849 and the tolerance table.)

## Decision rule

- **done** for F-683: every clause (a1 to a4: every row FS to B3) holds in its registered run, with no amendment of this
  registration; the defaults are bit-identical (DF, NS1 to NS3, B1 to B3); and each of M1, M2, M5, M6, M9 is caught by at
  least one of the tests it must be caught by.
- **partial**: otherwise: a row missed (recorded as a miss with its number and its cause; by rule 2 a missed check of the
  file would be held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays
  partial), a row met only after an amendment, a row not run, or a mutation not caught.
- **todo**: T1 and T3 could not be run.

## What is not covered

- What ADR 0611 lists as not covered: tetrahedra, wedges, ANDES membranes, layups, orthotropic and other materials,
  sectors touching the axis, supported sectors with the opt-in and stress stiffening on; these went to F-686 (ADR 0633).
- An independent reference for the whirl frequencies of the solid and shell sectors (WS compares with the copy route only).
- ADR 0606's NC3 test, which on its own misses M9; it is recorded under M9, not edited.

## Addendum 1: results (2026-11-29)

Commits: the registration d4e49967 (alone); the committed mutation M9, 66bdd9b2 (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered run, made once, at 66bdd9b2:
`cargo test -p rcfd-fem --release --test sa_free_sector_prestress_solids_shells_f683 -- --test-threads=1 --nocapture`
(log `f683-free-sector-prestress-unamended-scratch/run1.log`): 3 passed, 0 failed, 2 ignored (ADR 0611's run-1 records,
not run), 3.9 s. Every number below is the one that run printed; each equals ADR 0611's run 2 to the printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| FS | `<= 1e-10` each | S20 `1.03e-13`, S8 `1.40e-14`, SH4 `1.31e-15`, SH3 `2.42e-15` (copy route at nodes 4 and 67, 3 and 32, 1 and 10, 1 and 10) | yes |
| RX | `<= 1e-10` each | S20 `1.59e-14`, S8 `3.77e-15`, SH4 `4.79e-15`, SH3 `2.52e-15` | yes |
| RXc | `<= 1e-10` each | `3.03e-14`, `1.39e-14`, `6.21e-15`, `4.13e-15` | yes |
| OR | `<= 1e-13` each | `r_1`, `r_2`: S20 `5.98e-18`, `1.83e-17`; S8 `1.35e-17`, `1.15e-17`; SH4 `7.73e-17`, `8.84e-17`; SH3 `4.10e-17`, `3.31e-18` | yes |
| GN | interior; `<= 1e-12` | gauge nodes 7, 8, 1, 1, all interior; `2.22e-16`, `2.22e-16`, `0`, `0` | yes |
| WS | `<= 1e-8`; equal | S20 `4.26e-14` (6 modes, `Omega` 1.670038e3), SH4 `0` (6 modes, `Omega` 1.617833e2); counts and directions equal | yes |
| NC0s | refused | S20, SH4 refused `SingularStiffness` | yes |
| DF | `false` | `false` | yes |
| NS1 | bit-identical | bit-identical on all six models | yes |
| NS2 | bit-identical | bit-identical on all six (6 modes each) | yes |
| NS3 (a) | both `Ok` | the two clamped twins and the sprung S20 accepted both ways; sprung `unit_prestress` bit-identical | yes |
| NS3 (b) | equal | refused both ways, equal | yes |
| NS3 (c) | equal | `whirl_modes(7)` refused both ways, equal | yes |
| NS3 (d) | refused | clamped and sprung S20 refused `"free_sector_prestress"` | yes |
| B1 | pass | `baseline_hashes`: 3 passed, 1 ignored (its own, unchanged) | yes |
| B2 | pass | `sa_free_sector_prestress_f680` 5 passed, `sa_ring_whirl_beams_f679` 4 passed, `rcfd-fem --lib` 17 passed, 1 ignored (its own) | yes |
| B3 | as stated | `git diff 5f330d8a --stat -- crates`: the patch file only (14 lines) | yes |

`cargo fmt -p rcfd-fem --check` stopped with os error 206 (the command line too long on this machine); in its place
`rustfmt --check` on all 461 `.rs` files of `crates/rcfd-fem` (batches of 40, the workspace `rustfmt.toml`) gave exit 0 and
no output. `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`: clean. All 75 committed
`crates/*/tests/*.mutation.patch` files apply to 66bdd9b2 (`git apply --check`).

**Mutations** (a `git archive` copy of 66bdd9b2 each, its own target, one `Compiling rcfd-fem` per build in each log;
`run_mutations.sh`, `mut_M*.log`, `mut_summary.log` in the scratch folder; each run once with `--no-fail-fast`):

| Id | Caught by |
| --- | --- |
| M1 axial gauge dropped | T1: the `unwrap` at line 406 panics, `SingularStiffness { node: 45, component: 0 }` |
| M2 tangential gauge dropped | T1: as M1 |
| M5 a third, radial gauge | T1: FS `0.44` to `0.89`, RX `0.38` to `1.9`, WS `3.3e-2` (S20) and `6.9e-2` (SH4), on all four models |
| M6 default `true` | T3 (DF `false` missed) and T2 (NC0s: S20, SH4 not refused) |
| M9 branch without stress stiffening | T3, by the committed patch's own command (`--target-dir target/mutation` in its copy, exit 101) and by the whole file: NS1 on the four free models, NS3 (a) on the two clamped twins (refused `"free_sector_prestress"`) and the sprung S20. ADR 0606's `sa_free_sector_prestress_f680` still passes under M9 (5 of 5): its NC3, unedited, does not see it, as ADR 0611 recorded |

**Deviations.** (1) `cargo fmt -p rcfd-fem --check` could not run (os error 206); `rustfmt --check` on the files stands in for
it, as the lead allows. (2) `cargo test -p rcfd-cli --release --test docs_site` was run once before this addendum was
written (2 passed) and once after it, for the record of the tree that is handed back; the run after it is the one that
counts. No other deviation: no amendment, no limit changed, no test edited, ignored or run again.

What was not run: the two ignored tests of ADR 0611's run 1 (records of a defective set-up, rule 2, as registered).

Size (actual): done; 0; 0; 0; 120000

**Decision by the registered rule: done.** Every row FS to B3 holds in the one registered run with no amendment of this
registration; the defaults are bit-identical (DF, NS1 to NS3, B1 to B3); each of M1, M2, M5, M6 and M9 is caught by a test
it had to be caught by. F-683's acceptance is met clause by clause: the opt-in pre-stress on free solid (Hex20, Hex8) and
shell (Shell4, Shell3) sectors agrees with a constrained-copy route within `1.03e-13` (limit `1e-10`), the residual at the
interior nodes is within `1.59e-14` of the load (limit `1e-10`), with stress stiffening off the opt-in leaves
`unit_prestress`, the whirl frequencies and the refusals bit-identical on six models, and the defaults are bit-identical.

### Open questions for the maintainer

None. No question of scope came up: what ADR 0611 lists as not covered is F-686's (ADR 0633, done).

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0855, 2026-11-29, done: ADR 0611's checks run again on main as registered, with no amendment and no change of library or test (the corrected Hex8 set-up of ADR 0611 amendment 1 named before the run); the opt-in pre-stress of free Hex20, Hex8, Shell4 and Shell3 sectors agrees with a constrained-copy route within 1.03e-13 (limit 1e-10), the interior residual is within 1.59e-14 of the load (limit 1e-10), with stress stiffening off the opt-in changes no bit of unit_prestress, whirl frequencies or refusals on six models, baseline_hashes pass, five of five mutations caught (M9 committed as a patch).

## Answers of the maintainer (2026-11-29), written by the lead

No question was put. The lead records F-683 done as proposed, by the registered rule. Merged at 798ebe6f and pushed at
cb54ac20 (the push's selected Rust tests and the committed mutation's expect-fail as push_main ran them; no Studio file
changed, so no `npm test`).
