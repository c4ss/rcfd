# ADR 0899: F-680 registration: ADR 0606's checks of the free-sector pre-stress, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-680 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the estimates below are the measured numbers of ADR 0606's and ADR 0855's addenda, not measured again.
Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f680-cyclic-sector-prestress-unamended.md` ([the brief](briefs/f680-cyclic-sector-prestress-unamended.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f680-cyclic-sector-prestress-unamended`, at the brief's commit a6577eba (equal to `origin/main` when this was written).
Scratch folder `E:/projects/cfd/w49i-work/f680-cyclic-sector-prestress-unamended-scratch`. This is a further registration
of roadmap item F-680; its parent is
[ADR 0606](0606-f680-registration-the-centrifugal-pre-stress-of-a-free-cyclic-sector.md), whose checks it runs again, and it
takes the check NS1 of [ADR 0611](0611-f683-registration-the-free-sector-prestress-on-solid-and-shell-sectors.md) (F-683),
as run unamended by [ADR 0855](0855-f683-registration-adr-0611-checks-run-unamended.md), as the catcher of the mutation
that escaped ADR 0606 (M9). The file name follows the form of ADR 0855.

## The item and the lead's decision

The acceptance of F-680 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. RotatingSector::new with stress stiffening on a free sector (no constraint removing the index-0 rigid motions), behind an opt-in, solves the index-0 centrifugal static problem with the rigid motions removed and gives the pre-stress of the ADR 0602 free ring within 1e-10 of the constrained-copy route, with the whirl frequencies of ADR 0602 unchanged within 1e-10; the defaults bit-identical.

Its gap: "Eight of nine mutations were caught; the one that escaped (the code path taken with stress stiffening off) is not
seen because the check compared frequencies only. Not covered: supported or otherwise constrained sectors with the opt-in,
solid and shell sectors (F-683), RotatingPart::new on a free part."

The lead's decision of 2026-11-29 (in the brief): ADR 0606's checks are run again on main, with a check that sees the code
path of M9 registered before any run as that mutation's catcher, in a new test only if main has none, and no amendment, on
the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Scope ADR 0606 names as not
covered is not this work's.

ADR 0606's clauses are kept as it numbered them: **a0** every limit registered; **a1** `RotatingSector::new` with stress
stiffening on a free sector, behind an opt-in; **a2** the index-0 centrifugal static problem solved with the rigid motions
removed; **a3** the pre-stress of the ADR 0602 free ring within `1e-10` of the constrained-copy route; **a4** the whirl
frequencies of ADR 0602 unchanged within `1e-10`; **a5** the defaults bit-identical.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0606 in full (D1 to D3, its arithmetic, checks,
controls, M1 to M9, the decision rule, Addendum 1 and its remaining questions); ADR 0893 in full and ADR 0855's checks,
mutations and Addendum 1, for the form and for M9's catcher. On main (a6577eba): `crates/rcfd-fem/tests/sa_free_sector_prestress_f680.rs`
(522 lines, in full); `crates/rcfd-fem/tests/sa_free_sector_prestress_solids_shells_f683.rs` (lines 1 to 40 and 496 to 624,
the test T3 below); the sites of the mutations in `crates/rcfd-fem/src/rotating.rs` (lines 205 to 226, 983 to 1085, 1245 to
1262; the file was last changed by f37dd535, F-666, after ADR 0606, and the mutated texts are still there, each once, to
be checked by the script); the test list of `sa_ring_whirl_beams_f679.rs` (NC0 at line 731) and
`sa_rotating_cyclic_beams_f675.rs`; ADR 0606's mutation script `w49i-work/f680-scratch/mutate.py` (the exact texts of M1 to
M9, reused below); the tolerance table [tolerances.md](../process/tolerances.md); the committed `*.mutation.patch` files
of `crates/rcfd-fem/tests/` (none beside `sa_free_sector_prestress_f680.rs`; M9 is committed beside the F-683 file); the
roadmap entry of F-680 (by a script).

No arithmetic was done for this registration beyond the margins of the check table.

## What main holds of ADR 0606's checks

- **FP1, FP2, WH, AG, GN** (a1, a3, a4): T1 `fp1_fp2_wh_ag_gn_the_free_sector_prestress_against_the_constrained_copy`
  (line 237), not ignored; assertion at line 315.
- **RX, OR, RM, NI** (a2): T2 `rx_or_rm_the_rigid_motions_and_the_reaction_free_gauge` (line 355); assertion at line 446.
- **NC0b** (a5): T3a `nc0b_without_the_option_the_free_sector_is_refused` (line 454). **NC2**: T4
  `nc2_the_opt_in_refuses_supports_and_other_constraints` (line 466). **NC3, DF** (a5): T5
  `nc3_df_the_option_is_not_read_without_stress_stiffening_and_is_off_by_default` (line 494).
- **NC0** (a5): ADR 0602's `nc0_the_free_ring_static_solve_is_refused` in `sa_ring_whirl_beams_f679.rs` (line 731).
- **NS1 and NS3 (a)** (M9's catcher): T6 `ns1_ns2_ns3_df_the_opt_in_without_stress_stiffening_changes_no_bit_amended` in
  `sa_free_sector_prestress_solids_shells_f683.rs` (line 497): with stress stiffening off, `unit_prestress` with and
  without the opt-in bit-identical on four free sectors (line 530) and the clamped twins accepted both ways (lines 517 to
  527, 565); assertion at line 623. It sees M9's path directly (the pre-stress the branch computes, and the refusal the
  branch adds for a constrained sector), which NC3's frequencies cannot. Main has this check, so no new test is written
  (the brief allows one only where main has none). It runs on solid and shell sectors, not on the ADR 0602 ring: the
  branch of `RotatingSector::new` that M9 changes is the same for every element kind.
- **B1 to B3** (a5): `baseline_hashes`, the existing tests and the diff, as below.

## Design

No design of its own. The design is ADR 0606 D1 to D3; the code is the library on main and the test files on main, none
changed. The only file added under `crates/` is the committed mutation patch.

## Checks

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, at the commit that adds the mutation patch, by one script:

1. R-1: `cargo test -p rcfd-fem --release --test sa_free_sector_prestress_f680 -- --nocapture --test-threads=1`.
2. R-2: `cargo test -p rcfd-fem --release --test sa_ring_whirl_beams_f679 --test sa_rotating_cyclic_beams_f675 --test
   sa_free_sector_prestress_solids_shells_f683 -- --nocapture --test-threads=1`.
3. L: `cargo test -p rcfd-fem --release --lib`; G1: `cargo test -p rcfd-api --release --test baseline_hashes`.

Every limit is ADR 0606's (or, for T6, ADR 0611's), unchanged; estimates are ADR 0606's measured numbers (ADR 0855's for
T6); margins are limit over estimate (for a lower limit, estimate over limit), "exact" for a zero estimate or a bit test.
Lines are of `sa_free_sector_prestress_f680.rs` unless named.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| FP1 | a1, a3 | T1 lines 264 to 269: both meshes, opt-in `unit_prestress` against the copy route, `max abs diff / max abs S_copy` | `<= 1e-10` | the acceptance ("within 1e-10 of the constrained-copy route"); ADR 0606 FP1 | `8.98e-15` | 1.1e4 | code verification |
| FP2 | a3 | T1 lines 271 to 276: hoop force over `rho A R^2` minus 1 against ADR 0602 `PR_TABLE` | `<= 1e-8` absolute | ADR 0606 FP2; tolerance table, "Same discrete problem by two routes" | `1.03e-14` | 9.7e5 | code verification |
| WH | a4 | T1 lines 280 to 309: every whirl mode, both meshes, three speeds, `k = 2, 3`, `max abs(omega_new / omega_copy - 1)`; counts and directions | `<= 1e-10`; equal | the acceptance ("unchanged within 1e-10"); ADR 0606 WH | `4.03e-12`; equal | 25; exact | code verification |
| AG | a4 | T1 lines 296 to 314: coarse, the four lowest against ADR 0602 `AG_TABLE` | `<= 1e-8` relative | ADR 0606 AG; tolerance table, "Same discrete problem by two routes" | `1.61e-12` | 6.2e3 | code verification |
| GN | a2 | T1 lines 249 to 262: the gauge node in `1 ..= n_c - 1`, `abs(rho_g / R - 1)` | as stated; `<= 1e-12` | ADR 0606 GN (its D3) | node 1, node 2; 0 | exact | code verification |
| RX | a2 | T2 lines 358 to 383: `K u - f` at the interior nodes over `max abs f`, both meshes | `<= 1e-10` | ADR 0606 RX; tolerance table, "Linear and eigenvalue solver residual" | `1.87e-14` | 5.3e3 | code verification |
| OR | a2 | T2 lines 428 to 435: `abs(r_i^T f) / (norm r_i norm f)`, `r_1`, `r_2` | `<= 1e-13` | ADR 0606 OR (its D2) | `2.56e-17` | 3.9e3 | code verification |
| RM (i) | a2 | T2 lines 404 to 427: `norm_inf(K r) / (norm_inf K norm_inf r)`, six motions | `<= 1e-12` | ADR 0606 RM (its D1) | `3.2e-17` | 3.1e4 | code verification |
| RM (ii) | a2 | T2 lines 411 to 420: the cyclic mismatch over `norm_inf r`: `r_1`, `r_2`; the other four | `<= 1e-14`; `>= 0.1` | ADR 0606 RM (its D1, arithmetic 1) | `8.3e-17`; `0.216` | 120; 2.2 | code verification |
| NI | a2 | T2 lines 439 to 445: fine mesh, copy route at node 3 against node 1 | `<= 1e-10` | ADR 0606 NI (its D2) | `3.34e-15` | 3.0e4 | code verification |
| NC0b | a5 | T3a lines 456 to 462: opt-in off, free sector | refused `SingularStiffness` | ADR 0606 NC0b | as stated | exact | unchanged default output |
| NC2 | a1 | T4 lines 468 to 490: (a) displacement, (b) spring, (c) linear constraint, with the opt-in | each refused, key `free_sector_prestress` | ADR 0606 NC2 (its D3) | as stated | exact | code verification |
| NC3 | a5 | T5 lines 500 to 521: stress stiffening off, whirl frequencies with and without the opt-in | bit-identical | ADR 0606 NC3; tolerance table, "Bit-identity of default output" | bit-identical | exact | unchanged default output |
| DF | a5 | T5 line 495: `RotatingOptions::new(3).free_sector_prestress` | `false` | ADR 0606 DF; rule 3 | `false` | exact | unchanged default output |
| NC0 | a5 | `sa_ring_whirl_beams_f679.rs` line 731 (R-2) | passes | ADR 0606 NC0 (ADR 0602 NC0) | passes | exact | unchanged default output |
| NS1 | a5 (M9) | T6, `sa_free_sector_prestress_solids_shells_f683.rs` line 530 (R-2): stress stiffening off, `unit_prestress` with and without the opt-in | bit-identical (`to_bits`) | ADR 0611 NS1 (the acceptance of F-683); tolerance table, "Bit-identity of default output" | bit-identical | exact | unchanged default output |
| NS3 (a) | a5 (M9) | T6 lines 517 to 527, 565 and 567 to 586: clamped twins and the sprung sector accepted both ways, stress stiffening off | both `Ok` | ADR 0611 NS3 | `Ok` | exact | unchanged default output |
| B1 | a5 | G1: `baseline_hashes` passes; the file unchanged | passes | rule 3; ADR 0606 B1 | passes | exact | unchanged default output |
| B2 | a5 | R-2: every test of `sa_ring_whirl_beams_f679`, `sa_rotating_cyclic_beams_f675`, `sa_free_sector_prestress_solids_shells_f683` that is not ignored passes; L: `rcfd-fem --lib` passes | passes | ADR 0606 B2; rule 7 | passes | exact | unchanged default output |
| B3 | a5 | `git diff a6577eba --stat -- crates` at the end lists only `crates/rcfd-fem/tests/sa_free_sector_prestress_f680.mutation.patch` | as stated | rule 3; ADR 0606 B3 | as stated | exact | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site`, `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py
--check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

The controls are ADR 0606's: NC0, NC0b (without the option the free sector stays refused), NC2 (the opt-in refuses what it
cannot guarantee), NC3 (the option changes no frequency without stress stiffening), RM (ii) (the four other rigid motions
are not cyclic), all rows of the table above; and T6's NS1 and NS3 (a), the opt-in changes no bit without stress
stiffening.

The mutations are ADR 0606's M1 to M9, with the replacement texts of its `mutate.py`, each an exact replacement of a single
occurrence in `crates/rcfd-fem/src/rotating.rs`:

| Id | Mutation (site, lines of a6577eba) | Must be caught by |
|---|---|---|
| M1 | line 1070: the axial gauge constraint `a` not added | at least one of FP1, WH, RX (a panic inside T1 or T2 at the refused opt-in solve counts) |
| M2 | line 1070: the tangential gauge constraint `t` not added | as M1 |
| M3 | line 1070: `t` replaced by the radial direction | as M1 |
| M4 | line 1063: `t_g` from `a x x_g` (the origin not subtracted) | none: equivalent by ADR 0606 D2; FP1, WH, RX expected met |
| M5 (committed, rule 16) | line 1070: a third, radial gauge constraint | at least one of FP1, FP2, WH, RX |
| M6 | line 224: the default `free_sector_prestress: true` | DF and NC0 |
| M7 | lines 995, 1001: the refusals of supports and other constraints removed | NC2 |
| M8 | line 1251: the opt-in branch never taken | FP1 (T1 panics at the refused solve) |
| M9 | line 1251: the branch taken with the option regardless of `stress_stiffening` | NS1 or NS3 (a) of T6 |

That NC3 does not catch M9 is expected (ADR 0606's diagnosis: the geometric stiffness is scaled by zero without stress
stiffening) and is recorded, not counted.

M5 is committed as `crates/rcfd-fem/tests/sa_free_sector_prestress_f680.mutation.patch` (made with `git diff` on the scratch
copy), first line `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test
sa_free_sector_prestress_f680 fp1_fp2_wh_ag_gn_the_free_sector_prestress_against_the_constrained_copy`, on one line in the
file.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, with a git repository made in it; the source is restored before the next and the change
checked with `git diff --stat` in the copy before each run; all are built in the copy's `target/mutation`. The unmutated
copy is run first. For each mutation, once: `cargo test -p rcfd-fem --release --target-dir target/mutation --no-fail-fast
--test sa_free_sector_prestress_f680 --test sa_ring_whirl_beams_f679 --test sa_free_sector_prestress_solids_shells_f683 --
--nocapture --test-threads=1`. The rows that print `MISSED`, the failed assertions and the tests that fail are recorded. A
mutation is caught by a row if that row prints `MISSED`, or if the test stops (a panic, an `unwrap` of a refused call)
inside the computation of that row's measure before the row prints. M5 is applied in the copy by `git apply` of the
committed patch, and its first line's command is run there as well. Each log is checked for a compile of `rcfd-fem`. A
mutant that does not compile is not a run and is reported. Separately, every committed `crates/*/tests/*.mutation.patch`
is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 1; 0; 130000

(Expected done: the library and the test files are those of ADR 0606's run and ADR 0855's run, which met every row; M9's
catcher is registered from the start. One heavy run: the first release build of `rcfd-api` for G1 in a fresh target
folder. No question for the maintainer expected. Bytes to read: the reading list 42574, the two test files, the sites of
`rotating.rs`, ADR 0893 and ADR 0855.)

## Decision rule

- **done** for F-680 (the brief's rule): every row of the check table holds in its single registered run with no amendment
  of this registration; the defaults bit-identical (NC0, NC0b, NC3, DF, NS1, NS3 (a), B1 to B3); and each of M1 to M3 and
  M5 to M9 caught as the mutation table requires, M4 changing no row beyond its limit (ADR 0606's rule for its equivalent
  mutation, kept).
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause, held by rule 2 with its limit intact
  through an amendment), a row met only after an amendment, a row not run, or a mutation not caught as required.
- **todo**: the checks could not be run (the test files do not compile on main).

## Open questions for the maintainer

None at registration. The scope questions of ADR 0606 (its remaining questions 2 and 3: supported sectors; solids and
shells, since done by F-683) are outside the brief and are not reopened.

## What is not covered

- What ADR 0606 lists under "Limits (what is not covered)".
- M9's catcher runs on solid and shell sectors (T6), not on the Beam2 ring of ADR 0602; no check of the ring's pre-stress
  without stress stiffening is added.

## Addendum 1: results (2026-11-30)

Commits: the registration 72745d8c (alone); the committed mutation M5, dfa82259 (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered runs R-1, R-2, L and G1, with
fmt and clippy, were made once each at dfa82259 by one script (log
`f680-cyclic-sector-prestress-unamended-scratch/run1.log`).

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| FP1 | `<= 1e-10` | `1.26e-15` coarse, `8.98e-15` fine | yes |
| FP2 | `<= 1e-8` | `1.46e-15`, `1.03e-14` | yes |
| WH | `<= 1e-10`; equal | `0` on the coarse mesh and at `Omega_1`, `Omega_2` fine; `4.03e-12` (`k = 2`), `3.64e-13` (`k = 3`) at `Omega_3` fine; counts and directions equal | yes |
| AG | `<= 1e-8` | `1.61e-12` | yes |
| GN | node in `1 ..= n_c - 1`; `<= 1e-12` | node 1 (coarse), node 2 (fine); `0`, `0` | yes |
| RX | `<= 1e-10` | `4.01e-15` coarse (gauge 1), `1.87e-14` fine (gauge 2) | yes |
| OR | `<= 1e-13` | `1.06e-17` (`r_1`), `2.56e-17` (`r_2`) | yes |
| RM (i) | `<= 1e-12` | largest `3.17e-17` | yes |
| RM (ii) | `<= 1e-14`; `>= 0.1` | `0`, `8.33e-17`; `0.2157 .. 0.3242` | yes |
| NI | `<= 1e-10` | `3.34e-15` | yes |
| NC0b | `SingularStiffness` | `SingularStiffness` | yes |
| NC2 | each refused, key `free_sector_prestress` | (a), (b), (c) refused with that key | yes |
| NC3 | bit-identical | bit-identical | yes |
| DF | `false` | `false` | yes |
| NC0 | passes | passes (`SingularStiffness`) | yes |
| NS1 | bit-identical | bit-identical on S20, S8, SH4, SH3 and the two clamped twins | yes |
| NS3 (a) | both `Ok` | both `Ok` on the clamped twins and the sprung S20 (its `unit_prestress` bit-identical) | yes |
| B1 | passes | `baseline_hashes` 3 passed, 1 ignored (its own); the file unchanged | yes |
| B2 | passes | `sa_free_sector_prestress_f680` 5 passed; `sa_free_sector_prestress_solids_shells_f683` 3 passed, 2 ignored (ADR 0611's records); `sa_ring_whirl_beams_f679` 4 passed; `sa_rotating_cyclic_beams_f675` 4 passed, 1 ignored (its record); `rcfd-fem --lib` 17 passed, 1 ignored (its known miss) | yes |
| B3 | the patch file only | `git diff a6577eba --stat -- crates`: `crates/rcfd-fem/tests/sa_free_sector_prestress_f680.mutation.patch`, 15 lines | yes |

`python scripts/fmt_check.py rcfd-fem`: 386 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: exit 0. All 111 committed `*.mutation.patch` files apply to the branch head (`git apply
--check`), the new one included.

**Mutations** (one `git archive` copy of dfa82259 with a git repository made in it, `mutate.py` and `run_mutations.sh` in
the scratch folder, target `target/mutation` in the copy; `git diff --stat` showed the one changed file before each run;
one compile of `rcfd-fem` in each log `mut_*.log`, no mutant failed to compile; the unmutated copy passed first, every
test of the three files; each run once; the copy restored afterwards and its `target/mutation` deleted):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| M1 axial gauge dropped | one of FP1, WH, RX | FP1 and RX: T1 (line 244) and T2 (line 360) stopped at the `unwrap` of the refused opt-in solve (`SingularStiffness`); also F-683's FS test | yes |
| M2 tangential gauge dropped | as M1 | as M1 | yes |
| M3 radial in place of tangential | as M1 | as M1 | yes |
| M4 `t_g` from `a x x_g` | none (equivalent) | not caught, as registered: FP1 `2.72e-15`, WH `1.74e-12`, RX `9.30e-14`, every row met | yes |
| M5 third, radial gauge (committed) | one of FP1, FP2, WH, RX | FP1 (`0.944`, `0.940`), FP2 (`0.941`, `0.940`), WH (`0.259`, counts and directions), AG (`0.259`), RX (`1.89`, `3.71`); F-683's FS, RX, WS; the patch's own command failed (exit 101) | yes |
| M6 default `true` | DF and NC0 | DF (T5 and T6) and NC0 (`SingularStiffness false`); also F-683's NC0s | yes |
| M7 refusals removed | NC2 | NC2 (a), (b), (c); also F-683's NS3 (d) | yes |
| M8 branch never taken | FP1 | FP1: T1 stopped at line 244 (`SingularStiffness`); NC2 (the refusals are in the function the branch calls); F-683's FS and NS3 (d) | yes |
| M9 branch without stress stiffening | NS1 or NS3 (a) of T6 | NS1 on S20, S8, SH4, SH3; NS3 (a) on the two clamped twins (refused `free_sector_prestress`) and the sprung S20; `sa_free_sector_prestress_f680` still 5 of 5 under M9 (NC3 does not see it, as ADR 0606 found; recorded, not counted) | yes |

**Deviations.** None. No check was run more than once; no limit, test or golden was changed.

What was not run: nothing registered was left out. `cargo test -p rcfd-cli --release --test docs_site`, `python
scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are run after this addendum is
committed, and their results are in the report to the lead.

Size (actual): done; 0; 1; 0; 140000

**Decision by the registered rule: done.** Every row of the check table holds in its single registered run with no
amendment; the defaults are bit-identical (NC0, NC0b, NC3, DF, NS1, NS3 (a), B1 to B3); M1 to M3 and M5 to M9 are caught as
the mutation table requires, M9 by F-683's NS1 and NS3 (a), registered from the start; M4 changes no row beyond its limit.

### Open questions for the maintainer

None. Nothing came up in the runs.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0899, 2026-11-30, done: ADR 0606's checks run again on main as registered, with no amendment and no change of library or test, and F-683's NS1 and NS3 (a) registered from the start as the catcher of the branch taken without stress stiffening; on the free Beam2 ring of ADR 0602 the opt-in pre-stress equals the constrained-copy route within 8.98e-15 (limit 1e-10), the whirl frequencies are unchanged within 4.03e-12 (limit 1e-10), the interior residual is 1.87e-14 of the load, the defaults are bit-identical and baseline_hashes pass; nine of nine mutations as registered (M4 equivalent, M9 caught by NS1), M5 committed as a patch.
