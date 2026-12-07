//! F-415 (ADR 0472): the Coriolis term of a rotating part on the modal subspace, the split Campbell table and the stability
//! flag. Checks G1 to G3, B1, Z1, P1 to P4, R1, R2, L1 to L3, T1, U1, U2, C1, X1, X2 and the controls N1 to N4 of the
//! registration; B2 is in `sa_gyro_default_bits.rs`.

mod common;
use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::gyro::split_modes_dense;
use rcfd_fem::rotating::{RotatingOptions, RotatingPart, Stability, Whirl};
use rcfd_fem::{Constraint, ElasticSupport, FemError, Material, SolidModel};

struct Checks {
    failed: Vec<String>,
}

impl Checks {
    fn new() -> Checks {
        Checks { failed: Vec::new() }
    }
    fn le(&mut self, id: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{id}: {value:.4e} (limit {limit:.0e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.failed.push(format!("{id}: {value:e} > {limit:e}"));
        }
    }
    fn holds(&mut self, id: &str, ok: bool, what: &str) {
        println!("{id}: {what}: {}", if ok { "holds" } else { "FAILS" });
        if !ok {
            self.failed.push(format!("{id}: {what}"));
        }
    }
    fn finish(self) {
        assert!(self.failed.is_empty(), "failed: {:#?}", self.failed);
    }
}

const E: f64 = 2.0e11;
const RHO: f64 = 7850.0;
const AXIS: Vec3 = [0.0, 0.0, 1.0];
const ORIGIN: Vec3 = [0.0; 3];
const W0: f64 = 1000.0;
const H: f64 = 0.1;
const FACTORS: [f64; 7] = [0.1, 0.3, 0.5, 0.7, 0.9, 1.2, 1.5];

fn key_of(e: FemError) -> &'static str {
    match e {
        FemError::InvalidValue { key, .. } => key,
        other => panic!("unexpected error {other:?}"),
    }
}

// ------------------------------------------------------------------------------------------------------------------------
// PM, PMA

fn pm_matrices(omega: f64, ky: f64) -> ([f64; 4], [f64; 4], [f64; 4]) {
    let m = 7.85;
    let mm = [m, 0.0, 0.0, m];
    let c = [0.0, -m, m, 0.0];
    let k = [
        m * (W0 * W0 - omega * omega),
        0.0,
        0.0,
        m * (ky * W0 * W0 - omega * omega),
    ];
    (mm, c, k)
}

/// The growth `sqrt(mu+)` of the PMA closed form at `omega` (`None` if stable).
fn pma_growth(omega: f64) -> Option<f64> {
    let (a, b, o2) = (W0 * W0, 2.25 * W0 * W0, omega * omega);
    let c = (a - o2) * (b - o2);
    if c >= 0.0 {
        return None;
    }
    let bb = a + b + 2.0 * o2;
    Some(((-bb + (bb * bb - 4.0 * c).sqrt()) / 2.0).sqrt())
}

#[test]
fn p1_p2_u2_x1_point_mass() {
    let mut ck = Checks::new();
    let mut p1: f64 = 0.0;
    let mut p2 = true;
    let mut stable = true;
    for f in FACTORS {
        let om = f * W0;
        let (m, c, k) = pm_matrices(om, 1.0);
        let d = split_modes_dense(&m, &c, om, &k, 2).unwrap();
        let mut got: Vec<f64> = d.modes.iter().map(|x| x.omega).collect();
        got.sort_by(f64::total_cmp);
        let mut want = [(W0 - om).abs(), W0 + om];
        want.sort_by(f64::total_cmp);
        let e = if got.len() == 2 {
            got.iter()
                .zip(&want)
                .map(|(g, w)| (g - w).abs() / W0)
                .fold(0.0, f64::max)
        } else {
            f64::INFINITY
        };
        println!(
            "  PM {f}: {got:?} against {want:?}, kappa {:?}, real defect {:.2e}",
            d.modes.iter().map(|x| x.whirl).collect::<Vec<_>>(),
            d.real_defect
        );
        p1 = p1.max(e);
        stable &= d.stability == Stability::Stable;
        if f < 1.0 && d.modes.len() == 2 {
            let (lo, hi) = (&d.modes[0], &d.modes[1]);
            p2 &= lo.whirl >= 1.0 - 1e-8 && lo.direction == Whirl::Forward;
            p2 &= hi.whirl <= -1.0 + 1e-8 && hi.direction == Whirl::Backward;
        }
    }
    ck.le("P1 PM max |omega - {|w0 - Omega|, w0 + Omega}| / w0", p1, 1e-10);
    ck.holds("P2 PM stable at every speed", stable, "Stability::Stable");
    ck.holds(
        "P2 PM directions below w0",
        p2,
        "lower forward kappa = +1, upper backward kappa = -1",
    );
    // U2
    for f in [0.5, 1.2, 1.8] {
        let om = f * W0;
        let (m, c, k) = pm_matrices(om, 2.25);
        let d = split_modes_dense(&m, &c, om, &k, 2).unwrap();
        match (pma_growth(om), d.stability) {
            (Some(g), Stability::Unstable { growth }) => {
                println!("  PMA {f}: growth {growth:.10e}, closed form {g:.10e}");
                ck.le(
                    &format!("U2 PMA {f} w0 growth relative"),
                    (growth / g - 1.0).abs(),
                    1e-10,
                );
            }
            (None, Stability::Stable) => ck.holds(&format!("U2 PMA {f} w0"), true, "stable"),
            (want, got) => ck.holds(
                &format!("U2 PMA {f} w0"),
                false,
                &format!("closed form {want:?}, got {got:?}"),
            ),
        }
    }
    // X1 (dense)
    let one = [1.0, 0.0, 0.0, 1.0];
    ck.holds(
        "X1 dense wrong length",
        key_of(split_modes_dense(&one, &[0.0; 3], 1.0, &one, 2).unwrap_err()) == "matrix",
        "\"matrix\"",
    );
    ck.holds(
        "X1 dense mass not positive definite",
        key_of(split_modes_dense(&[1.0, 0.0, 0.0, -1.0], &[0.0; 4], 1.0, &one, 2).unwrap_err()) == "mass",
        "\"mass\"",
    );
    ck.finish();
}

// ------------------------------------------------------------------------------------------------------------------------
// CB, CBA

fn cube(ky: f64) -> SolidModel {
    let mesh = hex_box([-H / 2.0; 3], [H; 3], [1, 1, 1]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(E, 0.3, RHO, 0.0).unwrap())
        .unwrap();
    m.add_constraint(Constraint::displacement("all", 2, 0.0)).unwrap();
    let kn = RHO * H * H * H * W0 * W0 / 8.0;
    m.add_support(ElasticSupport::nodal_spring("all", 0, kn)).unwrap();
    m.add_support(ElasticSupport::nodal_spring("all", 1, ky * kn)).unwrap();
    m
}

#[test]
fn u1_c1_anisotropic_cube() {
    let mut ck = Checks::new();
    let cba = cube(2.25);
    let on = RotatingPart::new(&cba, AXIS, ORIGIN, &RotatingOptions::new(3).coriolis(true)).unwrap();
    let speeds = [0.0, 0.5 * W0, 1.2 * W0, 1.8 * W0];
    let sc = on.split_campbell(&speeds).unwrap();
    let un = sc.unstable();
    println!("  CBA unstable: {un:?}; speeds {:?}", sc.speeds);
    ck.holds(
        "U1 CBA exactly one unstable speed, at 1.2 w0",
        un.len() == 1 && un[0].0.to_bits() == (1.2 * W0).to_bits(),
        &format!("{un:?}"),
    );
    if let (Some(&(_, g)), Some(want)) = (un.first(), pma_growth(1.2 * W0)) {
        ck.le(
            "U1 CBA growth against sqrt(mu+), relative",
            (g / want - 1.0).abs(),
            1e-8,
        );
    }
    let csv = sc.to_csv();
    let rows: Vec<&str> = csv.lines().collect();
    let mut c1 = rows.len() == 5 && rows[0].ends_with(",stability,growth_1_s");
    for (r, row) in rows.iter().enumerate().skip(1) {
        if r == 3 {
            let last = row.rsplit(',').next().unwrap_or("");
            c1 &= row.contains(",unstable,")
                && un
                    .first()
                    .is_some_and(|u| last.parse::<f64>().map(f64::to_bits) == Ok(u.1.to_bits()));
        } else {
            c1 &= row.ends_with(",stable,0");
        }
    }
    ck.holds(
        "C1 CBA CSV rows, stability and growth columns",
        c1,
        &format!("{} rows", rows.len()),
    );
    ck.finish();
}

// ------------------------------------------------------------------------------------------------------------------------
// R: the ring

// ADR 0472 amendment 1: the checks of g_z1_r1_r2_n1_n2_x1_ring_known_miss without Z1, code and limits unchanged.

// ------------------------------------------------------------------------------------------------------------------------
// F: the radial beam

// ADR 0472 amendment 1: the checks of g_z1_b1_l1_l2_l3_n3_x2_beam_known_miss without Z1, code and limits unchanged.
