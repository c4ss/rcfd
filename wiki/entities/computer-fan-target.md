---
type: entity
tags: [fan, computer-fan, target, plan]
sources: [doc-fan-project-breakdown, doc-fan-measurement-protocol, doc-validation-data, doc-design-loop, doc-changelog, doc-milestone-fan, adr-thread-rom-reference-fan-and-c-grid, adr-thread-design-surrogate-and-fidelity, adr-thread-design-hypothesis-record, ref-martins-ning-2021-engineering-design-optimization, ref-frazier-2018-bayesian-optimization, adr-thread-fan01-design-point, adr-thread-turbomachinery-interfaces-and-blade-passages]
builds_on: [optimisation-basics, multi-fidelity-modelling]
created: 2026-11-22
updated: 2026-12-22
status: draft
---

# Computer-fan target (small axial fan, e.g. 120 mm)

**What it is:** the project goal of a parametric computer fan that Claude optimises over time, extending the FAN-01 milestone to "a fan model that predicts real-world behaviour" ([[doc-fan-project-breakdown]]).
**Where:** plan [docs/fan-project-breakdown.md](../../docs/fan-project-breakdown.md); measurement protocol [docs/fan-measurement-protocol.md](../../docs/fan-measurement-protocol.md); library `rcfd_mesh::fan`, `rcfd_api::design`.

## Details

- Scope: "axial or centrifugal, about 40 to 140 mm, 1 000 to 5 000 rpm, tip speed about 5 to 25 m/s (Mach below 0.1), chord Reynolds number about 2e4 to 2e5 ... working against a high-impedance system (heat sink, filter, grille). This is not FAN-01" ([[doc-fan-project-breakdown]]).
- 120 mm appears as the worked example: the protocol's pressure scale is "about 190 Pa for 120 mm at 2 000 rpm (U_tip = 12.6 m/s)" and a 120 mm fan at 2 000 rpm needs "about 9 mN m of torque" ([[doc-fan-measurement-protocol]]); the breakdown lists "Which fan to target first (axial 120 mm, centrifugal blower, other)" among what the user could decide ([[doc-fan-project-breakdown]]).
- Outputs per variant and condition: flow and pressure rise (and the operating point against a system impedance), shaft power and efficiency, noise, vibration, and their spread under manufacturing inaccuracy and ageing ([[doc-fan-project-breakdown]]).
- Validation data: "no open source is adequate as the first computer-fan reference case", so G2 needs a fan measured by the user ([[doc-validation-data]]). The protocol assumes a 5 % tolerance, giving about 1.7 % per measurement, until a registered limit replaces it ([[doc-fan-measurement-protocol]]).
- In 0.1.0, the parts not needing a converged fan solve exist: parametric blade geometry and sector meshes, tolerance tools, a reduced-order fan model, rotor-dynamics checks and a design ledger ([[doc-changelog]]).
- The fan objective of the design loop runs on the reduced-order fan only: "Every number is a model proxy: no measured fan data exists" ([[doc-design-loop]]).
- Status of the plan parts (2026-10-26 with later edits): B2, C6, D2 done; G3 exists; H3 done (F-698); everything else partial or missing ([[doc-fan-project-breakdown]]).

- The schema default `ComputerFan::default()` stalls in the reduced-order model; a usable default "needs a hub zero-lift angle of about 58 deg or more" (ADR 0639). Beside it, `ComputerFan::rom_reference()` (ADR 0643) is a 120 mm 7-blade fan that runs unstalled on [0.4, 1] q_f at 3000 rpm ([[adr-thread-rom-reference-fan-and-c-grid]]).
- Five opt-in C-grid constructions (S to S'''') mesh the reference and a second strongly staggered blade within 84.5 deg / 4.0 / 1000 (F-791 done). No case value exists yet (F-778) ([[adr-thread-rom-reference-fan-and-c-grid]]).
- The surrogate, the fidelity driver and the hypothesis record run on the reduced-order fan. GP/EI finds the grid optimum within 1 percent in 10 of 10 runs, and "+1 mm tip gap lowers eta_s by 7.39e-3 (confirmed, 'Not tested at cfd')" ([[adr-thread-design-surrogate-and-fidelity]], [[adr-thread-design-hypothesis-record]]).
- **State at d9f1af34a (2026-12-22):** FAN-01 now has a converged time march at its design point. It still misses the pressure rise by 46.15 Pa (80.31 against 126.46 Pa) and has the shaft power within its band (ADR 0831) ([[adr-thread-fan01-design-point]]). A blade of the computer fan can be meshed and loaded from a solid case file (F-593 done, ADR 0876) ([[adr-thread-turbomachinery-interfaces-and-blade-passages]]). The plan document itself is unchanged.
- **State of the reference rotor solve (2026-11-22):** on FAN-01, the public stand-in for the target fan, the solve does the measured rotor's work (Euler head 226.86 against 220.02 Pa over the measured span) and still misses the measured pressure rise by 52.47 Pa; whether the miss is the rotor's loss or the installation's recovery cannot be told from the LDA profiles, and F-882 and F-883 are entered to decide it (ADR 0765) ([[adr-thread-fan01-design-point]]). **At 2026-11-23 it is still not decided:** the measured casing pressure of F-883 puts the rotor's share at 32.26 Pa with a band of 29.19 Pa (ADR 0769), and the finer-mesh loss of F-882 extrapolates at an order outside its registered range (ADR 0768); the rig's rotor and inlet lose 26.85 Pa where the solve loses 62.87 Pa ([[adr-thread-fan01-design-point]]).

## Builds on

- [[optimisation-basics]]: the fan design posed as objective, design variables and constraints over a black-box analysis ([[ref-martins-ning-2021-engineering-design-optimization]] sec. 1.2).
- [[multi-fidelity-modelling]]: the reduced-order fan screens, CFD and measurement would confirm ([[ref-frazier-2018-bayesian-optimization]] sec. 5).

## Related

[[fan-01]], [[design-loop]], [[design-ledger]], [[simulation-milestones]], [[verification-vs-validation]], [[fan-passage-mesh]]

## Open questions

- Which fan to target first, whether the user supplies a measured fan, and whether to start structural/FSI coupling (E5) ([[doc-fan-project-breakdown]]).
- The comparison tolerance is "not set yet" ([[doc-fan-measurement-protocol]]).
