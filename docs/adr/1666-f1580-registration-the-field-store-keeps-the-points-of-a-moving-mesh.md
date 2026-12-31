# ADR 1666: F-1580 registration: the field store keeps the points of a moving mesh

Status: **REGISTERED 2026-12-27, written before any code of F-1580 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's message of that day (no brief file). The item comes from the lead's scoping in addendum 1 of ADR 1661, which is not on main yet. Rules: `docs/process/agent-rules.md`, version 10. The store itself is [ADR 0124](0124-wave47c-time-series-field-store.md).

Size (agent): partial; 0; 0; 1; 300000

## The acceptance

> output.store_interval and output.store_time_interval work with dynamic_mesh.enabled. The mesh is stored once and the points of every saved time beside its fields; at every saved time the points and fields read back equal the run's own, bit for bit, for a stretched and for a rigidly moved mesh. A sliding mesh, whose cells at the interface are joined anew at each step, is stored too or refused by name. A jump to any saved time gives what reading in order gives. A store without motion keeps every byte, and older stores stay readable. A planted fault is caught.

## What there is, read from the code and not yet run

- `crates/rcfd-api/src/case.rs` refuses either store key with `dynamic_mesh.enabled`. The test `h3_located_errors_and_warnings` of `fieldstore_w47c.rs` holds that refusal.
- The hook of the store (`fieldstore.rs`) writes `sim.geom.mesh` once, when it opens. After each step of a moving run `sim.geom` is the mesh of that step; the numbered `.vtu` files are written from it.
- **A fault of today.** Runs with `[mesh.sliding]` or `[mesh.overset]` also replace `sim.geom` at each step, and nothing refuses the store there. Their stores hold the mesh of the start beside the fields of every later time, without a word. The start plan asks for a store by default, so this is the usual case for a sliding run started in a project.
- `retain_every`, the append of a continued run and the footer know one mesh. The Studio's own reader (`tsstore.ts`) and the Rust windows do too; they are F-1581.

## Design

**D1. Which runs.** A run with a dynamic mesh, `[mesh.sliding]` or `[mesh.overset]` writes a *moving store*. Every other run writes the store of ADR 0124 by the same code, byte for byte.

**D2. The format.** The header and its version stay. Three things differ in a moving store:

| Part | Content |
|---|---|
| first frame, kind `MOVE` in place of `MESH` | the same payload: hash, cells, points, the mesh when the store was opened |
| each snapshot directory, one more key `mesh` | `at`: the offset of the mesh frame whose connectivity holds; `hash`: `Mesh::content_hash` of the mesh at that time; `points`: the points, as blocks like those of a field, always `f64`, 3 values a point; absent if the frame at `at` was written for this snapshot |
| further mesh frames, kind `NEXT` | hash, cells, points, then the length of the mesh's bytes and these bytes grouped by significance and deflated; written before a snapshot whose connectivity is not that of the snapshot before |

The version is not raised: a test of ADR 0124 holds that version 2 is refused, and stores without motion must keep their bytes. The other kind of the first frame does the same work: a reader of an older version refuses the file ("the first frame is not a mesh frame") and cannot show moved fields on a mesh at rest.

**D3. Connectivity** is faces, owners, neighbours, patches and zones; the writer keeps a 64-bit hash of it, no copy. So a stretched or rigidly moved mesh is written once, a sliding mesh whenever its joints change, a layered or remeshed one when it is replaced. A later change of mesh during a run (F-1509) needs nothing more in the file. The number of cells may differ between snapshots.

**D4. Reading.** `Reader::mesh_at(i)` gives the mesh of snapshot `i` and compares its hash; for a store without motion it is `Reader::mesh`. Each snapshot names what it needs, so nothing depends on the order of reading. `Reader::mesh` of a moving store **refuses** and names `mesh_at`: every caller of today would otherwise draw the wrong place in silence. `Reader::moves` tells which it is. Linear interpolation in time between snapshots with another number of cells is refused; with the same number it gives the values of the cells, as today.

**D5. A continued run** (sliding, ADR 1591) that appends to a moving store writes its mesh once more and goes on. An old store of a sliding run is not continued: its mesh differs, and the warning of today stays.

**D6. The refusal in the case check** is lifted together with the edit of the test that holds it. That edit needs the maintainer, so both are a patch beside this branch and not in it. The checks set the key after the case was read, which is the same path from there on. For the same reason the outcome expected here is partial until the patch is in.

**D7. Limits of memory and disk.** With `P` points and `C` cells:

- A snapshot of a moving mesh with unchanged connectivity takes `24 P` bytes more than one at rest, 28 bytes for each block of 65536 values, and at most 1024 bytes and 24 per block in the directory. `output.store_precision = "f32"` does not touch the points.
- A `NEXT` frame takes at most half of the bytes of the mesh as `MESH` holds it (about 192 a cell for hexahedra).
- The writer holds nothing between snapshots but the hash of D3; while it writes, the points once (`24 P`), or the bytes of a new mesh twice.

No limit on the number of snapshots is added; the interval is the user's. A sliding run in a project with the 100 snapshots of the start plan needs more disk than today, up to some 100 bytes a cell and snapshot.

## Checks

Cases: a piston in a box of 40 cells (`smoothing`, laminar, piso); the same box moved as a whole (`rigid`); a layered piston (`layering`), whose cell count changes; a ring of a few hundred cells with `[mesh.sliding]`. "The run's own" is a second simulation of the same case stepped beside the store, without one.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1 | stretched and rigid | points, content hash and the four fields of every snapshot against the run's own, by steps and by time interval | equal bits | the acceptance | equal | exact | code verification |
| P2 | stored once | in P1 the file holds one mesh frame; the points of the first and last snapshot differ | exact | the acceptance | 1 | exact | code verification |
| P3 | sliding | as P1 for the ring; at least two snapshots differ in connectivity | equal bits | the acceptance | equal | exact | code verification |
| P4 | another number of cells | as P1 for the layered piston; at least two snapshots differ in cells | equal bits | D3 | equal | exact | code verification |
| P5 | a jump | all snapshots in reverse and in a fixed mixed order, each from a fresh reader, against reading in order | equal bits | the acceptance | equal | exact | code verification |
| P6 | nothing else moves | `store`, `fieldstore_w47c`, `fieldstore_w48d`, `adapt_store_f476`, `shipped_store_f834`, `shipped_store_adr0748`, unedited; the last two hold the bytes of shipped stores | pass | the acceptance | pass | exact | unchanged default output |
| P7 | no silent mistake | `Reader::mesh` of a moving store refuses; the first frame is not `MESH`; a changed byte in the points, in a `NEXT` frame and in the directory is an error | as stated | ADR 0124 | as stated | exact | code verification |
| P8 | crash and append | a store cut in the middle of a snapshot keeps the ones before; an appended store and one thinned by `retain_every` give the meshes of the kept snapshots | equal bits | ADR 0124 | equal | exact | code verification |
| P9 | disk | the bytes of D7, for unchanged connectivity and for a `NEXT` frame | D7; 0.5 | the tolerance table, budget row | 0.35 | 1.4 | code verification |
| Q1 | rule 7 | the hosted checks of the pull request; `process_report.py --check` | pass | rule 7 | pass | exact | code verification |

**Mutation,** committed: every snapshot gets the points of the mesh at the opening. P1 must fail.

**Tests:** `crates/rcfd-tsstore/tests/moving_mesh_f1580.rs` (P5, P7 to P9), `crates/rcfd-api/tests/fieldstore_moving_f1580.rs` (P1 to P5). **Pages:** `docs/run-control.md`, `docs/dynamic-mesh.md`.

## Decision rule

**Done** if all rows hold, the fault is caught and the refusal is lifted. **Partial** if only the refusal is still there, or P3 or P4 misses. **Todo** if P1 or P6 misses.

## Not covered

The windows, the pictures and the Studio's own reader (F-1581): until then they refuse a moving store by name. For sliding runs that is a loss against today, when they showed the fields on the mesh of the start; the two items should reach main together. The start plan, which proposes no store for a dynamic mesh (`plan.rs`), changes with F-1581. Continuing a run with a dynamic mesh (F-1582).

## Amendment 1 (2026-12-27, after the code, before any run)

The lead's message is filed as `docs/adr/briefs/f1580-moving-mesh-store.md` ([the brief](briefs/f1580-moving-mesh-store.md)), which the process check asks for. Nothing else changes.

The patch of D6 is `case.rs` (the refusal goes), four lines of `h3_located_errors_and_warnings` (the key is accepted with a dynamic mesh) and two sentences of `docs/run-control.md`.
