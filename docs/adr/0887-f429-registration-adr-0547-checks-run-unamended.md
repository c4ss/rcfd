# ADR 0887: F-429 registration: ADR 0547's checks of the fracture parameters by the domain integral, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-429 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the estimates below are the measured numbers of ADR 0547's Addendum 1 and of ADR 0605's Addendum 1, not
measured again. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f429-fracture-domain-integral-unamended.md` ([the brief](briefs/f429-fracture-domain-integral-unamended.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f429-fracture-domain-integral-unamended`, at the brief's commit 4a77d6a9. Scratch folder
`E:/projects/cfd/w49i-work/f429-fracture-domain-integral-unamended-scratch`. This is a further registration of roadmap
item F-429; its parent is [ADR 0547](0547-f429-registration-fracture-parameters-domain-integral-stress-intensity-and-growth-life.md),
whose checks it runs again.

## The item and the lead's decision

The acceptance of F-429 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. Centre crack of half-length a in a plate of half-width W = 10 a under tension, plane strain (one layer, held in z), Hex20: K_I from J within 2 percent of sigma sqrt(pi a) sqrt(sec(pi a/(2 W))), the values of rings 2 to 4 within 1 percent of each other, and J equal to the change of potential energy between two models with half-lengths a +/- 0.02 a within 2 percent. K_I from the opening displacement within 5 percent. Penny-shaped crack of radius a in a cylinder of radius 10 a under tension (heavy record): K_I = 2 sigma sqrt(a/pi) within 3 percent, uniform along the front within 2 percent. Under pure shear loading of the centre crack the mode-I factor from the opening is zero within 1e-8 of the tension value. Growth: the cycles from a0 to a1 by the Paris law with K = d sigma sqrt(pi a) equal the closed-form integral for m = 3 and the logarithm for m = 2 within 1e-6. A front that is not straight within the registered tolerance and a ring that reaches the boundary are refused.

Its gap: "Mutation M12 (inner rings left out of the integral) was caught by no registered check (11 of 12 caught). The
note says a later check (EU2, ADR 0605) catches it on the circular path and recommends status done."

The lead's decision of 2026-11-29 (in the brief): ADR 0547's checks are run again on main, with EU2 of
[ADR 0605](0605-f632-registration-domain-integral-on-an-elliptical-front-and-mode-separation.md) registered from the start
as M12's catcher and no amendment, as ADRs [0855](0855-f683-registration-adr-0611-checks-run-unamended.md),
[0856](0856-f633-registration-adr-0567-checks-run-unamended.md) and
[0874](0874-f528-registration-adr-0543-checks-run-unamended.md) did for F-683, F-633 and F-528, on the maintainer's
standing instruction of 2026-11-26 (go with the recommended option always). ADR 0547's clauses are kept: **c0** every limit
registered; **c1** centre crack, K_I from J within 2 % of the secant form; **c2** rings 2 to 4 within 1 % of each other;
**c3** J against the potential-energy difference of `a +/- 0.02 a` within 2 %; **c4** K_I from the opening within 5 %;
**c5** penny crack K_I within 3 % of `2 sigma sqrt(a/pi)`; **c6** uniform along its front within 2 %; **c7** pure shear,
the opening K_I zero within `1e-8` of the tension value; **c8** Paris cycles for `m = 3` and `m = 2` within `1e-6`; **c9** a
front not straight within the registered tolerance refused; **c10** a ring reaching the boundary refused. Scope ADR 0547
names as not covered is not this work's.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0547 in full (the acceptance and clauses c0 to c10,
D1 to D9, arithmetic 1 to 9, the checks P1 to F1, the mutations M1 to M12, the decision rule, the limits, Addendum 1 with
the diagnosis of M12); [ADR 0883](0883-f412-registration-adr-0448-checks-run-unamended.md) for the form; ADR 0605 at D2
(the uniform-expansion check EU and its derivation: the correct integral is zero for any front and ring, and under M12 it is
`-p kappa A_in`, about `0.5 |p| h0` on the coarse penny at ring 2), its check table (EU2, limit `1e-8`), its mutation M1
(the same change as M12 here, expected caught by EU1 and EU2) and its Addendum 1 (EU2 measured `3.3e-15`, `2.2e-14`,
`9.1e-15` at rings 1 to 3; M1 caught by EU2 at `0.50` and `2.0`); the test file on main
`crates/rcfd-fem/tests/sa_fracture.rs` (598 lines) in full; `crates/rcfd-fem/tests/sa_fracture_modes.rs` lines 1 to 60
and 200 to 366 (the helper `uniform_expansion`, line 227, and the test `eu2_r5_coarse_penny`, line 338); the live X1 test
of `crates/rcfd-fem/tests/sa_scaffold.rs` (line 3710, the row `fracture` expecting `landed` at line 3734);
`crates/rcfd-fem/src/fracture.rs` at the mutation sites (the straightness test, lines 257 to 272; `rings`, lines 805 to
848; `check_boundary`, line 863; `j_integral`, lines 990 to 1145 (the call of `check_boundary` at line 1009); `plane_strain_k`, lines 1150 to 1162; `opening_k`, lines
1560 to 1581; `paris_cycles`, lines 1641 to 1695); the heads of `sa_fracture_closed.rs` and `sa_fracture_curved.rs` (later
items on the same module, not F-429's checks); `verify_patch` of `scripts/push_main.py`; the list of committed
`*.mutation.patch` files (100; none beside a `sa_fracture*.rs`); the [tolerance table](../process/tolerances.md); the
roadmap entry of F-429 (by a script). `rcfd-api`, `rcfd-cli` and `rcfd-mcp` do not call `rcfd_fem::fracture` (grep at
4a77d6a9).

No arithmetic was done for this registration beyond the margins of the check table (limit over the measured number of
ADR 0547, or of ADR 0605 for EU2).

## Design

No design of its own. The design is ADR 0547 D1 to D9, with the extensions of later items (ADR 0605 and after) that keep
the straight and circular paths; the code is the library on main and the test files on main, none changed. No new test is
written: every clause of the acceptance has a test on main (the table gives the assertion of each). The one change against
ADR 0547 is the catcher of M12: EU2 of ADR 0605 (`eu2_r5_coarse_penny` of `sa_fracture_modes.rs`), which prescribes the
isotropic expansion `u = 1e-3 x` on the coarse penny mesh of ADR 0547 PF and asks `max_j |J_j|/(|p| h0) <= 1e-8` at rings
1, 2 and 3. It is registered here from the start as a row of this registration, beside ADR 0547's rows. The same test
carries ADR 0605's refusal R5 of `interaction_integral` on a circular front; it is run with it and its outcome recorded,
but it is not a row of F-429.

The reference values are those of the F-429 section of the reference-data page and of the test file, used unchanged; this
registration adds none.

### The models (named before the run)

As the test files build them: the plate `P` = `centre_crack_plate(&PlateCrack::new(a, 10 a, 20 a, 0.05 a, a/40, 1.4, 4))`
(`sa_fracture.rs` line 72; `a = 0.01`, `E = 2e11`, `nu = 0.3`; `u_z = 0` on `all`, `u_x = u_y = 0` on `right_pin`, `u_y = 0`
on `left_pin`; `StaticSolver::Direct` with `refinement(2)`), tension `sigma = 1e8` on `top` and `bottom`, shear `tau = 1e8`
on the four sides (line 81); the coarse penny of PF (line 463; `h0 = a/8`, uniform zone 2, `n_theta = 4`, `s = 0.25 a`,
`n_t = 1`, `r_t = 0.5 a`, growths 1.5 and 1.6, `StaticSolver::Direct`); the heavy penny of PH (line 537; `h0 = a/32`, uniform
zone 4, `n_theta = 12`, `n_t = 2`, growths 1.25 and 1.4, `StaticSolver::SupernodalDirect`, about 96 000 unknowns); the EU2
penny (`sa_fracture_modes.rs` line 340, the same parameters as PF) with the expansion prescribed and no solve.

## Checks

The registered run is made once, in the worktree, with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, at the commit that adds the mutation patch (no library or test change before it):

1. `cargo test -p rcfd-fem --release --test sa_fracture -- --test-threads=1 --nocapture` (the fast rows; the ignored PH is
   not run by it)
2. `cargo test -p rcfd-fem --release --test sa_fracture -- --ignored --exact ph1_to_ph3_penny_heavy --nocapture`, alone
   on the run (the heavy record, run once)
3. `cargo test -p rcfd-fem --release --test sa_fracture_modes -- --exact eu2_r5_coarse_penny --nocapture`
4. `cargo test -p rcfd-fem --release --test sa_scaffold -- --exact x1_modules_and_pending_after_f415_f420_f422_f416_f417_f432_f423_f424_f410_f411_f428_f427_f425_f429 --nocapture`
5. `cargo test -p rcfd-fem --release --lib` and `cargo test -p rcfd-api --release --test baseline_hashes` (B1, B2).

Every limit is ADR 0547's, unchanged, except EU2's, which is ADR 0605's, unchanged. Estimates are ADR 0547's measured
numbers (Addendum 1) and, for EU2, ADR 0605's (largest over the rings); margin is limit over estimate. Lines are those of
the call that records the row in `sa_fracture.rs` unless another file is named. Each row prints its number and `met` or
`MISSED` before the test's one assertion (`Checks::finish`), so a miss of one row does not hide the others of its test; a
non-finite number fails its row (F1).

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1 | c1 | `P` tension: `plane_strain_k` of the J of rings 2, 3, 4 at both stations against `sigma sqrt(pi a) sqrt(sec(pi a/(2 W)))`, the largest error (`p1_p2_p4_p6_n1_n2_r2_tension`, line 193) | `<= 0.02` | the acceptance of F-429 | `2.12e-3` | 9.4 | code verification |
| P2 | c2 | `P` tension: per station `(max - min)/min` of the J of rings 2, 3, 4, the larger (line 207) | `<= 0.01` | the acceptance of F-429 | `1.20e-3` | 8.3 | code verification |
| P3 | c3 | `J_E` of the work difference of the `0.98 a` and `1.02 a` plates against the station mean of the ring-3 J of `P` (`p3_energy_difference`, line 265) | `<= 0.02` | the acceptance of F-429 | `7.45e-5` | 270 | code verification |
| P4 | c4 | `P` tension: `opening_k` over `[0.1 a, 0.4 a]` against the secant form (line 211) | `<= 0.05` | the acceptance of F-429 | `1.20e-2` | 4.2 | code verification |
| P5 | c7 | `P` shear: `abs(K_0)` of `opening_k` over the tension `K_0` (`p5_shear_opening`, line 284) | `<= 1e-8` | the acceptance of F-429 | `1.25e-13` | 8.0e4 | code verification |
| P6 | D3 | `P` tension: the two stations' ring-3 J, `abs(J_0 - J_1)/J_0` (line 218) | `<= 1e-10` | ADR 0547 P6; tolerance table, "Same discrete problem by two routes" | `2.8e-14` | 3.6e3 | code verification |
| PH1 | c5 | heavy penny (`ph1_to_ph3_penny_heavy`, ignored heavy record, run once alone): ring-3 K at every station against `2 sigma sqrt(a/pi)`, the largest error (line 586) | `<= 0.03` | the acceptance of F-429 | `2.24e-3` | 13 | code verification |
| PH2 | c6 | same: `(max - min)/mean` of the ring-3 K over the 13 stations (line 591) | `<= 0.02` | the acceptance of F-429 | `2.7e-7` | 7.4e4 | code verification |
| PH3 | record | same: rings 2 and 4 largest errors printed, each finite (lines 592 to 596) | printed; finite | ADR 0547 PH3 | `2.76e-3`, `2.22e-3` | | code verification |
| PF | D3 circular | coarse penny, ring-2 K at every station against `2 sigma sqrt(a/pi)`, the largest error (`pf_r4_coarse_penny`, line 505) | `<= 0.10` | ADR 0547 PF | `1.27e-2` | 7.9 | code verification |
| G1 | c8 | `paris_cycles`, `m = 3`, against `2 (a0^-1/2 - a1^-1/2)/k` (`g1_to_g3_paris`, line 428) | `<= 1e-6` | the acceptance of F-429 | `4.4e-16` | 2.3e9 | code verification |
| G2 | c8 | same, `m = 2`, against `ln(a1/a0)/k` (line 432) | `<= 1e-6` | the acceptance of F-429 | `2.2e-16` | 4.5e9 | code verification |
| G3 | D7 | `m = 3` with the factor `(1 + a/a1)` against the partial-fraction closed form (line 443) | `<= 1e-6` | ADR 0547 G3; tolerance table, "Agreement with a closed form" | `6.7e-16` | 1.5e9 | code verification |
| R1a | c9 | `P` with the middle front node moved by `1e-4 t`: refused, key `"crack front"`, "not straight" (`r1_front_not_straight`, line 325) | refused | the acceptance of F-429; ADR 0547 D1 (`FRONT_TOLERANCE = 1e-6`) | refused | 1 | code verification |
| R1b | c9 control | same moved by `1e-8 t`: accepted, J finite (line 332) | accepted | ADR 0547 R1b | accepted | 1 | code verification |
| R2a | c10 | `P` tension: ring `columns_to_edge + 1` refused, key `"ring"`, "reaches the boundary" (line 242) | refused | the acceptance of F-429 | refused | 1 | code verification |
| R2b | c10 control | ring `columns_to_edge` accepted, J finite (line 245) | accepted | ADR 0547 R2b | accepted | 1 | code verification |
| R3 | D1, D2, D6, D7 | the 13 refusals of `r3_refusals` (ring 0; a front of 2 nodes; a node twice; advance not normal; opening interval with fewer than 2 points; `r_min >= r_max`; Paris `a1 <= a0`, `C <= 0`, `m <= 0`, `Delta K = 0`; a negative J; gravity), each with its key (lines 384 to 413) | refused (each) | ADR 0547 R3 | refused | 1 | code verification |
| R4a | c9 | the coarse penny front given as straight: refused, "not straight" (line 518) | refused | ADR 0547 R4a | refused | 1 | code verification |
| R4b | c9 control | the penny centre moved by `1e-4 a` refused, "circle" (line 521); by `1e-8 a` accepted (line 525) | as stated | ADR 0547 R4b | as stated | 1 | code verification |
| N1 | control | `P` tension, ring 3: the J with `advance = (-1, 0, 0)` equals `-J` (line 230) | `<= 1e-12` | ADR 0547 N1; tolerance table, "Same discrete problem by two routes" | 0 | unbounded | code verification |
| N2 | control | ring-1 J against ring-3 J printed (line 232) | printed, no limit | ADR 0547 N2 | 7.2 % | | code verification |
| EU2 | M12 catcher | coarse penny, `u = 1e-3 x` prescribed: `max_j abs(J_j)/(abs(p) h0)` at rings 1, 2, 3 (`sa_fracture_modes.rs`, `eu2_r5_coarse_penny` line 354, recorded by `uniform_expansion` line 245) | `<= 1e-8` | ADR 0605 EU2 (D2: the correct integral is exactly zero) | `2.2e-14` | 4.5e5 | code verification |
| X1 | D9 | the live X1 of `sa_scaffold.rs` (line 3710) passes, the row `fracture` `landed` (line 3734) | passes | ADR 0547 D9 | passes | 1 | code verification |
| F1 | brief | every aggregated value of the rows above finite (`Checks::at_most`, line 29) | finite | ADR 0547 F1 | finite | 1 | code verification |
| B1 | defaults | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B2 | defaults | `cargo test -p rcfd-fem --release --lib` | pass | rule 7 | pass | 1 | unchanged default output |
| B3 | defaults | `git diff 4a77d6a9 --stat -- crates` lists only the committed patch `crates/rcfd-fem/tests/sa_fracture_modes.mutation.patch` | as stated | rule 3 | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. ADR 0547 had no digest record of its
own (D9: the module is called only by its tests, so no case result or golden can change); B1 to B3 are the defaults' bits.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and
`python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls: R1b, R2b, R4b (the refusals refuse no more than they should), N1 (q enters linearly with its sign), N2 (rings
differ near the tip, so P2 is not vacuous), EU2 at ring 1 (no inner rings, so M12 cannot move it; ADR 0605's control).

The mutations are ADR 0547's twelve, written now against the source on main (line numbers of 4a77d6a9). The catchers are
the registered rows that must fail; where ADR 0547's Addendum 1 found a named row blind to a mutation (P1 for M2, PF for
M4, PF for M12), that row is not named, and the row that caught it there, or EU2 for M12, is.

| Id | Mutation (site in `fracture.rs`) | Must be caught by (at least one) |
|---|---|---|
| M1 | the term `- W q_k,k` dropped: line 1099 `p[j][k] = v - if j == k { w } else { 0.0 };` -> `p[j][k] = v;` | P1, P3 |
| M2 | the gradient transposed: line 1097 `sigma[i][j] * du[i][k]` -> `sigma[i][j] * du[k][i]` | P3 |
| M3 | the half-symmetric factor 2 dropped: line 1131 `{ 2.0 }` -> `{ 1.0 }` | PF |
| M4 | plane stress: line 1160 `(j * e / (1.0 - nu * nu)).sqrt()` -> `(j * e).sqrt()` | P1 |
| M5 | `K_app` with `sqrt(pi/r)`: line 1579 `(2.0 * PI / r).sqrt()` -> `(PI / r).sqrt()` | P4 |
| M6 | the opening from the `x` component: lines 1573 and 1575 `geometry.n` -> `[1.0, 0.0, 0.0]` | P4 |
| M7 | the normalisation by the front length: line 1141 `factor * g_bar[j] / weight` -> `factor * g_bar[j] / (geometry.stations[n_st - 1] - geometry.stations[0])` | P1, P3, P6 |
| M8 | `rho` from `S_k`: line 835 `if level < ring {` -> `if level <= ring {` | R2b |
| M9 | the boundary test disabled: line 1009 `check_boundary(mesh, &geometry, &rho, ring)?;` removed | R2a |
| M10 | the straightness test disabled: line 262 `if off > FRONT_TOLERANCE * l {` -> `if false && off > FRONT_TOLERANCE * l {` | R1a, R4a |
| M11 | the substitution's Jacobian `a ln(a1/a0)` replaced by `a`: line 1666 `a * ln / (c * dk.powf(m))` -> `a / (c * dk.powf(m))` | G1, G2, G3 |
| M12 (committed, rule 16) | the inner rings left out: line 834 `elements.extend_from_slice(&new);` -> `if level == ring { elements.extend_from_slice(&new); }` | EU2 |

M12 is committed as `crates/rcfd-fem/tests/sa_fracture_modes.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_fracture_modes eu2_r5_coarse_penny`.
It is the mutation ADR 0547's checks did not see; committing it keeps the push script watching that EU2 still sees it.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder; before each run the script checks with `git diff --stat` in the copy (a `git init` of the
copy, its pristine tree committed) that exactly `fracture.rs` changed, and restores it after. All are built in the copy's
`target/mutation`, separate from the worktree's target, so no mutant binary meets an unpatched run. For each mutant the fast
tests of `sa_fracture.rs` and `eu2_r5_coarse_penny` of `sa_fracture_modes.rs` are run (the heavy PH not), each once with
`--no-fail-fast -- --test-threads=1 --nocapture`, and the rows that print `MISSED` are recorded. A mutant that does not
compile is not a run and is reported as such. M12 is applied in the copy by `git apply` of the committed patch, and its
first line's command is run there as well. Separately, every committed `crates/*/tests/*.mutation.patch` is checked to
still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 1; 0; 150000

(Expected done: the library and `sa_fracture.rs` are those of ADR 0547's run, which met every row, and EU2 met at
`2.2e-14` in ADR 0605 and caught the same mutation there. No further registration. One heavy run: PH, about 96 000
unknowns with the supernodal factor, about 36 s of solve in ADR 0547. No question for the maintainer expected. Bytes to
read: the brief's 59443 plus ADR 0605's 42863, the test files and the source sites.)

## Decision rule

- **done** for F-429: every clause (c1 to c10: the rows P1 to P5, PH1, PH2, G1, G2, R1a, R2a, R4a) and every other row
  (P6, PH3, PF, G3, R1b, R2b, R3, R4b, N1, EU2, X1, F1) holds in its registered run, with no amendment of this
  registration; the defaults are bit-identical (B1 to B3); and each of M1 to M12 is caught by at least one of the rows it
  must be caught by.
- **partial**: otherwise: a row or control missed (recorded as a miss with its number and cause; by rule 2 it would be held
  as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met only
  after an amendment, a row not run (the heavy PH included), or a mutation not caught by a row it must be caught by.
- **todo**: the test files could not be run.

## What is not covered

- What ADR 0547 lists under "Limits (not covered)": a linear elastic, isotropic, homogeneous domain without body force,
  thermal strain or crack-face traction; no mode separation (since ADR 0605, F-632's); straight and circular fronts (the
  ellipse since ADR 0605); no singular elements; the Paris law without threshold or closure; no case-file key.
- The checks of later items on the same module (`sa_fracture_modes.rs` other than EU2 and the R5 row it carries,
  `sa_fracture_closed.rs`, `sa_fracture_curved.rs`) are theirs and are not run here.

## Addendum 1: results (2026-11-30)

Commits: the registration d4839420 (alone); the committed mutation M12, 55b1677c (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered run, made once, at 55b1677c
(logs `f429-fracture-domain-integral-unamended-scratch/run1.log` and, for PH alone after it, `heavy.log`): `sa_fracture` 7
passed, 1 ignored (PH, run by step 2); PH 1 passed (32 089 nodes, 7128 Hex20, 96 267 unknowns, supernodal solve 30.1 s);
`eu2_r5_coarse_penny` 1 passed; the live X1 of `sa_scaffold` 1 passed; `rcfd-fem --lib` 17 passed, 1 ignored (its own);
`baseline_hashes` 3 passed, 1 ignored (its own). Every number below is the one that run printed; each equals ADR 0547's
Addendum 1 (and, for EU2, ADR 0605's) to its printed digits, except PH's solve time.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| P1 | `<= 0.02` | `2.1249e-3` | yes |
| P2 | `<= 0.01` | `1.2016e-3` | yes |
| P3 | `<= 0.02` | `7.4479e-5` (`J_E` 1442.875, ring-3 J 1442.768 J/m^2) | yes |
| P4 | `<= 0.05` | `1.2019e-2` (`K_0` 1.7620e7, 9 points) | yes |
| P5 | `<= 1e-8` | `1.2547e-13` | yes |
| P6 | `<= 1e-10` | `2.7737e-14` | yes |
| PH1 | `<= 0.03` | `2.2353e-3` | yes |
| PH2 | `<= 0.02` | `2.7142e-7` | yes |
| PH3 | printed; finite | ring 2 `2.7645e-3`, ring 4 `2.2161e-3`, both finite | yes |
| PF | `<= 0.10` | `1.2718e-2` | yes |
| G1 | `<= 1e-6` | `4.4409e-16` | yes |
| G2 | `<= 1e-6` | `2.2204e-16` | yes |
| G3 | `<= 1e-6` | `6.6613e-16` | yes |
| R1a | refused | refused, `crack front`, "not straight" (`5.0e-8` from the line) | yes |
| R1b | accepted | accepted, 2 finite values | yes |
| R2a | refused | ring 19 refused, `ring`, "reaches the boundary" (node 243 on `x = W`) | yes |
| R2b | accepted | ring 18 accepted, J 1442.98 at both stations | yes |
| R3 | refused (each) | all 13 refused, each with its key | yes |
| R4a | refused | refused, "not straight" | yes |
| R4b | as stated | `1e-4 a` refused ("off the circle"); `1e-8 a` accepted (5 values) | yes |
| N1 | `<= 1e-12` | 0 | yes |
| N2 | printed | ring 1 `7.1986e-2` below ring 3 | (record) |
| EU2 | `<= 1e-8` | rings 1, 2, 3: `3.2993e-15`, `2.1602e-14`, `9.0964e-15` | yes |
| X1 | passes | passes | yes |
| F1 | finite | every aggregated value finite | yes |
| B1 | pass | 3 passed, 1 ignored (its own) | yes |
| B2 | pass | 17 passed, 1 ignored (its own) | yes |
| B3 | as stated | `git diff 4a77d6a9 --stat -- crates`: the patch file only (16 lines) | yes |

The row R5 of ADR 0605 that `eu2_r5_coarse_penny` carries: the interaction integral of a circular front refused (as
there). `python scripts/fmt_check.py rcfd-fem`: 386 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: clean. All 101 committed `crates/*/tests/*.mutation.patch` files apply to 55b1677c (`git
apply --check`).

**Mutations** (one `git archive` copy of 55b1677c, `mutate.py`, target `target/mutation` in the copy; before each run
`git diff --stat` in the copy showed `fracture.rs` alone changed; every mutant compiled, `Compiling rcfd-fem` in each log;
`mut_M*.log` in the scratch folder; each run once with `--no-fail-fast`):

| Id | Must be caught by | Caught by (rows that printed `MISSED`, value) | As registered |
| --- | --- | --- | --- |
| M1 `- W q_k,k` dropped | P1, P3 | P1 (`7.66e-2`), P2, P3 (`0.160`) | yes |
| M2 gradient transposed | P3 | P3 (`3.10`) | yes |
| M3 half-symmetric factor dropped | PF | PF (`0.302`) | yes |
| M4 plane stress | P1 | P1 (`4.81e-2`) | yes |
| M5 `sqrt(pi/r)` | P4 | P4 (`0.301`) | yes |
| M6 opening from `x` | P4 | P4 (`1.00`), P5 | yes |
| M7 normalisation by the front length | P1, P3, P6 | P1 (`0.294`), P3, PF | yes |
| M8 `rho` from `S_k` | R2b | R2b, P1, P2, P3, P6, EU2 (rings 1 to 3) | yes |
| M9 boundary test disabled | R2a | R2a | yes |
| M10 straightness test disabled | R1a, R4a | R1a, R4a | yes |
| M11 substitution Jacobian dropped | G1, G2, G3 | G1, G2, G3 (`0.566` each) | yes |
| M12 inner rings left out | EU2 | EU2 rings 2 and 3 (`0.500`, `2.00`; ring 1 unchanged, the control); `sa_fracture` all passed, as in ADR 0547; the committed patch's own command failed (exit 101) | yes |

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. `cargo test -p rcfd-cli
--release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are
run after this addendum is committed, and their results are in the report to the lead (an ADR is not edited after its
commit).

What was not run: the checks of later items on `fracture.rs` other than EU2 and the R5 row it carries, as registered.

Size (actual): done; 0; 1; 0; 160000

**Decision by the registered rule: done.** Every clause c1 to c10 (P1 to P5, PH1, PH2, G1, G2, R1a, R2a, R4a) and every
other row (P6, PH3, PF, G3, R1b, R2b, R3, R4b, N1, EU2, X1, F1) holds in the one registered run, with no amendment of this
registration; the defaults are bit-identical (B1 to B3); each of M1 to M12 is caught by a row it had to be caught by, M12
by EU2 as registered from the start.

### Open questions for the maintainer

None. No question of scope came up: mode separation and the elliptical front are F-632's (ADR 0605), and the other limits
of ADR 0547 stay out of scope as the brief says.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0887, 2026-11-30, done: ADR 0547's checks run again on main as registered, with EU2 of ADR 0605 registered from the start as the catcher of M12 (inner rings left out), no amendment and no change of library or test; centre crack W = 10 a: K from J of rings 2-4 within 2.12e-3 of the secant form (limit 2e-2), rings within 1.20e-3, J against the energy difference within 7.45e-5, K from the opening within 1.20e-2 (limit 5e-2), shear opening factor 1.25e-13 (limit 1e-8); penny heavy record (96 267 unknowns) K within 2.24e-3 (limit 3e-2), uniform within 2.7e-7; Paris within 6.7e-16; bent front and ring at the boundary refused; defaults bit-identical (baseline_hashes pass); twelve of twelve mutations caught (M12 by EU2 at 0.50 and 2.0, committed as a patch).
