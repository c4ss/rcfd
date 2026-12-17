# ADR 1221: The Thobois/Graftieaux axisymmetric valve, read and located (record)

Status: RECORDED 2026-12-16, a documents-only record of candidate item E1 of
[ADR 1220](1220-engine-milestone-scoping-record.md) (no F-number yet). It registers no check and runs nothing. It
answers the brief [engine-e1-valve-flow-reference-reading](briefs/engine-e1-valve-flow-reference-reading.md) under the
rules `docs/process/agent-rules.md`, version 6.

Written by Claude Opus 5.5 (`claude-opus-5-5`) on the branch `engine-e1-valve-flow-reference-reading`, based at
fb0aead18. Started by the lead on the maintainer's word of 2026-12-16 "yes, start the three stage-1 engine items"; that
word answers none of ADR 1220's open questions, and this record takes no maintainer decision.

Size (agent): done; 0; 0; 1; 60000. Actual: done; 0; 0; 1; about 75000 (the two sources, a third for the tumble
definition, the reading list).

## Sources read

All three were fetched on 2026-12-16 into the scratch folder, converted with `pdftotext -layout`, and the pages with
equations and figures were rendered with `pdftoppm` and read as images, because the text layer garbles the symbols.
Nothing below is from memory. No file of any source is committed.

| Key | Source | Fetched from | PDF sha256 | Terms as stated at the source |
| --- | --- | --- | --- | --- |
| TR | L. Thobois, G. Rymer, T. Soulères, T. Poinsot, B. Van den Heuvel, "Large-Eddy Simulation for the Prediction of Aerodynamics in IC Engines", CERFACS TR/CFD/05/92, 15 pages, the preprint of Int. J. Vehicle Design 39(4):368-382, 2005 (the issue numbers are from AX's reference list; the TR's header says "Vol. X, No. Y, 2005") | `https://cerfacs.fr/~cfdbib/repository/TR_CFD_05_92.pdf` (2 330 000 bytes) | `5f78cd3d50c875fe0905e4b5634c5ae888ca2055b16160c224e05f0bc931dbfe` | **None found.** The PDF states no licence. The repository's index pages `https://cerfacs.fr/~cfdbib/` and `.../repository/` returned HTTP 403 |
| AX | L. Villanueva, K. Truffin, J. Borée, M. Meldi, "Enhancement of Large Eddy Simulation for the prediction of an intake flow rig using sequential Data Assimilation", arXiv:2503.14977v1, 19 March 2025, 44 pages | `https://arxiv.org/pdf/2503.14977` (26 101 214 bytes) and the abstract page | `a53e4e40019ed35b46d5e2229d4ec3e176f6feaa8fd36fbb4417e7cca88d861f` | CC BY 4.0, from the abstract page's licence link `creativecommons.org/licenses/by/4.0/`. v1 is the only version |
| TH | A. Theodorakakos, "Numerical Simulation and Comparison of Different Steady-State Tumble Measuring Configurations for Internal Combustion Engines", Computation 2024, 12, 138, doi:10.3390/computation12070138 | `https://www.mdpi.com/2079-3197/12/7/138/pdf` (10 822 166 bytes) | `b9529e09218d2de4aa239c0637d006712b344b3aecc795dda3ab4a05b551f280` | CC BY 4.0, as printed on p. 1: "an open access article distributed under the terms and conditions of the Creative Commons Attribution (CC BY) license" |

Reading depth: TR in full (all 15 pages). AX: the title page, section 3.1 and 3.2 with Figs. 6 to 9 (pp. 14 to 17) and
the reference list in full; the rest (the ensemble Kalman filter method and its results) was searched for every
occurrence of valve, lift, discharge, mass flow, Reynolds, swirl and tumble, and holds no further value of the valve
case. TH: section 2 (pp. 2 to 4) and section 3.1 (p. 7).

Not read, and why:

- **Graftieaux et al. 2001**, the source both TR and AX cite for the measurements. AX gives it as L. Graftieaux,
  M. Michard, N. Grosjean, "Combining PIV, POD and vortex identification algorithms for the study of unsteady turbulent
  swirling flows", Meas. Sci. Technol. 12(9):1422-1429, doi:10.1088/0957-0233/12/9/307. The publisher's page says "The
  computer you are using is not registered by an institution with a subscription to this article"; no open copy was
  found by a web search. Its abstract, read on that page, speaks of PIV in a swirling flow, POD and vortex
  identification, and mentions no valve. TR cites the same journal issue under another title ("Combining LDA and PIV
  for Turbulence Measurements in Unsteady Swirling Flows", TR ref. 19). Whether that paper holds the valve LDA is
  therefore not known.
- **Thobois 2006**, PhD thesis, CERFACS, the source AX gives for the mass flow and the LDA (AX p. 15). A web search
  found no record or open copy.
- **Thobois et al. 2004**, SAE 2004-01-1854, which AX's Fig. 8 caption names as the source of the plotted LDA points.
  SAE papers are sold; not fetched.

## The geometry

All from AX, Fig. 6 (p. 15), whose table is printed inside the figure, and the text below it (p. 15). TR gives no
dimension of this case; it gives only "The diameter of the upstream pipe is multiplied by 3.5 through the step"
(TR p. 6, section 5).

| Symbol (AX) | Value | Located | Meaning as stated, or as read from the drawing |
| --- | --- | --- | --- |
| D_v | 40 mm | Fig. 6; text p. 15 | "the diameter of the valve" |
| D_p | 120 mm | Fig. 6; text p. 15 | chamber diameter; "the radius of the outlet chamber R = D_p/2 = 60 mm" |
| L_p | 500 mm | Fig. 6; text p. 15 | chamber length |
| L_e | 104 mm | Fig. 6; text p. 15 | "the length of the inlet pipe"; the origin is on the axis at the inlet plane |
| L_vh | 10 mm | Fig. 6; text p. 15 | "The head of the valve is at a distance L_vh = 10 mm from the end of the inlet pipe" |
| L_g | 92 mm | Fig. 6 only | drawing: length of the central guide body in the inlet pipe, from the inlet plane |
| D_g | 16 mm | Fig. 6 only | drawing: diameter of the guide |
| D_e | 9 mm | Fig. 6 only | drawing: the arrow spans the annular gap between the pipe wall and the guide, so the pipe bore would be D_g + 2 D_e = 34 mm. The arithmetic below supports this reading (the stated 65 m/s) |
| R_pe | 40 mm | Fig. 6 only | drawing: from the chamber's lower wall up to a dotted mark at the pipe's end. Not stated in words |
| R_ge | 3.5 mm | Fig. 6 inset only | drawing: a short step at the end of the guide, where the valve stem leaves it. Not stated in words |
| R_vs | 14.5 mm | Fig. 6 inset only | drawing: the radius of the concave fillet from the stem to the valve head |
| beta_vh | 44.75 deg | Fig. 6 inset only | drawing: the angle of the valve head's conical face (the seat face) |
| beta_vs | 21 deg | Fig. 6 inset only | drawing: an angle at the stem end of the fillet |

What is **not** given by either source:

- **The valve lift.** Neither source uses the word for this case (TR's "The valve lift is 8 mm", p. 8, is the third,
  two-port case). AX's L_vh = 10 mm fixes the valve's axial position against the pipe's end, which with the drawing
  fixes the opening, but the seat-to-face gap is not stated as a number.
- **The seat width and the inner seat diameter.** The pipe's end has a chamfer at about 45 deg in the drawing, which
  is not dimensioned. TR's C_D uses "A_R, Reference area based on the inner seat diameter" (TR p. 1, nomenclature),
  whose value is not given.
- **The stem diameter** as a number. If R_ge is the step from the guide's radius to the stem's, the stem is
  16 - 2 x 3.5 = 9 mm; this is a reading of the drawing, not a statement.
- No CAD or coordinate file is published by either source.

Consistency, my arithmetic (scratch script `calc/opp.py`, not committed): with the pipe bore 34 mm, D_p over the bore
is 3.529, which agrees with TR's "multiplied by 3.5". TR's measurement station "20mm from the cylinder head" (Fig. 5
caption, p. 8) equals AX's LDA plane x = 0.124 m less L_e = 0.104 m (AX Fig. 8 caption, p. 17). TR's text calls the same
station "0.33 x/D" (p. 7) with D the downstream diameter; 0.33 x 120 mm is 40 mm, and 20 mm / 0.33 is 60.6 mm, which is
R, not D. This is an inconsistency inside TR; the 20 mm is the value both sources support.

## The operating point, and the conflict

| Quantity | TR (Table 3, p. 7) | AX (p. 15 and 16) |
| --- | --- | --- |
| Gas | N2 (the code "can only simulate the gazeous phase", p. 4; the case 2 table says N2) | air as an ideal gas, M = 28.9 g/mol, mu = 1.82e-5 kg/(m s), Pr = 0.708, T = 295 K at the inlet |
| Mass flow | 0.015 kg/s | 0.055 kg/s, "as in the experiments by Thobois [2006]" |
| Reynolds number | 30000, from Eq. 3, Re = rho u D / mu = m D / (S mu), "D is the diameter of the inlet section" (p. 3) | 37500, "calculated using the diameter of the inlet annular duct" |
| Outlet pressure | 101300 Pa | 101325 Pa (wave-transmissive outlet) |
| Inlet bulk velocity | not stated | 65 m/s, uniform |
| Pressure loss | measured 1910 Pa, LES 1730 Pa (p. 7) | not given |
| Inlet temperature | "the experimental temperature of the fluid" (p. 4), not given | 295 K |

Both TR's LES and AX's LES say they reproduce the experiment's Reynolds number (TR p. 6: "the mass flow rate is chosen
to have the same Reynolds number as the experiments"), yet the mass flows differ by a factor 3.67.

**Resolution: none located. Recorded as unresolved.** Neither source states which of the two mass flows is that of
the measurements in a way the other does not contradict, and the thesis AX cites could not be read. The arithmetic
below, on located values only, says which pairing is self-consistent; it is evidence, not a located statement.

- AX is self-consistent: rho = 1.1939 kg/m3 at 101325 Pa and 295 K gives u_b = 65.17 m/s in the 706.9 mm2 annulus
  (stated 65), and Re = m D_e / (S mu) = 38477 with D = D_e = 9 mm (stated 37500, 2.6 % off). With the hydraulic
  diameter 18 mm it would be 76954, so AX's "diameter of the inlet annular duct" is the gap width D_e.
- TR's Re 30000 at 0.015 kg/s fits TR's Eq. 3 with D = 34 mm and S the full circle of 34 mm (30864, taking AX's
  air viscosity as a stand-in, since TR gives none). In AX's convention 0.015 kg/s gives Re 10494, and Re 30000 would
  need 0.043 kg/s.
- TR's measured C_D = 0.163 and loss 1910 Pa, put into TR's Eq. 1 with p_T = 101300 Pa, p_0 = p_T + 1910 Pa and
  gamma = 1.4, give the reference area A_R that each mass flow implies. At 0.015 kg/s: 1347 to 1385 mm2 (equivalent
  diameter 41.4 to 42.0 mm) for T_0 from 288 to 295 K, N2 or air. At 0.055 kg/s: 4941 to 5079 mm2 (79 to 80 mm), twice the
  valve's 40 mm and larger than the 34 mm bore. So **TR's C_D and loss belong to a mass flow near 0.015 kg/s, not
  0.055 kg/s**, if A_R is the inner-seat area as TR defines it. The equivalent diameter of about 42 mm is still 1.4 to 2 mm larger
  than D_v, so A_R is not fully explained by Fig. 6 either.
- The two LDA profiles agree in shape. TR Fig. 5 (p. 8) plots U/U_bulk with a peak near 13 at r/R about 0.5. AX Fig. 8
  (p. 17) plots u_x/u_b with a peak near 0.78 at the same place. The ratio, by eye, is about 16. The chamber's area over
  the annulus area is 14400/900 = 16.0. So TR's U_bulk is the chamber bulk velocity and AX's is the annulus bulk
  velocity, and both plot the same normalised data. This says nothing about the mass flow. These eye readings are not
  reference values.

## The measured values

| Quantity | Value | Located | Form |
| --- | --- | --- | --- |
| Discharge coefficient, measured | 0.163 (LES 0.175, "about 7.4 %") | TR p. 8, text | number |
| Discharge coefficient, definition | C_D = (m sqrt(R_g T_0) / (A_R p_0)) (p_0/p_T)^(1/gamma) {2 gamma/(gamma - 1) [1 - (p_T/p_0)^((gamma-1)/gamma)]}^(-1/2), citing Heywood (TR ref. 15) | TR Eq. 1, p. 3 | equation; p_0 the upstream stagnation pressure, p_T the total pressure (TR nomenclature, p. 1) |
| Global pressure loss, measured | 1910 Pa (LES 1730 Pa, 9 %) | TR p. 7, text | number |
| Static pressure along the axis | figure only, about 20 points from x/R = -1.5 to 3 | TR Fig. 6, p. 8 (the axis is labelled r/R; the text uses x/D) | figure |
| LDA axial mean and rms velocity, 20 mm below the head | figure only, U/U_bulk and u'/U_bulk against r/R | TR Fig. 5, p. 8 | figure |
| LDA axial mean velocity at x = 0.124 m and 0.126 m (the same points in both panels) | figure only, u_x/u_b against r/R | AX Fig. 8, p. 17 | figure |

Self-check of TR's Eq. 1 (my arithmetic): for an ideal isentropic nozzle of area A_R the throat mass flow is
A_R rho_0 (p_T/p_0)^(1/gamma) u_T with u_T^2 = 2 gamma/(gamma - 1) R_g T_0 [1 - (p_T/p_0)^((gamma-1)/gamma)], and the
equation as printed returns 1 for it (`calc/opp.py` asserts it to 1e-12). So the printed form is consistent, with the
factor (p_0/p_T)^(1/gamma) the inverse of the throat density ratio.

Nothing was digitised. AX's Fig. 8 is CC BY 4.0, so E4 may digitise it with the method and reading uncertainty in its
own reference-data part; TR's figures have no stated terms, so digitising them is a maintainer question (below).

## Swirl and tumble definitions, read and located

- **Swirl number** (a flux ratio, not an engine swirl ratio): TR Eq. 2, p. 3, citing Gupta, Lilley and Syred (TR
  ref. 14): S(x) = (1/R(x)) [integral_0^R integral_0^2pi rho u w r^2 dtheta dr] / [integral_0^R integral_0^2pi rho u^2 r
  dtheta dr], with u the mean axial and w the mean tangential velocity; "commonly ... at x = 1.75 bore from the cylinder
  head".
- **Tumble**, TH section 2 and 3.1:
  - Ricardo rig, Eq. 2, p. 3: N_T-R = 8 G / (m V_o B), with G the measured torque, B the bore and
    V_o = sqrt(2 DeltaP / rho) the velocity head; half the mass flow is used if only half the torque is measured.
  - FEV rig, Eq. 3, p. 3: N_T-FEV = C_T / C_A = 2 pi N R_MPR / C_A, with C_T the circumferential velocity at the mean
    paddle radius and C_A the axial velocity in the cylinder.
  - From a computed field, Eq. 4 to 6, p. 7: omega_Y = L_Y / I_Y about the axis through the centre of mass,
    L_Y = sum m_n [(z_n - z_cm) u_n - (x_n - x_cm) w_n] and, as printed,
    I_Y = sum m_n [(z_n - z_cm)^2 - (x_n - x_cm)^2], with R_MPR = 0.5 B in Eq. 3.
  - **Eq. 6 as printed has a minus sign where the moment of inertia about Y needs a plus**: from first principles
    I_Y = sum m_n r_perp^2 with r_perp^2 = (x_n - x_cm)^2 + (z_n - z_cm)^2. E2 should use the plus and cite this note.
- **Flow and discharge coefficients, incompressible form**, TH Eq. 1, p. 3: C_f = Q / (A_in.seat V_o) and
  C_d = Q / (A_v V_o), A_in.seat the inner seat area, A_v "the orifice area between the valve head and the valve seat".
- A swirl **ratio** (angular speed over engine speed) is not defined by any of the three sources.

## What E4 can be set up on

The lift is fixed in effect by the drawing (L_vh = 10 mm with Fig. 6), but the seat chamfer and the inner seat diameter
are not, and the operating point is unresolved. The setups that remain:

- (a) AX's operating point, 0.055 kg/s of air at 295 K, Fig. 6 geometry with the undimensioned chamfer fixed by a
  stated assumption in E4's registration; validation row: the axial mean velocity at x = 0.124 m against AX Fig. 8
  (CC BY, digitisable). No C_D row, since no C_D is known at this flow.
- (b) TR's operating point, 0.015 kg/s; validation rows: C_D 0.163 and the loss 1910 Pa. A_R must be assumed (the
  arithmetic above implies 42 mm), so the C_D row tests the assumption as much as the flow.
- (c) Both, as two runs: (a) for the velocity profile, and (b) for the loss of 1910 Pa only, which needs no A_R; C_D
  reported but not a validation row.

Recommended: (c). The profile and the loss are the two measurements whose operating point each source states for
itself, and the loss avoids the unknown A_R. It costs a second run of about 12 to 25 minutes (ADR 1220's E4 estimate).

## Open questions for the maintainer

1. E4's setup (it changes E4's acceptance, so it is not taken under rule 6): (a) AX's point, velocity only; (b) TR's
   point, C_D and loss; (c) both, velocity at AX's point and the loss at TR's point, C_D reported only. Recommended:
   (c).
2. TR has no stated terms (rule 6: a source whose terms cannot be obtained). (a) use TR's numbers (C_D, loss, Eq. 1,
   Eq. 2) as cited values only and digitise nothing from it; (b) also digitise its Figs. 5 and 6; (c) ask CERFACS.
   Recommended: (a). Single numbers and equations cited with their place are what rule 4 asks for, and AX's CC BY
   Fig. 8 covers the profile.
3. The measurement source (Graftieaux 2001, paywalled; Thobois 2006 thesis and SAE 2004-01-1854, not found or sold):
   (a) proceed without them, with the operating point unresolved; (b) the maintainer obtains one of them. Recommended:
   (a), with (b) welcome if a copy is at hand, since it is the only route to a located resolution.

## For the lead: roadmap entries

> Proposed status of candidate E1: done.

> Note: ADR 1221, 2026-12-16, done: the Thobois/Graftieaux axisymmetric valve's geometry (AX Fig. 6), operating points, measured Cd 0.163 and loss 1910 Pa located in TR/CFD/05/92 and arXiv 2503.14977; the 0.015 against 0.055 kg/s conflict is unresolved, with arithmetic that ties the measured Cd and loss to about 0.015 kg/s; tumble defined from Theodorakakos 2024 Eq. 2 to 6 (Eq. 6 sign corrected); lift, seat width and inner seat diameter not stated by either source.

> E4 acceptance, sharpened: the axial mean velocity at x = 0.124 m against arXiv 2503.14977 Fig. 8 at 0.055 kg/s, and the loss of 1910 Pa (TR/CFD/05/92 p. 7) at 0.015 kg/s, each within a band E4's registration fixes; Cd reported, not a validation row; subject to question 1 of ADR 1221.

No proposal file is written: the item has no F-number yet (brief, rule 9). The reference values are in
`docs/reference-data.d/1221-engine-e1.part`.

## Sources read (2026-12-16)

Added the same day, after `python scripts/process_report.py --check` named two citations of the record above without a
place in the same paragraph, and counted the record's words "from memory" (which say that nothing is). Nothing above is
changed. The places, one source to a line:

- arXiv:2503.14977 (AX): geometry Fig. 6 and text, p. 15; operating point pp. 15 and 16; LDA Fig. 8, p. 17.
- (Graftieaux et al., 2001), doi:10.1088/0957-0233/12/9/307: not read (paywalled); its abstract was read on the
  publisher's page.
- (Thobois, 2006), PhD thesis, CERFACS: not read (no copy found).
- TR/CFD/05/92 (TR): Eq. 1 to 3, p. 3; Table 3, p. 7; Figs. 5 and 6, p. 8.
- Theodorakakos, Computation 12:138 (TH), doi:10.3390/computation12070138: Eq. 1 to 3, p. 3; Eq. 4 to 6, p. 7.

## Answers of the maintainer (2026-12-16)

Written on the branch at the lead's instruction of 2026-12-16, which relayed the answer. The lead put the three open
questions above to the maintainer as:

1. What the steady valve-flow item checks; recommended: both, the velocity profile at 0.055 kg/s and the 1910 Pa loss
   at 0.015 kg/s, with the discharge coefficient reported but not checked.
2. The report with no stated terms; recommended: cite its numbers and equations only and digitise nothing from it.
3. The measurement papers; recommended: proceed without them.

The maintainer's answer, verbatim: "yes to all three valve-flow recommendations". So question 1 is answered (c),
question 2 (a) and question 3 (a).

By answer 1(c), the acceptance of candidate E4 is restated in its brief
[engine-e4-axisymmetric-valve-steady-flow](briefs/engine-e4-axisymmetric-valve-steady-flow.md), in the commit after this
one, in its acceptance and its /goal line and nowhere else: the axial mean velocity 20 mm below the head (x = 0.124 m,
arXiv 2503.14977 Fig. 8) at 0.055 kg/s, and the global loss against the measured 1910 Pa (TR/CFD/05/92 p. 7) at
0.015 kg/s, each within a band E4's registration fixes; the discharge coefficient is reported at 0.015 kg/s and is not
a checked clause. That restatement is the maintainer's, by this answer. By answer 2(a), nothing is digitised from
TR/CFD/05/92. By answer 3(a), the operating-point conflict stays unresolved as recorded above.

The lead's note, not the maintainer's word: the lift is not located (section "The geometry"). E4's brief therefore says
that its registration fixes the lift as a stated assumption before any run and reports the loss at two or more lifts.
This is an open point for E4's registration, not a settled one.
