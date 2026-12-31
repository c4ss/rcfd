# ADR 1738: Plan: what a design loop of solid parts is missing

Status: **ACCEPTED 2026-12-29 as a scope.** The maintainer asked for it, with the complaints of the design session as its justification. No code and no registration: each item registers its checks, with their sources and margins, before its first line of code, in the ADR named here.

Written by Claude Opus 5.6 (`claude-opus-5-6`), the lead. Rules: [agent-rules.md](../process/agent-rules.md), version 10.

## Where it comes from

A design session shaped a cast part that others press on, with the solid cases of a trial version. It wrote down what slowed it or was missing, with the cost of each. Its case, its meshes and its results stay in its own workspace. What enters rcfd are general abilities, judged on general cases.

| Complaint, in the order of its cost | What it cost | Answer |
| --- | --- | --- |
| Contact is slow | hours of computing for a few questions about one shape; a finer mesh does not fit in memory | F-1643 of ADR 1724, begun; amended below |
| Fatigue and contact do not go together | pass or fail of the part comes from a script over three runs | F-1656 of ADR 1737, begun; amended below |
| A life made of many different loads | the result rests on an assumed share of the cycles at the highest load | F-1658 |
| A small detail can not be cut out | the whole part again for every variant of a small detail; never with contact | F-1659 |
| Nothing says that a stress can not be trusted | a sharp notch read much safer than the same notch with its real radius, and nothing warned; many rounds ranked with values nobody could vouch for | F-1657 |
| One gap for the whole contact | a script and new meshes for about a dozen shapes that differ by micrometres | F-1660 |
| A long solid run can not be stopped and continued | a long run lost when memory ran short | F-1661 |
| A solid can not be shaped by its stress | drawing after drawing of one corner, each only moved the peak; no lighter shape found | F-1662, F-1663, F-1664 |

## What is there today

Looked up in the source, not only in the docs:

- **Error of the stress.** `rcfd_fem::estimate` recovers the stress by element patches and estimates the error in the energy norm (F-432, partial, with its misses on record). No solid case, report or result file reaches it.
- **Damage.** `rcfd_fem::fatigue` has rainflow counting and the linear damage sum (F-413). The case file has one pass of named states, counted as one cycle of its worst pair (F-1628).
- **Prescribed displacement.** `[constraints.<name>]` takes one `value` for a whole set. No way to give each node its own.
- **Gap.** `[contacts.<name>] gap` and `interference` are one length for each contact.
- **Stop and continue.** `rcfd solid` has `--out`, `--check` and `--json`. The contact solve can start from a kept state in the library (F-1615), which is most of what is needed.
- **Shape.** The adjoint of F-137 is for flow. A named surface can be reshaped by a few given numbers (F-1573, not done); nothing moves it by a stress, and nothing removes material.

## The items

Order: first F-1643, F-1656 and F-1657, since the first gives back the most time and the other two decide whether a number can be trusted. Then F-1658, F-1659, F-1661, F-1660, then the shaping.

### F-1657, ADR 1739: a solid result says how far its stress can be trusted

Size: small to medium, one pull request. Uses F-432 as it is.

- A point field with the likely error of the stress, from the difference between the recovered and the raw stress, relative to the stress there, on by a key. In the report: the relative error of the whole model, and for the largest stress its likely error.
- The place of the largest stress is judged. It stands on a re-entrant edge or corner of the mesh without a radius: the value grows with every finer mesh and means nothing, said so. Or it changes much within one cell: too coarse, said so.
- With `[fatigue]` the same for the smallest safety: the stress there and what its likely error makes of the safety.
- The estimate is no bound, and the text says it. The known misses of F-432 stay named.

### F-1658, ADR 1740: damage summed over blocks of different loads

Size: medium, one pull request after F-1628 and F-1640.

- `[[fatigue.blocks]]`: the states of the block, a factor for single loads, and a number of cycles. Each block has the amplitude and mean of its worst pair at a node, the strength at its temperature, and gives `n/N`; the damages are added.
- The report gives damage at the worst node with the share of each block, the life in passes through all blocks, and the factor on all loads at which the damage is 1, since a designer needs that and not only a damage.
- Two things must be decided by the user and are refused without: whether cycles below the endurance limit count (after a larger one they do), and the allowed sum if it is not 1.
- The large cycle between blocks, from the lowest state of one to the highest of another, is counted once for each pass and named, since a sum block by block misses it.
- The slope of the strength line may change with temperature, not only its height, and a block may have a temperature field of its own.
- Small cycles within a block stay with F-1579.
- With contact a factor on a load is no factor on the stress, so each block needs its own solves. That way comes when F-1656 is there; until then it is refused with this reason.

### F-1659, ADR 1741: a cut-out of a solid with the displacements of a finished run

Size: medium to large, one or two pull requests.

- `[cut_out]` names the result of a finished run and the surfaces of the finer mesh that are cut faces. Each node there takes the displacement of the finished run at its place, by the shape functions of the cell it lies in, not from the nearest node; the temperature is taken at all nodes.
- Loads and contacts that lie inside the cut-out are given again in the case. A load that the finished run had there and the cut-out does not have is told, as far as both name their surfaces alike.
- The check that makes it honest: on the cut faces the stress of both runs is compared, and the report says how far they differ. If they differ much, the cut is too close to the detail.
- A finished run with contact gives its deformed bodies like any other. A node outside the finished mesh by more than a stated distance is refused with its place; between flat and curved faces a small distance is normal.
- To settle first: whether the result file holds enough digits and the order of the cells, or whether a run writes a file of its own for this.

### F-1660, ADR 1742: a gap that depends on the place, and a body that starts open

Size: small to medium, one or two pull requests.

- `gap` and `interference` also take an expression of `x`, `y`, `z` in the language of the case file, or a table over one or two coordinates, also in cylinder coordinates about a given axis.
- It is evaluated at the points of the contact in the undeformed place. The report gives its smallest and largest value; a value larger than a stated share of the cell size is warned of, since such a shape belongs into the mesh.
- A body that touches nothing at the start and is held by nothing else is brought to touch by its load, instead of being refused. The way is chosen at the registration; what holds the body until then must carry no force in the result, and the report shows that. A body whose load moves it away from every contact is still refused. One mesh then serves loads in opposite directions.
- One mesh then serves a sweep over many shapes. With F-1643 the condensed bodies stay the same too, so such a sweep should cost little.

### F-1661, ADR 1743: a solid run can be stopped and continued

Size: medium, one pull request, after F-1643 because the kept state is its state.

- `rcfd solid --checkpoint` and `--continue-from`, named and meant as for `rcfd run`, and the same through the project tools and the runner. A stop asks the run to save and end.
- Saved are the displacements, the contact state, the locked preloads, and the place in stages, states and load steps; after each load step and after a number of updates, so that no more than a few minutes are lost. The factor is not saved; its size and what it costs to make again are told.
- A file of another mesh, material or constraint is refused by name. Other loads on the same mesh are allowed as a start and said so in the report; with friction the way counts, so there it is refused.
- One line before the solve says when memory will not suffice, from the estimate of F-1632.

### F-1662, ADR 1744: a surface that grows where the stress is high

Size: medium to large, one or two pull requests, after F-1573 and F-1657.

- From an existing mesh: a named surface moves outwards where its stress is above a target and inwards where it is below, a little in each round, until the stress along it is even or a limit holds it. Published as biological growth (Mattheck and others); no gradient is needed.
- Limits: faces that stay, smallest radius, smallest wall, largest move, volume held or not. Several load states: the largest at each place counts; with `[fatigue]` its safety in place of the stress.
- The mesh inside follows smoothly. A cell that would become bad ends the round with a message; a new mesh is the user's.
- It evens out a notch. It makes no new holes and finds no new layout; that is F-1663.

### F-1663, ADR 1745: a part cut out of a block by its loads

Size: large, two to three pull requests.

- A block, its held places, several load cases with weights, and a share of the volume: the material is kept where it carries, by a density for each cell with a penalty on in-between values, a filter that sets the smallest wall, and the largest stiffness as the aim. Places that stay full or empty are named sets.
- Linear and without contact: the forces of a contact come in as loads. The solver is `cg` on one mesh, since the matrix pattern never changes.
- It ends with a closed, smooth surface as a file and the report of F-1571 on it. The surface is the start of a design and not a finished part, and the report says that.

### F-1664, ADR 1746: such a part can be cast, stands heat and keeps its strength

Size: large, after F-1663. Split at its registration if the parts do not hold together.

- A direction in which the mould opens, one or two sided: no undercut, with a smallest draft.
- Heat stress from a given temperature field, whose load falls with the material that is removed.
- A limit on the stress in place of a share of the volume, which is the question a designer asks. It is the uncertain part: such limits are hard for the method, so its first registration is a study with an open end.

## Added 2026-12-30, from two new complaints

### F-1665, ADR 1747: fatigue at a node where two materials meet

Size: small, one pull request after F-1628, F-1640 and F-1645. It goes before F-1656, since every part with an insert stops at it.

- `[fatigue]` and `[fatigue.states]` refuse such a node today, because they average the stress over all cells at it. The static report already averages over each material alone, by `nodal_average_per_material`.
- Each material at the node is judged with its own stress and its own strengths, at the temperature there. The field shows the lower safety and the higher damage; the report names the material of the worst node.
- Said in the report: at the edge where a joint of two materials meets a free surface the stress grows with every finer mesh. F-1657 judges that place.

### F-1666, ADR 1748: a face that stays flat and moves freely

Size: small, one pull request.

- A node set whose nodes share one unknown displacement along a direction, free or under a given total force. Within the face the nodes move freely, which a rigid set does not allow. The library already solves linear equations between nodes.
- The report gives the displacement found and the force on the face. It serves a slice out of a long part or a row, also with heat, in static cases and in load states.
- Beside contact, preload and modes it is taken where the equations allow it, and refused by name elsewhere.

## Added 2026-12-31, from a complaint about memory

### F-1668, ADR 1750: a solid run holds a memory limit

Size: small, one pull request after F-1632.

- Two runs side by side brought a computer critically low on memory. The estimate of one was 4 times too low, since the preconditioner of `cg` was not counted; F-1632 counts it now. Nothing stopped the runs: `mem_mb` of a project run is only what the runner books.
- With `--max-memory`, or the same limit in the settings of a project run, a run does not start when its estimate is above the limit. A running one ends itself before it passes it, with a message and an exit code of its own, on Windows and on Linux.
- Together with F-1661 it can save its state before it ends. That is not part of this item.

### F-1670, ADR 1752: when a contact solve may start from the answer to a neighbouring load

Size: small, one pull request after F-1661. Closed by its study.

- A design loop solves one part under loads that differ little, so a start from the answer before seemed to save time. An earlier plan judged such a start by the spread that the overlap tolerance leaves between two fresh solves. That is withdrawn: it would have accepted another state without noticing.
- The answer is proven not to depend on the start only for contact with a rigid plane without friction, and no case file has one. Between two bodies one contact point near the border of two faces is enough for two states of equilibrium. Both meet every tolerance, and only a fresh solve tells them apart.
- So no start is offered, and the item closes with that answer. The refusal of other loads gives the reason and names the way that is left: loads as states of one case, which share the condensed bodies.

### F-1671, ADR 1753: a solid case with cg needs less memory

Size: small, one pull request after F-1668.

- The run of the complaint held far more at its peak than while it iterated. Most of that is not needed: a list with the level of every entry, indices of 8 bytes, the values before and after the factorisation side by side, and the whole stiffness matrix for the reactions alone.
- Every result keeps its bits, the time does not grow, and the estimate of F-1632 follows.

### F-1672, ADR 1754: tightening, loads and load states share one condensation

Size: small, one pull request after F-1656 and F-1669.

- With a preload the bodies are condensed twice, for the tightening and for the loads. After F-1669 that is three quarters of the matrix work of a bolted joint of 20 thousand nodes.
- The two matrices differ in the length of the section alone. When its unknowns are kept beside those of the contacts, one condensation serves both, and the load states too.
- Where the stiffness or the held unknowns differ, the bodies are condensed again, and the report says why.

## Amended: the two items already begun

No limit changes. What the complaints add goes into their registrations by amendment before the runs concerned:

- **F-1643:** its case of 60 thousand nodes is about the size where a designer waits longest today, so its time and memory are what counts, not those of the small cases. Friction decides whether it may be used at all, since the other contacts of such a part have it.
- **F-1656:** all bodies of one case are judged in one run, each with the strengths of its material, with contact, gap, preload, heat stress and strengths over temperature together; a general case with all of them at once is among its checks. The mean stress by von Mises and by Sines comes from the same run, with the lower safety as a field, since the lower one decides.

## Not taken

- An iterative solver for contact beside F-1643: wait for what F-1643 brings at 60 thousand nodes.
- Automatic refinement of a solid mesh by its error: the mesh comes from the user's mesher. The error field of F-1657 tells where.
- Critical planes for turning stresses: stays where F-1628 left it.

For the lead: roadmap entries

- New items F-1657 to F-1666, F-1668 and F-1670 to F-1672, with the texts of `scope-1738.py` of the lead's roadmap step. They depend on items that enter with that step (F-1571, F-1573, F-1579, F-1628, F-1632, F-1640, F-1643, F-1656), so they go in after them.
