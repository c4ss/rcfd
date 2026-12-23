# ADR 1409: F-1309 registration: a case key for a run that does not depend on the mesh numbering, and the smoothing inside the deforming rotor

Status: **REGISTERED 2026-12-23, written before any code of F-1309 and before any run of its checks.** Results go in addenda at the end; nothing above them is
changed after a run.

Brief: `docs/adr/briefs/f1309-numbering-key.md`. Rules: `docs/process/agent-rules.md`, version 7. Deps: F-1268 (ADR 1353), F-1044 (ADR 1297). Written by Claude Opus 5.6
(`claude-opus-5-6`). Branch `f1309-numbering-key` from ccc79032e, scratch folder `E:/projects/cfd/w49i-work/f1309-scratch`.

Size (agent): done; 0; 0; 0; 250000

## What is there (base ccc79032e)

`Simulation::set_independent_of_numbering` (ADR 1353) sets the switches of the steady, transient and compressible solvers and of the dynamic mesh. No case key calls it. Four things it does not reach, found by reading:

1. `RotorDeformation::displaced` always calls `smooth_displacement`, whose coefficient `1 - n_k^2` on a slip patch is 0 or 1e-16 by the last bit of the normal (C1 of ADR 1353). It runs for the start mesh of the case, for the start of `DeformingRotorJoin` and in every step.
2. A run with `[mesh.adapt]`: its first step builds new solvers from the case, so a call on the built run is lost without a word.
3. A coarse pre-solve (`initial.method = "coarse"`) has run before the call can be made.
4. A `[cosim]` participant smooths its mesh by its own call of `smooth_displacement`, outside `Simulation`.

## Design

- **D1. The key** `solver.independent_of_numbering`, boolean, default `false`, left out of the hash and of the written text at its default. It sits beside the other numerical switches, since it concerns the flow step, the swept volumes and the smoothing alike.
- **D2. Where it is applied**: at the end of `Simulation::from_geometry`, through which every route goes (plain, `[mesh.adapt]` with each of its solves, `[mesh.sliding]`, the coarse pre-solve), by the library call itself. An error of the call is reported at the key.
- **D3. Located errors** from the static check, so `rcfd validate` gives them: at the key for `[mesh.overset]`, `solver.algorithm = "coupled"`, variable density, VOF (what the call refuses) and `[cosim]` (4 above). The first four name the same thing as the call.
- **D4. The rotor's smoothing.** `RotorDeformation::set_independent_of_numbering(on)` picks `smooth_displacement_rounded`; off for a new one. `DeformingRotorJoin::with_independent_smoothing()` is the join with it on, its start mesh computed again, for use before a solver is built;
  `DeformingRotorJoin::set_independent_smoothing(on)` switches a join whose walls are not displaced, and refuses to switch on one whose walls are: its present mesh was smoothed the other way.
  `DeformingRotorJoin::independent_of_numbering()` stays as it is, so **a case with `[dynamic_mesh.wall_displacement]` and without the key keeps its bits**.
- **D5. The call on a built run** switches the rotor's smoothing too. New refusals, with the run unchanged: rotor walls already displaced (write the key instead), and an adaptive run whose loop has not run (2 above; it did nothing before).
- **D6. Restart**, by the rule of ADR 1386 amendment 2. A file has the entry `independent_of_numbering: true` only when the run that wrote it had the switch on, by the key or by the call; a missing entry means off, always, whatever a later default may be. A run continued from a file
  of the other value goes on **with its own setting**, and the report of `restart_from` has the field `independent_of_numbering` with `file` and `run`. No value is refused: the state is valid for both, but the result then depends on the numbering through the part computed without the switch.
- **D7.** Documentation: `docs/case-schema.md`, `docs/dynamic-mesh.md`; inventory row (+1), `docs/studio-coverage.md`.

## Set-ups

- **B**: the tilted box of ADR 1353 as a Gmsh file, `first` as it is and `other` with nodes in a random order and hexahedra started at random corners, a random half upside down. Kinds: steady `simple`; `piso`; `piso` with a smoothed mesh; the turning hinged body of K7; the compressible case of K8; the layered case of K3. 10 steps.
- **TR**, the tilted rotor: the pair P3 of ADR 1294 (rotor 48 x 4 x 2 on radii 1 to 1.5, stator 40 x 4 x 3 to 2, height 0.4) whose rotor points are moved in the reference position by `s = z/0.4`, `q = (1.5 - r)/0.5`: the angle by `0.3 q s` and the radius by `0.12 s sin(pi (r - 1)/0.5)`.
  The interface and the planes `zmin`, `zmax` stay where they are; the cells are tilted against the planes. The wall `inner` waves as in ADR 1297, the rotor turns at 1 rad/s, 25 steps of 0.02 s, all linear solves as there but the smoothing at 1e-14 relative.
- **TC**: TR as a case, its two blocks in a Gmsh file, `first` and two files renumbered as for B; **TC0** the same with the wave's `sin(4t)` replaced by `cos(4t)`, so that the run starts displaced.

## Checks

In `crates/rcfd-api/tests/numbering_key_f1309.rs` (rows H to T) and `crates/rcfd-fv/tests/deforming_rotor_numbering_f1309.rs` (rows L). Each is run once. "Differ" is the largest difference over the largest value, for the velocity, for the pressure and, in L and T, for the cell centres.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| B0 content hash, text and field bits of every kind of B, and of TC and TC0, without the key: base build against this one, same machine | equal | acceptance | equal | exact | unchanged default output |
| H1 hash and text with the key written `false` against without | equal | D1 | equal | exact | unchanged default output |
| H2 the key `true`: hash; the text read back | differs; the same hash | D1 | as stated | exact | code verification |
| K1 the key against the call, every kind of B and TC: velocity, pressure (density for the gas), points | 0 values differ | acceptance | 0 | exact | code verification |
| K2 the key against the case without it, the same kinds | at least 1 value differs | negative control of K1 | many | exact | code verification (negative control) |
| K3 B `piso` with the key: `other` against `first`; without the key | `<= 1e-12`; `>= 1e-9` | ADR 1353 K1, K2 | 1e-14; 1e-5 | 1e2; 1e4 | code verification |
| A `[mesh.adapt]` with the key: the switch in the solver after the loop; the call on the pending run | on; refused | D2, D5 | as stated | exact | code verification |
| E the five located errors of D3; the same cases without the key | a diagnostic at the key naming the solver; no diagnostic at the key | acceptance | all | exact | code verification |
| R steady and `piso`, file on or off by run on or off: the entry in the file; the report | only when on; named exactly when they differ, both values; the run keeps its own setting | D6 | as stated | exact | code verification |
| R2 a file written after the library call, without the key | has the entry | D6 | has it | exact | code verification |
| L1 TR with both switches, two renumberings against the first mesh | `<= 1e-12` | acceptance | 1e-14 | 1e2 | code verification |
| L2 TR with `independent_of_numbering()` alone, the same | `>= 1e-9` for the cell centres | negative control of L1; the limit of ADR 1353 | 1e-4 | 1e5 | code verification (negative control) |
| L3 `set_independent_smoothing(true)` on displaced walls; before the first step from rest | refused, run unchanged; equal bits to `with_independent_smoothing` | D4 | as stated | exact | code verification |
| T1 TC and TC0 with the key, two renumbered files against `first` | `<= 1e-12` | acceptance | 1e-14 | 1e2 | code verification |
| T2 TC and TC0 without the key, the same | `>= 1e-9` for the cell centres | negative control of T1 | 1e-4 | 1e5 | code verification (negative control) |
| T3 the call on TC0 | refused, its message names the key | D5 | refused | exact | code verification |
| I inventory made from the built programs, against the base | 0 rows removed or changed, 1 added | the lead's approval | 1 | exact | unchanged default output |
| X existing tests on the touched paths (numbering, deforming rotor, sliding, moving mesh, restart, adapt, overset, schema, registry, inventory), `docs_site` | 0 failed, no existing file edited | rules 3, 7 | 0 | exact | unchanged default output |
| BH `baseline_hashes`, `case_hashes_w48u`, `w48v_case_hashes` | pass, unedited | rule 3 | pass | exact | unchanged default output |
| Q rustfmt, clippy with `-D warnings`, tracked mutation patches, proposal check, `process_report.py --check` | clean; the last may name the two generated files | rules 7, 9 | clean | exact | code verification |

### Mutations

- MU1 the key is read but the call is not made: K1, K3, T1. Committed as `numbering_key_f1309.mutation.patch`.
- MU2 `RotorDeformation` always smooths by `smooth_displacement`: L1, T1. Committed as `deforming_rotor_numbering_f1309.mutation.patch`.
- MU3 the start mesh of the case is smoothed without the switch: T1 on TC0.
- MU4 the restart entry is never written: R, R2.
- MU5 the key enters the hash at its default: H1.

## Decision rule

**done** when every row is met in its one run and every mutation is caught; otherwise partial, the missed row an ignored record with its limit. An existing test that breaks stops the work, and its text goes to the lead.

## Not covered

The default (F-1308). The smoothing of `[cosim]`, refused with the key. The solvers refused by ADR 1353. The hinge's dropped initial angular velocity (F-1278).

## Open questions for the maintainer

None.

## Amendment 1 (2026-12-23, after the first runs, before the corrected ones)

First run on the commit "the case key solver.independent_of_numbering": **met** H1, H2, K1 and K2 on every kind of B, K3, A, E, R, R2. **No value measured**: L1 to L3, T1 to T3 and the kind TC of K1 and K2. The set-up TR stops in its first step, with and without the
switch: the radial tilt takes the centres of the interface cells away from the interface, which leaves 9.5e-2 across it, and the interface is then 70.4 degrees non-orthogonal, above the limit of 70 (ADR 0112). A defect of the set-up.

*Corrected TR*: the rotor points move by the angle `0.15 q s` and **inwards**, the radius by `-0.08 s sin(pi (r - 1)/0.5)`; all else as registered. TC, TC0, every limit, control and mutation and the decision rule stay. K1 and K2 are run again whole, since TC is in their test.

## Amendment 2 (2026-12-23, after the mutation runs, before the runs it adds)

**MU5 is not caught by H1** as registered: H1 compares two cases of one build, and both hash the key. MU1 to MU4 are caught. The comparison B0 does see it, but only by hand. So one row is added, with a value taken from the base build (log of B0, set-up `piso`), and MU5 is run again against it:

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| H3 content hash of the `piso` case of B0 without the key and with the key `false` | `0x79a2203079f5dba6`, the value of ccc79032e | acceptance | equal | exact | unchanged default output |
