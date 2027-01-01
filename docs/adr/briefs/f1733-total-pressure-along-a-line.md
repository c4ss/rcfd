# Brief: F-1733, where along a duct the total pressure is lost

Branch: f1733-total-pressure-along-a-line
Items: F-1733
ADR: 1789
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; -; -; -; 76453

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal The points below, as a branch without a pull request.

1. From the `solution.vtu` of a finished run, without a new solve: the flow-weighted total pressure on a row of cuts along a line of points that the user gives, each cut across the line. The difference between two runs at the same place along the line.
2. The weight is the mass flow through the cut with its sign. The part that flows back is told, and so is the flow through each cut; its spread in a steady run is the measure of error.
3. A cut is limited to the duct the line runs through. What happens where two ducts join is said.
4. Static to total pressure by the relation of the run's own density setting. Where that is unknown it is refused with a sentence.
5. Polyhedra and tetrahedra. Cell values or linear reconstruction is chosen by a general case with a closed form.
6. General cases: a straight channel, a bent duct, a sudden enlargement as a report.
7. An argument or kind of an existing command and tool, no new tool. Text, JSON, CSV. A Studio screen is only named.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1682-f1597-registration-the-person-sees-and-follows-what-claude-reads.md 22526
- docs/process/tolerances.md 2978
- crates/rcfd-post/src/section.rs 9542
- crates/rcfd-workspace/src/windows/readings.rs 24894
