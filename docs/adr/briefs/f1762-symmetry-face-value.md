# Brief: F-1762, the value of a symmetry plane at the centre of its face

Branch: f1762-tangential-symmetry-face
Items: F-1762
ADR: 1818
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): done; 0; 0; 0; 50498

## Reading list

- docs/process/agent-rules.md 16513
- crates/rcfd-fv/src/bc.rs 23351
- crates/rcfd-fv/src/field.rs 10634

## Task

The task as the lead gave it on 2027-01-01, in short. ADR number 1818. The lead gave it in a message. The agent filed it here after the registration, because no brief file was issued; the Size (lead) line is the agent's.

Finding of F-1752 (ADR 1808): a symmetry plane gives its face the speed of the cell. On tetrahedra the centre of that face lies elsewhere than the cell centre, so a speed that changes along the plane comes out wrong. A plate that slides over fluid at rest shows a false cross flow of 1.4e-3 of its speed. Half models on tetrahedra have it.

1. Read on `main` what the face gets (velocity, pressure, k, omega, temperature), and whether `solver.symmetry_coupling` or F-1333 touches it. Name other boundary kinds with the same fault; do not repair them in this item.
2. A key, off by default and bit-identical when off: the value of the face from the cell value and the gradient along the plane, without the part normal to it.
3. Registration with limits before the code: a shear along the plane exact on tetrahedra, prisms and a tilted plane; half against whole channel on the same free mesh, laminar and turbulent; a wake as half model; a mesh with thin layers, where F-1747's correction ran away.
4. `simple` and `simplec` first; the others are wired or refused by name.

Added the same day: a turbulent channel of split bricks, where symmetry planes and periodic sides must agree, with a limit set before the code.
