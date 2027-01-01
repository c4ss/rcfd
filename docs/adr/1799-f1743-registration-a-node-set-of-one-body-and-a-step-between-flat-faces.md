# ADR 1799: F-1743 registration: a node set of one body, and a warning for a step between two flat faces

Status: **REGISTERED 2026-12-31, written before any code of F-1743 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 544aefc43, the branch of F-1692.

Size (agent): done; 0; 0; 0; 100000

Read: ADR 0949, 1677, 1732, 1748 and 1777; `solid_case.rs`, `solid_case/flat_faces.rs`, `bodies.rs` and `mesh_order.rs`; `cmd_solid.rs`, `rcfd-mcp/src/solid.rs`, `rcfd-workspace/src/solid_run.rs`.

## The problem

Several bodies end on one plane, a symmetry plane that may grow, and each is to stay flat there by itself. A node set by box takes the nodes of every body in it. One `[flat_faces]` on that set forces all bodies to one movement. Two boxes beside each other cut a body in two: its end then gets a step between them, since each face has a displacement of its own. Both cases converge and nothing is said.

## Design

- **D1, `body` in `[node_sets.<name>]`:** a name or a list of names. The selector, whichever `by` says, then takes only nodes of these bodies. A name is that of a table `[bodies.<name>]`; or that of an element set of the mesh, for a file that holds several bodies. An unknown name is refused with the names there are, `[bodies]` first. A selection without a node of the body says so. Without the key neither the settings text nor the hash nor the set changes.
- **D2, the hint before the run.** Two flat faces whose directions are parallel, whose places along it overlap within 1e-6 of the size of the mesh, and which both hold nodes of one connected body: `--check`, `solid_check` and the run say before the solve that this body can get a step between them, and the ways out: one face for the body, by `body`.
- **D3, the warning after the run.** The report has the distance between the two faces along the direction, with the state where it is largest, if it is above 1e-6 of the larger of the two displacements.
- **D4, one face, several bodies.** `--check` and the run say as a note, not as a warning, that these bodies are forced to the same movement: it may be wanted. The report has `bodies` and `note` in the entry of the face. A face on one body keeps its entry as it is.
- **D5.** "Body" in D2 and D4 is a part of the mesh that hangs together by its cells; ties and contacts do not join two.
- **D6.** Nothing is refused by D2 to D4 and no result changes.

## Checks

New test files `solid_case_node_set_of_body_f1743.rs` in `rcfd-api` and `solid_flat_face_hints_f1743.rs` in `rcfd-cli`. The case: two blocks and a bar side by side, one length `L` along x, all ending on the plane `x = L`; the bar is held at both ends across x, has a preload cut whose plane holds nodes of that end, and all are heated by `dT`.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A1 one flat face for each body by `body`, all on one box: displacement of each block against `alpha dT L` | 1e-8 | closed form | 1e-11 | 1e3 | code verification |
| A2 the force of the bar against `P - E A alpha dT` (tightened cold, then held at that length), and its displacement on the plane against `L (alpha dT - nu sigma / E)`, `sigma` its stress | 1e-8 | closed form | 1e-11 | 1e3 | code verification |
| A3 A has no hint, no warning and no note | exact | D2, D4 | exact | exact | code verification |
| B one face on the whole box, `nu = 0`: the one displacement against `L dT sum(E A alpha) / sum(E A)`; the note names all three bodies in `--check` and the report, and there is no warning | 1e-8; said | closed form; D4 | 1e-11 | 1e3 | code verification |
| C two faces side by side on one block with different forces: the hint before the run; the distance in the warning against that of the displacements of the `.vtu` | said; 1e-3 (the digits printed) | D2, D3 | 5e-4 | 2 | code verification |
| C2 the same with two states: the warning names the state with the larger distance | said | D3 | met | exact | code verification |
| C3 the same with equal forces on equal halves: the hint, and no warning after the run | met | D3 | met | exact | code verification |
| C4 no hint: faces at the two ends of a block; faces across two directions; two bodies on one plane | none | D2 | met | exact | code verification |
| D `body` with each of the four selectors, with a list, with an element set of a single mesh: the nodes against those counted from the mesh | equal | D1 | equal | exact | code verification |
| E refused, at the key with its line: an unknown name (with the names there are), a selection without a node of the body, an empty list | met | D1 | met | exact | code verification |
| F without the key: no `body` in the settings text; the hash equal to a constant taken on the base | equal | D1 | equal | exact | unchanged default output |
| G `rcfd solid --check` as text and `--json`, and the run: hint and note | said | D2 to D4 | met | exact | code verification |
| H the existing tests, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

Planted faults: `body` is read and not used (A1 fails); the body is not asked for in D2 (A3 fails).

**Decision rule.** Done when A to H hold on every system the pull request runs on and both faults are caught; partial otherwise.

## Not covered

- Two flat faces on two bodies that a tie joins: the tie is then stretched and nothing says so.
- `validate_case` does not have the hint.
- The other tables that select by a box, such as those of `[layout]`.

## Amendment 1, 2026-12-31: the stored checksums of the settings list, check I

Written after the first hosted runs, 53035785042 (Windows) and 53035788126 (Linux), on 4028ba16c, which A to G passed on both. H failed: ten test files hold checksums of the settings list, and the list has the new key `body`. The design above did not say that these would change.

- **What changes:** 14 checksums in ten of the eleven files for which the maintainer has allowed this in general (2026-12-28): those of F-593, F-616, F-621, F-889, F-973, F-1010, F-1028, F-1074, F-1080 and F-1142. No other line, no limit, no calculated value.
- **Check I, new:** `i_the_old_checksums_without_the_key` takes `body` out of the list and then does what each of these tests does; every old checksum must come back. Limit: all equal. A run of this code as a program on Windows gave 11 of 11 equal.
- **Not covered by that permission:** the test `l_the_schema_gains_the_kind_and_two_texts` of F-1619 holds one more. It stays red until the maintainer has answered.

Failures of these two runs that do not come from this item: on Windows the test D1 of F-1144, which hashes the lines on stderr too, known since F-1632; on Linux the recorded output bytes on the skip list and check A of F-1680, on the base of this branch.

## Addendum 1, 2027-01-01: the runs of the checksums

On 240b004ad: 53048285596 (Windows) and 53048288408 (Linux), with the ten files of the checksums, check I and the tests of A to G.

| | Windows | Linux |
| --- | --- | --- |
| A to G and I | all pass | all pass |
| the ten files with the new checksums | all pass | all pass but three tests |

The three are `d1_case_files_without_the_keys` of F-616, `b0_case_files_without_the_table` of F-973 and `b1_case_files_keep_their_bits` of F-1142. They compare output bytes recorded on Windows and fail on Linux without this item too; the gate leaves them out there by its skip list (ADR 1418), a run of chosen tests does not. H is open until the pull request has run the whole list.
