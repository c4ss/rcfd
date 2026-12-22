# ADR 1282: F-1122 registration: an element set of a solid case that carries loads and mass but no stiffness

Status: **REGISTERED 2026-12-22, written before any code of F-1122 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1122-solid-set-load-only.md` ([the brief](briefs/f1122-solid-set-load-only.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1122-solid-set-load-only`, base
879e61daf (the fixed commit of every comparison below), scratch folder
`E:/projects/cfd/w49i-work/f1122-solid-set-load-only-scratch`.

Size (agent): done; 0; 0; 1; 700000

(Done expected. One question: the registry entry and the role row, held by two existing tests, see D8.)

## The acceptance (F-1122, `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run. An optional key of the solid case makes an element set
> load-only (the semantics of open question 8 of ADR 0942): its elements give no stiffness, their mass is lumped onto the
> nodes they share with deformable elements so that gravity, centrifugal and inertia loads reach the structure, and its
> surfaces may still carry loads mapped conservatively to those nodes; a bar with a load-only tip block gives the static tip
> load and the first frequency of the closed form of a bar with the block's mass at its tip within limits registered before the
> run; a load-only region with no deformable neighbour is refused. The solid schema's reference gains only the new key; that
> golden edit is additive and waits for the maintainer's word at the merge. Defaults keep their bits: a case, mesh or call that
> does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass
> unedited.

Its clauses: (a1) the key; (a2) no stiffness; (a3) the mass on the shared nodes, reached by gravity, centrifugal and inertia
loads; (a4) surface loads mapped conservatively; (a5) the static tip load; (a6) the first frequency; (a7) the refusal; (a8) the
schema reference; (a9) the defaults.

**Question 8 of ADR 0942 is answered** there under "Answers of the maintainer (2026-11-30), written by the lead": (a),
non-structural mass, no stiffness, mass lumped onto the shared nodes, surface loads mapped to them.

## What was read

AGENTS.md, the rules and the brief, whole. ADR 0942 A6, question 8 and its answers; ADRs 1271 and 1276 whole;
`docs/process/tolerances.md`. The code: `solid_case.rs` (parse, semantic checks, `build`, the runs, the reports of the
analyses named below), `solid_case/{fatigue_fields,nl_retry,mass_props}.rs`; `rcfd-fem`: `model.rs`, `mesh.rs` (sets), `mass.rs`,
`loads.rs`, `assemble.rs`, the mass users of `rotating.rs`, `rotating/whirl.rs` and `follower.rs`; `validate_case/participation.rs`,
`validate_case_sd.rs`, `features.rs`, `rules/feature_registry.json`. No published source was needed: every formula below is
derived here. No vendor document was read. Nothing was built or run; the estimates come from a one-dimensional
finite-element script (40 linear elements, consistent mass, standard library Python).

## Design

**D1. The key**: `[load_only.<name>]` with `element_set = "<set>"` (required). A named table, as `rigid_sets` and `properties`
are, and the shape ADR 1276's E1 stands in for (`load_only....{name}.element_set`). It is **read beside the schema**, checked
by a small schema of its own, as `[mass_properties]` (ADR 1028 D2), `fatigue.fields` (ADR 1271 D2) and
`nonlinear.indefinite_retry` (ADR 1270) are: a row in `schema()` or `intermediate_schema()` changes digests pinned in
`solid_case_nl_transient_f1142.rs` (`s1_schemas_gain_only_the_new_keys`), `solid_case_nonlinear_default_bits_f973.rs`,
`solid_node_set_selectors_f1028.rs` and `solid_rigid_modes_f1080.rs`, which are not to be edited. Clause a8 is therefore met with
no golden edit: the schema's reference stays as it is, and `docs/solid-case-file.md` documents the key.

**D2. The structure.** `SolidCase::build` reads the mesh, adds the node sets and assigns the materials as today. With the key,
the model is then replaced by the *structure*: the mesh without the load-only elements and without the nodes that only they
have, in the old order of what stays; every set without its removed members, and a set that loses all of them is gone; the
block properties kept; the materials whose set still has an element. Nothing of the load-only elements is assembled, so they
give exactly no stiffness (a2). Removing them, and not giving them a small modulus, adds no parameter and no ill-conditioning.
The node and element numbers in the report and the `.vtu` are those of the structure, and the report says so (D7).

**D3. Parts and shared nodes.** The elements of one entry are split into parts joined by common nodes. The *shared nodes* of
a part are its nodes that also belong to a deformable element. A part with none is refused (a7): this covers an entry with no
neighbour, an entry with one stray piece, an entry whose only neighbour is another load-only entry, and an entry that takes
every element. Meshes whose nodes coincide without being the same node do not share it.

**D4. The weights.** For a shared node `i` of a part `P`, `w_i = s_i / sum_j s_j`, `s_i = sum_{e in P} int_e N_i^2 dV`, the
diagonal of the consistent mass at unit density. They are positive for every element kind, since the integrand is a square
(row sums are not: they are zero or negative at the corners of quadratic faces), they sum to 1, and on a regular interface they
are the tributary shares 1 : 2 : 4 of corner, edge and inner nodes, so a uniform bar is loaded uniformly.

**D5. The mass** (a3). The part's mass `m_P = sum_e rho_e V_e`, by the elements' mass rule with the density of their material,
is put on the shared nodes as point masses `m_i = w_i m_P`. `rcfd-fem` gets for this `SolidModel::add_nodal_mass(node, mass)`;
`mass::consistent` adds `m_i` to the diagonal of the three translations, gravity adds `m_i g`, a centrifugal load
`m_i omega^2 r_i` with `r_i` the node's own distance from the axis, and the Euler load of ADR 1121 `-m_i a x r_i`. The mass is
conserved exactly. **Its moments are not**: "lumped onto the shared nodes" moves the centre of mass to the weighted centre of
the shared nodes, so the moment of the block's weight about the interface and its rotary inertia are lost. That is the
semantics chosen by question 8, and it is what the closed form of a5 and a6 has. The documentation says it in plain words.

**D6. The loads** (a4). A `traction`, `pressure` or `nodal_force` whose set has a load-only face or a removed node is
evaluated on the whole mesh by the existing `nodal_load_vector`. The force at a node of the structure stays there. The
forces at the removed nodes of a part have a resultant `F` and a moment `M` about `c = sum w_i x_i`; they are replaced by

    f_i = w_i (F + b x r_i),   r_i = x_i - c,   J b = M,   J = sum_i w_i (|r_i|^2 I - r_i r_i^T).

Derivation: minimise `sum |f_i|^2 / w_i` subject to `sum f_i = F` and `sum r_i x f_i = M`. The Lagrange conditions give
`f_i = w_i (a + b x r_i)`; with `sum w_i r_i = 0` the first constraint gives `a = F` and the second `J b = M`. Force and
moment are kept exactly, and by transposition the work of the load is its work on the rigid motion that fits the shared nodes
best in the `w`-weighted least-squares sense. If the shared nodes lie on one line or at one point, `J` is singular
(`det J <= 1e-12 (tr J)^3`) and a moment cannot be carried: then a load with `|M| > 1e-12 sum |x_k - c| |f_k|` is refused and
one without it is mapped with `b = 0`. The result is a new `Load::NodalForces` (a list of nodes and forces) under the load's
own name. A load whose set loses nothing is the load of today.

**D7. The report** of the static, modal, buckling, pre-stressed modal, harmonic, transient and direct harmonic analyses gains
`load_only`: per entry its element set, elements, parts, mass and shared nodes, and the note that the numbers are those of
the structure. Without the key no report changes.

**Refusals**, each a diagnostic at its key with its line: an unknown key, a missing or unknown `element_set`, an element in two
entries, an element that is not a solid kind, a load-only element without material; a part without shared nodes; a
`constraints`, `linear_constraints`, `rigid_sets` or `supports` entry whose set loses a node or a face (it would hold less than
the case says); and the tables whose use with point masses is not checked here: `rotating`, `cyclic`, `cyclic_modal`,
`nonlinear`, `time_stepping`, `fatigue`, `random_vibration`, `radiated_sound`, `reduction`, `superelements`. In the library,
`spin_softening_mass` and the Coriolis matrix refuse a model with nodal masses, so that no caller loses them silently.

**D8. The role `load_only`, held.** One entry in `rules/feature_registry.json` and one row in `ROLE_FEATURES` would give the role.
By reading, three existing checks refuse them: `feature_registry_f1108.rs` A1 (a switch path that is not in the schema is a
problem, limit 0), the unit test `e2_every_role_feature_is_in_the_registry` of `participation.rs` (it asserts that the solid has
exactly 1 rule), and the digest tests of D1, which stand in the way of the schema row A1 asks for. By the brief this part is
not made and is reported as held; row H1 shows the failures on a scratch copy.

The code is a module `crates/rcfd-api/src/solid_case/load_only.rs`, short calls in `solid_case.rs`, and the point masses and the
load in `rcfd-fem`. The choices above are taken on the maintainer's standing instruction of 2026-11-11 (take the
recommendation).

## The bar

`E` = 2e11 Pa, `nu` = 0, `rho` = 7850, section 0.1 x 0.1 (`A` = 0.01), `L` = 1; the block continues it to x = 1.2 with density
39250, so `M` = 78.5 kg = `rho A L`. One mesh of 48 x 3 x 2 Hex8, 40 cells along the bar, written by the test to a native mesh
file with the element sets `bar` and `block`. The nodes with x <= 1 are held in y and z and those at x = 0 in x, so that the
model is the one-dimensional bar of the closed forms (with `nu` = 0 nothing couples). `c = sqrt(E/rho)`, `k = omega/c`.

- End traction 1 MPa on the block's far face, `F` = 1e4 N: `u(L) = F L/(E A)`.
- Gravity `g` = 9.81 along x: `u(L) = rho g L^2/(2E) + M g L/(E A)`.
- Rotation at 100 rad/s about z through the root: `u(L) = rho omega^2 L^3/(3E) + M omega^2 L^2/(E A)`.
- First frequency: `kL tan(kL) = rho A L/M = 1`, `kL` = 0.8603335890193797, 691.1418322461324 Hz.
- Tip force at `omega` = half the first: `u(L) = F/(E A k cot(kL) - M omega^2)`.
- The same force applied at t = 0 and kept: `u(L,t) = sum_n sin^2(k_n L) F/(m_n omega_n^2) (1 - cos omega_n t)`,
  `m_n = rho A (L/2 - sin(2 k_n L)/(4 k_n)) + M sin^2(k_n L)`, 2000 terms, at half the first period with 2000 steps of the
  average-acceleration method.

The three static values are nodally exact for linear elements with consistent loads. The others have the error of the mesh
and of the time step; the script gives it.

## Checks

The tests are `crates/rcfd-api/tests/solid_case_load_only_f1122.rs` and, for the library part, `crates/rcfd-fem/tests/nodal_mass_f1122.rs`.
"Largest" is over the nodes at x = L. Tolerance rows are those of `docs/process/tolerances.md`.

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | a5, a4 | end traction on the block: largest relative error of `u(L)` | `<= 1e-9` | tolerances: closed form exact for the discrete problem | 1e-12 | 1e3 | code verification |
| S2 | a3 | gravity: the same | `<= 1e-9` | as S1 | 1e-12 | 1e3 | code verification |
| S3 | a3 | centrifugal: the same | `<= 1e-9` | as S1 | 1e-12 | 1e3 | code verification |
| M1 | a6 | first frequency, relative error | `<= 1e-3` | tolerances: closed form exact for the continuum | 5.2e-6 | 190 | code verification |
| M2 | a6 | `[prestressed_modal]` under 200 MPa of block traction: first frequency over that of M1 against `sqrt(1 + sigma/E)`, relative | `<= 1e-6` | as S1 (both stiffnesses scale exactly) | 1e-9 | 1e3 | code verification |
| H1 | a3 | `[direct_harmonic]` tip amplitude, relative error | `<= 1e-3` | as M1 | 8.1e-7 | 1e3 | code verification |
| H2 | a3 | `[harmonic]`, 8 modes with static correction: the same | `<= 1e-3` | as M1 | 1e-5 | 100 | code verification |
| T1 | a3 | `[transient]` tip displacement at half the period, error over `F L/(E A)` | `<= 1e-3` | as M1 | 9.8e-6 | 100 | code verification |
| B1 | a2, a4 | `[buckling]`, the root clamped and nothing else held: factors against the library's on the bar alone with the traction on its end, largest relative | `<= 1e-8` | tolerances: same discrete problem by two routes | 1e-11 | 1e3 | code verification |
| C1 | a4 | an oblique traction on a side of the block, a pressure on two faces and a force on nodes of the block, each alone, Hex8 and Tet10: force and moment about the origin of the structure's load vector against the integrals by hand, relative to `F` and `F` times 1.2 m | `<= 1e-12` | tolerances: only rounding separates the two | 1e-15 | 1e3 | code verification |
| C2 | a4 | the root clamped, the oblique traction: force and moment of the reactions against the applied ones, relative | `<= 1e-8` | tolerances: two routes | 1e-11 | 1e3 | code verification |
| P1 | a3 | the nodal masses, Hex8 and Tet10: sum against `rho V`; all positive; exactly on the nodes at x = L; Hex8 with unequal cells: each against the tributary share by hand | `<= 1e-12`; 0 nodes wrong | as C1 | 1e-15 | 1e3 | code verification |
| P2 | a3 | library: gravity, centrifugal and Euler load vectors and the mass matrix of a model with nodal masses less those without, against `m g`, `m omega^2 r`, `-m a x r` and `m` on the diagonal, relative | `<= 1e-12` | as C1 | 1e-15 | 1e3 | code verification |
| E1 | a2 | a block of density 0 without loads: the `.vtu` against that of the case on a mesh of the bar alone | equal bytes | acceptance ("give no stiffness") | equal | exact | code verification |
| R1 | a7 | refused at `load_only.<n>.element_set` with its line: a block that shares no node; an entry with one stray piece; an entry that touches only another entry; an entry of all elements. No file written | 4 of 4 | acceptance of F-1122 | 4 | exact | code verification |
| R2 | D6, D7 | refused at the key with its line: each of the four tables on a set that loses members; each of the ten tables named above; a side load on a block that shares one line of nodes; and the library's two refusals | 17 of 17 | "Refusals" above, D6 | 17 | exact | code verification |
| R3 | a1 | refused at the key with its line: unknown key; no `element_set`; a number for it; an unknown set; an element in two entries; an element without material; a shell element | 7 of 7 | "Refusals" above | 7 | exact | code verification |
| W1 | D7 | the report of each of the seven analyses has `load_only` with the mass, elements and shared nodes; that of the case without the key has none | 7 of 7; 0 | D7 | 7; 0 | exact | code verification |
| D1 | a9 | unedited: `solid_case_nl_transient_f1142`, `solid_case_part2_default_bits_f435`, `solid_case_advanced_default_bits_f435`, `si_solid_case_default_bits`, `si_solid_case_dynamic_default_bits`, `solid_case_nonlinear_default_bits_f973`, `solid_case_hyperelastic_default_bits_f621`, `solid_nl_transient_f1144` (`rcfd-mcp`) | pass | rule 3 | pass | exact | unchanged default output |
| D2 | a8, a9 | the schema digests, unedited: `solid_node_set_selectors_f1028`, `solid_rigid_modes_f1080`, and `s1_...` of D1's first file | pass | rule 3 | pass | exact | unchanged default output |
| D3 | a9 | `baseline_hashes`, `case_hashes_w48u`, `w48v_case_hashes`, unedited | pass | acceptance of F-1122 | pass | exact | unchanged default output |
| X1 | rule 7 | unedited: `rcfd-api`: `si_solid_case`, `si_solid_case_dynamic`, `solid_case_part2_f435`, `solid_case_fatigue_fields_f533`, `solid_case_reduction_keys_f889`, `set_inertia_f1068`, `feature_registry_f1108`, `feature_registry_f1112`, `feature_registry_f1113`; `--lib` of `rcfd-fem` and `rcfd-api`; `docs_site` and `solid_cli_f405` (`rcfd-cli`); `solid_tools_f405`, `region_roles_f1117`, `validate_case_f1032` (`rcfd-mcp`) | pass | rule 7 | pass | exact | unchanged default output |
| N1 | a6 | negative control of M1: the measured frequency against the bar without the mass (`kL = pi/2`), relative | `>= 1e-3` | the row M1 it controls | 0.45 | 450 | code verification (negative control) |
| N2 | a4 | negative control of C1: the moment when `F` is shared by the weights without the term in `b`, relative | `>= 1e-12` | the row C1 it controls | 0.1 | 1e11 | code verification (negative control) |
| H1b | D8 | on a scratch copy with the registry entry and the role row: which existing tests fail, by name | at least one, each named | the brief ("report that part as held") | 2 files | 2 | code verification |

No row is a validation: the acceptance claims no agreement with a measured case.

**Mutations** (rule 16), each on a `git archive` copy, made and run once:

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | `mass::consistent` leaves the nodal masses out | M1 (committed as `solid_case_load_only_f1122.mutation.patch`) |
| MU2 | `b = 0`: the moment is dropped | C1 |
| MU3 | the centrifugal load leaves the nodal masses out | S3 |
| MU4 | equal weights in place of D4 | S1 |
| MU5 | a part without shared nodes is skipped and not refused | R1 |
| MU6 | the check of the sets that lose members is removed | R2 |
| MU7 | the sign of the Euler load of a nodal mass | P2 |

### The registered run

`CARGO_TARGET_DIR` under the scratch folder, `CARGO_BUILD_JOBS=2`, release. Clippy on the new tests first. Built once with
`--no-run` (`rcfd-cli`, `rcfd-runner` and `rcfd-mcp` first), then each test once: the two new files, D1 to D3, X1; H1b and the
mutations; `rustfmt --check` on the tracked `.rs` files of `rcfd-fem` and `rcfd-api`; clippy of both with `--all-targets -- -D
warnings`; `git apply --check` on every tracked `*.mutation.patch`; `scripts/roadmap_proposals.py check`;
`scripts/process_report.py --check`. Then one hosted gate, whose result the lead reads.

## Decision rule

**Done** if every row with a limit holds in the one run with no amendment and each mutation is caught by what it names. An
amendment that only corrects a defective set-up is reported beside the result and leaves the decision to the lead.
**Partial** if a row is missed or a mutation survives; a miss is kept as an ignored `*_known_miss` test. **Todo** if the run
cannot be made. The role of D8 is no clause of the acceptance; held, it does not make the item partial, and the report says
that `validate_case` and `inspect_mesh` still give `deformable` for the set.

## What is not covered

The moments of the block's weight and its rotary inertia (D5). The ten refused tables, `[mass_properties]` on a load-only set
(it is no set of the structure, so it is refused as unknown), temperature loads, shells and beams as load-only elements. A
bending frequency. The key in the schema listing, the Studio inventory, the registry and the roles (D1, D8).

## Addendum 1: two rows of the first run stopped in their set-up; the corrected tests (2026-12-22)

Written after the one run of every registered test (library code of a0430f3f0) and before any corrected run and any
mutation. Every other row was met. The last member of R3 and the last member of W1 were **not measured**, because the test
itself failed before it:

- **R3, "a shell element"** (6 of 7 refusals met): the test gave its Shell4 block a thickness and wrote the mesh to a native mesh
  file, which stores no block property (`rcfdmesh` format 1) and refuses to write one. No case was read.
- **W1, "that of the case without the key has none"** (7 of 7 reports met): the test ran a static case with the bar and the block
  as two materials that share nodes. Its report is refused today, by code this item does not touch (`nodal average`: a node
  that joins two materials), so there was no report to look at.

Corrections, in the test file only: the Shell4 block is written without a thickness, which the refusal does not need, as it
comes before any stiffness; the case without the key is the modal analysis of the same mesh and materials, whose report
averages no stress. The limits stay: 7 of 7, and 7 of 7 with 0. The old tests stay as ignored records and the corrected ones
stand beside them with every member of the row. The library code is not changed. The corrected tests are run once.

For the reader of a two-material case: with the key the static report is written, because the block is no longer in the mesh.
