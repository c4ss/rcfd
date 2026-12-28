# Brief: F-1487, `res_p` of the coupled solver in a closed box without flux (lead, 2026-12-27)

Branch: f1487-res-p-closed-box
Items: F-1487
ADR: 1615
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 60000

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

> F-1487 (ADR 1615): its registration must state from which side bits may change (res_p is a reported number and a stop criterion: list by reading every existing test, golden and stored run that holds a coupled res_p or a coupled iteration count, before any code). If any of them would change, make it additive or opt-in instead and tell me.

## Reading list

- crates/rcfd-fv/src/coupled.rs 60000
