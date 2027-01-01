# Brief: F-1790, a cut-out follows several states of the finished run

Branch: f1790-cut-out-states
Items: F-1790
ADR: 1846
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; -; -; -; 115497

The lead gave this work by message and approved the design. The agent put it on record here, so that the registration has a brief to cite.

/goal The points below, on the branch of F-1772.

`[cut_out]` puts one state of the whole model on the cut faces. A pressed-in ring sees several: press fit, load on, load off. The piece shall follow them in order, and the fatigue check shall see all states of the piece.

1. `[cut_out.states.<name>]`, one field for each state of `[fatigue.states]` or none. The path as today; no new kind of path.
2. States without friction first, usable by themselves.
3. Before friction is built: a measurement on a general ring, with and without friction in the whole model and in the piece, in all four pairs. How wrong is a piece with friction whose cut faces come from a whole model without? The log warns of that pair where `case` is given.
4. Displacement only; leave room for a temperature for each state.
5. Between states the cut faces go in straight lines. Show what one more state in between changes.
6. Registration before the code. General cases only.

## Reading list

- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- crates/rcfd-api/src/solid_case/cut_out.rs 28736
- crates/rcfd-api/src/solid_case/states_contact.rs 21726
- crates/rcfd-api/src/solid_case/fatigue_states.rs 16594
- docs/adr/1737-f1656-registration-fatigue-states-with-contacts-friction-and-preloads.md 15823
- docs/adr/1828-f1772-registration-the-bodies-of-a-cut-out-named-by-the-user.md 13127
