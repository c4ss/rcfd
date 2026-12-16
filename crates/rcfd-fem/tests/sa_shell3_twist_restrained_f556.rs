//! F-556 (ADR 1117, part B): the auxiliary checks of ADR 0483 that missed, with their set-ups corrected and their limits
//! carried over. C3': the AC and BD splits of the twisted strip, congruent, agree once the pairs are converged to `1e-12`.
//! C7', N3', T1, K1: the Hex20 first torsion against the closed form of a clamped-free strip with the root warping restrained
//! (ADR 1117 arithmetic 1). The set-up is that of `sa_shell3_twist_diagnosis.rs` (ADR 0483 D2 and amendment 1), copied.
//! Each registered run is made once; every value is printed.

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::hex20::upgrade_to_hex20_mapped;
use rcfd_fem::modal::{modal_analysis, ModalOptions, ModalResult};
use rcfd_fem::shell3::Shell3Membrane;
use rcfd_fem::{BlockProperty, Constraint, ElementKind, Material, SolidMesh, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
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
            "{name}: {value:.6e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name}: {value:e} > {limit:e}"));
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

const CHORD: f64 = 0.05;
const SPAN: f64 = 0.15;
const E: f64 = 2.0e11;
const NU: f64 = 0.3;
const RHO: f64 = 7850.0;

fn steel() -> Material {
    Material::isotropic_elastic(E, NU, RHO, 0.0).unwrap()
}

fn opts(tolerance: f64) -> ModalOptions {
    ModalOptions::new(6)
        .residual_test(ResidualTest::Backward)
        .tolerance(tolerance)
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Split {
    Ac,
    Bd,
}

/// A set-up of ADR 0483 D2; `twist` the root-to-tip twist, rad.
#[derive(Clone, Copy, Debug)]
struct Geo {
    nch: usize,
    nsp: usize,
    twist: f64,
    t: f64,
    split: Split,
}

const BASE: Geo = Geo {
    nch: 12,
    nsp: 36,
    twist: PI / 6.0,
    t: 0.001,
    split: Split::Ac,
};

impl Geo {
    fn with(self, f: impl FnOnce(&mut Geo)) -> Geo {
        let mut g = self;
        f(&mut g);
        g
    }
    /// The mid-surface point and unit normal at span `r`, chord `s` (ADR 0473 arithmetic 7).
    fn surface(&self, r: f64, s: f64) -> (Vec3, Vec3) {
        let th = self.twist * r / SPAN;
        let dth = self.twist / SPAN;
        let x = [r, s * th.cos(), s * th.sin()];
        let n = [-s * dth, -th.sin(), th.cos()];
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        (x, [n[0] / l, n[1] / l, n[2] / l])
    }
    fn idx(&self, i: usize, j: usize) -> usize {
        j * (self.nch + 1) + i
    }
    fn nodes(&self) -> Vec<Vec3> {
        let mut nodes = Vec::new();
        for j in 0..=self.nsp {
            for i in 0..=self.nch {
                let s = -0.5 * CHORD + CHORD * i as f64 / self.nch as f64;
                nodes.push(self.surface(SPAN * j as f64 / self.nsp as f64, s).0);
            }
        }
        nodes
    }
    fn triangles(&self) -> Vec<[usize; 3]> {
        let mut v = Vec::new();
        for j in 0..self.nsp {
            for i in 0..self.nch {
                let (a, b, c, d) = (
                    self.idx(i, j),
                    self.idx(i + 1, j),
                    self.idx(i + 1, j + 1),
                    self.idx(i, j + 1),
                );
                match self.split {
                    Split::Ac => {
                        v.push([a, b, c]);
                        v.push([a, c, d]);
                    }
                    Split::Bd => {
                        v.push([a, b, d]);
                        v.push([b, c, d]);
                    }
                }
            }
        }
        v
    }
    fn root(&self) -> Vec<usize> {
        (0..=self.nch).map(|i| self.idx(i, 0)).collect()
    }
    fn tip_axes(&self) -> (Vec3, Vec3) {
        let th = self.twist;
        ([0.0, th.cos(), th.sin()], [0.0, -th.sin(), th.cos()])
    }
}

/// The CST Shell3 strip, root clamped.
fn shell3_model(g: &Geo) -> SolidModel {
    let mut mesh = SolidMesh::new(g.nodes()).unwrap();
    let t = g.triangles();
    mesh.add_block(ElementKind::Shell3, t.concat()).unwrap();
    mesh.set_block_property(
        0,
        BlockProperty::shell_with_membrane(g.t, Shell3Membrane::ConstantStrain).unwrap(),
    )
    .unwrap();
    mesh.add_element_set("all", (0..t.len()).collect()).unwrap();
    mesh.add_node_set("root", g.root()).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    for c in 0..6 {
        m.add_constraint(Constraint::displacement("root", c, 0.0)).unwrap();
    }
    m
}

/// The Hex20 strip, one element through the thickness, root clamped.
fn solid_model(g: &Geo) -> SolidModel {
    let base = hex_box([-0.5 * CHORD, 0.0, -0.5 * g.t], [CHORD, SPAN, g.t], [g.nch, g.nsp, 1]).unwrap();
    let mesh = upgrade_to_hex20_mapped(&base, |p| {
        // ADR 0473 addendum 1: the thickness coordinate taken as -p[2] keeps the element orientation.
        let (x, n) = g.surface(p[1], p[0]);
        let z = -p[2];
        [x[0] + z * n[0], x[1] + z * n[1], x[2] + z * n[2]]
    })
    .unwrap()
    .0;
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("ymin", c, 0.0)).unwrap();
    }
    m
}

fn displacement(r: &ModalResult, k: usize, node: usize) -> Vec3 {
    let d = r.dofs();
    [0, 1, 2].map(|c| r.modes[k][d.equation(node, c).unwrap()])
}

/// The Hex20 mid-edge nodes on `S(L, -+c/2)`.
fn tip_nodes(g: &Geo, m: &SolidModel) -> [usize; 2] {
    let find = |p: Vec3| {
        let mut best = (f64::INFINITY, 0);
        for (i, x) in m.mesh().nodes().iter().enumerate() {
            let d = ((x[0] - p[0]).powi(2) + (x[1] - p[1]).powi(2) + (x[2] - p[2]).powi(2)).sqrt();
            if d < best.0 {
                best = (d, i);
            }
        }
        assert!(best.0 < 1e-9, "no Hex20 node at {p:?} (nearest {:e})", best.0);
        best.1
    };
    [
        find(g.surface(SPAN, -0.5 * CHORD).0),
        find(g.surface(SPAN, 0.5 * CHORD).0),
    ]
}

/// The first torsion of ADR 0483 amendment 1 with its T1 checks: (frequency, Hz).
fn hex20_first_torsion(name: &str, g: &Geo, c: &mut Checks) -> f64 {
    let m = solid_model(g);
    let r = modal_analysis(&m, &opts(1e-10)).unwrap();
    let tips = tip_nodes(g, &m);
    let (ec, en) = g.tip_axes();
    let dot = |a: Vec3, b: Vec3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let taus: Vec<f64> = (0..r.frequencies.len())
        .map(|k| {
            let (ul, ut) = (displacement(&r, k, tips[0]), displacement(&r, k, tips[1]));
            let (wl, wt) = (dot(ul, en), dot(ut, en));
            let (cl, ct) = (dot(ul, ec), dot(ut, ec));
            (wl - wt).abs() / ((wl + wt).abs() + (wl - wt).abs() + (cl + ct).abs())
        })
        .collect();
    let f: Vec<String> = r.frequencies.iter().map(|v| format!("{v:.6}")).collect();
    let ta: Vec<String> = taus.iter().map(|v| format!("{v:.4}")).collect();
    println!("{name}: Hz {}; tau {}", f.join(", "), ta.join(", "));
    let index = taus.iter().position(|&t| t >= 0.8);
    c.holds(
        &format!("T1 {name}: a mode with tau >= 0.8"),
        index.is_some(),
        &format!("{index:?}"),
    );
    let index = index.unwrap_or(0);
    let below = taus[..index].iter().copied().fold(0.0, f64::max);
    c.holds(
        &format!("T1 {name}: every mode below the first torsion tau < 0.5"),
        below < 0.5,
        &format!(
            "first torsion mode {index} at {:.6} Hz, largest tau below {below:.6}",
            r.frequencies[index]
        ),
    );
    r.frequencies[index]
}

/// The free closed form of ADR 0483 arithmetic 2, Hz, and the parts `(GJ, EG, rho I_p)` of ADR 1117 arithmetic 1.
fn parts(g: &Geo) -> (f64, f64, f64) {
    let gm = E / (2.0 * (1.0 + NU));
    let thp = g.twist / SPAN;
    let gj = gm * CHORD * g.t.powi(3) / 3.0 + E * g.t * CHORD.powi(5) * thp * thp / 180.0;
    let d = E * g.t.powi(3) / (12.0 * (1.0 - NU * NU));
    (gj, d * CHORD.powi(3) / 12.0, RHO * CHORD.powi(3) * g.t / 12.0)
}

fn free_closed_form(g: &Geo) -> f64 {
    let (gj, _, ip) = parts(g);
    PI / (2.0 * SPAN) * (gj / ip).sqrt() / (2.0 * PI)
}

fn det4(mut m: [[f64; 4]; 4]) -> f64 {
    let mut d = 1.0;
    for i in 0..4 {
        let p = (i..4).max_by(|&a, &b| m[a][i].abs().total_cmp(&m[b][i].abs())).unwrap();
        if m[p][i] == 0.0 {
            return 0.0;
        }
        if p != i {
            m.swap(i, p);
            d = -d;
        }
        d *= m[i][i];
        for r in i + 1..4 {
            let f = m[r][i] / m[i][i];
            for c in i..4 {
                m[r][c] -= f * m[i][c];
            }
        }
    }
    d
}

/// The determinant of the four end conditions of ADR 1117 arithmetic 1 at `w` (rad/s).
fn end_conditions(w: f64, gj: f64, eg: f64, ip: f64) -> f64 {
    let q = (gj * gj + 4.0 * eg * ip * w * w).sqrt();
    let a = ((gj + q) / (2.0 * eg)).sqrt();
    let b = ((q - gj) / (2.0 * eg)).sqrt();
    let e = (-a * SPAN).exp();
    let (cb, sb) = ((b * SPAN).cos(), (b * SPAN).sin());
    let t = gj * a - eg * a.powi(3);
    det4([
        [e, 1.0, 1.0, 0.0],
        [a * e, -a, 0.0, b],
        [a * a, a * a * e, -b * b * cb, -b * b * sb],
        [t, -t * e, -(gj + eg * b * b) * b * sb, (gj + eg * b * b) * b * cb],
    ])
}

/// The first torsion of the strip with the root warping restrained (ADR 1117 arithmetic 1), Hz; `eg_scale` scales `EG`.
fn restrained_closed_form(g: &Geo, eg_scale: f64) -> f64 {
    let (gj, eg, ip) = parts(g);
    let eg = eg * eg_scale;
    let w0 = PI / (2.0 * SPAN) * (gj / ip).sqrt();
    let (lo, hi, n) = (0.5 * w0, 3.0 * w0, 4000);
    let h = (hi - lo) / n as f64;
    let f = |w: f64| end_conditions(w, gj, eg, ip);
    let mut prev = f(lo);
    for k in 1..=n {
        let w = lo + h * k as f64;
        let v = f(w);
        if prev * v < 0.0 {
            let (mut x, mut y) = (w - h, w);
            for _ in 0..200 {
                let m = 0.5 * (x + y);
                if f(x) * f(m) <= 0.0 {
                    y = m;
                } else {
                    x = m;
                }
            }
            return 0.5 * (x + y) / (2.0 * PI);
        }
        prev = v;
    }
    f64::NAN
}

fn rel(a: f64, b: f64) -> f64 {
    (a / b - 1.0).abs()
}

#[test]
fn c3p_ac_bd_congruence_converged() {
    let mut c = Checks::new();
    let bd = BASE.with(|g| g.split = Split::Bd);
    let a = modal_analysis(&shell3_model(&BASE), &opts(1e-12)).unwrap();
    let b = modal_analysis(&shell3_model(&bd), &opts(1e-12)).unwrap();
    for k in 0..a.frequencies.len() {
        println!(
            "C3' mode {k}: AC {:.9} Hz, BD {:.9} Hz, {:.4e}",
            a.frequencies[k],
            b.frequencies[k],
            rel(b.frequencies[k], a.frequencies[k])
        );
    }
    let worst = a
        .frequencies
        .iter()
        .zip(&b.frequencies)
        .map(|(x, y)| rel(*y, *x))
        .fold(0.0, f64::max);
    c.holds(
        "C3' six frequencies each",
        a.frequencies.len() == 6 && b.frequencies.len() == 6,
        "",
    );
    c.at_most("C3' AC against BD, max abs(f_BD/f_AC - 1)", worst, 1e-8);
    c.finish();
}

#[test]
fn c7p_n3p_hex20_against_the_restrained_closed_form() {
    let mut c = Checks::new();
    let g0 = BASE.with(|g| g.twist = 0.0);
    let k1 = rel(restrained_closed_form(&g0, 1e-10), free_closed_form(&g0));
    c.at_most(
        "K1 restrained form with EG x 1e-10 against the free form, twist 0",
        k1,
        1e-3,
    );
    let setups = [
        ("twist 0", g0),
        ("twist 15 deg", BASE.with(|g| g.twist = PI / 12.0)),
        ("base", BASE),
        ("0.5 mm", BASE.with(|g| g.t = 0.0005)),
        ("2 mm", BASE.with(|g| g.t = 0.002)),
    ];
    let mut f = Vec::new();
    for (name, g) in setups {
        let fh = hex20_first_torsion(name, &g, &mut c);
        let cf = restrained_closed_form(&g, 1.0);
        println!(
            "C7' {name}: Hex20 {fh:.6} Hz, restrained {cf:.6} Hz, free {:.6} Hz",
            free_closed_form(&g)
        );
        c.at_most(&format!("C7' {name} abs(f_Hex20/f_closed - 1)"), rel(fh, cf), 6e-2);
        f.push((fh, cf));
    }
    let r = f[2].0 / f[0].0;
    let rc = f[2].1 / f[0].1;
    c.holds(
        "N3' r > 1.5 and abs(r - r_closed) <= 0.1",
        r > 1.5 && (r - rc).abs() <= 0.1,
        &format!("r {r:.6}, r_closed {rc:.6}, difference {:.4e}", (r - rc).abs()),
    );
    c.finish();
}
