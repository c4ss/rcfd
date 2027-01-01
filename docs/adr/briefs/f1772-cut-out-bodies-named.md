# Brief: F-1772, the bodies of a cut-out named by the user

Branch: f1772-cut-out-bodies-named
Items: F-1772
ADR: 1828
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; -; -; -; 83129

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal The points below, as a branch from ee38e45be.

A piece with two bodies that touch, meshed again finer, is refused by `[cut_out]`: "one body of the cut-out lies in two of the finished run, which share no node". The two meshes differ a little at a sharp corner, so some points of one body lie inside the other. The user wants to name, for each body of the cut-out, the body of the finished run it belongs to. Its points are then looked up in that body only, at the nearest point where none of its cells contains them.

1. The form of the setting, in the style of `[cut_out]`. Without it every case keeps its bits and its refusals.
2. How far a point may lie from its body: a default limit with a reason, the largest distance with its place in the report, refused beyond it. A wrong pairing must not pass in silence.
3. Checks: two bodies with a gap-free contact and with a press fit; the piece meshed finer by 2 and by 3; displacement and temperature against the same piece with equal cells; a jump across the contact stays a jump; a swapped pairing is refused.
4. The refusal of today names the new setting as the way out.
5. Registration before the code. General cases only.

## Reading list

- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- crates/rcfd-api/src/solid_case/cut_out.rs 25825
- crates/rcfd-fem/src/sample.rs 13233
- crates/rcfd-io/src/vtu_read.rs 6417
- docs/adr/1741-f1659-registration-a-cut-out-of-a-solid-takes-the-displacements-of-a-finished-run.md 18163
