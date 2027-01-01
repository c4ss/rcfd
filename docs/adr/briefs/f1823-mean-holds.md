# Brief: F-1823, a hold by the mean of a set (ADR 1879)

Branch: f1823-mean-holds
Items: F-1823
ADR: 1879
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; 120000

The lead gave this work as messages; the agent filed it here. The reading list is the agent's, with the bytes of the parts that concern the item.

## Goal

From a user's complaint: a round ring pressed into a round seat with friction, in a cycle of load states. Nothing holds it exactly against a turn about its own axis, so one node was fixed in space. The body around it warms and moves, and the node drags the ring round against the friction.

Wanted:

1. First, as a part that can land alone: the report names the force of every fixed set for each state, with a warning when a set of a few nodes bears a noticeable share of the contact friction. No warning without friction, and the pass is named in a cycle.
2. A table of holds: a set, and the mean displacement along a direction or the mean rotation about one, one equation each, weighted by area or volume. In space, or relative to another body. Growth and a shift must not react.
3. With contacts, friction, `condense = "on"`, states and cycles. Cut-outs may come later and are refused until then.
4. The answer must not depend on the node or the stiffness of the helper spring of the solve.
5. The report has what each hold bears and its share, with a warning when it bears load.
6. General cases with known answers, a comparison of the node with the hold in a cycle without a limit on the outcome, and two planted faults. Small rotations only.

## Reading list

- crates/rcfd-fem/src/contact.rs 50000
- crates/rcfd-fem/src/contact/condense.rs 20000
- crates/rcfd-api/src/solid_case/bodies.rs 30000
- crates/rcfd-api/src/solid_case/states_contact.rs 20000
