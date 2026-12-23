//! F-678 (ADR 1389): the consistent mass of a warping section whose shear centre is not its centroid. The rows M0, A, M2, O, V,
//! E, R, P, F, H, HP, T, TP, the element part of B0 and the negative control N of the registration. The test has its own
//! element, written from equations (3) and (4) of the ADR with an eight-point rule; every value is printed.

use rcfd_core::vec3::Vec3;
use rcfd_fem::beam_warping::{
    local_mass, modal_analysis, prestressed_modes, section_local_mass, section_local_stiffness, solve_static, Warping,
    WarpingHarmonic, WarpingHarmonicOptions, WarpingPrestress, WarpingSection, WarpingTransient,
};
use rcfd_fem::element::ElementMatrix;
use rcfd_fem::harmonic::HarmonicLoad;
use rcfd_fem::modal::ModalOptions;
use rcfd_fem::transient::TransientOptions;
use rcfd_fem::{BeamSection, BlockProperty, Constraint, ElementKind, Load, Material, SolidMesh, SolidModel};

/// Measured values against their limits; the test fails at the end if any missed. A value that is not finite is a miss.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn holds(&mut self, name: &str, ok: bool, detail: String) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(
            name,
            value.is_finite() && value <= limit,
            format!("{value:.4e} (limit <= {limit:e})"),
        );
    }
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(
            name,
            value.is_finite() && value > limit,
            format!("{value:.4e} (limit > {limit:e})"),
        );
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

const E: f64 = 2.0e11;
const NU: f64 = 0.3;
const RHO: f64 = 7850.0;
const KAPPA: f64 = 5.0 / 6.0;
const L: f64 = 3.0;
const N_EL: usize = 16;

/// ADR 0597 D5: the coupled Timoshenko-Rayleigh pinned frequency.
const OMEGA_T: f64 = 152.755814868645;
/// ADR 1389: the predicted lowest `omega^2` of the fork beam with 16 elements.
const W2_16: f64 = 2.333453717677e4;
/// ADR 1389: the predicted `omega` of A-S.
const OMEGA_S: f64 = 166.490009391631;

type Mat = Vec<Vec<f64>>;

fn rel(a: f64, b: f64) -> f64 {
    (a / b - 1.0).abs()
}

fn steel() -> Material {
    Material::isotropic_elastic(E, NU, RHO, 0.0).unwrap()
}

fn mono() -> (BeamSection, WarpingSection) {
    WarpingSection::monosymmetric_i(0.15, 0.012, 0.08, 0.008, 0.2, 0.006, KAPPA).unwrap()
}

/// The section of `mono` with `C_w` alone and its shear centre at `(y_0, z_0)`.
fn at(y_0: f64, z_0: f64) -> WarpingSection {
    WarpingSection::new(mono().1.c_w(), 0.0, 0.0)
        .unwrap()
        .with_shear_centre(y_0, z_0)
        .unwrap()
}

/// `n` elements over `L` from the origin along `axis`, section axis y along `e_2`; `backwards`: every element numbered from
/// its far node. Sets `all`, `x0`, `xl`, `mid`, `nodes`.
fn mesh_model(n: usize, axis: Vec3, e_2: Vec3, backwards: bool) -> SolidModel {
    let nodes: Vec<Vec3> = (0..=n).map(|i| axis.map(|a| a * L * i as f64 / n as f64)).collect();
    let mut mesh = SolidMesh::new(nodes).unwrap();
    let conn: Vec<usize> = (0..n)
        .flat_map(|i| if backwards { [i + 1, i] } else { [i, i + 1] })
        .collect();
    mesh.add_block(ElementKind::Beam2, conn).unwrap();
    mesh.set_block_property(0, BlockProperty::beam(mono().0, e_2).unwrap())
        .unwrap();
    mesh.add_element_set("all", (0..n).collect()).unwrap();
    mesh.add_node_set("x0", vec![0]).unwrap();
    mesh.add_node_set("xl", vec![n]).unwrap();
    mesh.add_node_set("nodes", (0..=n).collect()).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    m
}

/// The fork beam of ADR 0597: `u = 0` at node 0, `v = w = phi = 0` at both ends, warping free.
fn fork(n: usize) -> SolidModel {
    let mut m = mesh_model(n, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], false);
    for c in [0, 1, 2, 3] {
        m.add_constraint(Constraint::displacement("x0", c, 0.0)).unwrap();
    }
    for c in [1, 2, 3] {
        m.add_constraint(Constraint::displacement("xl", c, 0.0)).unwrap();
    }
    m
}

fn plain() -> Warping {
    Warping::new().block(0, mono().1)
}

/// Name, load point, `lambda_ref`, `omega_ref`, and `omega` as predicted by ADR 1389.
type Case = (&'static str, Option<[f64; 2]>, f64, f64, f64);

/// The three cases of ADR 0597.
const CASES: [Case; 3] = [
    ("S", None, 135.747863965, 166.799139498357, OMEGA_S),
    ("C", Some([0.0, 0.0]), 163.396623703, 161.354294924654, 161.053479097847),
    (
        "F",
        Some([0.0, 0.0718681318681]),
        126.453805543,
        168.883949617271,
        168.571223065673,
    ),
];

/// The warping and the pre-stress of a case at half its buckling load (the readings of ADR 0597).
fn loaded(point: Option<[f64; 2]>, lambda_ref: f64) -> (Warping, WarpingPrestress) {
    let q = [0.0, 0.0, -0.5 * lambda_ref * 1000.0];
    let mut l = fork(N_EL);
    l.add_load(Load::line_load("all", q)).unwrap();
    let r = solve_static(&l, &plain(), None).unwrap();
    let pre = WarpingPrestress::from_static(&l, &plain(), &r, [0.0; 2]).unwrap();
    let w = match point {
        Some(p) => plain().line_load_point("all", q, p),
        None => plain(),
    };
    (w, pre)
}

// ---------------------------------------------------------------------------------------------------------------------------
// The test's own element.
// ---------------------------------------------------------------------------------------------------------------------------

const GAUSS8: [(f64, f64); 4] = [
    (0.183_434_642_495_649_8, 0.362_683_783_378_362),
    (0.525_532_409_916_329, 0.313_706_645_877_887_3),
    (0.796_666_477_413_626_7, 0.222_381_034_453_374_48),
    (0.960_289_856_497_536_3, 0.101_228_536_290_376_26),
];

/// The deflection and the rotation at `x` of a Timoshenko element with end values `(d_0, r_0, d_1, r_1)`, from its closed
/// solution: `r = r_0 + a x + b x^2`, the shear strain `g = d' - r` constant, `g = -2 b EI/(k G A)`.
fn timoshenko(ei: f64, ks: f64, l: f64, x: f64, q: [f64; 4]) -> (f64, f64) {
    let [d0, r0, d1, r1] = q;
    // a l + b l^2 = r1 - r0;  d1 - d0 = (r0 + g) l + a l^2/2 + b l^3/3.
    let s = -2.0 * ei / ks;
    let b = (d1 - d0 - r0 * l - (r1 - r0) * l / 2.0) / (s * l - l.powi(3) / 6.0);
    let a = (r1 - r0) / l - b * l;
    let d = d0 + (r0 + s * b) * x + a * x * x / 2.0 + b * x.powi(3) / 3.0;
    (d, r0 + a * x + b * x * x)
}

/// `(u, v_c, w_c, phi, theta_y, theta_z)` at `x` for the 14 centroid unknowns `d` (equation (3) of ADR 1389).
fn fields(s: &BeamSection, sc: [f64; 2], l: f64, x: f64, d: &[f64; 14]) -> [f64; 6] {
    let ks = E / (2.0 * (1.0 + NU)) * KAPPA * s.area();
    let [y0, z0] = sc;
    let xi = x / l;
    let phi = d[3] * (1.0 - 3.0 * xi * xi + 2.0 * xi.powi(3))
        + d[6] * x * (1.0 - xi) * (1.0 - xi)
        + d[10] * xi * xi * (3.0 - 2.0 * xi)
        + d[13] * x * xi * (xi - 1.0);
    let (vs, tz) = timoshenko(
        E * s.i_z(),
        ks,
        l,
        x,
        [d[1] - z0 * d[3], d[5], d[8] - z0 * d[10], d[12]],
    );
    // In the x-z plane the rotation of the closed solution is -theta_y.
    let (ws, r) = timoshenko(
        E * s.i_y(),
        ks,
        l,
        x,
        [d[2] + y0 * d[3], -d[4], d[9] + y0 * d[10], -d[11]],
    );
    [d[0] * (1.0 - xi) + d[7] * xi, vs + z0 * phi, ws - y0 * phi, phi, -r, tz]
}

/// Equation (4) of ADR 1389 with the eight-point rule.
fn own_mass(s: &BeamSection, sc: [f64; 2], l: f64) -> Mat {
    let weight = [s.area(), s.area(), s.area(), s.i_y() + s.i_z(), s.i_y(), s.i_z()];
    let mut m = vec![vec![0.0; 14]; 14];
    for (g, w) in GAUSS8.iter().flat_map(|&(g, w)| [(g, w), (-g, w)]) {
        let x = 0.5 * l * (1.0 + g);
        let col: Vec<[f64; 6]> = (0..14)
            .map(|j| {
                let mut d = [0.0; 14];
                d[j] = 1.0;
                fields(s, sc, l, x, &d)
            })
            .collect();
        for i in 0..14 {
            for j in 0..14 {
                for f in 0..6 {
                    m[i][j] += 0.5 * l * w * RHO * weight[f] * col[i][f] * col[j][f];
                }
            }
        }
    }
    m
}

fn dense(a: &ElementMatrix) -> Mat {
    (0..14).map(|i| (0..14).map(|j| a.get(i, j)).collect()).collect()
}

/// The free unknowns of the fork beam in the order `7 node + component`, and the assembly of one element matrix over them.
fn assemble(n: usize, a: &Mat) -> (Vec<usize>, Mat) {
    let size = 7 * (n + 1);
    let mut full = vec![vec![0.0; size]; size];
    for e in 0..n {
        for i in 0..14 {
            for j in 0..14 {
                full[7 * e + i][7 * e + j] += a[i][j];
            }
        }
    }
    let held = [0, 1, 2, 3, 7 * n + 1, 7 * n + 2, 7 * n + 3];
    let free: Vec<usize> = (0..size).filter(|i| !held.contains(i)).collect();
    let out = free
        .iter()
        .map(|&i| free.iter().map(|&j| full[i][j]).collect())
        .collect();
    (free, out)
}

/// Gauss elimination with partial pivoting.
fn solve(a: &Mat, b: &[f64]) -> Vec<f64> {
    let n = b.len();
    let (mut a, mut b) = (a.clone(), b.to_vec());
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs())).unwrap();
        a.swap(c, p);
        b.swap(c, p);
        for r in c + 1..n {
            let f = a[r][c] / a[c][c];
            if f != 0.0 {
                for k in c..n {
                    let v = a[c][k];
                    a[r][k] -= f * v;
                }
                b[r] -= f * b[c];
            }
        }
    }
    for c in (0..n).rev() {
        let s: f64 = (c + 1..n).map(|k| a[c][k] * b[k]).sum();
        b[c] = (b[c] - s) / a[c][c];
    }
    b
}

fn times(a: &Mat, x: &[f64]) -> Vec<f64> {
    a.iter().map(|r| r.iter().zip(x).map(|(p, q)| p * q).sum()).collect()
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// The offsets and lengths of the rows E, R and P.
fn element_cases() -> Vec<(f64, [f64; 2])> {
    let z = mono().1.shear_centre()[1];
    [0.1, 0.7, 3.0]
        .iter()
        .flat_map(|&l| [[0.0, z], [0.03, 0.0], [0.03, z], [-0.05, -0.1]].map(|o| (l, o)))
        .collect()
}

fn library_mass(l: f64, o: [f64; 2]) -> Mat {
    dense(&section_local_mass(l, &mono().0, &steel(), &at(o[0], o[1])))
}

// ---------------------------------------------------------------------------------------------------------------------------
// The rows.
// ---------------------------------------------------------------------------------------------------------------------------

#[test]
fn m0_unloaded_frequency_against_the_coupled_closed_form() {
    let mut c = Checks::new();
    let r = modal_analysis(&fork(N_EL), &plain(), &ModalOptions::new(1)).unwrap();
    println!("omega^2 {:.12e}", r.eigenvalues[0]);
    c.at_most("M0 (acceptance)", rel(r.eigenvalues[0].sqrt(), OMEGA_T), 1e-4);
    c.finish();
}

#[test]
fn a_prestressed_frequencies() {
    let mut c = Checks::new();
    for (name, point, lambda_ref, omega_ref, predicted) in CASES {
        let (w, pre) = loaded(point, lambda_ref);
        let r = prestressed_modes(&fork(N_EL), &pre, &w, &ModalOptions::new(1)).unwrap();
        let omega = r.eigenvalues[0].sqrt();
        println!("{name}: omega {omega:.12}");
        c.at_most(&format!("A-{name} (acceptance)"), rel(omega, omega_ref), 1e-2);
        c.at_most(&format!("V A-{name} as predicted"), rel(omega, predicted), 1e-8);
    }
    c.finish();
}

#[test]
fn m2_two_offsets_against_the_closed_form() {
    let mut c = Checks::new();
    let w = Warping::new().block(0, at(0.03, mono().1.shear_centre()[1]));
    let r = modal_analysis(&fork(N_EL), &w, &ModalOptions::new(2)).unwrap();
    println!("omega^2 {:?}", r.eigenvalues);
    for (i, want) in [2.28723722481e4f64, 6.40375122619e4].iter().enumerate() {
        c.at_most(
            &format!("M2 mode {}", i + 1),
            rel(r.eigenvalues[i].sqrt(), want.sqrt()),
            1e-4,
        );
    }
    c.finish();
}

#[test]
fn o_v_order_and_predicted_eigenvalues() {
    let mut c = Checks::new();
    let mut last: Option<f64> = None;
    for (n, predicted) in [
        (8, None),
        (16, Some(W2_16)),
        (32, Some(2.333438206490e4)),
        (64, Some(2.333434933380e4)),
    ] {
        let w2 = modal_analysis(&fork(n), &plain(), &ModalOptions::new(1))
            .unwrap()
            .eigenvalues[0];
        let e = w2.sqrt() / OMEGA_T - 1.0;
        println!("n {n}: omega^2 {w2:.12e}, error {e:+.4e}");
        if let Some(p) = predicted {
            c.at_most(&format!("V {n} elements as predicted"), rel(w2, p), 1e-8);
        }
        if let Some(before) = last {
            let order = (before / e).log2();
            c.holds(
                &format!("O order at {n} elements"),
                order.is_finite() && order >= 1.9,
                format!("{order:.3} (limit >= 1.9)"),
            );
        }
        last = Some(e);
    }
    // The model of V1 of ADR 0553.
    let mut m = fork(N_EL);
    for comp in [0, 2, 4] {
        m.add_constraint(Constraint::displacement("nodes", comp, 0.0)).unwrap();
    }
    let r = modal_analysis(&m, &plain(), &ModalOptions::new(3)).unwrap();
    println!("V1 omega^2 {:?}", r.eigenvalues);
    c.at_most(
        "V V1 lowest as predicted",
        rel(r.eigenvalues[0], 2.333453717661e4),
        1e-8,
    );
    c.at_most(
        "V V1 second as predicted",
        rel(r.eigenvalues[1], 7.182275708795e4),
        1e-8,
    );
    c.finish();
}

#[test]
fn e_element_mass_against_the_own_integral() {
    let mut c = Checks::new();
    let mut worst = 0.0f64;
    for (l, o) in element_cases() {
        let (got, want) = (library_mass(l, o), own_mass(&mono().0, o, l));
        for i in 0..14 {
            for j in 0..14 {
                worst = worst.max((got[i][j] - want[i][j]).abs() / (want[i][i] * want[j][j]).sqrt());
            }
        }
    }
    c.at_most("E largest scaled entry difference", worst, 1e-12);
    c.finish();
}

#[test]
fn r_rigid_motions() {
    let mut c = Checks::new();
    let s = mono().0;
    let (a, iy, iz) = (s.area(), s.i_y(), s.i_z());
    let mut worst = 0.0f64;
    for (l, [y0, z0]) in element_cases() {
        // Columns: three translations, the turn about the shear-centre line, about y and about z through node 0.
        let mut r = vec![vec![0.0; 14]; 6];
        for (o, x) in [(0, 0.0), (7, l)] {
            for k in 0..3 {
                r[k][o + k] = 1.0;
                r[k + 3][o + k + 3] = 1.0;
            }
            r[3][o + 1] = z0;
            r[3][o + 2] = -y0;
            r[4][o + 2] = -x;
            r[5][o + 1] = x;
        }
        let m = library_mass(l, [y0, z0]);
        // Per rho l.
        let mut want = vec![vec![0.0; 6]; 6];
        want[0][0] = a;
        want[1][1] = a;
        want[2][2] = a;
        want[3][3] = iy + iz + a * (y0 * y0 + z0 * z0);
        want[4][4] = a * l * l / 3.0 + iy;
        want[5][5] = a * l * l / 3.0 + iz;
        for (i, j, v) in [
            (1, 3, a * z0),
            (2, 3, -a * y0),
            (2, 4, -a * l / 2.0),
            (1, 5, a * l / 2.0),
            (3, 4, a * y0 * l / 2.0),
            (3, 5, a * z0 * l / 2.0),
        ] {
            want[i][j] = v;
            want[j][i] = v;
        }
        for i in 0..6 {
            for j in 0..6 {
                let got = dot(&r[i], &times(&m, &r[j])) / (RHO * l);
                let scale = a * l.powi(i32::from(i > 2) + i32::from(j > 2));
                worst = worst.max((got - want[i][j]).abs() / scale);
            }
        }
    }
    c.at_most("R largest scaled entry difference", worst, 1e-12);
    c.finish();
}

#[test]
fn p_symmetric_and_positive_definite() {
    let mut c = Checks::new();
    let mut cases = element_cases();
    for l in [0.01, 0.1, 0.7, 3.0, 30.0] {
        cases.push((l, [0.0, 1.0]));
        cases.push((l, [-1.0, 2.0]));
    }
    let (mut symmetric, mut least) = (true, f64::INFINITY);
    for (l, o) in cases {
        let m = library_mass(l, o);
        let mut g = vec![vec![0.0f64; 14]; 14];
        for i in 0..14 {
            for j in 0..=i {
                symmetric &= m[i][j].to_bits() == m[j][i].to_bits();
                let a = m[i][j] / (m[i][i] * m[j][j]).sqrt() - dot(&g[i][..j], &g[j][..j]);
                if i == j {
                    // `min` would drop a NaN.
                    least = if a.is_nan() { a } else { least.min(a) };
                    g[i][i] = a.sqrt();
                } else {
                    g[i][j] = a / g[j][j];
                }
            }
        }
    }
    c.holds("P symmetric to the bit", symmetric, String::new());
    c.above("P least pivot", least, 0.0);
    c.finish();
}

#[test]
fn f_the_frame_and_the_node_order_change_nothing() {
    let mut c = Checks::new();
    let z = mono().1.shear_centre()[1];
    let t = 1.0 / 3.0;
    for (name, axis, e_2, backwards, z_0) in [
        ("along x", [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], false, z),
        ("oblique", [t, 2.0 * t, 2.0 * t], [2.0 * t, t, -2.0 * t], false, z),
        ("backwards", [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], true, -z),
    ] {
        let mut m = mesh_model(8, axis, e_2, backwards);
        for comp in 0..6 {
            m.add_constraint(Constraint::displacement("x0", comp, 0.0)).unwrap();
        }
        let w = Warping::new().block(0, at(0.03, z_0)).restrain("x0");
        let r = modal_analysis(&m, &w, &ModalOptions::new(3)).unwrap();
        println!("{name}: {:?}", r.eigenvalues);
        for (i, want) in [3.572683186659e3, 1.421734541636e4, 3.399250662330e4]
            .iter()
            .enumerate()
        {
            c.at_most(&format!("F {name}, mode {}", i + 1), rel(r.eigenvalues[i], *want), 1e-8);
        }
    }
    c.finish();
}

/// The equation of `7 node + component` in the numbering of the warping model.
fn equation(m: &SolidModel, h: &rcfd_fem::beam_warping::WarpingDofs, i: usize) -> usize {
    if i % 7 == 6 {
        h.equation(i / 7).unwrap()
    } else {
        m.dof_map().equation(i / 7, i % 7).unwrap()
    }
}

#[test]
fn h_harmonic_response_against_a_dense_solve() {
    let mut c = Checks::new();
    let m = fork(N_EL);
    let h = WarpingHarmonic::new(&m, &plain(), &WarpingHarmonicOptions::new()).unwrap();
    let omega = 0.9 * OMEGA_T;
    let l = L / N_EL as f64;
    let (s, ws) = mono();
    let (free, k) = assemble(N_EL, &dense(&section_local_stiffness(l, &s, &steel(), &ws)));
    let (_, mm) = assemble(N_EL, &own_mass(&s, ws.shear_centre(), l));
    let a: Mat = k
        .iter()
        .zip(&mm)
        .map(|(k, m)| k.iter().zip(m).map(|(k, m)| k - omega * omega * m).collect())
        .collect();
    let mut f = vec![0.0; 7 * (N_EL + 1)];
    f[7 * 5 + 1] = 1000.0;
    f[7 * 8 + 3] = 30.0;
    let own = solve(&a, &free.iter().map(|&i| f[i]).collect::<Vec<f64>>());
    let mut load = vec![0.0; h.dofs().n_equations()];
    for (i, v) in f.iter().enumerate() {
        load[equation(&m, h.dofs(), i)] = *v;
    }
    let r = h.response(&HarmonicLoad::real(load).unwrap(), omega).unwrap();
    let largest = own.iter().fold(0.0f64, |a, b| a.max(b.abs()));
    let worst = free
        .iter()
        .zip(&own)
        .map(|(&i, x)| (r.re[equation(&m, h.dofs(), i)] - x).abs())
        .fold(0.0, f64::max);
    println!("v(mid) {:.12e}", r.re[equation(&m, h.dofs(), 57)]);
    c.at_most("H response against the dense solve", worst / largest, 1e-8);
    c.finish();
}

#[test]
fn hp_prestressed_resonance() {
    let mut c = Checks::new();
    let m = fork(N_EL);
    let (w, pre) = loaded(None, CASES[0].2);
    let h = WarpingHarmonic::new(&m, &w, &WarpingHarmonicOptions::new().prestress(pre)).unwrap();
    let j = equation(&m, h.dofs(), 7 * 8 + 1);
    let mut load = vec![0.0; h.dofs().n_equations()];
    load[j] = 1000.0;
    let load = HarmonicLoad::real(load).unwrap();
    // 1/x is linear in omega^2 near its zero.
    let [(a, ra), (b, rb)] = [1.0 - 1e-4, 1.0 + 1e-4].map(|f| {
        let omega = f * OMEGA_S;
        (omega * omega, 1.0 / h.response(&load, omega).unwrap().re[j])
    });
    let omega = (a - ra * (b - a) / (rb - ra)).sqrt();
    println!("resonance {omega:.12}");
    c.holds(
        "HP the reciprocal changes sign",
        ra * rb < 0.0,
        format!("{ra:e} {rb:e}"),
    );
    c.at_most("HP resonance", rel(omega, OMEGA_S), 1e-6);
    c.finish();
}

/// 200 average-acceleration steps of `T/40` from `mode` at rest against `cos(n theta)`; the largest difference over the
/// largest entry of the mode.
fn free_vibration(tr: impl FnOnce(&TransientOptions) -> WarpingTransient, mode: &[f64], omega: f64) -> f64 {
    let dt = 2.0 * std::f64::consts::PI / omega / 40.0;
    let mut tr = tr(&TransientOptions::new(dt));
    tr.start(0.0, mode, &vec![0.0; mode.len()]).unwrap();
    tr.run(200).unwrap();
    let f = (200.0 * 2.0 * (0.5 * omega * dt).atan()).cos();
    let u = tr.displacement().unwrap();
    println!("cos(n theta) {f:.12}");
    let largest = mode.iter().fold(0.0f64, |a, b| a.max(b.abs()));
    u.iter().zip(mode).map(|(u, m)| (u - f * m).abs()).fold(0.0, f64::max) / largest
}

#[test]
fn t_transient_free_vibration() {
    let mut c = Checks::new();
    let m = fork(N_EL);
    let r = modal_analysis(&m, &plain(), &ModalOptions::new(1)).unwrap();
    let e = free_vibration(
        |o| WarpingTransient::new(&m, &plain(), &[], o).unwrap(),
        &r.modes[0],
        W2_16.sqrt(),
    );
    c.at_most("T free vibration", e, 1e-8);
    c.finish();
}

#[test]
fn tp_prestressed_transient_free_vibration() {
    let mut c = Checks::new();
    let m = fork(N_EL);
    let (w, pre) = loaded(None, CASES[0].2);
    let r = prestressed_modes(&m, &pre, &w, &ModalOptions::new(1)).unwrap();
    let e = free_vibration(
        |o| WarpingTransient::with_prestress(&m, &w, &[], o, &pre).unwrap(),
        &r.modes[0],
        OMEGA_S,
    );
    c.at_most("TP free vibration with the pre-stress", e, 1e-8);
    c.finish();
}

#[test]
fn b0_no_offset_keeps_the_bits() {
    let mut c = Checks::new();
    let (s, mat) = (mono().0, steel());
    for l in [0.1, 0.7, 3.0] {
        let (a, b) = (section_local_mass(l, &s, &mat, &at(0.0, 0.0)), local_mass(l, &s, &mat));
        let same = a
            .values()
            .iter()
            .zip(b.values())
            .all(|(x, y)| x.to_bits() == y.to_bits());
        c.holds("B0 bits of local_mass", same, format!("length {l}"));
    }
    c.finish();
}

/// The lowest `omega` of the fork beam with the element matrices `k`, `m`, by inverse iteration.
fn lowest(k: &Mat, m: &Mat) -> f64 {
    let (_, k) = assemble(N_EL, k);
    let (_, m) = assemble(N_EL, m);
    let mut x: Vec<f64> = (0..k.len()).map(|i| 1.0 + 0.1 * (i % 7) as f64).collect();
    let mut w2 = 0.0;
    for _ in 0..60 {
        let y = solve(&k, &times(&m, &x));
        let my = times(&m, &y);
        w2 = dot(&y, &times(&k, &y)) / dot(&y, &my);
        let norm = dot(&y, &my).sqrt();
        x = y.iter().map(|v| v / norm).collect();
    }
    w2.sqrt()
}

#[test]
fn n_the_old_mass_misses_the_acceptance() {
    let mut c = Checks::new();
    let (s, ws) = mono();
    let l = L / N_EL as f64;
    let k = dense(&section_local_stiffness(l, &s, &steel(), &ws));
    let old = lowest(&k, &dense(&local_mass(l, &s, &steel())));
    let own = lowest(&k, &own_mass(&s, ws.shear_centre(), l));
    println!(
        "own mass {:+.4e}, old mass {:+.4e}",
        own / OMEGA_T - 1.0,
        old / OMEGA_T - 1.0
    );
    c.above("N the old mass against the closed form", rel(old, OMEGA_T), 1e-4);
    c.finish();
}
