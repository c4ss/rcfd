# Brief: F-1536, gas properties by composition and temperature in the pipes (lead, 2026-12-27)

Branch: engine-pipe-gas
Items: F-1536
ADR: 1641
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 121175

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

> Gas properties by composition and temperature in the pipes, stacked on `engine-pipe-junctions`, own draft pull request. One gas description for the cylinder and the pipe, so that mass, energy and composition pass a valve without conversion; the common part lies below `rcfd-fv` and `rcfd-engine`, its place agreed with the agent of F-1525. Limits to register: the constant gas gives the numbers of pull request 1507 to rounding; contact surfaces between fresh and burnt gas without false pressure waves above a registered size, with the published method and its loss of conservation, if any, named; the speed of a wave in burnt gas against the closed form; the cost per cell and stage beside today's.

No edit of existing tests or goldens; hosted runs only through the draft pull request.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1629-f1512-registration-a-network-of-gas-exchange-pipes.md 22435
- crates/rcfd-fv/src/pipe1d.rs 37561
- crates/rcfd-fv/src/pipe_network.rs 24903
- crates/rcfd-fv/src/riemann.rs 19763
