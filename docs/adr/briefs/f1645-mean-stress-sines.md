# Brief: F-1645, the mean stress of a fatigue check jumps where a part turns from pulled to pressed (lead, 2026-12-28)

Branch: f1645-mean-stress-sines
Items: F-1645
ADR: 1726
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-28
Size (lead): not given; not given; not given; not given; 135530

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

The equivalent mean stress of `[fatigue]` is the von Mises stress with the sign of the hydrostatic part. Where that part passes zero the mean jumps from a large push to a large pull, and the safety with it. A user who compared the safety at 18 thousand nodes with a calculation of their own found the same temperatures, amplitudes and yield safety, and other mean stresses.

Wanted:

1. A third value of `fatigue.equivalent`, named by what it does or by the known criterion of Sines, with a primary source that was really read: the amplitude is the von Mises stress of the difference, the mean the sum of the three normal stresses of the mean tensor.
2. For `[fatigue.states]`, and for `mean_loads` and `alternating_loads` where it makes sense; refused elsewhere.
3. In the report the measure used at the weakest place and the mean of both measures there, and the number of nodes where they differ in sign.
4. The default unchanged, bit for bit.
5. Checks by hand: one axis (equal to today's), two equal axes, a mean of pure shear (0), a state near zero hydrostatic part (smooth), pressure alone.

An added value may move digests of the schemas in existing tests: say which, change none.

Base: the branch of F-1640 (afacff55e).

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1721-f1640-registration-fatigue-and-yield-safety-with-strengths-over-temperature.md 16734
- docs/adr/0449-f413-registration-stress-life-rainflow-miner.md 43005
- crates/rcfd-fem/src/fatigue.rs 46908
- crates/rcfd-api/src/solid_case/fatigue_states.rs 12370
