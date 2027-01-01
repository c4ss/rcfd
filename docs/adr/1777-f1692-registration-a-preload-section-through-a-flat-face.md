# ADR 1777: F-1692 registration: a section of a preload through the nodes of a flat face

Status: **REGISTERED 2026-12-31, written before any code of F-1692 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 6f82806f3, the branch of F-1679.

Size (agent): done; 0; 0; 0; 100000

Read: ADR 1697, 1748 and 1756; `preload.rs` and `mpc.rs` of `rcfd-fem`; `solid_case/flat_faces.rs`, `bodies.rs`, `before.rs` and `states_contact.rs`.

## The problem

A bolt cut in half by a symmetry plane has nodes of every section on that plane. ADR 1748 D7 refuses a section through the nodes of a flat face, so the plane can be held but can not grow. A user then finds the growth by hand from two runs, and has to do it again for every change.

## Why it may be taken

A section with the normal `n` makes each node `q` of it two, `q` and `p`, with `u_p - u_q = s n`; `s` is one number for the section. Let a linear row bind the node by `a . u_q`. For `a . n = 0`

`a . u_p = a . u_q + s a . n = a . u_q`

so the row holds for `p` as soon as it holds for `q`. The row stays as it is; a second one for `p` would say nothing new. The pull `P n` does no work on what the row binds, and the force of the row has no part along `n`. For `a . n` not 0 the row binds the opening of the section, and its force would mix with that of the bolt.

## Design

- **D1, taken:** a section through nodes of a linear row, if at every such node the coefficients of the row are at right angles to the normal of its section, within 1e-9 of their size. That is a `[flat_faces]` whose direction lies in the plane of the section, and a `[linear_constraints]` with such a direction, by the same code.
- **D2, refused:** any other row, with the node and the angle between its direction and the plane of the section. A tie binds all components, so it stays refused; the message keeps its words. A cyclic constraint stays refused by its name.
- **D3, the force of the face** acts on one node. That is one off every section if there is one, since a section takes no node with a nodal force.
- **D4, `force` in the report.** Its virtual motion moves both nodes of a pair.
- **D5, why `force` is null.** It is null where a `mortar` tie, the default method of `[ties]`, makes nodes of the face follow nodes off it (ADR 1748 D10); a contact does not do that, by small runs before this text. The entry then also has `force_why`, and `force_with_ties`: the given force and what all constraints do on a motion of 1 along the direction that they allow. For a free face that is `given_force` to rounding.
- **D6.** `--check` and the run ask the same function. A case without a section on such a row keeps its files bit for bit.

## Checks

New file `crates/rcfd-api/tests/solid_case_section_on_flat_face_f1692.rs`. The model: two plates and a bolt with a head, clamped through a hole with clearance, in tetrahedra of ten nodes from a mesh file. It is cut by the planes `x = 0`, held, and `y = Y`, free, which halves the bolt and its section. The temperature is even, with tables of `expansion` and `youngs_modulus`; bolt and plates differ in both. `P` is the preload.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A contact, preload and heat: the free plane against the interpolation to no force between two runs with the plane held 1 % on either side of the growth found: growth, displacement and stress at every node | 1e-5 of the largest value | limits of check E of ADR 1748 | 1e-8 | 1000 | code verification |
| A2 in the same run: the force on the plane; the preload after the tightening | 1e-6 of `P` | springs in line; D4 | 1e-9 | 1000 | code verification |
| A3 the plane held at 0 | a force on it above 0.1 of `P` | negative control | 1 | 10 | negative control |
| B the same with `condense = "on"` against A: displacement, force of the bolt | 1e-6 of the largest value; 1e-6 | ADR 1720 | 1e-9 | 1000 | code verification |
| C the full bolt, mirrored at `y = Y`, its far end the flat face: displacement at the nodes of the half; the force of the bolt, twice that of the half | 1e-6 of the largest value; 1e-6 | symmetry | 1e-9 | 1000 | code verification |
| D ties in the place of the contacts, linear: interpolation between the plane held at 0 and at 0.1 mm | 1e-9 of the largest value | as check C of ADR 1748 | 1e-12 | 1000 | code verification |
| D2 the same with `method = "cg"` against `direct` | 1e-6 of the largest value | tolerance 1e-10 of the solver | 1e-8 | 100 | code verification |
| D3 a direction oblique within the plane of the section, against `[linear_constraints]` with the displacement found; the same for the direction of D | 1e-9 of the largest value | D1 | 1e-12 | 1000 | code verification |
| E `[fatigue.states]` with contact, a load and heat in one state, nothing in the other: each against its own static case, displacement, force of the bolt and on the plane | 1e-6 of the largest value; 1e-6 of `P` | as check D of ADR 1748 | 1e-9 | 1000 | code verification |
| F a force on the plane: that found | 1e-6 | D3, D4 | 1e-9 | 1000 | code verification |
| G directions along the normal and oblique to it, by both tables: refused with the angle; the check and the run say the same | equal | D2, D6 | met | exact | input refusal |
| H a mortar tie at the face: `force` null as before, `force_why`, `force_with_ties` | said; 1e-9 of the force of the held run | D5 | 1e-12 | 1000 | code verification |
| K every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

**Planted faults,** two patches: every linear row is taken (G must fail); the virtual motion leaves out the second node of a pair (A must fail).

**Decision rule.** Done when A to K hold on every system the pull request runs on, A3 misses as stated and both faults are caught; partial otherwise.

## Not covered

- A tie or a cyclic constraint at a section.
- A rigid set at a section.
- A flat face whose nodes all lie on sections or ties, with a `force`: refused as a nodal force on a section.

For the lead: roadmap entries

- F-1692: the proposal is `docs/roadmap/proposals/1777-F-1692.json`, written with the code.

## Amendment 1 (2026-12-31, before any run of the checks)

Reading for the test file showed that a case with `[preloads]` takes neither `[solver]` nor `[linear_constraints]` (`NOT_WITH_CONTACTS` in `solid_case/bodies.rs`): such a case has a factor of its own. No limit changes.

- **D1:** in a case file the rule serves `[flat_faces]`. A linear row of another origin is taken by the library function alone.
- **D2 of the checks** compared `cg` with `direct`, which no case can ask for. It becomes: a case with `[solver] method = "cg"` beside a flat face and a preload is refused as before, by the check and the run with the same words.
- **D3 of the checks** runs in the library: the model of the built case with the oblique flat face, against the same model with one linear row for each node and the displacement found as its value. G asks the library for the linear rows too.
- **D5 and H, both methods.** `force` is null with `node_to_surface` too, where tied nodes on the face follow nodes off it. H has two pairs of tied blocks with cells that do not match, each with both methods, under a load and a given force: both blocks end at the face; and one block ends there while the other goes on. The force told, by `force` or else by `force_with_ties`, is held against the balance of the whole body, the load and the sum of the constraint forces, within 1e-9 of the load. The held run of H falls away.

## Addendum 1 (2026-12-31): the first run

Hosted run 52993341395 (Linux, commit 641dda53a). Held: A2, C, E, F and H. A3, B and D2 were not reached. Missed:

- **A, displacement: 6.4e-5, limit 1e-5;** the growth held (4.9e-7). The two held runs lie 1 % of the growth to either side, 690 N each, and a contact does not follow a straight line over that. That is the error of the reference and not of the free run, as far as the numbers tell; the next run judges it. The two runs now lie 0.1 % to either side. **The limit stays.** New, before its run: **A4,** the plane held at the very growth found: no force on it within 1e-6 of `P`, displacement and stress within 1e-6 of the largest value (the same equations, estimate 1e-9, code verification).
- **D and D3 did not start:** the set under the head had faces over the hole, where a tie finds no surface. A fault of the test's mesh; the set now ends at the hole. A contact has nothing opposite there and so loses nothing.
- **G, a fault of the program:** the oblique direction was refused with the right words at `contacts` and not at `preloads.p`. The rows of an oblique face are added after the sections have been looked at. The sections are now looked at once more with them.

## Addendum 2 (2026-12-31): the cause of A, and the references of A and D

The cases of the test were run as a program on Windows. **What addendum 1 supposed of A is wrong.** Steps of 1, 0.3 and 0.1 % gave the same 6.2e-5, so it is no matter of a straight line.

- **The cause is the reference.** A preload is two solves: the bolt is tightened to its force, then its length is locked and the loads act. While it is tightened every held value is 0 (ADR 1697). A free plane grows then too, by the push of the bolt's force; one held at a value stays at 0. The same preload so locks another length: 2.46593e-5 m with the plane held, 2.46669e-5 m with it free. The free plane is right, as the full bolt of check C shows.
- **A and D now** give the held runs the preload that locks the length of the free run, found by a straight line between two; the length is met to 1.8e-10 (A) and 2e-15 (D). The steps of A are 1 % again, as registered. A4 also compares the force of the bolt. **D4** is the same for the ties, limit 1e-9.
- **D compares the displacement** with the interpolation, and the stress with the run held at the growth found (D4). Where two materials share a node the file has the stress of the one with the larger von Mises stress, which is no straight line; two such nodes of 913 changed their material between 0 and 0.1 mm.
- **D3** compares the two solves apart, each with the motion found in it. A linear row with a value keeps it while the sections are tightened, unlike a held value; no case file can ask for that together with a preload, so it is left.
- **The limits stay.** Found as a program, limits in brackets:

| Check | Value |
| --- | --- |
| A growth, displacement, stress | 3.6e-10, 6.2e-8, 2.2e-7 (1e-5) |
| A4 force on the plane, displacement, stress | 1.1e-11, 3.7e-11, 1.1e-10 (1e-6) |
| B displacement | 7.5e-15 (1e-6) |
| C displacement, force of the bolt | 4.9e-7, 6.2e-9 (1e-6) |
| D growth, displacement; D4 stress | 2.2e-15, 1.1e-14; 5.1e-14 (1e-9) |
| D3, greatest of all | 2.8e-14 (1e-9) |

E to H hold too. C has a margin of 2 where 1000 was expected: the two meshes are mirrored, but the contact is only converged to its tolerance. That is a supposition; the limit is met. The hosted runs decide.

## Addendum 3 (2026-12-31): the hosted runs

Runs 53004560315 (Windows) and 53004564330 (Linux), commit caa19319e, 13 test files: 98 tests passed on each, none failed, 3 are ignored as before. All eight tests of `solid_case_section_on_flat_face_f1692.rs` hold on both, with the limits as registered. The hosted log prints no values of a test that holds, so the numbers of addendum 2, from the same code on Windows, stand for them.

Still open: check K, every existing test, which the pull request runs, and the two planted faults, which it applies. Until then the item is partial.
