"""ADR 1145 (F-1198): the process report reads a registration's table of checks: a `|` inside a code span, escaped or
not; a kind by a registered abbreviation; a kind given by an amendment to a table that has a column "kind", the later
statement winning. The rows are copied verbatim from the ADRs named in ADR 1144 (each at the commit ADR 1145 names).

    python scripts/test_process_report_f1198.py
"""
import os
import shutil
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import process_report as pr  # noqa: E402

# key: ADR number; first entry the header of its table of checks, then its rows
ROWS = {
    '1108': [
        '| Id | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |',
        '| C2 | `c2_uniform_gas_state_passes_unchanged`: Gauss donor 10 x 16 and the identical receiver faces, 5 bands, `rho = 1.1`, `p = 9e4`, `u_n = 120`, swirl `Gamma/r` with `Gamma = 60`, `u_r = 0`: every receiving face\'s `rho`, `p`, `u` | relative `<= 1e-9` (velocity relative to `|u|`) | tolerances.md, "agreement with a closed form", exact for the discrete problem | 1e-14 | 1e5 | code verification |',
        '| C4 | `c4_mixing_raises_the_entropy_flux`: two streams of one band (unequal `T` and `u_n`, swirl) and the C3 donor: `sum m (s_after - s_before) >= 0`, strictly positive for the non-uniform cases; the C2 uniform state: `|Delta| <= 1e-12` of `sum m |s|` | `>= 0`; `<= 1e-12` uniform | second law ([W] eq. (7) for `s`; [C] page 5: the mixed-out average introduces the mixing loss); tolerances.md rounding row for the uniform case | positive; 1e-15 | n/a; 1000 | code verification |',
        '| R1 | `r1_rothalpy_two_forms_of_wu_eq_9`: 200 faces of the C3 donor in a frame `omega = 300` (blade speed up to 300): `rothalpy(...)` (first form) against `h0 - omega r u_theta` (second form) | relative to `|h0|`: `<= 1e-12` | tolerances.md, two routes, rounding only | 1e-15 | 1000 | code verification |',
        "| D1 | `d1_downstream_velocity_constraint_satisfies_chima_eq_3`: C3 bands passed onto the receiver, interior states perturbed in `rho`, `u` (all components), `p`: for every face, `C1..C4` of [C] eq. (1) of the result about the mixed-out state, and `C5` of the result minus `C5` of the interior; the tangential and radial velocities against `Gamma/r_g` and `U_r` | `<= 1e-12` relative to `p` (C's) and to `|u|` (velocities) | tolerances.md, two routes (eq. (1) against eq. (3)), rounding only | 1e-14 | 100 | code verification |",
    ],
    '1107': [
        '| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |',
        '| A3 | c2, c3 | `a3_k6_exact_uniform_state_with_frame_walls`: K6 case, `face_integral = true`: `max_c max(|ux|, |uy|, |uz - 1|)` after 300 iterations | `<= 1e-8` (of U = 1) | ADR 0113 K6 (the limit registered there for this set-up); tolerance table, "Agreement with a closed form", exact for the discrete problem | 1e-12 (c2 point 2: closure to rounding; the linear solvers at 1e-12) | 1e4 | code verification |',
        '| A4 | c2 | `a4_face_integral_closes_every_cell`: library level on the FAN-01 B3 mesh, zone all, `cyclic_seams`, walls hub, shroud, blade: the offset of `add_frame_flux_with(.., integral = true, ..)` plus the inlet and outlet `F^int`; per cell `|sum_f s_cf off_f| / (|Omega| r_c sum_f |S_f|)` with seam faces counted once each (their partner\'s cell holds the other); also `|sum_i n_i/2 - S_f| / |S_f|` per face (the fan is the mesh\'s) | max `<= 1e-12`; `<= 1e-12` | ADR 0116 G2 ("per-cell closure of the frame flux <= 1e-12"); tolerance table, "Same discrete problem by two routes", rounding only | 1e-15; 1e-16 | 1e3; 1e4 | code verification |',
        "| N1 | c2 | negative control of A3 (`n1_k6_face_centre_walls_do_not_close`): K6 case with the table but `face_integral = false` | `max |u - U| >= 1e-8` | the row of A3, reversed | about 1e-4 (the closure of the probe, 1.5e-4, against K6's 7.4e-4 at 1.8e-2) | 1e4 | code verification |",
        '| R1 | c4 | `r1_refusals_keep_their_message`: (a) the FAN-01 B3 bladed MRF case without the table, (b) with the table and `patches = ["hub", "shroud"]` (blade left in the check): each refused at `sources.frame.zone` with the base\'s text `the boundary of an MRF zone (walls, symmetry planes and the interface to other cells) must be a surface of revolution about the rotation axis; the frame flux (Omega x r).S is <v> of |Omega||r||S| on a zone boundary face of patch \'<p>\' (limit 1e-6; cyclic seams need cyclic_seams = true)`, `<p>` = `blade` in (b) | 2 of 2 | the brief (c4); rule 3 | 2 of 2 | 1 | unchanged default output |',
    ],
    '1119': [
        '| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |',
        "| V1 to V4 | c3 | `|Lambda_1,inf(400, 800) - 100 lambda_1|` at `nu` = 0, 2, 5, 10 against Table 1 Case B (0.03516, 0.03622, 0.04074, 0.05049) | <= 5e-4 each | Banerjee and Kennedy 2014, Table 1 (p. 20), half a unit of the fifth printed decimal (D4) | 2.5e-4 (the mean rounding of a printed value; the solid's remainder below 1e-5) | 2 | code verification (a published benchmark solution) |",
        '| V5 to V8 | c3 | `|Lambda_2,inf(400, 800) - 100 lambda_2|` at `nu` = 0, 2, 5, 10 against Table 1 Case B (0.22035, 0.22526, 0.24950, 0.32120) | <= 5e-4 each | the same | 2.5e-4 | 2 | code verification (a published benchmark solution) |',
        '| P1 to P8 | c3 | `|Lambda_i,inf(400, 800) - Lambda_i,inf(200, 400)|`, modes 1 and 2 at the four speeds (the premise of D3) | <= 5e-4 each | the same band (D4) | 5e-5 | 10 | solution verification |',
    ],
    '1121': [
        '| id | clause | check (test) | limit | source of the limit | estimate | margin | kind |',
        '| A1 | c1, c2, c6 | rod, history `omega = 100 t` on `[0, 3]`; runs of 100, 200 and 300 steps (`omega` = 100, 200, 300): `max_k |N_k / (c (R^2 - r_mid,k^2 - h^2/12)) - 1|` over the 20 slabs, each speed (`a1_axial_force_at_each_speed`) | `<= 1e-6` | tolerances row "agreement with a closed form", exact for the discrete problem | 1e-7 (lag 3.2e-8 at `t = 1`, larger toward the tip) | 10 | CV |',
        '| G2 | c4, c5 | rod, `coriolis = true`, `spin_softening = true`, history `omega = 100 t`, 50 steps: the case\'s last displacement against the library run of the same model (`Integrator::new` with the two patterns and `with_rotation` of `coriolis_matrix` and `spin_softening_mass`) (`g2_case_equals_library_with_rotation`) | `max |diff| <= 1e-12 max |u|` | tolerances row "same discrete problem by two routes", rounding only | 0 | n/a | CV |',
        '| E1 | c10 | `times = [0.0, 1.0, 1.0]` refused at `transient.speed_history.times` with its line (`e1_non_increasing_time_refused`) | refused, path and line | the acceptance | refused | n/a | CV |',
        '| U1 | c12 | the existing tests that hold the bytes of case files with `[transient]` and the schema digests pass unedited in the gate run: `b1_case_files_keep_their_bits` and `s1_schemas_gain_only_the_new_keys` (f1142), `b0_case_files_without_the_table` and `s0_schemas_unchanged` (f973), `a1_schema_gains_only_the_new_keys` (f1028), `si_solid_case_dynamic` whole, `baseline_hashes` whole | pass | rule 3 | pass | n/a | UD |',
    ],
    '1134': [
        '| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |',
        '| G12 | p2, p3 | `Render.test_d4_the_text_of_the_new_parts`: inputs `only`, `select_base` are strings with default `\'\'`; the `issues` condition holds `!inputs.only && !inputs.select_base`; the last-green query holds `(.name \\| contains(", selected") \\| not)`; no `${{ inputs.` inside a `run:` block of `decide`; the run-name gives `Full gate` without inputs | all | brief, p3 ("does not open or close gate-failure issues", "does not move the last green gate") | all | exact | code verification |',
    ],
    '1143': [
        '| row | clause | check | limit | source of the limit | estimate | margin | kind |',
        '| A1 | c1 | the script lists every FAILED row of the four `times.tsv`, once each, with one class | listed = FAILED rows; sum of the class counts = listed | F-1191 acceptance ("the classes add up to the failed set") | 122 = 122 | 1 | CV |',
        "| B1 | (c), brief | `textdiff` of B1's Tet4 text, Windows against Linux; the Windows hash and length equal the record | verdict reported; hash and length equal `0xe741f54ce312ad4d`, 20588 | `si_beam_output_bytes` B1 (ADR 0423) | numbers | n.a. | UD |",
    ],
    '1110': [
        '| Id | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |',
        '| N1 | `n1_untripped_eq2_misses_ladson_cd0`: Eq. (2) against the same Ladson Cd | abs >= 0.0010 | the row of C4, the other way round | 1.96 x 10^-3 | 1.96 | negative control |',
        '| N2 | `n2_thin_airfoil_slope_misses_eq1`: `2 pi` per radian against Eq. (1) at 6 x 10^6 | relative >= 2 % | the row of C3, the other way round | 3.19 % | 1.6 | negative control |',
    ],
    '0741': [
        '| # | Check | Limit | Source of the limit | Estimate | Margin | Kind |',
        '| 12 | The reading R5 (the Studio uses the shared plan), with file and line | stated | the brief | stated above | - | reading, no run |',
    ],
    '0851': [
        '| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |',
        '| R11 | `cargo fmt`, `clippy`, `--lib`: no crate is touched | not run | rule 7 (asks them of the crates touched) | | | |',
    ],
    '0983': [
        '| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |',
        "| FB0, FBP, GP | c3 | T-H, lines 1378 to 1460 | ADR 0981's, unchanged | ADR 0697 D3; ADR 0694 | met (cited) | as ADR 0981 | code and solution verification |",
    ],
}
SEP = {k: "|" + "---|" * len(pr.cells(v[0])) for k, v in ROWS.items()}
HEAD = ("# ADR 0009: F-004 registration: x\n\nStatus: **REGISTERED 2026-12-16.**\n\n"
        "Rules: docs/process/agent-rules.md version 6. Brief: docs/adr/briefs/f004-work.md.\n\nSize (agent): done, 0, 0, 0, 1\n\n")
NAME = "0009-f004-registration-x.md"


def table(adr, *rows):
    return "\n".join([ROWS[adr][0], SEP[adr], *rows]) + "\n"


def kinds(*pairs):
    return "\n| Id | Kind |\n|---|---|\n" + "".join(f"| {i} | {k} |\n" for i, k in pairs)


class F1198(unittest.TestCase):
    def setUp(self):
        self.root = tempfile.mkdtemp()
        os.makedirs(os.path.join(self.root, "docs", "adr"))

    def tearDown(self):
        shutil.rmtree(self.root)

    def fails(self, text):
        with open(os.path.join(self.root, "docs", "adr", NAME), "w", encoding="utf-8", newline="\n") as fh:
            fh.write(HEAD + text)
        return [f for f in pr.sec_r(self.root, pr.load_adrs(self.root))[1] if f.startswith("r: kind")]

    def test_t1_pipes_in_code_spans_are_read_as_the_cells_written(self):
        for adr, kind in (("1108", "code verification"), ("1107", None), ("1119", None)):
            head, rows = pr.checks_table(table(adr, *ROWS[adr][1:]))
            for row in rows:
                self.assertEqual(len(row), len(head), row[0])
                if kind:
                    self.assertEqual(row[-1], kind, row[0])
            self.assertEqual(self.fails(table(adr, *ROWS[adr][1:])), [], adr)
        self.assertEqual([r[-1] for r in pr.checks_table(table("1107", *ROWS["1107"][1:]))[1]],
                         ["code verification", "code verification", "code verification", "unchanged default output"])
        self.assertEqual([r[-1] for r in pr.checks_table(table("1119", *ROWS["1119"][1:]))[1]],
                         ["code verification (a published benchmark solution)"] * 2 + ["solution verification"])
        head, rows = pr.checks_table(table("1121", *ROWS["1121"][1:3]))
        self.assertEqual([(len(r), r[-1]) for r in rows], [(len(head), "CV"), (len(head), "CV")])
        self.assertEqual(self.fails(table("1121", *ROWS["1121"][1:3])), [])

    def test_t2_an_escaped_pipe_in_a_code_span_is_read(self):
        head, rows = pr.checks_table(table("1134", ROWS["1134"][1]))
        self.assertEqual((len(rows[0]), rows[0][-1]), (8, "code verification"))
        self.assertIn('(.name \\| contains(", selected") \\| not)', rows[0][2])
        self.assertEqual(self.fails(table("1134", ROWS["1134"][1])), [])

    def test_t3_registered_abbreviations_are_read_and_an_unknown_one_fails(self):
        a1 = ROWS["1143"][1]
        self.assertEqual(self.fails(table("1143", a1, ROWS["1143"][2])), [])
        self.assertEqual(self.fails(table("1121", *ROWS["1121"][3:5])), [])
        for kind in ("SV", "CV (negative control)", "cv"):
            self.assertEqual(self.fails(table("1143", a1.replace("| CV |", f"| {kind} |"))), [], kind)
        for kind in ("VV", "CVX"):
            got = self.fails(table("1143", a1.replace("| CV |", f"| {kind} |")))
            self.assertEqual(len(got), 1, kind)
            self.assertIn(f"kind '{kind}' is not one of the four", got[0])

    def test_t4_an_amendment_gives_the_kind_of_a_table_with_the_column_the_later_winning(self):
        reg = table("1110", *ROWS["1110"][1:])
        self.assertEqual(len(self.fails(reg)), 2)
        first = kinds(("N1", "validation"), ("N2", "validation"))
        self.assertEqual(self.fails(reg + first), [])
        got = self.fails(reg + first + kinds(("N1", "a check")))
        self.assertEqual(len(got), 1)
        self.assertIn("N1", got[0])
        self.assertEqual(self.fails(reg + first + kinds(("N1", "a check")) + kinds(("N1", "validation"))), [])
        self.assertEqual(len(self.fails(first + "\n" + reg)), 2)

    def test_t5_a_backtick_without_its_closer_is_literal(self):
        row = "| Z1 | a lone ` backtick | 1e-6 | the row | 1e-7 | 10 | code verification |"
        head, rows = pr.checks_table(table("1108", row))
        self.assertEqual((len(rows[0]), rows[0][1], rows[0][-1]), (len(head), "a lone ` backtick", "code verification"))
        self.assertEqual(self.fails(table("1108", row)), [])

    def test_t6_an_escaped_pipe_outside_a_code_span_is_read(self):
        # ADR 1145 registration 2: ADR 0176, header line 118 and row P4 line 126, verbatim
        text = ("| Id | Check | Limit | Control |\n|---|---|---|---|\n"
                "| P4 | G4: mass balance | \\|m_in + m_out\\| <= 1e-3 max(\\|m_in\\|, \\|m_out\\|) | |\n")
        self.assertEqual(pr.checks_table(text), (["id", "check", "limit", "control"], [
            ["P4", "G4: mass balance", "\\|m_in + m_out\\| <= 1e-3 max(\\|m_in\\|, \\|m_out\\|)", ""]]))

    def test_n1_real_rows_that_are_checks_without_a_kind_still_fail(self):
        for adr, kind in (("0741", "reading, no run"), ("0851", "")):
            got = self.fails(table(adr, ROWS[adr][1]))
            self.assertEqual(len(got), 1, adr)
            self.assertIn(f"kind '{kind}' is not one of the four", got[0])
        amended = kinds(("FB0", "code verification"), ("FBP", "code verification"), ("GP", "code verification"))
        got = self.fails(table("0983", ROWS["0983"][1]) + amended)
        self.assertEqual(len(got), 1)
        self.assertIn("kind 'code and solution verification' is not one of the four", got[0])


if __name__ == "__main__":
    unittest.main()
