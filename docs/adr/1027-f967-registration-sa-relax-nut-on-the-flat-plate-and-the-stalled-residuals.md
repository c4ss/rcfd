# ADR 1027: F-967 registration: steady Spalart-Allmaras with relax_nut = 1.0 on the flat plate, and the stalled residuals at 13 and 16 degrees

Status: **REGISTERED 2026-12-05, written before any code of F-967 and before any run of its checks.**
Before this text no check of this work ran. What was done: reading (below); a release build of `rcfd-cli` from the
unchanged base and the mesh M1w-far500 built with it by ADR 0167's driver (its sha256 was printed by the driver and equals
ADR 0167's P2: disclosed, so P2 is not a fresh check here); the new test file written and compiled, not run; each planned
mutation applied to a scratch copy and compiled (`cargo check`), not run. Results go in addenda at the end; nothing above
them is changed after a run.

It answers the brief `docs/adr/briefs/f967-sa-relax-nut-second-case.md` and follows `docs/process/agent-rules.md`,
version 6. Branch `f967-sa-relax-nut-second-case` from main e24e19c296c7cad6cfd11161584b844b92f18527, scratch
`E:/projects/cfd/w49i-work/f967-sa-relax-nut-second-case-scratch`. Model: Claude Opus 5.5. Parents:
[ADR 0772](0772-f887-registration-naca0012-lift-curve-without-eddy-viscosity-relaxation.md) (the setting, its twelve
angles and the maintainer's answer of 2026-11-25 that made this item),
[ADR 0760](0760-f868-registration-naca0012-lift-curve-against-ladson.md) (the default runs at 13 and 16 degrees),
[ADR 0014](0014-sa-and-turbulence-interface.md) (the flat plate and its checks S1 to S6),
[ADR 0159](0159-job48y-naca0012-angle-of-attack-sweep-through-stall.md) (the mesh M2w named in the acceptance) and
[ADR 0167](0167-job49d-naca0012-aoa-sweep-with-the-sa-drag-fixes-at-500-chords.md) (the mesh M1w-far500).

## What is asked

The acceptance of F-967 (`docs/roadmap.json`, read by a script): "Every limit not stated here is registered in the ADR
before the run. The default of the steady Spalart-Allmaras route is unchanged. The aerofoil example cases and the topic
page of the turbulence models name relax_nut = 1.0 as the setting of ADR 0772 with what it measured. With relax_nut =
1.0, a second steady SA validation case of the repository (ADR 0159's mesh M2w, or another named in the registration) is
run with its registered checks, each met or missed against its existing limit; and the residuals that stall at 13 and 16
degrees in ADR 0772 are diagnosed by a registered control that shows where and why the residual targets are not reached."

## What was read

- `AGENTS.md`, `docs/process/agent-rules.md` (version 6) and the brief, whole; the entry F-967 of `docs/roadmap.json` by a
  script.
- ADR 0772 whole; ADR 0159 whole; in ADR 0014 the lines a search for the flat plate gave (its checks S1 to S6, lines 86 to
  99, and its results, lines 161 to 174); **ADR 0014, 0760 and 0167 not read whole**. ADR 0760's and ADR 0772's records
  `docs/investigations/f868-naca0012-lift-curve/results.json` and `docs/investigations/f887-naca0012-lift-curve-relax-nut/
  results.json` by a script (values below), and their case files RN-a13 and SA-a13 (they differ in the head comment, the
  title and the one line `relax_nut = 1.0`).
- `crates/rcfd-turb/src/sa.rs` lines 720 to 740 and 860 to 975 (the update and its measure `change`);
  `crates/rcfd-turb/src/model.rs` lines 680 to 800 (no run-time setter of `relax_nut`); `crates/rcfd-api/src/sim.rs`: the
  steady stop (lines 4005 to 4030 and 4630 to 4660), `reconfigure_turbulence` (3575 to 3615), `field` (4741 to 4790), the
  monitor `res_nut` (4588) and `status_json` (`nut_change`, 5324); the schema defaults of `solver.tolerance_u` and
  `tolerance_p` (1e-6).
- `crates/rcfd-turb/tests/flat_plate_sa.rs` whole; `crates/rcfd-api/tests/naca0012_lift_curve_relax_nut_f887.rs` (its
  helpers and fast tests); `crates/rcfd-mcp/tests/example_projects_w48h.rs` (what pins the example trees: lines 27 to 45,
  120 to 200, and the names of S7, S8 and T1); `crates/rcfd-api/tests/case_schema_page.rs` lines 1 to 30; the `turbulence`
  section of `docs/case-schema.md` (lines 73 to 200); `example-projects/wind-tunnel/notes/naca0012.md` lines 1 to 80 and
  one example case; [tolerances.md](../process/tolerances.md) rows of its table.
- `git diff --stat d6e44b27 e24e19c2` over the solver sources: `rcfd-fv` (`convection.rs`, `diffusion.rs`, `simple.rs`)
  and `rcfd-linalg` changed since ADR 0772's build. The default outputs are held by `baseline_hashes`; whether ADR 0772's
  runs reproduce bit for bit on this build is checked (D13, D16) and not assumed.

## Arithmetic and facts fixed beforehand

1. **What the steady route calls converged** (`sim.rs` line 4015): `res_u < tolerance_u`, `res_p < tolerance_p` and,
   with a turbulence model, `change < tolerance_u`, all 1e-6 by default. `change` is the largest over all cells of
   `abs(nut_new - nut_old) / (nut_old + nu)` (`sa.rs` line 901), with `nut_new = a target + (1 - a) nut_old` and `a` =
   `relax_nut`: a maximum norm over 32 768 cells, unlike the normalised momentum and pressure residuals.
2. **What the records say.** ADR 0760's SA-a13 met the targets at iteration 777 with `res_u` 7.3e-10 and `res_p` 1.7e-10,
   so the binding target there was the eddy viscosity's; its final cl_eff is 1.342885863544769. ADR 0772's RN-a13 ran to
   8000 without meeting them, with cl_eff 1.3428856874240052 at iteration 8000 and a window range of 9.1e-7: 1.8e-7 from
   the default's final value, so the unrelaxed run is not resting at the fixed point. RN-a16: 8000 iterations, window range
   4.5e-6; SA-a16: 2008 iterations, exit 0.
3. **The fixed point does not depend on `a`** (ADR 0772 arithmetic 1), so a run that switches `a` from 1.0 to 0.5 at the
   state of iteration 8000 starts next to the default's fixed point. If the stall is a property of the unrelaxed iteration
   there, the default's relaxation reaches the targets from that state in fewer iterations than it took from the free
   stream (777 and 2008), and a switch from the default's converged state to 1.0 loses them again.
4. **The switch is made through the public route** `Simulation::reconfigure_turbulence` with the case text changed in the
   one value: it builds the model again from the case and seeds it with the current eddy viscosity
   (`initialize_from_nut`), so the eddy-viscosity state (and negative nuTilda, which has `nut = 0`) is re-seeded, while the
   velocity, pressure and flux are kept. The switch is therefore a perturbation of the eddy-viscosity variables only; the
   3000 iterations allowed after it exceed the default's 2008 from the free stream.

## The design

### Clause 1: the default stays

No file under `crates/*/src/` changes; `relax_nut` keeps its default 0.5. Every run of this work sets the value itself.

### Clause 2: where users look

- **The topic page of the turbulence models**: under `docs/` there is no page of that name; the turbulence models are
  documented in the `turbulence` section of [case-schema.md](../case-schema.md), whose `spalart_allmaras` part is the
  topic page of this subject (taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation)). A
  paragraph there names `relax_nut = 1.0` as the setting of ADR 0772 and what it measured. No code block is added (the
  blocks of that page are in a case hash table) and every dotted key in backticks resolves in the schema (its test).
- **The aerofoil example cases**: the four case files `example-projects*/wind-tunnel/cases/naca0012-aoa*.toml` are pinned:
  `example_projects_w48h` (S1) compares each byte for byte with the `case.snapshot` of its committed run, and the case hash
  table `crates/rcfd-api/tests/fixtures/case_hashes_6867e40.txt` holds the text hash of `naca0012-aoa2.toml` and
  `naca0012-aoa4.toml`, so a comment in them is a changed case and a changed hash (rule 2 of the brief). They are not edited; the setting is named on their page,
  `notes/naca0012.md`, in both trees with the same text (T1 compares the two copies; S7 checks the paths a notes page
  names; S8 the size caps, 28.1 MB of 35 MB). The example cases use k-omega SST; the paragraph says the setting belongs to
  steady Spalart-Allmaras runs of this aerofoil.

### Clause 3: the second validation case (named here: ADR 0014's flat plate)

**The case**: ADR 0014's NASA TMR zero-pressure-gradient flat plate, Re 5e6 per metre, as `flat_plate_sa.rs` builds it
(140 cells along, three meshes: y+ 0.5 with `auto`, y+ 30 with `auto`, y+ 0.5 with `resolved`), with the one change
`model.relax_nut = 1.0`, the field the case key `turbulence.relax_nut` sets (`model.rs` line 693). Every other value,
the 8000-iteration cap and the stop rule (after iteration 200, `du < 1e-9` and `change < 1e-6`) are that file's.

**Why this case and not M2w**: the acceptance allows "another named in the registration". The flat plate is a second
case set in the sense of ADR 0772 question 1: another flow (attached, zero pressure gradient, three wall treatments),
with existing limits of kind validation against published TMR values. ADR 0159's M2w is the same aerofoil on a finer
grid, and its only check with M2w is G1, report only, without a limit, so "each met or missed against its existing
limit" could not be judged there beyond ADR 0159's D4 and L1; its runs are also of order 1.5 hours each. M2w is left as a
question (below).

**Checks**: ADR 0014's S1 to S6 with their limits unchanged, each with ADR 0014's convergence condition in front as its
tests have it. A plate that does not meet the stop rule within 8000 iterations misses every row of its mesh, with its
band values recorded. The twin with the default 0.5 on this build is run beside it, report only.

### Clause 4: the diagnosis of the stalled residuals

**Runs** (in process, `Simulation::step`, one thread, the committed case texts read from the repository with two lines
changed: the mesh path to the scratch mesh M1w-far500, and `max_iterations` raised from 8000 to 11000 so that the switch
can run; `min_iterations` stays 8000, the cap enters no equation):

- **R13, R16**: ADR 0772's RN-a13 and RN-a16 (relax_nut = 1.0), 8000 iterations.
- **X13, X16**: from R's state at 8000, the switch to relax_nut = 0.5 (arithmetic 4), at most 3000 iterations, stopping
  when the targets are met.
- **T13, T16**: ADR 0760's SA-a13 and SA-a16 (the default), to their targets (at most 8000).
- **Z13, Z16**: from T's converged state, the switch to relax_nut = 1.0, 3000 iterations unless the targets are met.

**What is measured at every iteration**: `res_u`, `res_p` (the step summary), `res_nut` (the solver's own `nut_change`
in `status_json`), the same measure recomputed by the test from the eddy viscosity before and after the iteration, the
cell where it is largest, and every cell's signed increment of `nut`, kept for the last 1000 iterations (the window).

**What the diagnosis reads from the window** (of R, and of Z):

- *which*: the share of the window in which each target holds;
- *where*: the dominant cell (the cell that holds the largest change in the most iterations of the window), its share,
  its position in the chord frame (the mesh rotated back by alpha about the quarter chord), its wall distance, whether it
  is a wall cell, `nut / nu`, `nuTilda / nu`, a region by this fixed rule: wall cell; else wall distance below 0.02 c
  ("near wall"); else more than 5 c from mid-chord ("far field"); else x > c and abs(y) < 0.5 c ("wake"); else "outer
  flow"; and the count and regions of the cells above the target at the last iteration;
- *how*: the increments of the dominant cell: the share of consecutive pairs of opposite sign (alternation) and the
  median of the ratio of their sizes, classed by this fixed rule: alternation at least 0.9 and median ratio 0.9 to 1.1,
  "period-2 oscillation, not decaying"; alternation at least 0.9 and ratio below 0.9, "decaying"; above 1.1, "growing";
  alternation at most 0.1, "drift of one sign"; otherwise "irregular".

**Why** comes from the switches: X says whether the default's relaxation reaches the targets from the unrelaxed run's
state, Z whether the unrelaxed iteration loses them from the default's converged state. The sentence of the addendum is
written by this reading, fixed now: if Q names `res_nut` alone, L holds, X holds and Z holds, "the targets are not reached
because the unrelaxed update of the eddy viscosity does not contract at the dominant cell (its region and class) below
the 1e-6 maximum-norm target, while the momentum and pressure targets are met; with the default relaxation the same state
meets the targets"; any other combination is written as it comes out, row by row, and does not decide the "why" beyond
what its rows show.

### Fast tests on the same paths

- **FT1**: on a coarse plate (the wall-function mesh with 40 cells along, 60 iterations) with relax_nut = 1.0, after
  every update but the first each cell's `nut` equals `nut_from_nutilde(nuTilda)` capped at 1e5 nu (`sa.rs` lines 891 and 899).
  **NC1**: the same relation fails in at least one cell with 0.5.
- **FT2**: ADR 0772's RN-a13 on the committed coarse example mesh `example-projects/wind-tunnel/meshes/naca0012-ogrid`
  (6144 cells), 40 iterations: the recomputed measure equals `nut_change` at every iteration. **NC2**: the recomputed
  measure of the iteration before does not.
- **DOC**: the `spalart_allmaras` part of `docs/case-schema.md` and both copies of `notes/naca0012.md` contain
  `relax_nut = 1.0`, `ADR 0772`, `1.5514`, `13 and 16 degrees` and `default`; the two copies are equal.

### Placement

New: `crates/rcfd-api/tests/sa_relax_nut_second_case_f967.rs` (header "ADR 1027 (F-967)"; the plate code is a copy of
`flat_plate_sa.rs`'s set-up, because an integration test cannot import another's functions), its mutation patch, this
ADR, `docs/roadmap/proposals/1027-F-967.json`. Edited: `docs/case-schema.md` (one paragraph in `spalart_allmaras`), the two
`example-projects*/wind-tunnel/notes/naca0012.md` (one section each, the same). The heavy tests print their record
(`RECORD` lines) and write it to `F967_OUT` when set; the numbers go into the addendum. No investigation folder.

## Table of checks

Margin is the limit divided by the expected value where both are numbers.

| Id | Check | Limit | Source of the limit | Expected | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| E | acceptance, clause 1: `git diff --stat e24e19c2 HEAD` names no file under `crates/*/src/`, no existing test, no golden, no hash table, no example case file | none | rule 3 of `docs/process/agent-rules.md`; acceptance of F-967 (the default unchanged) | holds | n/a | unchanged default output |
| BH | `cargo test -p rcfd-api --release --test baseline_hashes` | passes | rule 3; the goal of the brief | passes | n/a | unchanged default output |
| DOC | acceptance, clause 2: `f967_doc_pages_name_the_setting` | all five phrases on the three pages; the copies equal | acceptance of F-967 (the pages name the setting with what it measured) | holds | n/a | code verification |
| DX | the pages keep their checks: `case_schema_page`, `case_hashes_w48u` and `example_projects_w48h` (S7, T1, S8 among its tests) | pass as at the base | the tests themselves (ADR 0142, 0150; I5 of the documentation review) | pass | n/a | unchanged default output |
| P-S1 | acceptance, clause 3, ADR 0014 S1, y+ 0.5 `auto` with relax_nut 1.0: converged, and abs(Cf(0.97) / 2.70565e-3 - 1) | converged; < 0.05 | ADR 0014, S1 (and its convergence condition) | +2.97 % (ADR 0014's result with the default, the same fixed point); convergence not known | 1.7 | validation |
| P-S2 | ADR 0014 S2: converged, and abs(Cf / (0.0576 Re_x^-0.2) - 1) at x = 0.4, 0.6, 1.0 | converged; < 0.05 each | ADR 0014, S2 | +5.29 % at x = 1.0: **a miss is expected** (ADR 0014's known miss) | 0.95 | validation |
| P-S3 | ADR 0014 S3: converged, and abs(Cf / White - 1) at x = 0.4, 0.6, 0.97, 1.0 | converged; < 0.05 each | ADR 0014, S3 | 4.1 % at most | 1.2 | validation |
| P-S4 | ADR 0014 S4: converged, and within 5 % of each TMR theory curve at x = 0.97 | converged; < 0.05 each | ADR 0014, S4 | 3.36 % at most | 1.5 | validation |
| P-S5 | ADR 0014 S5, y+ 30 mesh: converged, first-cell y+ at 0.97 in 20 to 60, abs(Cf(0.97) / 2.70565e-3 - 1) | converged; y+ in band; < 0.10 | ADR 0014, S5 | +5.81 %, y+ 31.7 | 1.7 | validation |
| P-S6 | ADR 0014 S6, `resolved` mode: converged, abs(Cf(0.97) / 2.70565e-3 - 1) | converged; < 0.05 | ADR 0014, S6 | +2.97 % | 1.7 | validation |
| D13, D16 | R reproduces ADR 0772's RN-a13, RN-a16: 8000 iterations without meeting the targets, and cl_eff at 8000 equal to the record's final value | equal bits | [tolerances.md](../process/tolerances.md), row "Bit-identity of default output", for the same case body | equal, unless the solver changes since d6e44b27 move the last bits (then reported, not a stop) | n/a | code verification |
| DT13, DT16 | T reproduces ADR 0760's SA-a13, SA-a16: the iteration of meeting the targets (777, 2008) and cl_eff final | equal; equal bits | the same row | equal | n/a | code verification |
| M | in R13, R16, T13, T16 and FT2: the recomputed measure against `nut_change`, every iteration | relative difference <= 1e-12 | [tolerances.md](../process/tolerances.md), row "Same discrete problem by two routes" (only rounding between them) | 0 | n/a | code verification |
| Q13, Q16 | acceptance, clause 4 (which): over R's window, the share in which each target holds; at least one target holds at no iteration of the window | one named | acceptance of F-967 (shows where the residual targets are not reached); the targets of the steady route (1e-6) | res_nut 0 %, res_u and res_p 100 % (arithmetic 2) | n/a | solution verification |
| L13, L16 | acceptance, clause 4 (where): the dominant cell holds the largest change in at least half of R's window; its region by the fixed rule | share >= 0.5 | acceptance of F-967 (where); half is the majority: the cell then holds it more often than all others together | not known | n/a | solution verification |
| Y13, Y16 | the class of the dominant cell's increments by the fixed rule | one class named | acceptance of F-967 (why) | not known | n/a | solution verification |
| X13, X16 | acceptance, clause 4 (the control, why): after the switch to 0.5 at R's state the targets are met within 3000 iterations, and cl_eff then within 0.018 of R's at 8000 | met within 3000; <= 0.018 | ADR 0760's record (the default met the targets from the free stream in 777 and 2008 iterations); ADR 0772 row A (acceptance of F-887) | met, below 2008 iterations; difference below 1e-6 | n/a; 18000 | solution verification |
| Z13, Z16 | the reverse control: after the switch to 1.0 at T's converged state the targets are not met in 3000 iterations, and cl_eff stays within 0.018 of T's | not met in 3000; <= 0.018 | ADR 0772's record (RN-a13 and RN-a16 did not meet them in 8000); ADR 0772 row A | not met; below 1e-6 | n/a; 18000 | solution verification |
| FT1 | coarse plate, relax_nut 1.0: `nut` equals its nuTilda's value after every update but the first | relative <= 1e-12, every cell and update | [tolerances.md](../process/tolerances.md), "Same discrete problem by two routes" | 0 | n/a | code verification |
| NC1 | negative control: the same with 0.5 | at least one cell fails | FT1, the other way round | most cells | n/a | code verification |
| FT2 | coarse aerofoil: the recomputed measure equals `nut_change` (row M on the fast path) | relative <= 1e-12 | as M | 0 | n/a | code verification |
| NC2 | negative control: the measure of the iteration before | above 1e-12 | FT2, the other way round | far above | n/a | code verification |
| F | `python scripts/fmt_check.py rcfd-api`; `cargo clippy -p rcfd-api --all-targets -- -D warnings`; `cargo test -p rcfd-api --release --lib`; `cargo test -p rcfd-cli --release --test docs_site` | clean; clean; passes; passes | rule 7 of `docs/process/agent-rules.md` | clean | n/a | code verification |
| P | `python scripts/process_report.py --check` and `python scripts/roadmap_proposals.py check --start 1145` on the proposal | no failure of this work (a generated file only not current is named) | rules 7 and 9 of `docs/process/agent-rules.md` | none | n/a | code verification |

## Negative controls and mutations

NC1 and NC2 run in the gate. Mutations, each on a scratch copy of the tree at the last code commit (own target folder),
release, each run once; what failed is recorded. Each was compiled on a scratch copy of the base with the new test file
before this registration.

- **M1** (committed as `crates/rcfd-api/tests/sa_relax_nut_second_case_f967.mutation.patch`, first line
  `# expect-fail: cargo test -p rcfd-api --release --test sa_relax_nut_second_case_f967 f967_ft1`): in the test,
  `RELAX_NUT` 1.0 to 0.5. Reach: every run of this file that uses the setting. Catcher: FT1.
- **M2**: in `sa.rs` line 901, the measure's denominator `nut_old + nu` to `nut_old + 2 nu`. Reach: `res_nut` of every
  steady SA run. Catcher: FT2 (and M in the heavy runs, not re-run).
- **M3**: in `sa.rs` line 894, the steady `alpha = self.relax_nut` to `1.0`. Reach: every steady SA run with the default.
  Catcher: NC1.
- **M4**: the phrase `relax_nut = 1.0` removed from the `spalart_allmaras` part of `docs/case-schema.md`. Catcher: DOC.

## Size

Size (agent): done; 0; 1; 1; 330000

The one heavy batch: four aerofoil chains (R13 and R16 of 11 000 iterations, T13 and T16 of about 3800 and 5000; 32 768
cells, one thread each; ADR 0772's runs took about 41 minutes for 8000 iterations) and the plates (three with 1.0, three
with 0.5), at most four processes at a time, free memory checked before.

## Decision rule

- **done** if every clause holds in its registered run with no amendment (E and BH; DOC and DX; the six P rows each run
  and recorded met or missed against its limit, a miss held as a miss; Q, L and the switches X and Z run and recorded,
  with Q13, Q16, L13 and L16 holding, so that the diagnosis names where and the switches say why), the defaults are
  bit-identical (E, BH) and each mutation M1 to M4 is caught by a registered check; FT1, FT2, NC1, NC2, M, F and P hold.
- **partial** otherwise: a run not made, an amendment needed, Q or L not holding (the diagnosis does not locate the
  stall), a mutation not caught, or a gate check failing.

A row that misses is recorded with its number and is not re-run; its heavy test is renamed with the suffix `_known_miss`,
its ignore reason naming the miss, the limit intact (rule 2). D and DT misses, the solver sources being changed since the
records' builds, are reported with the numbers and are not a stop. X and Z are controls whose outcome is the finding:
a miss of X or Z is recorded and read by the rule above; it does not make the item partial by itself.

## What is not covered, stated before any result

- ADR 0159's M2w; any other mesh, angle or model; Linux.
- The plates' heavy rows are not re-run in the gate; the gate holds FT1, FT2, NC1, NC2 and DOC.
- A remedy of the stall (a change of the measure or of the update): out of scope, no solver source is changed.
- Whether relax_nut = 1.0 becomes the default: the maintainer's question (a) of ADR 0772, asked again after this item.

## Questions foreseen (rule 6)

1. Whether ADR 0159's M2w is also wanted as a third case set before the default question is asked again: options and a
   recommendation in the addendum.
2. ADR 0772's question (a), asked again with this item's results, as the maintainer's answer of 2026-11-25 says.
