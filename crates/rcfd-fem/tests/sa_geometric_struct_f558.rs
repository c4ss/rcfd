//! F-558 (ADR 0508): moment, shear and Wagner terms of the beam geometric stiffness and the t^2/12 rotation terms of the
//! shells, opt-in. Checks L1 to L5b, C1, H1 to H4, R1, R2, S1 to S5, N1 to N3 and the ignored record I1 of the registration.
//! Each registered run is made once; every value is printed.

use rcfd_core::vec3::Vec3;
use rcfd_fem::buckling::{factors, BucklingOptions};
use rcfd_fem::geometric::Prestress;
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{
    beam, shell, shell3, BeamSection, BlockProperty, Constraint, ElementKind, Load, Material, SolidMesh, SolidModel,
};
use std::f64::consts::PI;

/// Measured values against their limits; every value is printed, the test fails at the end if any missed. A value that is
/// not finite is a miss.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value <= limit;
        println!(
            "{name}: {value:.4e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value > limit;
        println!(
            "{name}: {value:.4e} (expected > {limit:e}) {}",
            if ok { "as expected" } else { "NOT AS EXPECTED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} <= {limit:e}"));
        }
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

const E: f64 = 2.0e11;
const NU: f64 = 0.3;
const KAPPA: f64 = 5.0 / 6.0;

fn steel() -> Material {
    Material::isotropic_elastic(E, NU, 7850.0, 0.0).unwrap()
}

// ------------------------------------------------------------------------------------------------------------ beams

const B: f64 = 0.01;
const H: f64 = 0.2;

/// `J` of the thin rectangle (arithmetic 1 of the registration).
fn rect_j() -> f64 {
    (H * B * B * B / 3.0) * (1.0 - 0.63 * (B / H) * (1.0 - B.powi(4) / (12.0 * H.powi(4))))
}

fn rect_section() -> BeamSection {
    beam::rectangle_section(B, H, rect_j(), KAPPA).unwrap()
}

fn local_vec(a: f64, b: f64) -> [f64; 12] {
    let mut f = [0.0; 12];
    f[4] = -a;
    f[10] = a;
    f[5] = -b;
    f[11] = b;
    f
}

#[test]
#[ignore = "H3 hand values wrong: record of the first run, amendment 2"]
fn h1_to_h4_r1_element_checks() {
    let mut c = Checks::new();
    let mat = steel();
    // H1: the Euler limit, uniform M_y = M.
    let stiff = beam::rectangle_section(B, H, rect_j(), 1e9).unwrap();
    let (l, mm) = (2.0, 7.0);
    let mut f = [0.0; 12];
    f[4] = -mm;
    f[10] = mm;
    let k = beam::local_moment_geometric_stiffness(l, &stiff, &mat, &f);
    let hand = [((3, 7), 1.0), ((9, 7), -1.0), ((3, 1), -1.0), ((9, 1), 1.0)];
    let mut worst: f64 = 0.0;
    for ((i, j), s) in hand {
        let want = s * mm / l;
        println!("H1 K[{i}][{j}] = {:.10e}, hand {want:.10e}", k.get(i, j));
        worst = worst.max((k.get(i, j) - want).abs() / (mm / l));
        worst = worst.max((k.get(j, i) - want).abs() / (mm / l));
    }
    c.at_most("H1 max |K - hand|/(M/L)", worst, 1e-7);
    // H2: Wagner.
    let (by, bz) = (0.7, -0.4);
    let (my, mz) = (3.0, 2.0);
    let mut f = [0.0; 12];
    f[4] = -my;
    f[10] = my;
    f[5] = -mz;
    f[11] = mz;
    let k = beam::local_wagner_geometric_stiffness(l, &f, [by, bz]);
    let bm = (by * my - bz * mz) / l;
    let mut worst: f64 = 0.0;
    for i in 0..12 {
        for j in 0..12 {
            let want = match (i, j) {
                (3, 3) | (9, 9) => bm,
                (3, 9) | (9, 3) => -bm,
                _ => 0.0,
            };
            worst = worst.max((k.get(i, j) - want).abs());
        }
    }
    println!("H2 beta M / L = {bm:.6e}");
    c.at_most("H2 max |K - hand|", worst, 1e-12);
    // H3: shear entries, Euler limit, V_y = 5.
    let vy = 5.0;
    let mut f = [0.0; 12];
    f[1] = -vy;
    f[7] = vy;
    let k = beam::local_shear_geometric_stiffness(l, &stiff, &mat, &f);
    let mut worst: f64 = 0.0;
    for ((i, j), s) in [((3, 8), 0.5), ((9, 8), 0.5), ((3, 2), -0.5), ((9, 2), -0.5)] {
        println!("H3 K[{i}][{j}] = {:.10e}, hand {:.10e}", k.get(i, j), s * vy);
        worst = worst.max((k.get(i, j) - s * vy).abs() / vy);
    }
    c.at_most("H3 max |K - hand|/V", worst, 1e-7);
    // H4: the sum of the three parts.
    let sec = rect_section();
    let mut f = local_vec(3.0, 2.0);
    f[1] = -1.5;
    f[7] = 1.5;
    f[3] = -0.5;
    f[9] = 0.5;
    let w = [0.7, -0.4];
    let all = beam::local_resultant_geometric_stiffness(l, &sec, &mat, &f, w);
    let p1 = beam::local_moment_geometric_stiffness(l, &sec, &mat, &f);
    let p2 = beam::local_shear_geometric_stiffness(l, &sec, &mat, &f);
    let p3 = beam::local_wagner_geometric_stiffness(l, &f, w);
    let mut worst: f64 = 0.0;
    let mut big: f64 = 0.0;
    for i in 0..144 {
        let sum = p1.values()[i] + p2.values()[i] + p3.values()[i];
        worst = worst.max((all.values()[i] - sum).abs());
        big = big.max(all.values()[i].abs());
    }
    c.at_most("H4 max |sum - parts|/max", worst / big, 1e-14);
    // R1: rigid rotation, translation rows, the equilibrated end forces of amendment 1.
    let (n, vy, vz, l) = (5.0, 2.0, -3.0, 2.0);
    let sec = beam::rectangle_section(B, H, rect_j(), KAPPA).unwrap();
    let f = [-n, -vy, -vz, 0.0, 0.0, 0.0, n, vy, vz, 0.0, l * vz, -l * vy];
    let mut k = beam::local_geometric_stiffness(l, &sec, &mat, n);
    let part = beam::local_resultant_geometric_stiffness(l, &sec, &mat, &f, [0.0; 2]);
    for (a, b) in k.values_mut().iter_mut().zip(part.values()) {
        *a += b;
    }
    let fv = [n, vy, vz];
    let mut worst: f64 = 0.0;
    for axis in 0..3 {
        let mut om = [0.0; 3];
        om[axis] = 1.0;
        // u_1 = omega x (L, 0, 0), theta = omega at both nodes.
        let u1 = [0.0, om[2] * l, -om[1] * l];
        let mut d = [0.0; 12];
        d[6..9].copy_from_slice(&u1);
        d[3..6].copy_from_slice(&om);
        d[9..12].copy_from_slice(&om);
        let kd = k.matvec(&d);
        let wf = [
            om[1] * fv[2] - om[2] * fv[1],
            om[2] * fv[0] - om[0] * fv[2],
            om[0] * fv[1] - om[1] * fv[0],
        ];
        for k in 0..3 {
            println!(
                "R1 axis {axis} comp {k}: node 1 {:.10e}, node 0 {:.10e}, omega x F {:.10e}",
                kd[6 + k],
                kd[k],
                wf[k]
            );
            worst = worst.max((kd[6 + k] - wf[k]).abs()).max((kd[k] + wf[k]).abs());
        }
    }
    c.at_most("R1 max |K_G rigid - omega x F|/max|F|", worst / 5.0, 1e-12);
    c.finish();
}

#[test]
fn l5b_skew_element_frame_invariance() {
    let mut c = Checks::new();
    let mat = steel();
    let sec = rect_section();
    let f = {
        let mut f = local_vec(3.0, 2.0);
        f[1] = -1.5;
        f[7] = 1.5;
        f[2] = 0.8;
        f[8] = -0.8;
        f[3] = -0.5;
        f[9] = 0.5;
        f
    };
    let w = [0.7, -0.4];
    let l = 2.0;
    let k0 =
        beam::element_resultant_geometric_stiffness(&[[0.0; 3], [l, 0.0, 0.0]], &sec, [0.0, 1.0, 0.0], &mat, &f, w)
            .unwrap();
    // The rotation about z by 45 degrees followed by the rotation about x by 30 degrees.
    let (c1, s1) = (std::f64::consts::FRAC_PI_4.cos(), std::f64::consts::FRAC_PI_4.sin());
    let (c2, s2) = (std::f64::consts::FRAC_PI_6.cos(), std::f64::consts::FRAC_PI_6.sin());
    let rz = [[c1, -s1, 0.0], [s1, c1, 0.0], [0.0, 0.0, 1.0]];
    let rx = [[1.0, 0.0, 0.0], [0.0, c2, -s2], [0.0, s2, c2]];
    let mut q = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            q[i][j] = (0..3).map(|k| rx[i][k] * rz[k][j]).sum();
        }
    }
    let rot = |v: Vec3| -> Vec3 { [0, 1, 2].map(|i| (0..3).map(|j| q[i][j] * v[j]).sum()) };
    let k1 = beam::element_resultant_geometric_stiffness(
        &[rot([0.0; 3]), rot([l, 0.0, 0.0])],
        &sec,
        rot([0.0, 1.0, 0.0]),
        &mat,
        &f,
        w,
    )
    .unwrap();
    let mut worst: f64 = 0.0;
    let mut big: f64 = 0.0;
    for i in 0..12 {
        for j in 0..12 {
            let mut s = 0.0;
            for a in 0..3 {
                for b in 0..3 {
                    s += q[i % 3][a] * k0.get(3 * (i / 3) + a, 3 * (j / 3) + b) * q[j % 3][b];
                }
            }
            worst = worst.max((k1.get(i, j) - s).abs());
            big = big.max(s.abs());
        }
    }
    c.at_most("L5b max |K_skew - Q K Q^T|/max|K|", worst / big, 1e-12);
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------ shells

fn tensor_x(n: f64, t: f64) -> [f64; 6] {
    [n / t, 0.0, 0.0, 0.0, 0.0, 0.0]
}

fn shell_mesh(kind: ElementKind, conn: Vec<usize>, nodes: Vec<Vec3>, t: f64) -> SolidMesh {
    let mut m = SolidMesh::new(nodes).unwrap();
    m.add_block(kind, conn).unwrap();
    m.set_block_property(0, BlockProperty::shell(t).unwrap()).unwrap();
    m
}

#[test]
fn s1_s2_n3_shell_element_entries() {
    let mut c = Checks::new();
    let (t, n) = (0.3, 11.0);
    let scale = n * t * t;
    // S1: Shell4, unit square, counter-clockwise.
    let quad: [Vec3; 4] = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
    let xi = [0usize, 1, 1, 0];
    let yi = [0usize, 0, 1, 1];
    let g = [[1.0, -1.0], [-1.0, 1.0]];
    let mm = [[1.0 / 3.0, 1.0 / 6.0], [1.0 / 6.0, 1.0 / 3.0]];
    let stress = tensor_x(n, t);
    let extra = shell::element_rotation_geometric_stiffness(&quad, t, &stress).unwrap();
    let mut worst: f64 = 0.0;
    for a in 0..4 {
        for b in 0..4 {
            let h = t * t / 12.0 * n * g[xi[a]][xi[b]] * mm[yi[a]][yi[b]];
            for r in 0..6 {
                for s in 0..6 {
                    let want = if r == s && (r == 3 || r == 4) { h } else { 0.0 };
                    worst = worst.max((extra.get(6 * a + r, 6 * b + s) - want).abs());
                }
            }
        }
    }
    println!("S1 entry node 0-0 {:.10e}, hand {:.10e}", extra.get(3, 3), scale / 36.0);
    c.at_most("S1 max |K - hand|/(n t^2)", worst / scale, 1e-12);
    // The rotated copy: Q K Q^T.
    let (c1, s1) = (0.6f64, 0.8f64);
    let q = [[c1, -s1, 0.0], [s1, c1, 0.0], [0.0, 0.0, 1.0]];
    let rot = |v: Vec3| -> Vec3 { [0, 1, 2].map(|i| (0..3).map(|j| q[i][j] * v[j]).sum()) };
    let rq = quad.map(rot);
    let tens = |s: &[f64; 6]| [[s[0], s[3], s[5]], [s[3], s[1], s[4]], [s[5], s[4], s[2]]];
    let ts = tens(&stress);
    let mut rs = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            for a in 0..3 {
                for b in 0..3 {
                    rs[i][j] += q[i][a] * ts[a][b] * q[j][b];
                }
            }
        }
    }
    let rstress = [rs[0][0], rs[1][1], rs[2][2], rs[0][1], rs[1][2], rs[2][0]];
    let extra_r = shell::element_rotation_geometric_stiffness(&rq, t, &rstress).unwrap();
    let mut worst: f64 = 0.0;
    for i in 0..24 {
        for j in 0..24 {
            let mut s = 0.0;
            for a in 0..3 {
                for b in 0..3 {
                    s += q[i % 3][a] * extra.get(3 * (i / 3) + a, 3 * (j / 3) + b) * q[j % 3][b];
                }
            }
            worst = worst.max((extra_r.get(i, j) - s).abs());
        }
    }
    c.at_most("S1 rotated copy max |K - Q K Q^T|/(n t^2)", worst / scale, 1e-12);
    // S2: Shell3.
    let tri: [Vec3; 3] = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let extra = shell3::element_rotation_geometric_stiffness(&tri, t, &stress).unwrap();
    let gx = [-1.0, 1.0, 0.0];
    let mut worst: f64 = 0.0;
    for a in 0..3 {
        for b in 0..3 {
            let h = t * t / 12.0 * n * 0.5 * gx[a] * gx[b];
            for r in 0..6 {
                for s in 0..6 {
                    let want = if r == s && (r == 3 || r == 4) { h } else { 0.0 };
                    worst = worst.max((extra.get(6 * a + r, 6 * b + s) - want).abs());
                }
            }
        }
    }
    c.at_most("S2 max |K - hand|/(n t^2)", worst / scale, 1e-12);
    // N3: zero pre-stress.
    let zero = shell::element_rotation_geometric_stiffness(&quad, t, &[0.0; 6]).unwrap();
    let z3 = shell3::element_rotation_geometric_stiffness(&tri, t, &[0.0; 6]).unwrap();
    c.holds(
        "N3 zero pre-stress gives a zero matrix",
        zero.values().iter().chain(z3.values()).all(|&v| v == 0.0),
        "exact",
    );
    // The shell mesh helper is also used to take the option through the assembled path below.
    let _ = shell_mesh(ElementKind::Shell3, vec![0, 1, 2], tri.to_vec(), t);
    c.finish();
}

fn grid(nx: usize, ny: usize, t: f64, tri: bool) -> SolidModel {
    let idx = |i: usize, j: usize| j * (nx + 1) + i;
    let mut nodes = Vec::new();
    for j in 0..=ny {
        for i in 0..=nx {
            nodes.push([i as f64 / nx as f64, j as f64 / ny as f64, 0.0]);
        }
    }
    let mut conn = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            let (a, b, cc, d) = (idx(i, j), idx(i + 1, j), idx(i + 1, j + 1), idx(i, j + 1));
            if tri {
                conn.extend_from_slice(&[a, b, cc, a, cc, d]);
            } else {
                conn.extend_from_slice(&[a, b, cc, d]);
            }
        }
    }
    let ne = if tri { 2 * nx * ny } else { nx * ny };
    let mut mesh = shell_mesh(
        if tri { ElementKind::Shell3 } else { ElementKind::Shell4 },
        conn,
        nodes,
        t,
    );
    mesh.add_element_set("all", (0..ne).collect()).unwrap();
    let col = |i: usize| (0..=ny).map(|j| idx(i, j)).collect::<Vec<_>>();
    let row = |j: usize| (0..=nx).map(|i| idx(i, j)).collect::<Vec<_>>();
    let mut edges: Vec<usize> = col(0).into_iter().chain(col(nx)).chain(row(0)).chain(row(ny)).collect();
    edges.sort_unstable();
    edges.dedup();
    mesh.add_node_set("edges", edges).unwrap();
    mesh.add_node_set("x0", col(0)).unwrap();
    mesh.add_node_set("xl", col(nx)).unwrap();
    mesh.add_node_set("y0", row(0)).unwrap();
    mesh.add_node_set("yl", row(ny)).unwrap();
    mesh.add_node_set("c00", vec![idx(0, 0)]).unwrap();
    mesh.add_node_set("xl_end", vec![idx(nx, 0), idx(nx, ny)]).unwrap();
    mesh.add_node_set("xl_mid", (1..ny).map(|j| idx(nx, j)).collect())
        .unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    m
}

/// The lowest buckling load over `E` of the hard simply supported square plate (probe set-up of the registration), without
/// and with the rotation terms.
fn plate_ratio(cells: usize, t: f64, tri: bool) -> (f64, f64) {
    let mut m = grid(cells, cells, t, tri);
    m.add_constraint(Constraint::displacement("edges", 2, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("x0", 0, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("c00", 1, 0.0)).unwrap();
    for (set, c) in [("x0", 3), ("xl", 3), ("y0", 4), ("yl", 4)] {
        m.add_constraint(Constraint::displacement(set, c, 0.0)).unwrap();
    }
    let h = 1.0 / cells as f64;
    let n_ref = 1000.0;
    let mut loaded = m.clone();
    loaded
        .add_load(Load::nodal_force("xl_mid", [-n_ref * h, 0.0, 0.0]))
        .unwrap();
    loaded
        .add_load(Load::nodal_force("xl_end", [-0.5 * n_ref * h, 0.0, 0.0]))
        .unwrap();
    let r = solve_static(&loaded, &StaticOptions::default()).unwrap();
    let pre = Prestress::from_static(&loaded, &r).unwrap();
    let base = factors(&m, &pre, &BucklingOptions::new(2)).unwrap().factors[0] * n_ref / E;
    let with = factors(&m, &pre.with_shell_rotation_terms(), &BucklingOptions::new(2))
        .unwrap()
        .factors[0]
        * n_ref
        / E;
    (base, with)
}

/// The Reissner-Mindlin ratio `n_1/n_0` of arithmetic 3 (exact root of the quadratic, by the stable form).
fn mindlin_ratio(t: f64) -> f64 {
    let d = t.powi(3) / (12.0 * (1.0 - NU * NU)) * PI * PI;
    let s = KAPPA * t / (2.0 * (1.0 + NU));
    let n0 = 8.0 * s * d / (4.0 * d + 2.0 * s);
    let cc = PI * PI * t * t / 6.0;
    // cc N^2 - (2 s cc + 4 d + 2 s) N + 8 s d - ... : (2s - N)(4d + 2s - N cc) - 4 s^2 = 0.
    let b = 2.0 * s * cc + 4.0 * d + 2.0 * s;
    let c0 = 2.0 * s * (4.0 * d + 2.0 * s) - 4.0 * s * s;
    // The smaller root by the stable form 2 c0/(b + sqrt(b^2 - 4 cc c0)).
    let n1 = 2.0 * c0 / (b + (b * b - 4.0 * cc * c0).sqrt());
    n1 / n0
}

#[test]
#[ignore = "S3 and S4 compared the lowest factors, an in-plane mode crosses: record of the first run, amendment 2"]
fn s3_s4_s5_n1_thick_plate_ratio() {
    let mut c = Checks::new();
    for (name, cells, t, tri, limit) in [
        ("S3 Shell4 16 x 16, t/a = 0.2", 16, 0.2, false, 5e-3),
        ("S4 Shell3 16 x 16 x 2, t/a = 0.2", 16, 0.2, true, 1e-2),
    ] {
        let (base, with) = plate_ratio(cells, t, tri);
        let want = mindlin_ratio(t);
        println!(
            "{name}: N_cr/E base {base:.6e}, with {with:.6e}, ratio {:.8}, closed {want:.8}",
            with / base
        );
        c.at_most(
            &format!("{name} |r/r_closed - 1|"),
            (with / base / want - 1.0).abs(),
            limit,
        );
        c.above(&format!("N1 {name} base minus with"), base - with, 0.0);
    }
    let (base, with) = plate_ratio(16, 0.01, false);
    let want = mindlin_ratio(0.01);
    println!(
        "S5 t/a = 0.01: base {base:.6e}, with {with:.6e}, ratio {:.10}, closed {want:.10}",
        with / base
    );
    c.at_most("S5 |r - r_closed|", (with / base - want).abs(), 5e-5);
    c.finish();
}

// ------------------------------------------------------------------------------------------ amendment 2 (corrected runs)

#[test]
fn a2_h1_to_h4_r1_element_checks() {
    let mut c = Checks::new();
    let mat = steel();
    let stiff = beam::rectangle_section(B, H, rect_j(), 1e9).unwrap();
    let (l, mm) = (2.0, 7.0);
    let mut f = [0.0; 12];
    f[4] = -mm;
    f[10] = mm;
    let k = beam::local_moment_geometric_stiffness(l, &stiff, &mat, &f);
    let hand = [((3, 7), 1.0), ((9, 7), -1.0), ((3, 1), -1.0), ((9, 1), 1.0)];
    let mut worst: f64 = 0.0;
    for ((i, j), s) in hand {
        let want = s * mm / l;
        worst = worst.max((k.get(i, j) - want).abs() / (mm / l));
        worst = worst.max((k.get(j, i) - want).abs() / (mm / l));
    }
    c.at_most("H1 max |K - hand|/(M/L)", worst, 1e-7);
    let (by, bz) = (0.7, -0.4);
    let (my, mz) = (3.0, 2.0);
    let mut f = [0.0; 12];
    f[4] = -my;
    f[10] = my;
    f[5] = -mz;
    f[11] = mz;
    let k = beam::local_wagner_geometric_stiffness(l, &f, [by, bz]);
    let bm = (by * my - bz * mz) / l;
    let mut worst: f64 = 0.0;
    for i in 0..12 {
        for j in 0..12 {
            let want = match (i, j) {
                (3, 3) | (9, 9) => bm,
                (3, 9) | (9, 3) => -bm,
                _ => 0.0,
            };
            worst = worst.max((k.get(i, j) - want).abs());
        }
    }
    c.at_most("H2 max |K - hand|", worst, 1e-12);
    // H3 with the corrected hand values of amendment 2: +-V/4.
    let vy = 5.0;
    let mut f = [0.0; 12];
    f[1] = -vy;
    f[7] = vy;
    let k = beam::local_shear_geometric_stiffness(l, &stiff, &mat, &f);
    let mut worst: f64 = 0.0;
    for ((i, j), s) in [((3, 8), 0.25), ((9, 8), 0.25), ((3, 2), -0.25), ((9, 2), -0.25)] {
        println!("H3 K[{i}][{j}] = {:.10e}, hand {:.10e}", k.get(i, j), s * vy);
        worst = worst.max((k.get(i, j) - s * vy).abs() / vy);
    }
    c.at_most("H3 max |K - hand|/V", worst, 1e-7);
    let sec = rect_section();
    let mut f = local_vec(3.0, 2.0);
    f[1] = -1.5;
    f[7] = 1.5;
    f[3] = -0.5;
    f[9] = 0.5;
    let w = [0.7, -0.4];
    let all = beam::local_resultant_geometric_stiffness(l, &sec, &mat, &f, w);
    let p1 = beam::local_moment_geometric_stiffness(l, &sec, &mat, &f);
    let p2 = beam::local_shear_geometric_stiffness(l, &sec, &mat, &f);
    let p3 = beam::local_wagner_geometric_stiffness(l, &f, w);
    let mut worst: f64 = 0.0;
    let mut big: f64 = 0.0;
    for i in 0..144 {
        let sum = p1.values()[i] + p2.values()[i] + p3.values()[i];
        worst = worst.max((all.values()[i] - sum).abs());
        big = big.max(all.values()[i].abs());
    }
    c.at_most("H4 max |sum - parts|/max", worst / big, 1e-14);
    let (n, vy, vz, l) = (5.0, 2.0, -3.0, 2.0);
    let f = [-n, -vy, -vz, 0.0, 0.0, 0.0, n, vy, vz, 0.0, l * vz, -l * vy];
    let mut k = beam::local_geometric_stiffness(l, &sec, &mat, n);
    let part = beam::local_resultant_geometric_stiffness(l, &sec, &mat, &f, [0.0; 2]);
    for (a, b) in k.values_mut().iter_mut().zip(part.values()) {
        *a += b;
    }
    let fv = [n, vy, vz];
    let mut worst: f64 = 0.0;
    for axis in 0..3 {
        let mut om = [0.0; 3];
        om[axis] = 1.0;
        let u1 = [0.0, om[2] * l, -om[1] * l];
        let mut d = [0.0; 12];
        d[6..9].copy_from_slice(&u1);
        d[3..6].copy_from_slice(&om);
        d[9..12].copy_from_slice(&om);
        let kd = k.matvec(&d);
        let wf = [
            om[1] * fv[2] - om[2] * fv[1],
            om[2] * fv[0] - om[0] * fv[2],
            om[0] * fv[1] - om[1] * fv[0],
        ];
        for k in 0..3 {
            worst = worst.max((kd[6 + k] - wf[k]).abs()).max((kd[k] + wf[k]).abs());
        }
    }
    c.at_most("R1 max |K_G rigid - omega x F|/max|F|", worst / 5.0, 1e-12);
    c.finish();
}

/// The lowest factors of the model with and without the rotation terms of the plate mode (amendment 2): the lowest of the
/// first four modes whose out-of-plane translation is at least `1e-6` of the largest component.
fn plate_mode_ratio(cells: usize, t: f64, tri: bool) -> (f64, f64, usize, usize) {
    let mut m = grid(cells, cells, t, tri);
    m.add_constraint(Constraint::displacement("edges", 2, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("x0", 0, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("c00", 1, 0.0)).unwrap();
    for (set, c) in [("x0", 3), ("xl", 3), ("y0", 4), ("yl", 4)] {
        m.add_constraint(Constraint::displacement(set, c, 0.0)).unwrap();
    }
    let h = 1.0 / cells as f64;
    let n_ref = 1000.0;
    let mut loaded = m.clone();
    loaded
        .add_load(Load::nodal_force("xl_mid", [-n_ref * h, 0.0, 0.0]))
        .unwrap();
    loaded
        .add_load(Load::nodal_force("xl_end", [-0.5 * n_ref * h, 0.0, 0.0]))
        .unwrap();
    let r = solve_static(&loaded, &StaticOptions::default()).unwrap();
    let pre = Prestress::from_static(&loaded, &r).unwrap();
    let dofs = m.dof_map();
    let pick = |p: &Prestress| -> (f64, usize) {
        let res = factors(&m, p, &BucklingOptions::new(4)).unwrap();
        for (j, phi) in res.modes.iter().enumerate() {
            let big = phi.iter().fold(0.0f64, |a, v| a.max(v.abs()));
            let wmax = (0..phi.len())
                .filter(|&e| dofs.node_component(e).unwrap().1 == 2)
                .fold(0.0f64, |a, e| a.max(phi[e].abs()));
            if wmax >= 1e-6 * big {
                return (res.factors[j] * n_ref / E, j);
            }
        }
        (f64::NAN, usize::MAX)
    };
    let (base, jb) = pick(&pre);
    let (with, jw) = pick(&pre.with_shell_rotation_terms());
    (base, with, jb, jw)
}

#[test]
fn a2_s3_s4_s5_n1_thick_plate_ratio_of_plate_modes() {
    let mut c = Checks::new();
    for (name, cells, t, tri, limit) in [
        ("S3 Shell4 16 x 16, t/a = 0.2", 16, 0.2, false, 5e-3),
        ("S4 Shell3 16 x 16 x 2, t/a = 0.2", 16, 0.2, true, 1e-2),
        ("S5 Shell4 16 x 16, t/a = 0.01", 16, 0.01, false, 5e-5),
    ] {
        let (base, with, jb, jw) = plate_mode_ratio(cells, t, tri);
        let want = mindlin_ratio(t);
        println!(
            "{name}: plate mode index base {jb}, with {jw}; N_cr/E base {base:.6e}, with {with:.6e}, ratio {:.8}, closed {want:.8}",
            with / base
        );
        let err = if t < 0.05 {
            (with / base - want).abs()
        } else {
            (with / base / want - 1.0).abs()
        };
        c.at_most(&format!("{name} ratio error"), err, limit);
        c.above(&format!("N1 {name} base minus with"), base - with, 0.0);
    }
    c.finish();
}

// ------------------------------------------------------------------------- added after the mutation run (gap of X8, see addendum)
