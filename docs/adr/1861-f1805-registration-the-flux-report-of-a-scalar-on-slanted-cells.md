# ADR 1861: F-1805 registration: the flux report of a scalar on slanted cells

- Status: registered 2027-01-01, before any code of this item
- Item: F-1805
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`

Size (agent): one function, one test file; 0; 0; 0; 32000

Brief: [docs/adr/briefs/f1805-the-flux-report-of-a-scalar-on-slanted-cells.md](briefs/f1805-the-flux-report-of-a-scalar-on-slanted-cells.md)

## The fault

`reports.<name>.type = "scalar_flux"` sums `-D ds/dn |S|` over the faces of a patch, with the slope from the cell centre to the face, and adds the convection. Where the line `d` from the cell centre to the face centre does not stand square on the face, the equation has another part there: `D k . g`, with `k = S - d |S|^2 / (S . d)` and `g` the gradient in the cell (`diffusion::laplacian`, on faces with a given value). The report leaves it out, so it is not the flux that was solved, and the balance over all boundaries does not close. ADR 1797 repaired the same fault for the heat of a gas.

`k` lies in the face. So the part is `D |S| tan(a)` times the slope along the wall, with `a` the angle between `d` and the normal. It is zero where the cells stand square on the wall, such as prism layers and boxes, and where the value does not change along the wall.

## Design

- **D1.** `ScalarTransport::boundary_flux`, which the report, the balance and its scale read, adds that part on faces with a given value, with the gradient and the options (`gradient_*`, `periodic_scheme`) the equation takes.
- **D2.** Not with `upwind`, `central` and `blended`: the equation leaves the part out there, so the report is right.
- **D3.** A face with `|k|` below 1e-12 of its area counts as square: no bit moves on boxes and square layers.
- **D4.** No existing test, stored value or golden is edited. If one moves, the repair stops and the list goes to the maintainer.

**What can move, by reading.** Values of `scalar_flux` only, no field and no run. In the repository two tests read it, `rcfd-api/tests/scalars.rs` and `rcfd-fv/tests/species.rs`, both on boxes (D3). No example case and no golden does.

In a run in time and before a run has settled, the equation took the gradient of the iteration before; the report takes that of the values it reports. The two agree when the run has settled.

## Checks

Box of tetrahedra of ADR 1670 (`tests/tetrahedra_box`), 4 bricks a side.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| F1 | a value linear in all three directions put in, `linear_upwind`: diffusive flux through each of the six sides against the exact one | 1e-10 of the largest | least squares is exact for a linear field | not stated | code verification |
| F2 | solved, values on all sides not linear along them, a source, a flow through the box: fluxes of all boundaries minus the source | 1e-9 of the sum of the fluxes | the order of the lead; the sweeps go to 1e-12 | not stated | code verification (conservation) |
| F2c | F2 with the flux of before (`scalar::boundary_flux`) | at least 1e-4 | shows that F2 can fail | unknown | code verification (control) |
| F3 | F2 with each of `corrected`, `dropped`, Barth-Jespersen and with `upwind` | as F2 | D1, D2 | not stated | code verification (conservation) |
| F4 | wedges standing square on the wall, and a box: the flux of before | the same bits | D3 | exact | unchanged default output |
| F5 | the same wedges leaning by 20 degrees, uniform wall value: change of the wall flux | reported | | not stated | code verification |
| F6 | all tests and goldens that exist | unedited, green | D4 | not stated | unchanged default output |

**Planted fault.** The part with the other sign (F1 and F2 must fail).

**Decision rule.** Done when F1 to F4 and F6 hold.

**Not covered.** The heat through a wall with constant density (`heat_flow`, `EnergySolver::heat_flow_out`, `heat_flow_out_var`) has the same gap by reading. Many tests read it, so that is for the lead to decide. Whether the flux that was solved is a good one on steep cells is F-1802.

## Amendment 1 (2027-01-02): results

Hosted run 53240808197 (Ubuntu), a branch for measuring only, with the callers changed. Each row is a solved field whose exact flux is known; both fields have given values on all sides. "Straight" rises evenly in two directions, "curved" is `sin(pi x) sinh(pi z) / sinh(pi)`. The report of a scalar and the heat report have the same numbers.

| Mesh | Field | Wall | Today's report | With the part along the face |
|---|---|---|---|---|
| tetrahedra, 384 / 3072 / 10368 cells | straight | bottom | +19.6 / +19.3 / +19.9 % | 0 |
| | straight | top | +19.6 / +19.4 / +20.0 % | 0 |
| | curved | bottom | +1.0 / +0.4 / +0.1 % | +3.4 / +1.4 / +0.4 % |
| | curved | top | +1.9 / +5.2 / +2.5 % | -6.1 / -1.9 / -1.0 % |
| wedges leaning by 20 degrees, 512 / 2048 cells | straight | bottom and top | +14.6 / +14.6 % | 0 |
| | curved | bottom | +0.3 / -0.0 % | +0.4 / +0.1 % |
| | curved | top | -3.2 / -3.7 % | +0.3 / -0.1 % |

- Today's error on the straight field does not get smaller with finer cells. The repaired report has none there, and its error on the curved field falls with every finer mesh.
- **The repaired value is not nearer in every row.** On the curved field it is further off at the bottom on every mesh, and at the top on the coarsest tetrahedra. What is reported then is the flux that was solved, with the error of the solution on that mesh; today two errors cancel in part.
