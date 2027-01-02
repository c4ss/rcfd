# Brief: F-1827, how the sides of a contact move against each other from pass to pass

Branch: f1827-how-the-sides-move
Items: F-1827
ADR: 1883
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-02
Size (lead): not given; -; -; -; 39207

The lead gave this work by message, from a user's wish. The agent put it on record here, so that the registration has a brief to cite.

/goal After every pass of a cycle the program says, for each contact, by which shift and turn its first side moved against the second, since the start and since the pass before.

1. The best rigid motion by least squares weighted by area, with the centre it turns about, what it leaves as an rms, and the largest slip with its node; for every state, and the state where the change is largest.
2. In the line of the pass only the contact with the largest change; in the report all of them, also after the last pass of a cycle that did not repeat.
3. A turn that the points do not determine is not told as a number.
4. Going on from a saved state gives the same lines. What the file of a cycle needs goes into its form 3, the one of F-1826.
5. Nothing of this decides when a cycle repeats, and no result changes its bits.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1882-f1826-registration-the-swing-can-judge-that-a-cycle-repeats.md 10454
- docs/adr/1873-f1817-registration-a-cycle-goes-on-from-its-last-pass.md 12240
