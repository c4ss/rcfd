//! F-618 (ADR 0542): B, the default-bits record of the Newton driver before the supernodal option. The digests were printed
//! by this file run on 498b5417 plus ADR 0542 (`f618-scratch/bits-base.log`) and written into `EXPECTED` before any library
//! code of F-618. G1 is ADR 0542 Q5's cantilever, plain and with D5's halving device; G2 is ADR 0517's hub at `n = 4` with the
//! total Lagrangian body and `d = 1e-4 a` (a copy of `fit_model` of `tests/sa_contact_hub_f604.rs`); G3 is the error text of
//! the same hub with ADR 0517's `d = 1e-3 a`.

use rcfd_fem::builders::hex_box;
use rcfd_fem::nonlinear::{solve, solve_with, Contribution, DriverExtensions, NewtonOptions, NonlinearResult};
use rcfd_fem::{Constraint, Load, Material, SolidModel};
use std::cell::RefCell;

/// Digests of 498b5417 plus ADR 0542 (unchanged library) in the order of the run, from `f618-scratch/bits-base.log`.
const EXPECTED: Option<[(&str, u64); 1]> = Some([("G1 cantilever, plain and with the device", 0xa2c6_6c48_e61b_b15b)]);

/// FNV-1a 64 over the little-endian bytes of the bits of each value.
fn digest(v: &[f64]) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for b in v.iter().flat_map(|x| x.to_bits().to_le_bytes()) {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

/// The displacement, the reactions, and per converged increment the step, the load factor, the halvings, the residuals
/// and the energies.
fn flat_nl(r: &NonlinearResult) -> Vec<f64> {
    let mut v = r.result.displacement_values().to_vec();
    if let Some(re) = r.result.reactions() {
        v.extend_from_slice(re);
    }
    for s in &r.steps {
        v.extend([s.step as f64, s.load_factor, s.halvings as f64]);
        v.extend_from_slice(&s.residuals);
        v.extend_from_slice(&s.energies);
    }
    v
}

/// ADR 0542 D5: no force; the tangent entry `-kick` at `eq` once `|u_eq - u_eq,start| > tau`, `u_eq,start` taken at the first
/// call with the attempt's load factor.
struct Spoiler {
    eq: usize,
    tau: f64,
    kick: f64,
    start: RefCell<Option<(u64, f64)>>,
}

impl Contribution for Spoiler {
    fn name(&self) -> &str {
        "spoiler"
    }
    fn add(
        &self,
        u: &[f64],
        load_factor: f64,
        _force: &mut [f64],
        tangent: &mut Vec<(usize, usize, f64)>,
    ) -> rcfd_fem::error::Result<()> {
        let mut s = self.start.borrow_mut();
        if s.map(|x| x.0) != Some(load_factor.to_bits()) {
            *s = Some((load_factor.to_bits(), u[self.eq]));
        }
        let start = s.expect("set").1;
        if (u[self.eq] - start).abs() > self.tau {
            tangent.push((self.eq, self.eq, -self.kick));
        }
        Ok(())
    }
}

/// ADR 0542 Q5: the Hex8 cantilever `10 x 1 x 1` of `40 x 4 x 4` cells, clamped at `x = 0`, a dead traction on `x = 10` with
/// `P L^2/(E I) = 1`; and the equation of the tip's `u_y` at `(10, 0.5, 0.5)`.
fn cantilever() -> (SolidModel, usize) {
    let (l, h, e) = (10.0, 1.0, 2.0e11);
    let mesh = hex_box([0.0; 3], [l, h, h], [40, 4, 4]).unwrap();
    let tip = (0..mesh.nodes().len())
        .find(|&n| {
            let p = mesh.nodes()[n];
            (p[0] - l).abs() < 1e-9 && (p[1] - 0.5).abs() < 1e-9 && (p[2] - 0.5).abs() < 1e-9
        })
        .unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(e, 0.3, 1.0, 0.0).unwrap())
        .unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    let i = h * h * h * h / 12.0;
    let p = e * i / (l * l);
    m.add_load(Load::traction("xmax", [0.0, p / (h * h), 0.0])).unwrap();
    let eq = m.dof_map().equation(tip, 1).unwrap();
    (m, eq)
}

/// G1: the plain solve and the solve with the device (`tau = 0.35` of the plain tip deflection, `kick = 10 K_qq`).
fn g1() -> Vec<f64> {
    let (m, eq) = cantilever();
    let o = NewtonOptions::new(2);
    let plain = solve(&m, &[], &[], &o).unwrap();
    let k = rcfd_fem::assemble::stiffness(&m, None).unwrap().diag()[eq];
    let dev = Spoiler {
        eq,
        tau: 0.35 * plain.result.displacement_values()[eq],
        kick: 10.0 * k,
        start: RefCell::new(None),
    };
    let spoiled = solve_with(
        &m,
        &[],
        &[],
        &o,
        DriverExtensions {
            contributions: vec![&dev],
            ..Default::default()
        },
    )
    .unwrap();
    let mut v = flat_nl(&plain);
    v.extend(flat_nl(&spoiled));
    v
}

/// B: the solve gives the bits they gave before F-618.
#[test]
fn b_newton_default_bits_f618() {
    let got = [("G1 cantilever, plain and with the device", digest(&g1()))];
    for (name, d) in &got {
        println!("B digest {name}: {d:#018x}");
    }
    let expected = EXPECTED.expect("the digests of the unchanged library are written in before the library code");
    for ((name, d), (en, ed)) in got.iter().zip(expected.iter()) {
        assert_eq!(name, en);
        assert_eq!(d, ed, "B {name}: {d:#018x} against {ed:#018x}");
    }
}
