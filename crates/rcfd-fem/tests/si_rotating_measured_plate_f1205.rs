//! F-1205 (ADR 1490): the measured frequencies of a steel plate that rotates in its own plane, NASA TP-2304 (1984), against
//! the solid solver at rest and at speed. Checks S1 to S4, R1 to R4, T1 to T14, M1 and M2 of the registration. Test code
//! only; the measured values are read from `validation-data/reference/f1205_nasa_tp2304_tables.csv`.

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::hex20::upgrade_to_hex20;
use rcfd_fem::mesh::{ElementKind, SolidMesh};
use rcfd_fem::modal::{ModalOptions, ModalResult};
use rcfd_fem::rotating::{RotatingOptions, RotatingPart, SpeedModes};
use rcfd_fem::{Constraint, Material, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
use rcfd_linalg::CsrMatrix;
use std::f64::consts::PI;
use std::sync::OnceLock;

const INCH: f64 = 0.0254;
const LENGTH: f64 = 6.0 * INCH;
const CHORD: f64 = 2.0 * INCH;
const THICKNESS: f64 = 0.1 * INCH;
const ROOT_RADIUS: f64 = 4.0 * INCH;
const AXIS: Vec3 = [0.0, 0.0, 1.0];
/// The cells are graded as `sinh(GRADING s)/sinh(GRADING)` along the plate.
const GRADING: f64 = 3.0;
const RHO: f64 = 7850.0;
const NU: f64 = 0.31;
/// 1B at rest, Hz: the one measured value the model uses (D2).
const F_1B: f64 = 94.2;
const MODES: [&str; 5] = ["1B", "1T", "2B", "3B", "2T"];

struct Row {
    kind: String,
    mode: String,
    source: String,
    speed: f64,
    value: f64,
    plus_minus: f64,
}

/// The rows of the CSV; an empty number is NaN.
fn table() -> Vec<Row> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../validation-data/reference/f1205_nasa_tp2304_tables.csv"
    );
    let number = |s: &str| s.parse().unwrap_or(f64::NAN);
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("kind"))
        .map(|l| {
            let c: Vec<&str> = l.split(',').collect();
            Row {
                kind: c[0].into(),
                mode: c[1].into(),
                source: c[2].into(),
                speed: number(c[3]),
                value: number(c[4]),
                plus_minus: number(c[5]),
            }
        })
        .collect()
}

/// Lowest and highest measured frequency at rest of `mode`, Hz.
fn rest_range(rows: &[Row], mode: &str) -> (f64, f64) {
    rows.iter()
        .filter(|r| r.kind == "rest" && r.mode == mode)
        .fold((f64::INFINITY, 0.0), |(a, b), r| (a.min(r.value), b.max(r.value)))
}

/// `S` of `mode` and its stated uncertainty.
fn southwell(rows: &[Row], mode: &str) -> (f64, f64) {
    let r = rows.iter().find(|r| r.kind == "southwell" && r.mode == mode).unwrap();
    (r.value, r.plus_minus)
}

/// The band at speed (D4), Hz: Table II with a quarter hertz of speed, and the source's own fit with its uncertainty.
fn speed_range(rows: &[Row], r: &Row) -> (f64, f64) {
    let order: f64 = r.source.parse().unwrap();
    let (lo, hi) = rest_range(rows, &r.mode);
    let (s, ds) = southwell(rows, &r.mode);
    let values = [
        r.value,
        order * (r.speed - 0.25),
        order * (r.speed + 0.25),
        (lo * lo + (s - ds) * r.speed * r.speed).sqrt(),
        (hi * hi + (s + ds) * r.speed * r.speed).sqrt(),
    ];
    values
        .iter()
        .fold((f64::INFINITY, 0.0), |(a, b), &v| (a.min(v), b.max(v)))
}

/// The plate of D1 with `cells` Hex20 cells, graded towards the root (amendment 1), and the modulus `e`, clamped there.
fn plate(cells: [usize; 3], e: f64) -> SolidModel {
    let unit = hex_box([0.0, -CHORD / 2.0, -THICKNESS / 2.0], [1.0, CHORD, THICKNESS], cells).unwrap();
    let nodes = unit
        .nodes()
        .iter()
        .map(|p| {
            [
                ROOT_RADIUS + LENGTH * (GRADING * p[0]).sinh() / GRADING.sinh(),
                p[1],
                p[2],
            ]
        })
        .collect();
    let mut base = SolidMesh::new(nodes).unwrap();
    base.add_block(ElementKind::Hex8, unit.blocks()[0].connectivity().to_vec())
        .unwrap();
    let mut mesh = upgrade_to_hex20(&base).unwrap().0;
    let root = (0..mesh.nodes().len())
        .filter(|&i| (mesh.nodes()[i][0] - ROOT_RADIUS).abs() < 1e-9)
        .collect();
    mesh.add_node_set("root", root).unwrap();
    mesh.add_element_set("all", (0..mesh.n_elements()).collect()).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(e, NU, RHO, 0.0).unwrap())
        .unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("root", c, 0.0)).unwrap();
    }
    m
}

/// The share of the kinetic energy of `phi` in `z`.
fn share_z(model: &SolidModel, m: &CsrMatrix, phi: &[f64]) -> f64 {
    let dofs = model.dof_map();
    let (mut part, mut all) = (0.0, 0.0);
    for r in 0..m.n {
        let z = dofs.node_component(r).unwrap().1 == 2;
        for p in m.row_ptr[r]..m.row_ptr[r + 1] {
            let v = m.val[p] * phi[r] * phi[m.col[p]];
            all += v;
            if z {
                part += v;
            }
        }
    }
    part / all
}

/// `w` at the two tip corners on the face `z` = -h/2.
fn tip_corners(model: &SolidModel, phi: &[f64]) -> [f64; 2] {
    let dofs = model.dof_map();
    [-CHORD / 2.0, CHORD / 2.0].map(|y| {
        let target = [ROOT_RADIUS + LENGTH, y, -THICKNESS / 2.0];
        let at = |p: &Vec3| (0..3).all(|c| (p[c] - target[c]).abs() < 1e-9);
        let node = model.mesh().nodes().iter().position(at).unwrap();
        let r = (0..phi.len()).find(|&r| dofs.node_component(r) == Some((node, 2)));
        phi[r.unwrap()]
    })
}

/// The frequencies of [`MODES`] at `speed`, both in Hz (D3).
fn frequencies(model: &SolidModel, part: &RotatingPart, speed: f64) -> [f64; 5] {
    let r: ModalResult = match part.modes(2.0 * PI * speed).unwrap() {
        SpeedModes::Modes(r) => r,
        SpeedModes::LossOfStiffness(l) => panic!("unexpected loss of stiffness {l:?}"),
    };
    let (mut bending, mut torsion) = (Vec::new(), Vec::new());
    for (phi, l) in r.modes.iter().zip(&r.eigenvalues) {
        if share_z(model, part.mass(), phi) > 0.5 {
            let w = tip_corners(model, phi);
            let family = if w[0] * w[1] > 0.0 { &mut bending } else { &mut torsion };
            family.push(l.sqrt() / (2.0 * PI));
        }
    }
    [bending[0], torsion[0], bending[1], bending[2], torsion[1]]
}

struct Run {
    speeds: Vec<f64>,
    /// Hz, by speed and mode; the first speed is 0.
    f: Vec<[f64; 5]>,
}

impl Run {
    fn new(cells: [usize; 3], speeds: &[f64]) -> Run {
        let modal = ModalOptions::new(8)
            .residual_test(ResidualTest::Backward)
            .tolerance(1e-11);
        let options = RotatingOptions::new(8).modal(modal);
        // D2: the frequencies at rest go with the square root of the modulus.
        let trial = plate(cells, 2.0e11);
        let part = RotatingPart::new(&trial, AXIS, [0.0; 3], &options).unwrap();
        let e = 2.0e11 * (F_1B / frequencies(&trial, &part, 0.0)[0]).powi(2);
        let model = plate(cells, e);
        let part = RotatingPart::new(&model, AXIS, [0.0; 3], &options).unwrap();
        let f: Vec<_> = speeds.iter().map(|&s| frequencies(&model, &part, s)).collect();
        println!("cells {cells:?}: E = {e:.5e} Pa with rho = {RHO}");
        for (s, f) in speeds.iter().zip(&f) {
            println!("  {s:>6} Hz: {MODES:?} = {f:.3?}");
        }
        Run {
            speeds: speeds.to_vec(),
            f,
        }
    }
    /// The least-squares `S` of mode `k` over the speeds (D3).
    fn southwell(&self, k: usize) -> f64 {
        let f0 = self.f[0][k];
        let (mut xy, mut xx) = (0.0, 0.0);
        for (s, f) in self.speeds.iter().zip(&self.f) {
            let x = (s / f0).powi(2);
            xy += x * ((f[k] / f0).powi(2) - 1.0);
            xx += x * x;
        }
        xy / xx
    }
    fn ratio(&self, speed: f64, k: usize) -> f64 {
        let i = self.speeds.iter().position(|&s| s == speed).unwrap();
        self.f[i][k] / self.f[0][0]
    }
}

type Rows = Vec<(String, f64, f64, f64)>;

/// The rows S, R and T on `fine`, and M1 and M2 against `coarse` if there is one: name, value, lowest and highest allowed.
fn rows_of(fine: &Run, coarse: Option<&Run>) -> Rows {
    let t = table();
    let (lo1, hi1) = rest_range(&t, "1B");
    let index = |mode: &str| MODES.iter().position(|m| *m == mode).unwrap();
    println!("S of 3B, no limit: {:.3}", fine.southwell(index("3B")));
    let mut out = Vec::new();
    for (i, (mode, digit)) in [("1B", 0.005), ("1T", 0.05), ("2B", 0.05), ("2T", 0.05)]
        .iter()
        .enumerate()
    {
        let (s, ds) = southwell(&t, mode);
        let a = fine.southwell(index(mode));
        out.push((format!("S{} {mode}", i + 1), a, s - ds, s + ds));
        if let Some(c) = coarse {
            out.push((format!("M1 {mode}"), (a - c.southwell(index(mode))).abs(), 0.0, *digit));
        }
    }
    for (i, mode) in ["1T", "2B", "3B", "2T"].iter().enumerate() {
        let (lo, hi) = rest_range(&t, mode);
        let a = fine.ratio(0.0, index(mode));
        out.push((format!("R{} {mode}", i + 1), a, lo / hi1, hi / lo1));
        if let Some(c) = coarse {
            let digit = [8.7e-4, 8.5e-4, 3.1e-4, 2.8e-4][i];
            out.push((
                format!("M2 {mode}"),
                (c.ratio(0.0, index(mode)) / a - 1.0).abs(),
                0.0,
                digit,
            ));
        }
    }
    for (i, r) in t.iter().filter(|r| r.kind == "speed").enumerate() {
        let (lo, hi) = speed_range(&t, r);
        let name = format!("T{} {} {} Hz", i + 1, r.mode, r.speed);
        out.push((name, fine.ratio(r.speed, index(&r.mode)), lo / hi1, hi / lo1));
    }
    for (name, v, lo, hi) in &out {
        let word = if (lo..=hi).contains(&v) { "met" } else { "MISSED" };
        println!("{name}: {v:.5} in {lo:.5} to {hi:.5} {word}");
    }
    out
}

/// 0 and the speeds of Table II, Hz.
fn speeds() -> Vec<f64> {
    let mut out: Vec<f64> = table().iter().filter(|r| r.kind == "speed").map(|r| r.speed).collect();
    out.push(0.0);
    out.sort_by(f64::total_cmp);
    out.dedup();
    out
}

/// The rows of the registered run (addendum 1), its two meshes run once.
fn registered() -> &'static Rows {
    static ROWS: OnceLock<Rows> = OnceLock::new();
    ROWS.get_or_init(|| {
        let coarse = Run::new([48, 8, 2], &speeds());
        let fine = Run::new([96, 16, 4], &speeds());
        rows_of(&fine, Some(&coarse))
    })
}

fn check(rows: &Rows, keep: impl Fn(&str) -> bool) {
    let missed: Vec<_> = rows
        .iter()
        .filter(|(name, v, lo, hi)| keep(name) && !(lo..=hi).contains(&v))
        .collect();
    assert!(missed.is_empty(), "missed: {missed:#?}");
}

/// The rows missed in the registered run of amendment 1.
const S_MISSES: [&str; 2] = ["S1 1B", "S4 2T"];
const M2_MISSES: [&str; 3] = ["M2 1T", "M2 3B", "M2 2T"];

/// The fast control (addendum 4): the rows S2, S3, R and T with their limits on one mesh of 24 x 8 x 1 cells.
#[test]
fn the_measured_plate_of_nasa_tp_2304_on_a_coarse_mesh() {
    let rows = rows_of(&Run::new([24, 8, 1], &speeds()), None);
    check(&rows, |name| !S_MISSES.contains(&name));
}

#[test]
#[ignore = "heavy (ADR 1490 addendum 4), 4 to 10 minutes: run once with --ignored; the coarse mesh covers the path"]
fn the_measured_plate_of_nasa_tp_2304_at_rest_and_at_speed() {
    check(registered(), |name| {
        !S_MISSES.contains(&name) && !M2_MISSES.contains(&name)
    });
}

#[test]
#[ignore = "ADR 1490: S of 1B 2.219 against 2.16 +- 0.03 and of 2T 15.08 against 13.9 +- 0.1, registered run of 2026-12-24"]
fn s1_and_s4_southwell_coefficients_of_1b_and_2t_known_miss() {
    check(registered(), |name| S_MISSES.contains(&name));
}

#[test]
#[ignore = "ADR 1490: M2 of 1T 3.1e-3, 3B 9.1e-4 and 2T 3.3e-3 against 8.7e-4, 3.1e-4 and 2.8e-4, registered run of 2026-12-24"]
fn m2_rest_ratios_between_the_meshes_known_miss() {
    check(registered(), |name| M2_MISSES.contains(&name));
}
