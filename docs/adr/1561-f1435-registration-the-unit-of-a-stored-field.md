# ADR 1561: F-1435 registration: the unit of a stored field

Status: **REGISTERED 2026-12-25, written before any code of F-1435 and before any run of its checks.** Results go in addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md` version 8,
for the brief `docs/adr/briefs/f1435-field-units.md`. Branch `f1435-field-units`, base 0b626cc1d.

Size (agent): done; 0; 0; 0; 400000

## What was read

- `crates/rcfd-api/src/fieldstore.rs`: the store of a run records `m/s` for the velocity, `K` for `T`, and `unknown` for the rest,
  since "kinematic vs static pressure depends on the engine".
- What each engine's pressure is: kinematic in `rcfd-fv` `simple.rs`, `coupled.rs` and `pimple.rs`; static in Pa in
  `rcfd-api/src/comp.rs`, `rcfd-fv/src/varden.rs` (dynamic part in the low-Mach mode) and `rcfd-fv/src/vof.rs`.
- `Simulation::field` in `crates/rcfd-api/src/sim.rs`: the order in which a name is looked up. A passive scalar may have any
  name, also that of a built-in field.

Existing tests that hold the bytes and the files, none of which may be edited:

| Test | What it holds |
|---|---|
| `rcfd-workspace` `shipped_store_adr0748.rs`, `shipped_store_f834.rs` | the hashes of `store.rts` and of `index.json` of ten shipped cases |
| `rcfd-api` `fieldstore_w47c.rs` H1 | the unit of `p` in the store's own record is `unknown` |
| `rcfd-api` `fieldstore_w48d.rs` R11 | exactly two files in the store's folder |
| `rcfd-cli` `run_flags_w48a.rs` A6 | the output folder holds the same files with and without `--store-dir` |

So the unit can stand neither in the store, nor in its index, nor in a third file of its folder, nor in a file whose place follows
`--store-dir`.

## Design

**D1, who knows.** `Simulation::field_unit(name)` gives the unit of a cell field, or none. It goes through the same order as
`Simulation::field`, so a user's scalar that has the name of a built-in field gets none. The pressure's unit is asked of the
running engine: `m2/s2` where it is kinematic, `Pa` where it is static. A field without a dimension has `-`, which the engine's own
table of units reads as such. A passive scalar, a transported field of a plugin turbulence model and anything not listed have none.

**D2, where it stands.** When the store writes its first snapshot, the engine writes `field-units.json` into the output folder, before the
snapshot becomes visible: the units it knows, the first step they are true from, and a mark of the store they belong to (the
checksum of its first block of values). Without an output folder, or if the file cannot be written, nothing is said and the run
goes on. `store.rts`, `index.json` and the store's folder stay byte for byte as they are.

**D3, who reads.** `Reader::known_fields(i)` in `rcfd-tsstore` gives the records of a snapshot with the unit filled in where the store
says `unknown` and the file knows it. It looks where the engine puts it: the folder above the store, and `output` beside it. It takes
the file only if the mark is that of this store and the step is not before the first one named. In any other case the store's
own word stays. The windows (legend, probe, curve), `sample_field`, `field_summary` and the pictures of a run read through it.

**D4, a store that is continued.** A run that adds to an older store keeps what both parts agree on. Where the older part has no
units, they count from the first new step on. A name whose unit has changed is left out.

**D5, the page.** Step 3 of `docs/windows-trial.md` and the paragraph on units of `docs/run-control.md` say what is true now.

## Checks

| Check | What | Limit | Margin | Source | Kind |
|---|---|---|---|---|---|
| U1 | small cases of the engines simplec, coupled, piso, compressible, variable density and free surface, laminar and with k-epsilon, SST and Spalart-Allmaras, solved in metres, seconds and kilograms and again in units of 2, 8 and 1024 times less: every stored field that has a unit changes by the factor its unit says | relative 1e-6 of the field's largest value, after 3 steps; no field that is zero throughout | factors are powers of two, round-off expected: 1e6 | the principle that an equation holds in any units; round-off of the linear solvers | code verification |
| U2 | the pressure's unit | `m2/s2` for simplec, coupled and piso; `Pa` for the other three | exact | the engines' own documents, above | code verification |
| U3 | a passive scalar named `vorticity_z`, which hides the built-in field, and a scalar of any other name | no unit | exact | the acceptance: never a guessed one | code verification |
| U4 | the four tests of the table above, unedited | pass | exact | the brief | unchanged default output |
| U5 | a store without the file; with a file of another store; with a damaged file | the store's own word, `unknown` for `p`; no error | exact | the acceptance: a store written before still reads | code verification |
| U6 | an older store continued by a run that knows | `unknown` before, the unit from the first new step on; a name whose unit changed has none | exact | D4 | code verification |
| U7 | a reader that polls while a run stores | no visible snapshot of `p` without its unit | 0 | D2 | code verification |
| U8 | the packaged Studio on a new run: legend, probe, curve and the answer of `sample_field`, for `p` and `k` | each says `m2/s2`; after the file is taken away and the run opened again, `unknown` | exact | the acceptance | code verification |
| U9 | existing tests, counts, planted faults, clippy, fmt, type checks, `process_report.py --check` | pass, none edited | none | rules 3 and 7 | unchanged default output |

Planted faults, committed as patches: the pressure is `Pa` for every engine (U1, U2); the mark is not compared (U5); the first step is not
looked at (U6).

## Decision

Done if U1 to U9 are met and every planted fault is caught; else each miss is named with its number and the status is partial.

## Not covered

The old field page and the comparison page read `store.rts` by themselves and go on saying `unknown`: they are frozen, and existing
tests hold their text to the store's own record. Runs computed before this item: nobody recorded what they knew. A run copied without its
output folder. Units of monitors and residuals.

## Amendment 1 (2026-12-25, before any run)

U3 names a scalar that cannot exist: `vorticity_z` is one of the names that `scalars.rs` refuses for a user's scalar. The names it
does not refuse and that hide a built-in field are, among others, `G` (the incident radiation) and `joule_heat`. U3 is tried with a passive
scalar named `G`, a species, and a scalar of any other name; a species is a mass fraction and has `-`. No limit is changed.

## Amendment 2 (2026-12-25, before any run)

**The spelling.** `rcfd_core::units` reads powers with a caret, so the units are written `m^2/s^2`, `m^2/s^3`, `m^2/s`, `kg/m^3` and so
on, not `m2/s2` as above; U2 and U8 expect `m^2/s^2`. D1 says that this table reads `-`; it lists the sign, but its parser does not
accept it alone. `-` stays as the word for a number without a dimension, and U1 takes it as the factor 1. No limit is changed.

## Amendment 3 (2026-12-25, after the first run, 51831770908 on Ubuntu and 51831770927 on Windows)

No limit is changed. The first run did not reach every case, and one case missed U1:

- The coupled engine missed the limit of 1e-6: up to 1.1e-4 for `p` and 7.2e-5 for the velocity, on both systems. The factors are right
  to four digits, so the units are not in doubt; the supposed cause is that its linear solver stops at a relative residual that adds momentum
  and mass, which weighs them otherwise in other units. The case now asks for `pressure_rel_tol = 1e-12`. If that is the cause, the
  difference falls below the limit; if not, U1 stays missed for this engine.
- Three cases of the tests were refused by the case check, before any solve: a turbulent flow with a lid that counted as an inlet (it is a
  moving wall now), k-epsilon with `piso` (now `pimple`, as SST in U1), and species whose fractions did not add up to 1.

## Amendment 4 (2026-12-25, after the second run, 51837483621 on Ubuntu and 51837483329 on Windows)

No limit is changed. With the tighter solver the coupled engine is within 3.8e-13, so the cause named in amendment 3 was right. The turbulence
models refuse a moving wall too; the lid stays an inlet and gets a turbulence length. The test now names every case that is refused
instead of stopping at the first.
