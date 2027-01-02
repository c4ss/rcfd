# ADR 1894: F-1838 registration: a surface that is not closed or not turned alike is refused at the first try

Status: **REGISTERED 2027-01-02, before any code of F-1838 and before any run.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1838-faults-of-a-surface-first.md` ([the brief](briefs/f1838-faults-of-a-surface-first.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 0; 30955

## What there is (read from the code, not run)

`volume_mesh` makes the triangles of a surface anew and fills it. If that fails, it tries again with smaller edges, up to eight more times ([ADR 1760](1760-f1676-registration-the-volume-mesher-ends-with-a-mesh.md)), and then says "give a smaller size, or look for a very thin wall or a sharp corner there".

The filling refuses a surface at once that has open edges, edges with more than two triangles, triangles turned to different sides, sheets that touch in a point, or that is inside out as a whole. Smaller edges change none of these. So `volume_mesh` makes eight more surfaces, each with about four times the triangles, and ends with advice that cannot help. The lead saw 108 s and 247 s for this in a hosted run.

`surface_faults` names all of these but the last, with number and place.

**Callers.** Outside the tests `volume_mesh` has one: the family `surface` of `build_mesh`, which the command and the tool share. It asks `surface_faults` and turns the shells first, and refuses in its own words. So a user of the command or the tool never comes here with such a surface; who calls the library does.

## Design

- **D1, when.** After the first try has given no good mesh, `volume_mesh` asks `surface_faults` about the surface it was given. If there is a fault, it ends there. Not before the first try: so a surface that gives a mesh today cannot be refused, and nothing is computed twice where all is well.
- **D2, inside out.** If there is no fault but the surface encloses no positive volume, it ends there too.
- **D3, the words.** "no mesh after 1 try, and a smaller size cannot help: ", then each fault with its number, the place of the first one and what to do:

| Fault | What to do |
|---|---|
| a hole, open edges | close the surface there |
| edges with more than two triangles | leave one skin there |
| triangles turned to different sides | turn the piece on one side of these edges |
| sheets that touch in a point | part them, or join them along an edge |
| inside out | turn all triangles |

- **D4, what stays.** The words of `build_mesh`, of the filling and of a surface that crosses itself, and the message after the last try for a surface without a fault.

## Checks

New test: `crates/rcfd-mesh/tests/surface_faults_first_f1838.rs`, on a box.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| F1 | one triangle turned; one taken out; one more on an edge; two boxes that share a corner; all triangles turned | each refused with "after 1 try", the number of edges or points that follows by hand, a place on the fault to 1e-4 m, and its row of D3; no "smaller size" as advice | the lead's request | as stated | exact | code verification |
| F2 | a box with one side turned as a whole | 1 fault, the number of edges round the side | by hand | equal | exact | code verification |
| F3 | the same box without a fault | a mesh after one try | ADR 1760 | as stated | exact | unchanged default output |
| F4 | the existing tests of `volume_mesh` and of the family `surface` (`volume_tries_f1676`, `surface_volume_f1497`) | pass, none edited | rules | pass | exact | unchanged default output |

**Planted faults,** committed. M1: the question is asked only after the last try (F1 must fail). M2: inside out is not looked at (F1 must fail).

**Decision rule.** **Done** if F1 to F4 hold and both faults are caught.

## Amendment 1 (2027-01-02, before any code and any run)

"What there is" was wrong in one point, found while reading on: open edges and edges with more than two triangles do not run through nine tries. The remesher refuses them before the first filling, with "remesh needs a closed manifold surface (every edge used by exactly two triangles)". That is quick, but has no number and no place. The nine tries are for triangles turned to different sides, sheets that touch in a point, and inside out.

So D1 also holds where the remesher refuses the surface at the first try: `volume_mesh` then ends with the faults in the words of D3. `remesh` itself keeps its message. Row F1 is as it was.

## Addendum 1 (2027-01-02): results of run 53238254590 (`ubuntu-24.04`, on the join of the branches of ADR 1745, 1835 and 1844)

| Row | Result |
|---|---|
| F1 | **met:** all five surfaces are refused after 1 try with their number, place and advice. |
| F2 | **met:** 4 edges. |
| F3 | **met.** |
| F4 | **met:** none of the existing tests was edited. |

Both planted faults are caught. With M1 the same triangle took 9 tries until the refusal, with M2 the box that is inside out took 5 and was told to use a smaller size. The item is **done**.
