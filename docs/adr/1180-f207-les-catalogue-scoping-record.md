# ADR 1180: F-207, LES acceptance in three parts (scoping record)

Status: RECORDED 2026-12-16, a scoping record. It registers no check. It splits the acceptance of F-207 into three
parts, each with its own registration (ADRs 1181 to 1183), which fixes its limits before any code.

Written by the controller of F-207 (Claude Opus 5.5, `claude-opus-5-5`) at main 5e699d995, on the branch
`ctl-f207-les-catalogue`, under the lead's controller rules of 2026-12-16 (the maintainer's request of that day:
"spin up subagent controllers for the 'swarms within themselves' tickets you talked about - allow them to spin up
subagents themselves"). No number below is a measurement of this record; the wall times are estimates from earlier
ADRs' timings.

## The acceptance

F-207 (`docs/roadmap.json`): "Synthetic inflow reproduces prescribed Reynolds-stress and spectrum targets in a
statistical test; channel LES recovers the log law within 5 percent after a developing length; decaying isotropic
turbulence follows the published spectrum decay". Its gap: none of the three is met. The subgrid and hybrid variants
the title lists (dynamic Smagorinsky, Vreman, sigma, WMLES, IDDES, SAS, stress-blended hybrid, embedded zones, bounded
central differencing) are not in the acceptance and are out of scope here.

## What exists at 5e699d995

- Subgrid models: `crates/rcfd-turb/src/les.rs` (360 lines; F-045, ADR 0026): Smagorinsky (`smagorinsky_nu`, line
  56), WALE (`wale_nu`, line 62), van Driest damping (line 91), `WallInfo` (line 97), `SgsKind` (line 209),
  `AlgebraicSgs` (line 224); filter width the cube root of the cell volume (line 39). Constants Cs 0.17, Cw 0.325,
  A+ 25 are recorded in F-045's note as not checked against a published source.
- The transposed viscous term: `solver.viscous_stress = full` (ADR 0032; `crates/rcfd-api/src/schema.rs` line 1269);
  boundary faces other than periodic ones do not contribute to it.
- SA-based DES and DDES (ADR 0032); not used by this acceptance.
- Library-level LES pattern: `crates/rcfd-turb/tests/sgs_taylor_green.rs` drives `rcfd_fv::pimple::PimpleSolver`
  (PISO, central convection) with a model updated every step (`m.update`, `s.nu_face = Some(m.nu_face())`), on a
  periodic `box_2d`.
- Meshes: `rcfd_mesh::gen::box_mesh(n, l, grading)` (`crates/rcfd-mesh/src/gen.rs` line 224) and `channel` (line
  392), `Mesh::set_periodic(patch, partner)` (`crates/rcfd-mesh/src/mesh.rs` line 692). No generator of the case tree
  makes a triply periodic 3D box (`box_3d` has no periodic pairs; `periodic_x/y` act on `box_2d` only); a library-level
  test can make one.
- Driving force: `PimpleSolver.body_force` (`crates/rcfd-fv/src/pimple.rs` line 1385). `solver.bulk_velocity` is for
  steady algorithms only (`schema.rs` line 1226).
- Inlet conditions: `VectorField::set_bc(geom, patch, Box<dyn Bc>)` (`crates/rcfd-fv/src/field.rs` line 169) takes a
  user implementation of `Bc`; no time-varying inflow generator exists.
- Tools: a radix-2 FFT `rcfd_post::acoustics::fft` (`crates/rcfd-post/src/acoustics.rs` line 102; rcfd-turb does
  not depend on rcfd-post), a seeded generator `rcfd_core::rng::Rng` (xoshiro256**, bit-reproducible).
- Reference values in the repository: log law kappa 0.41, B 5.2 (verified, `docs/reference-data.d/0000-base.part`
  line 151); Moser, Kim and Mansour `chan180.means`, Re_tau 178.12, U+ at y+ 5 to 150 (verified, file read, line
  1270).
- Not in the repository: the Comte-Bellot and Corrsin spectra. They are public: the AGARD database file
  `https://torroja.dmt.upm.es/turbdata/agard/chapter3/HOM00/Hom00.dat`, "Table 3 from Comte-Bellot and Corrsin
  (J.F.M. 1971)", E(k) in cm3/s2 at tU0/M = 42, 98, 171 for k = 0.15 to 20 cm-1 (fetched by this controller on
  2026-12-16 to check it can be read; the part's agent reads and cites it itself).

## Cost basis for the wall-time estimates

ADR 0363: 0.91 s per PISO step for 53 136 cells, one thread, loaded machine, i.e. about 17 us per cell-step. The
speed-up of four threads on this solver is not measured here; the estimates assume between 1x and 3x.

## The parts

| Part | Branch | ADR | Clause | Owns | Mesh, run length, estimated wall time (4 threads) | Starts from |
| --- | --- | --- | --- | --- | --- | --- |
| P1 | `f207-synthetic-inflow` | 1181 | synthetic inflow: Reynolds-stress and spectrum targets in a statistical test | `crates/rcfd-turb/src/synthetic_inflow.rs` (new), the one `pub mod` line in `crates/rcfd-turb/src/lib.rs`, `crates/rcfd-turb/tests/f207_synthetic_inflow.rs` and its mutation patch, `docs/reference-data.d/1181-F-207.part`, `docs/roadmap/proposals/1181-F-207.json` | no flow solve; an inlet plane of about 1e3 faces, about 2e4 time samples; under 1 min | control head |
| P2 | `f207-decaying-hit` | 1182 | decaying isotropic turbulence against Comte-Bellot and Corrsin | `crates/rcfd-turb/tests/f207_decaying_hit.rs` and its mutation patch (initial field, spectrum and any DFT inside it), `docs/reference-data.d/1182-F-207.part`, `docs/roadmap/proposals/1182-F-207.json` | triply periodic 32^3 = 32 768 cells, about 500 steps (tU0/M 42 to 171), about 2 to 5 min; a 64^3 run (262 144 cells, about 1000 steps) is estimated at 25 to 75 min and is NOT started by the part (see below) | control head |
| P3 | `f207-channel-les` | 1183 | channel LES, log law within 5 percent after a developing length | `crates/rcfd-turb/tests/f207_channel_les.rs` and its mutation patch; a `Bc` adapter of P1's generator added to `crates/rcfd-turb/src/synthetic_inflow.rs` (P1 finished by then); `docs/roadmap/proposals/1183-F-207.json` | inflow-outflow channel at Re_tau 180, about 128 x 64 x 32 = 262 144 cells, about 3000 steps (about 10 flow-throughs of a 8 pi delta channel); 1.2 to 3.7 h: HEAVY, NOT started by the part | P1's finished head |

Order: P1 and P2 at once; P3 when P1 has reported. P2 is independent of P1. No two parts running at once own the same
file. Each part registers its mesh, run length and expected wall time in its own registration before any run, from a
timing probe of at most 20 steps where it solves a flow.

## Runs over 30 minutes, for the lead to schedule

- P3's registered channel run: about 262 144 cells, about 3000 PISO steps, estimated 1.2 to 3.7 h on 4 threads. The
  part writes it as an ignored heavy test, runs only a timing probe of at most 20 steps and the fast checks, and hands
  the command, mesh, run length and its own updated estimate to the lead. The log-law clause stays unmet until the
  lead's run.
- P2's optional 64^3 run: estimated 25 to 75 min on 4 threads. It is not part of P2's registered decision; if P2
  registers it, it is an ignored heavy record for the lead to schedule, not started by the part.

## Out of scope

Dynamic Smagorinsky, Vreman, sigma, wall-modelled LES, IDDES, SAS, stress-blended hybrid, embedded LES zones, bounded
central differencing, any separated-flow validation, case-tree keys for the synthetic inflow (a follow-up item), SGS in
the compressible engines. The constants Cs 0.17, Cw 0.325, A+ 25 are not re-sourced here unless a part's derivation
needs them sourced (a part that uses one cites a source it read, or records it as unverified).

## Open questions for the maintainer

1. "After a developing length" in the channel clause. (a) A spatially developing channel fed by P1's synthetic
   inflow, the log law measured downstream of a developing length fixed in the registration (the literal reading;
   heavy, depends on P1). (b) A periodic channel, "developing" read as the initial transient (an amended acceptance;
   about 65 536 cells and 5500 steps, estimated 35 min to 1.7 h). Recommended: (a), which is how P3 is scoped, since it needs no
   amendment of the acceptance; (b) only if the maintainer prefers a cheaper sanity check.
2. Scheduling of P3's heavy run (1.2 to 3.7 h on 4 threads) and of any registered 64^3 run of P2: by the lead on
   the shared machine (a), or on a hosted runner (b). Recommended: (a), one at a time, after the part's gate is read.
3. Case-tree keys for the synthetic inflow (an inlet condition in the case file, the CLI and tool listing): a
   follow-up item (a) or in P1 (b). Recommended: (a); P1 stays library-level.

## Addendum 1: part P1 read by the controller (2026-12-16)

Part P1 (ADR 1181), branch `f207-synthetic-inflow`, head 14d176895, accepted as done by its registered rule. The
controller checked:
- `git log --reverse --stat cfc9647a0..14d176895`: the registration 44e6e217b is the first commit, alone (one file).
- The files changed against cfc9647a0 are only those the brief lets it own. In `crates/rcfd-turb/src/lib.rs` the one
  change is the line `pub mod synthetic_inflow;`.
- `git status --short` is empty.
- `gate/f207-synthetic-inflow` is deleted from origin.
- Gate run 49893398603 (Windows, 4 shards) on 350f9c8bb concluded success. The base run 49811001639 had no failed
  test.
The measured values and the mutation results are the part's report (ADR 1181, addenda 1 and 2); the controller did
not re-run them. Addenda 3 and 4 come after the gated head and change documents only.

What P3 needs from P1: the public items `rcfd_turb::synthetic_inflow::{InflowSpec, SyntheticInflow}`. The generator
returns fluctuations only, so the caller adds the mean profile. P3 starts from 14d176895 (rule 8) and adds the `Bc`
adapter in the same module.

## Addendum 2: part P2 read by the controller (2026-12-16)

Part P2 (ADR 1182), branch `f207-decaying-hit`, head 225931746. Its verdict is partial by its registered rule, and
the controller accepts that verdict. The controller checked:
- `git log --reverse --stat cfc9647a0..225931746`: the registration c28faa8ca is the first commit, alone.
- Amendment 1 (d9e77aed8, the timing note) applies the 120 s rule registered beforehand. It is committed before the
  ignore marks (49bbe7b40) and before the known-miss renames (d5e6bf794).
- The diff d9e77aed8..d5e6bf794 of the test file only renames C1 and C2 to `*_known_miss` and adds ignore reasons.
  No limit line changes.
- The files changed against cfc9647a0 are only the five the brief lets it own. No library source changed.
- `git status --short` is empty, and `gate/f207-decaying-hit` is deleted from origin.
- Gate run 49894544216 (Windows, 4 shards) on ec20036de concluded success.
The measured values are the part's report, not re-run by the controller:
- C1 missed: largest 0.2395 against 0.20.
- C2 missed at tU0/M 98: +0.1493 against 0.13. C2 is met at tU0/M 171.
- C3, C4, F1 and N1 are met, and M1 to M4 are caught.
The cause of the misses is not diagnosed. The part proposes follow-up F-1209 to diagnose it (the lead renumbers).

The part's open question is carried to the lead. The tolerance table has no row for agreement with a measured
spectrum. (a) Add a row at 20 percent per point and 13 percent on the energy, sourced from AGARD AR-345 pp. 3 and 11
(recommended by the part). (b) Other values.

## Addendum 3: part P3 read by the controller, and a diagnosis part P4 (2026-12-17)

Part P3 (ADR 1183), branch `f207-channel-les`, head 43973e7a8. Its verdict is partial by its registered rule, and
the controller accepts that verdict. The controller checked:
- `git log --reverse --stat 14d176895..43973e7a8`: the registration a61716a07 is the first commit, alone.
- The files changed are only the ones P3 owns.
- In `crates/rcfd-turb/src/synthetic_inflow.rs` the diff only adds lines; P1's items keep their bits. The new
  public item is `InflowBc`, with `next_bc`.
- The known-miss commit 37eba8fed renames the timing probe and adds an ignore reason. It changes no limit.
- `git status --short` is empty, and `gate/f207-channel-les` is not on origin.
The part reports that gate run 49926008908 succeeded with 0 failed tests. The measured values are the part's report,
not re-run by the controller:
- A1, M1, E1 and E2 are met.
- The timing probe P1 missed: a mean step of 42.349 s against 17.8 s. The run had 262 144 cells, 4 threads and 10
  steps, on a loaded machine.
- The heavy run H1 was not run. Extrapolated from the probe, it would take about 35.3 h, against this record's
  estimate of 1.2 to 3.7 h. The estimate in "Cost basis" above is therefore wrong by about a factor of 10 for this
  case. That number stands as it was written; this addendum records the miss and does not restate it.

The lead's instruction of 2026-12-17, taken on the maintainer's standing instruction (the recommended option, P3's
question 1): diagnose before scheduling H1. Part P4 is issued:
- ADR 1184, branch `f207-channel-les-timing`, made at P3's head 43973e7a8.
- It is a read-and-measure part. It changes no solver code and no existing test.
- It times the parts of one step on the P3 case, reports the pressure iterations per step, and explains the factor
  between the measured cost and this record's estimate.
- It separates shares and counts, which can be trusted, from absolute times on the loaded machine.
- It looks for a published source for Cw 0.325 (P3's question 2).
- Its result is a ranked list and one recommended change, as a proposal for a follow-up item.
- It runs no heavy run. It runs a hosted gate only if it adds a test file.

## Addendum 4: part P4 read by the controller, and the state of F-207 (2026-12-17)

Part P4 (ADR 1184), branch `f207-channel-les-timing`, head fb504ba9a. Its outcome is "diagnosed" by its registered
rule, and the controller accepts that outcome. The controller checked:
- `git log --reverse --stat fa2007c33..fb504ba9a`: the registration 90dcca49d is the first commit, alone.
- Amendment 1 is committed before the runs R2 to R5 that it covers (the part's account).
- Only the three owned documents changed. No source or test changed, nothing was pushed, and no gate ran.
- `git status --short` is empty.
The measured values are the part's report, not re-run by the controller:
- On the P3 case at 262 144 cells and 4 threads, the mean step is 3.586 s (13.7 us per cell-step). That is 0.80 of
  this record's cost basis, so H1's 3000 steps would take about 3.0 h, inside this record's estimate of 1.2 to 3.7 h.
- P3's probe of 42.3 s is 11.8 times slower than this measurement. The part infers a much heavier machine load
  during P3's probe; that load was not recorded.
- The two pressure solves take 83.7 % of a step. A new AMG hierarchy built for every solve takes 37.8 % and the CG
  iterations 34.4 %. The periodic pair always sends the solve down this branch (`pressure.rs` lines 488 to 505).
- 4 threads give 1.006 times the speed of one thread.
- The pressure iterations, about 10 per solve, do not grow from step to step.
- The recommended change (a follow-up item, overlapping F-1131): build the matrix and the AMG hierarchy once per
  step. It is expected to save 21 to 27 % of a step.
- Cw: Nicoud and Ducros 1999 (open copy hal-00910373) was read. The paper does not state 0.325. Its Table 1 ratio
  with Cs 0.1 reproduces 0.325; that reconstruction is the part's, not the paper's.
- Risk for H1: the Courant number rose from 0.67 to 1.16 over R3's six steps, against P3's estimate of 0.58.

State of the acceptance:
- Clause 1 (synthetic inflow) is met by P1.
- Clause 3 (decaying isotropic turbulence) is not met: P2 records known misses on C1 and C2.
- Clause 2 (channel log law) is not run. H1 is the lead's to schedule.
F-207 stays partial.
